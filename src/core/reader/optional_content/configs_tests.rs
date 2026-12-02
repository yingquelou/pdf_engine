//! `/OCProperties /Configs` 备用配置读写模型测试（Table 100/101/103）。

use super::*;
use crate::core::types::{Array, Dict, Document, Object, Trailer, Value};

fn config_dict(entries: Vec<(&str, Value)>) -> Value {
    let mut dict = Dict::new();
    for (key, value) in entries {
        dict = dict.insert(key, value);
    }
    Value::Dict(dict)
}

fn document_with(oc_properties: Value) -> Document {
    let mut doc = Document::new();
    doc.set_object(Object::new(
        1,
        0,
        Value::Dict(
            Dict::new()
                .insert("Type", Value::Name("Catalog".into()))
                .insert("OCProperties", oc_properties),
        ),
    ));
    doc.trailer = Trailer {
        dict: Dict::new().insert("Root", Value::Ref(1, 0)),
    };
    for number in [10, 11, 12] {
        doc.set_object(Object::new(
            number,
            0,
            Value::Dict(
                Dict::new()
                    .insert("Type", Value::Name("OCG".into()))
                    .insert("Name", Value::String(format!("Layer {number}"))),
            ),
        ));
    }
    doc
}

fn base_properties(configs: Value) -> Value {
    let mut dict = Dict::new()
        .insert(
            "OCGs",
            Value::Array(
                Array::new()
                    .push(Value::Ref(10, 0))
                    .push(Value::Ref(11, 0))
                    .push(Value::Ref(12, 0)),
            ),
        )
        .insert(
            "D",
            config_dict(vec![("BaseState", Value::Name("ON".into()))]),
        );
    dict = dict.insert("Configs", configs);
    Value::Dict(dict)
}

#[test]
fn alternate_configurations_read_table_101_entries() {
    let app = config_dict(vec![
        ("Event", Value::Name("Print".into())),
        ("OCGs", Value::Array(Array::new().push(Value::Ref(10, 0)))),
        (
            "Category",
            Value::Array(
                Array::new()
                    .push(Value::Name("View".into()))
                    .push(Value::Name("Print".into())),
            ),
        ),
    ]);
    let config = config_dict(vec![
        ("Name", Value::String("Print layout".into())),
        ("Creator", Value::String("pdf_engine test".into())),
        ("BaseState", Value::Name("OFF".into())),
        ("ON", Value::Array(Array::new().push(Value::Ref(10, 0)))),
        ("OFF", Value::Array(Array::new().push(Value::Ref(11, 0)))),
        ("Intent", Value::Name("View".into())),
        ("AS", Value::Array(Array::new().push(app))),
        (
            "Order",
            Value::Array(
                Array::new()
                    .push(Value::Ref(10, 0))
                    .push(Value::Array(Array::new().push(Value::Ref(11, 0)))),
            ),
        ),
        ("ListMode", Value::Name("VisiblePages".into())),
        (
            "RBGroups",
            Value::Array(Array::new().push(
                Value::Array(
                    Array::new()
                        .push(Value::Ref(11, 0))
                        .push(Value::Ref(12, 0)),
                ),
            )),
        ),
        ("Custom", Value::Integer(7)),
    ]);
    let document = document_with(base_properties(
        Value::Array(Array::new().push(config)),
    ));
    let properties = document
        .optional_content_properties()
        .expect("OCProperties should parse")
        .expect("properties should exist");
    assert_eq!(properties.configs.len(), 1);
    let config = &properties.configs[0];
    assert_eq!(config.name.as_deref(), Some("Print layout"));
    assert_eq!(config.creator.as_deref(), Some("pdf_engine test"));
    assert_eq!(config.base_state, BaseState::Off);
    assert_eq!(config.on, vec![10]);
    assert_eq!(config.off, vec![11]);
    assert_eq!(config.intent, vec!["View"]);
    assert_eq!(config.order, vec![10, 11]);
    assert_eq!(config.list_mode.as_deref(), Some("VisiblePages"));
    assert_eq!(config.radio_groups, vec![vec![11, 12]]);
    assert_eq!(config.other.get("Custom"), Some(&Value::Integer(7)));
    assert_eq!(config.applications.len(), 1);
    let app = &config.applications[0];
    assert_eq!(app.event, UsageEvent::Print);
    assert_eq!(app.groups(), &[10]);
    assert_eq!(app.category, vec!["View", "Print"]);

    assert_eq!(properties.configuration("Print layout"), Some(config));
    assert_eq!(properties.is_visible_in("Print layout", 10), Some(true));
    assert_eq!(properties.is_visible_in("Print layout", 11), Some(false));
    assert_eq!(properties.is_visible_in("Print layout", 12), Some(false));
    assert_eq!(properties.is_visible_in("missing", 10), None);
}

#[test]
fn configs_absent_or_empty_yields_no_alternate_configurations() {
    let without = document_with({
        let mut dict = Dict::new().insert(
            "OCGs",
            Value::Array(Array::new().push(Value::Ref(10, 0))),
        );
        dict = dict.insert(
            "D",
            config_dict(vec![("BaseState", Value::Name("ON".into()))]),
        );
        Value::Dict(dict)
    });
    let properties = without
        .optional_content_properties()
        .expect("parse")
        .expect("properties");
    assert!(properties.configs.is_empty());

    let empty = document_with(base_properties(Value::Array(Array::new())));
    let properties = empty
        .optional_content_properties()
        .expect("parse")
        .expect("properties");
    assert!(properties.configs.is_empty());
}

#[test]
fn malformed_configs_are_typed_errors() {
    fn error_with(configs: Value, needle: &str) {
        let document = document_with(base_properties(configs));
        let error = document
            .optional_content_properties()
            .expect_err("malformed /Configs must error");
        assert!(
            error.to_string().contains(needle),
            "error {error} should mention {needle}"
        );
    }

    error_with(Value::Integer(1), "/Configs must be an array");
    error_with(
        Value::Array(Array::new().push(Value::Integer(1))),
        "/Configs entries must be dictionaries",
    );
    error_with(
        Value::Array(Array::new().push(config_dict(vec![(
            "BaseState",
            Value::Name("Maybe".into()),
        )]))),
        "/BaseState must be /ON, /OFF or /Unchanged",
    );
    error_with(
        Value::Array(Array::new().push(config_dict(vec![(
            "ListMode",
            Value::Name("Some".into()),
        )]))),
        "/ListMode must be /AllPages or /VisiblePages",
    );
    let app = config_dict(vec![("Event", Value::Name("Render".into()))]);
    error_with(
        Value::Array(Array::new().push(config_dict(vec![(
            "AS",
            Value::Array(Array::new().push(app)),
        )]))),
        "/Event must be /View, /Print or /Export",
    );
    let app_without_category = config_dict(vec![("Event", Value::Name("View".into()))]);
    error_with(
        Value::Array(Array::new().push(config_dict(vec![(
            "AS",
            Value::Array(Array::new().push(app_without_category)),
        )]))),
        "/Category is required",
    );
}
