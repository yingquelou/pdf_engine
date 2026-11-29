//! 未知子类型保留与非法动作字典的 typed error 测试（12.6.2）。

use crate::core::types::{Dict, Value};

use super::*;

#[test]
fn unknown_action_subtype_is_preserved() {
    let doc = document_with_pages(1);
    let action = Value::Dict(action_dict("Hologram"));
    assert_eq!(
        doc.action(&action).unwrap(),
        Action::Unknown {
            subtype: "Hologram".into()
        }
    );
}
#[test]
fn malformed_actions_are_typed_errors() {
    let doc = document_with_pages(1);

    let cases = [
        Value::Dict(Dict::new()),
        Value::Dict(Dict::new().insert("S", Value::Integer(1))),
        Value::Dict(action_dict("GoTo")),
        Value::Dict(action_dict("GoToR").insert("F", Value::String("a.pdf".into()))),
        Value::Dict(
            action_dict("Launch")
                .insert("F", Value::String("a.exe".into()))
                .insert("NewWindow", Value::Integer(1)),
        ),
        Value::Dict(action_dict("URI").insert("URI", Value::Integer(1))),
        Value::Dict(action_dict("JavaScript")),
        Value::Dict(
            action_dict("GoToR")
                .insert("F", Value::Integer(1))
                .insert("D", Value::Integer(0)),
        ),
        Value::Dict(
            action_dict("GoToR")
                .insert("F", Value::String("a.pdf".into()))
                .insert("D", Value::Bool(true)),
        ),
        Value::Integer(3),
    ];
    for case in cases {
        assert!(
            matches!(doc.action(&case), Err(ActionError::Malformed(_))),
            "{case:?}"
        );
    }

    let missing_page =
        Value::Dict(action_dict("GoTo").insert("D", arr(vec![Value::Ref(99, 0), name("Fit")])));
    assert_eq!(
        doc.action(&missing_page),
        Err(ActionError::PageNotFound),
        "未知页面应返回 PageNotFound"
    );
}

#[test]
fn action_entries_preserve_unmodeled_entries() {
    let doc = document_with_pages(1);
    let mut dict = action_dict("URI");
    dict = dict.insert("URI", Value::String("https://example.test".into()));
    // 厂商扩展键：类型化 Action::Uri 不解释它，原始视图须保留。
    dict = dict.insert("CustomExtension", Value::Ref(77, 0));
    dict = dict.insert("ExtraFlag", Value::Bool(true));
    doc.set_object(crate::core::types::Object::new(
        77,
        0,
        Value::String("extension payload".into()),
    ));

    let entries = doc.action_entries(&Value::Dict(dict)).expect("entries");
    assert_eq!(
        entries.get("S").and_then(Value::as_name),
        Some("URI")
    );
    assert_eq!(
        entries.get("CustomExtension"),
        Some(&Value::String("extension payload".into())),
        "间接引用应解一层且未建模条目保留"
    );
    assert_eq!(entries.get("ExtraFlag"), Some(&Value::Bool(true)));

    // 类型化视图仍只解释已知条目。
    let typed = doc
        .action(&Value::Dict(action_dict("URI").insert("URI", Value::String("https://example.test".into()))))
        .expect("typed action");
    assert_eq!(typed, Action::Uri("https://example.test".into()));

    assert!(
        matches!(doc.action_entries(&Value::Integer(7)), Err(ActionError::Malformed(_))),
        "非字典值应类型化拒绝"
    );
}
