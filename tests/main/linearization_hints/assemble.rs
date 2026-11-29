//! 附录 F.4 多表 hint 流装配的集成验证：各 `encode_*` 产出的表字节经
//! `assemble_hint_stream` 拼接后，页偏移表恒在流偏移 0，其余表按 Table F.2
//! 键给出的位置可被读端类型化解析回原值（字节对齐、残位补零、位置互校）。

use std::collections::BTreeMap;

use pdf_engine::core::reader::linearization::hints::GenericHintTable;
use pdf_engine::core::writer::linearization::{HintTableEncoder, assemble_hint_stream};

use super::*;

#[test]
fn assembled_hint_stream_roundtrips_keyed_tables_through_reader() {
    let encoder = HintTableEncoder::new();

    // 页偏移表：先用读端集成脚手架的位写手造一张占位表（内容由 F.4.1 解析，
    // 本用例只关心它恒在偏移 0 与其字节长度），再让装配器拼接。
    let mut page_offset = BitWriter::default();
    for value in [1u64, 6000, 2, 12, 120, 5, 2, 4, 40, 7000, 1, 900] {
        page_offset.unsigned(value, 32);
    }
    let page_offset = page_offset.finish();
    assert_eq!(page_offset.len(), 48);

    let outline = GenericHintTable {
        key: "O",
        first_object_number: 21,
        first_object_location: 8000,
        object_count: 3,
        group_length: 512,
        start_byte: 0,
        bits_consumed: 128,
    };
    let destinations = GenericHintTable {
        key: "E",
        first_object_number: 30,
        first_object_location: 9000,
        object_count: 2,
        group_length: 256,
        start_byte: 0,
        bits_consumed: 128,
    };
    let outline_bytes = encoder.encode_generic_table(&outline).expect("outline encode");
    let dest_bytes = encoder.encode_generic_table(&destinations).expect("dest encode");
    assert_eq!(outline_bytes.len(), 16);
    assert_eq!(dest_bytes.len(), 16);

    let mut tables = BTreeMap::new();
    tables.insert("O".to_string(), outline_bytes);
    tables.insert("E".to_string(), dest_bytes);
    let assembled = assemble_hint_stream(&page_offset, &tables).expect("assemble");

    assert_eq!(assembled.page_offset_len, 48);
    assert_eq!(assembled.bytes.len(), 48 + 16 + 16);
    assert_eq!(assembled.positions.len(), 2);
    assert_eq!(assembled.positions["E"], 48);
    assert_eq!(assembled.positions["O"], 64);

    let parsed_outline = GenericHintTable::parse(
        &assembled.bytes,
        assembled.positions["O"] as usize,
        "O",
    )
    .expect("parse outline at assembled position");
    assert_eq!(parsed_outline.first_object_number, 21);
    assert_eq!(parsed_outline.first_object_location, 8000);
    assert_eq!(parsed_outline.object_count, 3);
    assert_eq!(parsed_outline.group_length, 512);
    assert_eq!(parsed_outline.start_byte, 64);
    assert_eq!(parsed_outline.bits_consumed, 128);

    let parsed_dest = GenericHintTable::parse(
        &assembled.bytes,
        assembled.positions["E"] as usize,
        "E",
    )
    .expect("parse destinations at assembled position");
    assert_eq!(parsed_dest.first_object_number, 30);
    assert_eq!(parsed_dest.object_count, 2);
    assert_eq!(parsed_dest.start_byte, 48);
}
