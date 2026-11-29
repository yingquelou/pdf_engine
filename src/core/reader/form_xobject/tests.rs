use crate::core::types::{Array, Dict, Document, Object, StreamData, Trailer, Value};

use super::{FormXObjectError, identity_matrix};

fn dict(entries: Vec<(&str, Value)>) -> Dict {
    let mut dict = Dict::new();
    for (key, value) in entries {
        dict = dict.insert(key, value);
    }
    dict
}

fn form(entries: Vec<(&str, Value)>) -> Value {
    Value::Stream(dict(entries), StreamData::Owned(b"0 0 m 1 1 l S".to_vec()))
}

fn numbers(values: &[f64]) -> Value {
    Value::Array(Array(
        values
            .iter()
            .map(|v| Value::Float(*v))
            .collect(),
    ))
}

fn document_with_objects(objects: Vec<(i64, Value)>) -> Document {
    let mut document = Document::new();
    for (num, value) in objects {
        document.set_object(Object::new(num, 0, value));
    }
    document.trailer = Trailer {
        dict: Dict::new()
            .insert("Root", Value::Ref(1, 0))
            .insert("Size", Value::Integer(64)),
    };
    document
}

fn document_with_page_xobject(name: &str, xobject: Value) -> Document {
    document_with_objects(vec![
        (
            1,
            Value::Dict(dict(vec![
                ("Type", Value::Name("Catalog".into())),
                ("Pages", Value::Ref(2, 0)),
            ])),
        ),
        (
            2,
            Value::Dict(dict(vec![
                ("Type", Value::Name("Pages".into())),
                ("Kids", Value::Array(Array(vec![Value::Ref(3, 0)]))),
                ("Count", Value::Integer(1)),
            ])),
        ),
        (
            3,
            Value::Dict(dict(vec![
                ("Type", Value::Name("Page".into())),
                ("Parent", Value::Ref(2, 0)),
                (
                    "Resources",
                    Value::Dict(dict(vec![(
                        "XObject",
                        Value::Dict(dict(vec![(name, Value::Ref(4, 0))])),
                    )])),
                ),
            ])),
        ),
        (4, xobject),
    ])
}

fn assert_invalid(value: Value, needle: &str) {
    let document = Document::new();
    match document.form_xobject(&value) {
        Err(error) => {
            let message = error.to_string();
            assert!(
                message.contains(needle),
                "error {message:?} should mention {needle}"
            );
        }
        Ok(form) => panic!("expected an invalid form XObject, got {form:?}"),
    }
}

#[test]
fn form_xobject_reads_table_95_entries_with_defaults() {
    let document = Document::new();
    let value = form(vec![
        ("Type", Value::Name("XObject".into())),
        ("Subtype", Value::Name("Form".into())),
        ("BBox", numbers(&[10.0, 20.0, 110.0, 120.0])),
        (
            "Resources",
            Value::Dict(dict(vec![(
                "Font",
                Value::Dict(dict(vec![("F1", Value::Ref(9, 0))])),
            )])),
        ),
    ]);
    let form = document.form_xobject(&value).expect("form should parse");

    assert_eq!(form.bbox.llx, 10.0);
    assert_eq!(form.bbox.lly, 20.0);
    assert_eq!(form.bbox.urx, 110.0);
    assert_eq!(form.bbox.ury, 120.0);
    assert_eq!(form.matrix, identity_matrix(), "/Matrix defaults to identity");
    assert!(form.resources.is_some());
    assert_eq!(form.group, None);
    assert_eq!(form.struct_parent, None);
    assert_eq!(form.struct_parents, None);
    assert!(form.other.is_empty());
}

#[test]
fn form_xobject_normalizes_bbox_and_reads_matrix() {
    let document = Document::new();
    let value = form(vec![
        ("Subtype", Value::Name("Form".into())),
        ("FormType", Value::Integer(1)),
        ("BBox", numbers(&[200.0, 300.0, 0.0, 0.0])),
        ("Matrix", numbers(&[1.0, 0.0, 0.0, 1.0, 5.0, 7.0])),
    ]);
    let form = document.form_xobject(&value).expect("form should parse");

    assert_eq!(
        (form.bbox.llx, form.bbox.lly, form.bbox.urx, form.bbox.ury),
        (0.0, 0.0, 200.0, 300.0),
        "BBox is normalized per 7.9.5"
    );
    assert_eq!(form.matrix, [1.0, 0.0, 0.0, 1.0, 5.0, 7.0]);
}

