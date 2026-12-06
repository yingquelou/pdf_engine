//! 12.6.3 附加动作字典读端测试：注解 Table 194 / 页面 Table 195 /
//! 目录 Table 197 的标准事件类型化、未知名保留与错误路径。

use crate::core::types::{Dict, Object, Value};

use super::*;

fn action(js: &str) -> Value {
    Value::Dict(
        Dict::new()
            .insert("Type", Value::Name("Action".into()))
            .insert("S", Value::Name("JavaScript".into()))
            .insert("JS", Value::String(js.to_owned())),
    )
}

fn aa(events: &[(&str, Value)]) -> Value {
    let mut dict = Dict::new();
    for (key, value) in events {
        dict = dict.insert(*key, value.clone());
    }
    Value::Dict(dict)
}

#[test]
fn annotation_aa_standard_events_are_typed_and_others_preserved() {
    let doc = document_with_pages(1);
    const ANNOT: i64 = 100;
    let annot = Dict::new()
        .insert("Type", Value::Name("Annot".into()))
        .insert("Subtype", Value::Name("Link".into()))
        .insert("Rect", arr(vec![
            Value::Integer(0),
            Value::Integer(0),
            Value::Integer(10),
            Value::Integer(10),
        ]))
        .insert(
            "AA",
            aa(&[
                ("E", action("enter")),
                ("X", action("exit")),
                ("D", action("down")),
                ("U", action("up")),
                ("Fo", action("focus")),
                ("Bl", action("blur")),
                ("PO", action("page open")),
                ("PC", action("page close")),
                ("PV", action("page visible")),
                ("PI", action("page invisible")),
                ("ZZ", Value::Name("vendor".into())),
            ]),
        );
    doc.set_object(Object::new(ANNOT, 0, Value::Dict(annot)));
    let page = Dict::new()
        .insert("Type", Value::Name("Page".into()))
        .insert("Annots", arr(vec![Value::Ref(ANNOT, 0)]));
    doc.set_object(Object::new(PAGE_BASE, 0, Value::Dict(page)));
    let annotations = doc.page_annotations(0).expect("parse annotation");
    let parsed = &annotations[0];
    let actions = doc
        .annotation_actions(parsed)
        .expect("parse annotation /AA")
        .expect("present");
    let mut calls = Vec::new();
    for key in [
        "E", "X", "D", "U", "Fo", "Bl", "PO", "PC", "PV", "PI",
    ] {
        match actions.get(key).expect(key) {
            Action::JavaScript(js) => calls.push(js.as_str()),
            other => panic!("unexpected action for /{key}: {other:?}"),
        }
    }
    assert_eq!(
        calls,
        vec![
            "enter", "exit", "down", "up", "focus", "blur", "page open", "page close",
            "page visible", "page invisible"
        ]
    );
    assert!(actions.has_standard());
    assert!(actions.has_pdf_15());
    assert_eq!(actions.other.len(), 1);
    assert_eq!(actions.other[0].0, "ZZ");
}

#[test]
fn page_and_catalog_aa_are_typed() {
    let doc = document_with_pages(1);
    let page = Dict::new()
        .insert("Type", Value::Name("Page".into()))
        .insert("AA", aa(&[("O", action("open")), ("C", action("close"))]));
    doc.set_object(Object::new(PAGE_BASE, 0, Value::Dict(page)));

    let mut catalog = Dict::new()
        .insert("Type", Value::Name("Catalog".into()))
        .insert("Pages", Value::Ref(PAGES_OBJECT, 0))
        .insert(
            "AA",
            aa(&[
                ("WC", action("wc")),
                ("WS", action("ws")),
                ("DS", action("ds")),
                ("WP", action("wp")),
                ("DP", action("dp")),
            ]),
        );
    doc.set_object(Object::new(1, 0, Value::Dict(std::mem::take(&mut catalog))));

    let page_actions = doc
        .page_actions(0)
        .expect("parse page /AA")
        .expect("present");
    assert!(matches!(
        page_actions.open,
        Some(Action::JavaScript(ref js)) if js == "open"
    ));
    assert!(matches!(
        page_actions.close,
        Some(Action::JavaScript(ref js)) if js == "close"
    ));
    assert!(page_actions.has_standard());

    let catalog_actions = doc
        .catalog_actions()
        .expect("parse catalog /AA")
        .expect("present");
    for (key, expected) in [
        ("WC", "wc"),
        ("WS", "ws"),
        ("DS", "ds"),
        ("WP", "wp"),
        ("DP", "dp"),
    ] {
        assert!(
            matches!(
                catalog_actions.get(key),
                Some(Action::JavaScript(js)) if js == expected
            ),
            "/{key} must round-trip"
        );
    }
    assert!(catalog_actions.has_standard());
}

#[test]
fn malformed_aa_entries_are_typed_errors() {
    let doc = document_with_pages(1);
    let page = Dict::new()
        .insert("Type", Value::Name("Page".into()))
        .insert("AA", aa(&[("O", Value::Name("not an action".into()))]));
    doc.set_object(Object::new(PAGE_BASE, 0, Value::Dict(page)));
    let error = doc.page_actions(0).expect_err("malformed /AA");
    assert!(matches!(error, ActionError::Malformed(_)));

    let mut catalog = Dict::new()
        .insert("Type", Value::Name("Catalog".into()))
        .insert("Pages", Value::Ref(PAGES_OBJECT, 0))
        .insert("AA", Value::Name("not a dict".into()));
    doc.set_object(Object::new(1, 0, Value::Dict(std::mem::take(&mut catalog))));
    let error = doc.catalog_actions().expect_err("malformed catalog /AA");
    assert!(matches!(error, ActionError::Malformed(_)));
}

#[test]
fn catalog_open_action_parses_destination_and_action_forms() {
    let doc = document_with_pages(2);

    // 显式目标数组：页号经页面树映射为 0 基索引。
    let mut catalog = Dict::new()
        .insert("Type", Value::Name("Catalog".into()))
        .insert("Pages", Value::Ref(PAGES_OBJECT, 0))
        .insert(
            "OpenAction",
            arr(vec![page_ref(1), Value::Name("Fit".into())]),
        );
    doc.set_object(Object::new(1, 0, Value::Dict(std::mem::take(&mut catalog))));
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        super::OpenAction::Destination(super::OutlineDestination::Explicit(destination)) => {
            assert_eq!(destination.page(), 1);
        }
        other => panic!("unexpected open action: {other:?}"),
    }

    // 命名目标形态。
    let mut catalog = Dict::new()
        .insert("Type", Value::Name("Catalog".into()))
        .insert("Pages", Value::Ref(PAGES_OBJECT, 0))
        .insert("OpenAction", Value::Name("intro".into()));
    doc.set_object(Object::new(1, 0, Value::Dict(std::mem::take(&mut catalog))));
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        super::OpenAction::Destination(super::OutlineDestination::Named(name)) => {
            assert_eq!(name, "intro");
        }
        other => panic!("unexpected open action: {other:?}"),
    }

    // 动作字典形态。
    let mut catalog = Dict::new()
        .insert("Type", Value::Name("Catalog".into()))
        .insert("Pages", Value::Ref(PAGES_OBJECT, 0))
        .insert("OpenAction", action("on open"));
    doc.set_object(Object::new(1, 0, Value::Dict(std::mem::take(&mut catalog))));
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        super::OpenAction::Action(Action::JavaScript(js)) => assert_eq!(js, "on open"),
        other => panic!("unexpected open action: {other:?}"),
    }
}
