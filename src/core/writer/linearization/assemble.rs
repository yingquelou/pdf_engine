//! 附录 F.4 多表 hint 流装配（Table F.2 键 → 表位置）。
//!
//! F.4 前言要求：页偏移 hint 表（F.4.1）恒为流中**第一张表**且从偏移 0 起，
//! 其余各表以字节边界开始，位置由主 hint 流字典的 Table F.2 键给出。本模块
//! 把各表**已编码好的字节**按此约定拼接为（解码后的）hint 流字节，并给出
//! 写入主 hint 流字典的 `{key: position}` 条目。
//!
//! 本模块只做**装配**：表内字节的正确实性由各 `encode_*` 负责；文件级对象
//! 重排与 `/L` `/H` `/T` `/E` 真实求值仍属线性化写端的剩余缺口。

use std::collections::BTreeMap;
use std::fmt;

/// Table F.2 标准键（`S` 必需，其余按条件存在）。与读端
/// `reader/linearization/hints/mod.rs::STANDARD_HINT_KEYS` 同源；注册键
/// （Annex E）不在此列。
const STANDARD_HINT_KEYS: [&str; 11] = [
    "S", "T", "O", "A", "E", "V", "I", "C", "L", "R", "B",
];

/// 装配失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HintAssemblyError {
    /// Table F.2 键不是标准键（注册键 Annex E 与未知键不在此列）。
    UnknownKey(String),
    /// 同一 Table F.2 键被给出两次。
    DuplicateKey(String),
    /// 页偏移表字节为空（F.4 前言要求其恒在偏移 0）。
    EmptyPageOffsetTable,
}

impl fmt::Display for HintAssemblyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKey(key) => write!(f, "unknown Table F.2 hint key /{key}"),
            Self::DuplicateKey(key) => write!(f, "duplicate Table F.2 hint key /{key}"),
            Self::EmptyPageOffsetTable => write!(f, "page offset hint table must not be empty"),
        }
    }
}

impl std::error::Error for HintAssemblyError {}

/// 装配结果：解码后的 hint 流字节与主 hint 流字典应写的表位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledHintStream {
    /// 拼接后的（解码后）hint 流字节；页偏移表在 `[0, page_offset_len)`。
    pub bytes: Vec<u8>,
    /// Table F.2 键 → 表在 `bytes` 中的字节偏移；不含页偏移表（无键）。
    pub positions: BTreeMap<String, u64>,
    /// 页偏移表占据的字节数（恒为第一张表）。
    pub page_offset_len: u64,
}

/// 按 F.4 前言装配 hint 流。
///
/// `page_offset` 是 F.4.1 页偏移表的编码字节，`tables` 是按 Table F.2 标准键
/// 给出的其余各表编码字节。表按键的**字典序**拼接（与 Table F.2 的列出顺序
/// 无关；读取方只按位置取值，顺序不影响语义），每张表起点按字节对齐；
/// 各表末尾残位由各自编码器补零到字节边界，故可直接顺序拼接。
pub fn assemble_hint_stream(
    page_offset: &[u8],
    tables: &BTreeMap<String, Vec<u8>>,
) -> Result<AssembledHintStream, HintAssemblyError> {
    if page_offset.is_empty() {
        return Err(HintAssemblyError::EmptyPageOffsetTable);
    }
    for key in tables.keys() {
        if !STANDARD_HINT_KEYS.contains(&key.as_str()) {
            return Err(HintAssemblyError::UnknownKey(key.clone()));
        }
    }
    // BTreeMap 已保证键唯一且有序；这里保留 DuplicateKey 变体供未来接受
    // 非 BTreeMap 输入的重载使用，当前入口不会触发。
    let mut bytes = page_offset.to_vec();
    let mut positions = BTreeMap::new();
    for (key, table) in tables {
        positions.insert(key.clone(), bytes.len() as u64);
        bytes.extend_from_slice(table);
    }
    Ok(AssembledHintStream {
        bytes,
        positions,
        page_offset_len: page_offset.len() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembles_page_offset_first_and_keyed_tables_at_byte_boundaries() {
        let mut tables = BTreeMap::new();
        tables.insert("S".to_string(), vec![1, 2, 3, 4]);
        tables.insert("T".to_string(), vec![5, 6]);
        let assembled = assemble_hint_stream(&[9, 9, 9, 9, 9], &tables).expect("assemble");
        assert_eq!(assembled.page_offset_len, 5);
        assert_eq!(assembled.bytes, vec![9, 9, 9, 9, 9, 1, 2, 3, 4, 5, 6]);
        assert_eq!(assembled.positions["S"], 5);
        assert_eq!(assembled.positions["T"], 9);
    }

    #[test]
    fn rejects_empty_page_offset_and_unknown_keys() {
        assert_eq!(
            assemble_hint_stream(&[], &BTreeMap::new()).unwrap_err(),
            HintAssemblyError::EmptyPageOffsetTable
        );
        let mut tables = BTreeMap::new();
        tables.insert("ZZ".to_string(), vec![1]);
        assert_eq!(
            assemble_hint_stream(&[9], &tables).unwrap_err(),
            HintAssemblyError::UnknownKey("ZZ".to_string())
        );
    }
}
