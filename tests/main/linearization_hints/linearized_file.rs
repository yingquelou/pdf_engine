//! 附录 F 线性化文件写端的集成验证：`write_linearized` 产出的字节应被本库
//! 读端按线性化路径识别——Table F.1 的 `/L` `/H` `/O` `/E` `/T` 全部类型化，
//! `/L` 等于实际文件长度，hint 流位置由 Table F.2 键定位。

use std::collections::BTreeMap;

use pdf_engine::core::types::{Dict, PdfVersion, Value};
use pdf_engine::core::writer::linearization::{
    AssembledHintStream, LinearizedFile, assemble_hint_stream, write_linearized,
};

use super::*;

fn linearized_bytes() -> (Vec<u8>, AssembledHintStream) {
    let mut tables = BTreeMap::new();
    tables.insert("S".to_string(), vec![1, 2, 3, 4]);
    let hints = assemble_hint_stream(&[9, 9, 9, 9, 9, 9, 9, 9], &tables).expect("assemble");
    let input = LinearizedFile {
        version: PdfVersion::V1_7,
        catalog_num: 4,
        first_page_num: 5,
        first_group: vec![
            (
                4,
                Value::Dict(Dict::new().insert("Type", Value::Name("Catalog".into()))),
            ),
            (
                5,
                Value::Dict(
                    Dict::new()
                        .insert("Type", Value::Name("Page".into()))
                        .insert(
                            "MediaBox",
                            Value::Array(
                                crate::core::types::Array::new()
                                    .push(Value::Integer(0))
                                    .push(Value::Integer(0))
                                    .push(Value::Integer(612))
                                    .push(Value::Integer(792)),
                            ),
                        )
                        .insert("Resources", Value::Dict(Dict::new())),
                ),
            ),
        ],
        second_group: vec![
            (
                1,
                Value::Dict(Dict::new().insert("Type", Value::Name("Font".into()))),
            ),
            (
                2,
                Value::Dict(Dict::new().insert("Type", Value::Name("Info".into()))),
            ),
        ],
        hints: &hints,
    };
    let bytes = write_linearized(&input).expect("write");
    (bytes, hints)
}

#[test]
fn written_linearized_file_is_detected_by_reader() {
    let (bytes, _hints) = linearized_bytes();
    let document = parse_buf(&bytes);
    let info = document
        .linearization()
        .expect("linearization parse")
        .expect("file should be detected as linearized");

    assert_eq!(info.object_number, 3);
    assert_eq!(info.first_page_object, Some(5));
    assert_eq!(info.declared_file_length, Some(bytes.len() as u64));
    assert!(info.hint_streams.is_some());
    assert_eq!(info.first_page_object, Some(5));
    assert!(
        info.is_consistent(),
        "generated linearized file should satisfy all Appendix F shall checks: {:?}",
        info.issues
    );
}

#[test]
fn written_linearized_file_hint_positions_are_located() {
    let (bytes, hints) = linearized_bytes();
    let document = parse_buf(&bytes);
    let hints_info = document
        .linearization_hints()
        .expect("hint parse")
        .expect("hint stream should be parsed");
    assert_eq!(
        hints_info.position_of("S"),
        hints.positions.get("S").copied()
    );
}
