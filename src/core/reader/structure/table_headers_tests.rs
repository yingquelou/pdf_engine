//! `/Headers` 表头引用完整性诊断的单元测试（ISO 32000-1 14.8.5.7 Table 348）。

use super::tests::{arr, element, insert, name, struct_root};
use super::{TableHeaderRule, TableHeaderViolation};
use crate::core::reader::structure::StructureTree;
use crate::core::types::{Dict, Document, Value};

const ROOT: i64 = 2;

fn tree_of(document: &Document) -> StructureTree {
    document
        .structure_tree()
        .expect("structure tree parses")
        .expect("structure tree is present")
}

/// 顶层一个 TD（对象 5），其 `/Headers` 指向 `target_id`；另给一个
/// 目标元素（对象 6）声明 `/ID`，由 `/IDTree` 映射到它。
/// `target_type` 为目标元素的 `/S`。
fn document_with_headers(target_id: &str, target_type: &str) -> Document {
    let root = struct_root(
        Dict::new()
            .insert("K", arr(vec![Value::Ref(5, 0), Value::Ref(6, 0)]))
            .insert(
                "IDTree",
                Value::Dict(Dict::new().insert(
                    "Names",
                    arr(vec![Value::String(target_id.into()), Value::Ref(6, 0)]),
                )),
            ),
    );
    let doc = super::tests::document_with_root(root);
    let id_bytes = target_id.as_bytes();
    let mut hex = String::new();
    for byte in id_bytes {
        hex.push_str(&format!("{byte:02X}"));
    }
    let headers_value = Value::HexString(hex);
    let cell = element("TD", ROOT).insert(
        "A",
        Value::Dict(
            Dict::new()
                .insert("O", name("Table"))
                .insert("Headers", arr(vec![headers_value])),
        ),
    );
    insert(&doc, 5, Value::Dict(cell));
    insert(&doc, 6, Value::Dict(element(target_type, ROOT).insert("ID", Value::String(target_id.into()))));
    doc
}

fn violation(id: &str, rule: TableHeaderRule) -> TableHeaderViolation {
    TableHeaderViolation {
        element: 0,
        header_index: 0,
        id: id.as_bytes().to_vec(),
        rule,
    }
}

#[test]
fn table_headers_accept_reference_to_header_cell() {
    let doc = document_with_headers("h1", "TH");
    assert!(tree_of(&doc).table_header_violations().is_empty());
}

#[test]
fn table_headers_report_unresolvable_id() {
    let doc = document_with_headers("h1", "TH");
    // IDTree 映射的是 h1，但单元格却声明另一个未声明的 ID。
    let tree = tree_of(&doc);
    let cell = tree.element(0).expect("TD element");
    let mut dict = cell.dict.clone();
    if let Some(Value::Dict(attributes)) = dict.get("A") {
        let attributes = attributes
            .clone()
            .insert("Headers", arr(vec![Value::String("missing".into())]));
        dict = dict.insert("A", Value::Dict(attributes));
    }
    insert(&doc, 5, Value::Dict(dict));
    let tree = tree_of(&doc);
    assert_eq!(
        tree.table_header_violations(),
        vec![violation("missing", TableHeaderRule::Unresolvable)]
    );
}

#[test]
fn table_headers_report_non_header_target() {
    let doc = document_with_headers("h1", "P");
    assert_eq!(
        tree_of(&doc).table_header_violations(),
        vec![violation("h1", TableHeaderRule::NotHeaderCell)]
    );
}
