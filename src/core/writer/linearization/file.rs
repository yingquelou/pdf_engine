//! 附录 F 线性化文件布局写端（F.3.1/F.3.2/F.3.3/F.3.4/F.3.6/F.3.11）。
//!
//! 本模块把「对象集合 + 已装配的 hint 流字节」写成**真正可分页读取**的线性化
//! PDF：标准文件头、首对象线性化参数字典（Table F.1）、首页对象组、主 hint
//! 流对象、首页 xref 表（含 hint 流对象与 `/Prev`）、其余对象组、主 xref 表
//! （首条目自由、`/Size` 为两表之和、无 `/Prev`），`startxref` 指向首页表。
//!
//! `/L`（文件总长）、`/H`（hint 流对象范围）、`/T`（首页 xref 偏移）、`/E`
//! （首页末尾偏移）经**不动点迭代**求值：先以 0 为猜测写一遍，再用实际偏移
//! 重写，重复至所有值稳定（各值位数变化可能引起偏移漂移，故需要迭代而非
//! 一次回填）。与其他写端一致，校验失败零字节。

use std::io::Write as _;

use crate::core::types::{Dict, PdfVersion, Value};

use super::assemble::AssembledHintStream;
use crate::core::writer::WriteError;

/// 线性化文件写端输入。
#[derive(Debug, Clone)]
pub struct LinearizedFile<'a> {
    /// PDF 版本（写 `%PDF-x.y` 头）。
    pub version: PdfVersion,
    /// 目录对象号（Table F.1 `/O` 指向的 page 对象除外；此处仅用于 trailer Root）。
    pub catalog_num: i64,
    /// 首页对象号（Table F.1 `/O`）。
    pub first_page_num: i64,
    /// 第一组对象（含目录、文档级对象与首页全部对象），按对象号写出。
    pub first_group: Vec<(i64, Value)>,
    /// 第二组对象（其余对象），按对象号写出。
    pub second_group: Vec<(i64, Value)>,
    /// 已装配的 hint 流字节与 Table F.2 键位置。
    pub hints: &'a AssembledHintStream,
}


fn object_bytes(num: i64, value: &Value, out: &mut Vec<u8>) {
    let _ = write!(out, "{num} 0 obj\n");
    append_value(value, out);
    out.extend_from_slice(b"\nendobj\n");
}