#[test]
fn form_xobject_resolves_indirect_references() {
    let document = document_with_objects(vec![
        (10, Value::Name("Form".into())),
        (11, Value::Integer(42)),
        (
            12,
            form(vec![
                ("Subtype", Value::Ref(10, 0)),
                ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
                ("StructParent", Value::Ref(11, 0)),
            ]),
        ),
    ]);
    let form = document
        .form_xobject(&Value::Ref(12, 0))
        .expect("indirect form should parse");
    assert_eq!(form.struct_parent, Some(42));
}

#[test]
fn form_xobject_preserves_unmodeled_entries() {
    let document = Document::new();
    let metadata = Value::Ref(20, 0);
    let piece_info = Value::Dict(dict(vec![("App", Value::Ref(21, 0))]));
    let value = form(vec![
        ("Subtype", Value::Name("Form".into())),
        ("BBox", numbers(&[0.0, 0.0, 10.0, 10.0])),
        ("Metadata", metadata.clone()),
        ("PieceInfo", piece_info.clone()),
        ("Name", Value::Name("FM1".into())),
        ("OC", Value::Ref(22, 0)),
    ]);
    let form = document.form_xobject(&value).expect("form should parse");

    assert_eq!(form.other.get("Metadata"), Some(&metadata));
    assert_eq!(form.other.get("PieceInfo"), Some(&piece_info));
    assert_eq!(
        form.other.get("Name"),
        Some(&Value::Name("FM1".into()))
    );
    assert_eq!(form.other.get("OC"), Some(&Value::Ref(22, 0)));
}

#[test]
fn form_xobject_rejects_struct_parent_pair() {
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
            ("StructParent", Value::Integer(1)),
            ("StructParents", Value::Integer(2)),
        ]),
        "mutually exclusive",
    );
}

#[test]
fn form_xobject_rejects_malformed_shape() {
    assert_invalid(Value::Dict(Dict::new()), "must be a stream");
    assert_invalid(
        form(vec![("BBox", numbers(&[0.0, 0.0, 1.0, 1.0]))]),
        "/Subtype is required",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Image".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
        ]),
        "/Subtype must be /Form",
    );
    assert_invalid(
        form(vec![
            ("Type", Value::Name("Page".into())),
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
        ]),
        "/Type must be /XObject",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("FormType", Value::Integer(2)),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
        ]),
        "/FormType must be 1",
    );
    assert_invalid(
        form(vec![("Subtype", Value::Name("Form".into()))]),
        "/BBox is required",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0])),
        ]),
        "exactly 4 numbers",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
            ("Matrix", numbers(&[1.0, 0.0, 0.0, 1.0])),
        ]),
        "exactly 6 numbers",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, f64::INFINITY, 1.0])),
        ]),
        "must be finite",
    );
    assert_invalid(
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 1.0, 1.0])),
            ("StructParent", Value::Name("bad".into())),
        ]),
        "/StructParent must be an integer",
    );
}

#[test]
fn page_form_xobject_reads_and_decodes_names() {
    let document = document_with_page_xobject(
        "F#6Frm1",
        form(vec![
            ("Subtype", Value::Name("Form".into())),
            ("BBox", numbers(&[0.0, 0.0, 50.0, 50.0])),
        ]),
    );
    let form = document
        .page_form_xobject(0, "Form1")
        .expect("lookup should succeed")
        .expect("form should exist");
    assert_eq!((form.bbox.urx, form.bbox.ury), (50.0, 50.0));

    assert!(
        document
            .page_form_xobject(0, "Missing")
            .expect("lookup should succeed")
            .is_none()
    );
}

#[test]
fn form_xobject_error_variant_is_stable() {
    let document = Document::new();
    let error = document.form_xobject(&Value::Null).unwrap_err();
    assert!(matches!(error, FormXObjectError::Invalid(_)));
    assert!(error.to_string().contains("form XObject"));
}