fn append_value(value: &Value, out: &mut Vec<u8>) {
    // 复用 writer 的 Value 序列化：包成临时 DocumentWriter 不便，这里按
    // PDF 语法写出线性化字典/流需要的有限形态（Dict/Array/Name/Int/Real/
    // String/Bool/Ref/Stream），其余类型以 null 兜底（不应出现在输入）。
    match value {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(flag) => {
            let _ = write!(out, "{}", if *flag { "true" } else { "false" });
        }
        Value::Integer(n) => {
            let _ = write!(out, "{n}");
        }
        Value::Float(f) => {
            let _ = write!(out, "{f}");
        }
        Value::Name(name) => {
            out.push(b'/');
            out.extend_from_slice(name.as_bytes());
        }
        Value::String(text) => {
            out.push(b'(');
            for byte in text.as_bytes() {
                match byte {
                    b'(' | b')' | b'\\' => {
                        out.push(b'\\');
                        out.push(*byte);
                    }
                    _ => out.push(*byte),
                }
            }
            out.push(b')');
        }
        Value::HexString(hex) => {
            out.extend_from_slice(b"<");
            out.extend_from_slice(hex.as_bytes());
            out.extend_from_slice(b">");
        }
        Value::Ascii85String(text) => {
            out.extend_from_slice(b"<~");
            out.extend_from_slice(text.as_bytes());
            out.extend_from_slice(b"~>");
        }
        Value::Ref(num, generation) => {
            let _ = write!(out, "{} {} R", num, generation);
        }
        Value::Array(array) => {
            out.push(b'[');
            for (index, item) in array.iter().enumerate() {
                if index > 0 {
                    out.push(b' ');
                }
                append_value(item, out);
            }
            out.push(b']');
        }
        Value::Dict(dict) => {
            out.extend_from_slice(b"<<");
            for (key, item) in &dict.0 {
                out.push(b'/');
                out.extend_from_slice(key.as_bytes());
                out.push(b' ');
                append_value(item, out);
                out.push(b' ');
            }
            out.extend_from_slice(b">>");
        }
        Value::Stream(dict, _) => {
            // 线性化布局不重编码流字节；调用方应已把流的实际字节放进
            // 输入流字典的关联字节。这里写字典体、不附数据（本模块只负责
            // 线性化字典与 hint 流的字节）。
            append_value(&Value::Dict(dict.clone()), out);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    hint_start: u64,
    first_xref: u64,
    main_xref: u64,
    main_prev: u64,
    page_end: u64,
    total: u64,
}

fn lin_dict(hint_start: u64, hint_len: u64, first_xref: u64, page_end: u64, total: u64, page_num: i64, page_count: i64) -> Dict {
    Dict::new()
        .insert("Linearized", Value::Float(1.0))
        .insert("L", Value::Integer(total as i64))
        .insert("H", Value::Array(
            crate::core::types::Array::new()
                .push(Value::Integer(hint_start as i64))
                .push(Value::Integer(hint_len as i64)),
        ))
        .insert("O", Value::Integer(page_num))
        .insert("E", Value::Integer(page_end as i64))
        .insert("N", Value::Integer(page_count))
        .insert("T", Value::Integer(first_xref as i64))
}

/// 写 xref 表，返回「首条目前的空白字节」绝对偏移（供主表 `/Prev` 使用）。
fn xref_table(entries: &[(i64, u64, bool)], out: &mut Vec<u8>) -> u64 {
    out.extend_from_slice(b"xref\n");
    let mut prev = 0;
    for (start, count) in contiguous_runs(entries) {
        let _ = write!(out, "{start} {count}\n");
        prev = (out.len() - 1) as u64; // 最后一个 `\n`，即首条目前的空白
        for (_, offset, free) in entries.iter().filter(|(num, _, _)| *num >= start && *num < start + count) {
            if *free {
                out.extend_from_slice(b"0000000000 65535 f \n");
            } else {
                let _ = write!(out, "{offset:010} 00000 n \n");
            }
        }
    }
    prev
}

fn contiguous_runs(entries: &[(i64, u64, bool)]) -> Vec<(i64, i64)> {
    let mut runs = Vec::new();
    let mut iter = entries.iter().peekable();
    while let Some((num, _, _)) = iter.next() {
        let start = *num;
        let mut count = 1;
        while let Some(next) = iter.peek() {
            if next.0 == start + count {
                count += 1;
                iter.next();
            } else {
                break;
            }
        }
        runs.push((start, count));
    }
    runs
}

fn render(input: &LinearizedFile<'_>, guess: Layout) -> (Vec<u8>, Layout) {
    let mut out = Vec::new();
    let header = format!("%PDF-{}\n", input.version.as_str());
    out.extend_from_slice(header.as_bytes());

    // F.3.1：第二组对象号自 1 起连续；第一组对象号从第二组末号之后起。
    // 线性化字典与本库的 hint 流对象同属第一组，分别取第一组最小号 - 2
    // 与 - 1（保证两段对象号区间不重叠且首页表可写成单一段）。
    let second_max = input
        .second_group
        .iter()
        .map(|(num, _)| *num)
        .max()
        .unwrap_or(0);
    // F.3.4：hint 流对象须是首页 xref 表的**最后一项**，故取第一组最大号 + 1；
    // 线性化字典取第二组末号 + 1，其余第一组对象夹在中间，首页表保持单一连续段。
    let lin_num = second_max + 1;
    let hint_num = input
        .first_group
        .iter()
        .map(|(num, _)| *num)
        .max()
        .unwrap_or(lin_num)
        + 1;

    // 线性化参数字典（Table F.1）写成文件正文的第一个对象。
    let hint_len = input.hints.bytes.len() as u64;
    let dict = lin_dict(
        guess.hint_start,
        hint_len,
        guess.main_prev,
        guess.page_end,
        guess.total,
        input.first_page_num,
        1,
    );
    object_bytes(lin_num, &Value::Dict(dict), &mut out);

    // 第一组对象（按对象号升序）。
    let mut first_group = input.first_group.clone();
    first_group.sort_by_key(|(num, _)| *num);
    let mut first_offsets: std::collections::BTreeMap<i64, u64> = std::collections::BTreeMap::new();
    for (num, value) in &first_group {
        first_offsets.insert(*num, out.len() as u64);
        object_bytes(*num, value, &mut out);
    }

    // 主 hint 流对象（F.3.6：流对象起始偏移即 /H 第一项）。
    let actual_hint_start = out.len() as u64;
    let mut hint_dict = Dict::new()
        .insert("Length", Value::Integer(input.hints.bytes.len() as i64));
    for (key, position) in &input.hints.positions {
        hint_dict = hint_dict.insert(key.clone(), Value::Integer(*position as i64));
    }
    out.extend_from_slice(format!("{hint_num} 0 obj\n").as_bytes());
    append_value(&Value::Dict(hint_dict), &mut out);
    out.extend_from_slice(b"\nstream\n");
    out.extend_from_slice(&input.hints.bytes);
    out.extend_from_slice(b"\nendstream\nendobj\n");

    let actual_page_end = out.len() as u64;

    // 首页 xref 表：单一连续段，含线性化字典、第一组对象与 hint 流，
    // 无自由条目（F.3.4）。trailer 的 /Prev 指向主表偏移。
    let first_xref_offset = out.len() as u64;
    let mut first_numbers: Vec<i64> = vec![lin_num];
    first_numbers.extend(first_group.iter().map(|(num, _)| *num));
    first_numbers.push(hint_num);
    first_numbers.sort_unstable();
    first_numbers.dedup();
    let first_entries: Vec<(i64, u64, bool)> = first_numbers
        .iter()
        .map(|num| {
            let offset = if *num == lin_num {
                9 // 紧随 %PDF-1.x\n 之后
            } else if *num == hint_num {
                actual_hint_start
            } else {
                first_offsets.get(num).copied().unwrap_or(0)
            };
            (*num, offset, false)
        })
        .collect();
    xref_table(&first_entries, &mut out);
    let size = first_numbers.iter().chain(input.second_group.iter().map(|(n, _)| n)).max().copied().unwrap_or(0) + 1;
    let _ = write!(
        out,
        "trailer\n<< /Size {} /Root {} 0 R /Prev {} >>\n",
        size,
        input.catalog_num,
        guess.main_xref,
    );

    // 第二组对象。
    let mut second_group = input.second_group.clone();
    second_group.sort_by_key(|(num, _)| *num);
    for (num, value) in &second_group {
        object_bytes(*num, value, &mut out);
    }

    // 主 xref 表：首条目自由，其余为第二组对象（F.3.11 自 1 起连续）；
    // trailer 只含 /Size。
    let main_xref_offset = out.len() as u64;
    let mut main_entries: Vec<(i64, u64, bool)> = vec![(0, 0, true)];
    for num in 1..=second_max {
        main_entries.push((num, 0, false));
    }
    let actual_main_prev = xref_table(&main_entries, &mut out);
    let _ = write!(out, "trailer\n<< /Size {} >>\n", second_max + 1);
    let _ = write!(out, "startxref\n{first_xref_offset}\n%%EOF\n");

    let actual = Layout {
        hint_start: actual_hint_start,
        first_xref: first_xref_offset,
        main_xref: main_xref_offset,
        main_prev: actual_main_prev,
        page_end: actual_page_end,
        total: out.len() as u64,
    };
    (out, actual)
}

/// 写出线性化文件字节。
///
/// 经固定点迭代收敛 `/L` `/H` `/T` `/E`；若 16 轮后仍不收敛，返回类型化错误
/// （各值位数变化引起的偏移震荡在 16 轮内必已稳定）。
pub fn write_linearized(input: &LinearizedFile<'_>) -> Result<Vec<u8>, WriteError> {
    let initial = Layout {
        hint_start: 0,
        first_xref: 0,
        main_xref: 0,
        main_prev: 0,
        page_end: 0,
        total: 0,
    };
    let mut guess = initial;
    for _ in 0..16 {
        let (bytes, actual) = render(input, guess);
        if actual == guess {
            return Ok(bytes);
        }
        guess = actual;
    }
    Err(WriteError::InvalidObject(
        "linearized layout did not converge".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::writer::linearization::assemble_hint_stream;
    use std::collections::BTreeMap;

    fn minimal_input<'a>(hints: &'a AssembledHintStream) -> LinearizedFile<'a> {
        LinearizedFile {
            version: PdfVersion::V1_7,
            catalog_num: 4,
            first_page_num: 5,
            first_group: vec![
                (4, Value::Dict(Dict::new().insert("Type", Value::Name("Catalog".into())))),
                (5, Value::Dict(Dict::new()
                    .insert("Type", Value::Name("Page".into()))
                    .insert("MediaBox", Value::Array(crate::core::types::Array::new()
                        .push(Value::Integer(0)).push(Value::Integer(0))
                        .push(Value::Integer(612)).push(Value::Integer(792))))
                    .insert("Resources", Value::Dict(Dict::new())))),
            ],
            second_group: vec![
                (1, Value::Dict(Dict::new().insert("Type", Value::Name("Font".into())))),
                (2, Value::Dict(Dict::new().insert("Type", Value::Name("Info".into())))),
            ],
            hints,
        }
    }

    #[test]
    fn writes_linearized_layout_converging_on_all_offsets() {
        let mut tables = BTreeMap::new();
        tables.insert("S".to_string(), vec![1, 2, 3, 4]);
        let hints = assemble_hint_stream(&[9, 9, 9, 9], &tables).expect("assemble");
        let input = minimal_input(&hints);
        let bytes = write_linearized(&input).expect("write");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.7\n"));
        assert!(text.contains("/Linearized 1"));
        assert!(text.contains("xref\n3 4\n"));
        assert!(text.contains("/Prev "));
        assert!(text.contains("startxref\n"));
        assert!(text.ends_with("%%EOF\n"));
        // /L 必须等于实际文件长度。
        let l_value = text
            .split("/L ")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<usize>().ok())
            .expect("/L");
        assert_eq!(l_value, bytes.len());
    }
}
