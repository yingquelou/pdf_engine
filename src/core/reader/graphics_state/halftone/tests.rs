use std::collections::BTreeMap;

use crate::core::types::{Array, Dict, Document, Object, StreamData, Value};

use super::{
    CompositeHalftone, HalftoneModel, Type1Halftone, Type10Halftone, Type16Halftone,
    Type2Halftone, Type6Halftone,
};

fn document_with_objects(objects: Vec<(i64, Value)>) -> Document {
    let document = Document::new();
    for (num, value) in objects {
        document.set_object(Object::new(num, 0, value));
    }
    document
}

fn dict(entries: Vec<(&str, Value)>) -> Dict {
    let mut dict = Dict::new();
    for (key, value) in entries {
        dict = dict.insert(key, value);
    }
    dict
}

fn function_dict() -> Value {
    Value::Dict(dict(vec![
        ("FunctionType", Value::Integer(2)),
        (
            "Domain",
            Value::Array(Array(vec![Value::Integer(0), Value::Integer(1)])),
        ),
        (
            "Range",
            Value::Array(Array(vec![Value::Integer(0), Value::Integer(1)])),
        ),
    ]))
}

fn function_stream() -> Value {
    Value::Stream(
        dict(vec![("Filter", Value::Name("ASCIIHexDecode".into()))]),
        StreamData::Owned(Vec::new()),
    )
}

fn assert_halftone_invalid(document: &Document, value: Value, needle: &str) {
    match document.halftone(&value) {
        Err(error) => {
            let message = error.to_string();
            assert!(
                message.contains(needle),
                "error {message:?} should mention {needle}"
            );
        }
        Ok(model) => panic!("expected an invalid halftone, got {model:?}"),
    }
}

#[test]
fn parses_type1_halftone_dictionary() {
    let document = document_with_objects(vec![(9, function_stream())]);
    let value = Value::Dict(dict(vec![
        ("Type", Value::Name("Halftone".into())),
        ("HalftoneType", Value::Integer(1)),
        ("XFrequency", Value::Float(187.5)),
        ("Angle", Value::Integer(45)),
        ("SpotFunction", Value::Ref(9, 0)),
        ("TransferFunction", function_dict()),
    ]));

    let model = document
        .halftone(&value)
        .expect("type 1 halftone should parse");

    match model {
        HalftoneModel::Type1(Type1Halftone {
            x_frequency,
            angle,
            spot_function,
            transfer_function,
        }) => {
            assert_eq!(x_frequency, 187.5);
            assert_eq!(angle, 45.0);
            assert_eq!(spot_function, function_stream());
            assert_eq!(transfer_function, Some(function_dict()));
        }
        other => panic!("expected a type 1 halftone, got {other:?}"),
    }
}

#[test]
fn parses_type2_halftone_with_uncompensated_flag() {
    let document = Document::new();
    let value = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(2)),
        ("Frequency", Value::Integer(60)),
        ("Angle", Value::Float(75.5)),
        ("Width", Value::Integer(0)),
        ("Uncompensated", Value::Bool(true)),
        ("SpotFunction", function_dict()),
    ]));

    let model = document
        .halftone(&value)
        .expect("type 2 halftone should parse");

    match model {
        HalftoneModel::Type2(Type2Halftone {
            frequency,
            angle,
            width,
            uncompensated,
            spot_function,
            transfer_function,
        }) => {
            assert_eq!(frequency, 60.0);
            assert_eq!(angle, 75.5);
            assert_eq!(width, 0.0);
            assert!(uncompensated);
            assert_eq!(spot_function, function_dict());
            assert_eq!(transfer_function, None);
        }
        other => panic!("expected a type 2 halftone, got {other:?}"),
    }
}

#[test]
fn type3_and_type4_and_named_halftones_are_unmodeled() {
    let document = Document::new();
    // 类型 3/4 是 PostScript 专有类型，PDF Table 129 不列出，保留原值；
    // 类型 5 已在 Table 134 建模，见 type5_halftone_parses_colorants_and_default。
    for kind in 3..=4u8 {
        let value = Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(kind as i64)),
            ("ScreenList", Value::Array(Array(vec![Value::Ref(4, 0)]))),
        ]));
        let model = document
            .halftone(&value)
            .expect("type 3-4 should stay unmodeled");
        assert_eq!(model, HalftoneModel::Unmodeled(value));
    }
    let named = document
        .halftone(&Value::Name("70LineScreen".into()))
        .expect("named halftone reference should stay unmodeled");
    assert_eq!(
        named,
        HalftoneModel::Unmodeled(Value::Name("70LineScreen".into()))
    );
}

#[test]
fn parses_halftone_composite_dictionary() {
    let type3 = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(3)),
        ("ScreenList", Value::Array(Array(vec![Value::Integer(1)]))),
    ]));
    let type1 = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(1)),
        ("XFrequency", Value::Integer(85)),
        ("Angle", Value::Integer(0)),
        ("SpotFunction", function_dict()),
    ]));
    let document = document_with_objects(vec![(5, type3)]);
    let value = Value::Dict(dict(vec![
        ("DefaultHalftoneType", Value::Integer(1)),
        (
            "DefaultColorant",
            Value::Dict(dict(vec![("Cyan", Value::Integer(0))])),
        ),
        ("CY", Value::Ref(5, 0)),
        ("M", type1.clone()),
        (
            "K",
            Value::Array(Array(vec![Value::Integer(1), Value::Integer(2)])),
        ),
        ("*HalftoneType", Value::Integer(1)),
        ("Duplex", Value::Name("DuplexFlipY".into())),
    ]));

    let model = document
        .halftone(&value)
        .expect("composite halftone should parse");

    match model {
        HalftoneModel::Composite(CompositeHalftone {
            default_type,
            colorants,
            other,
        }) => {
            assert_eq!(default_type, Some(1));
            assert_eq!(
                colorants.get("CY"),
                Some(&HalftoneModel::Unmodeled(Value::Ref(5, 0))),
                "indirect unmodeled colorant keeps its written reference"
            );
            assert_eq!(
                colorants.get("K"),
                Some(&HalftoneModel::Unmodeled(Value::Array(Array(vec![
                    Value::Integer(1),
                    Value::Integer(2),
                ]))))
            );
            assert!(
                matches!(colorants.get("M"), Some(HalftoneModel::Type1(_))),
                "inline type 1 colorant must be typed"
            );
            assert_eq!(colorants.len(), 3);
            let mut expected_other: BTreeMap<String, Value> = BTreeMap::new();
            expected_other.insert(
                "DefaultColorant".into(),
                Value::Dict(dict(vec![("Cyan", Value::Integer(0))])),
            );
            expected_other.insert("*HalftoneType".into(), Value::Integer(1));
            expected_other.insert("Duplex".into(), Value::Name("DuplexFlipY".into()));
            assert_eq!(other, expected_other);
        }
        other => panic!("expected a composite halftone, got {other:?}"),
    }
}

#[test]
fn rejects_malformed_halftone_dictionaries() {
    let document = Document::new();
    let good_spot = function_dict();

    assert_halftone_invalid(
        &document,
        Value::Integer(4),
        "halftone must be a dictionary, stream or name",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![("Frequency", Value::Integer(60))])),
        "requires /HalftoneType or /DefaultHalftoneType",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![("HalftoneType", Value::Integer(6))])),
        "halftone /Width is required",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(1)),
            ("XFrequency", Value::Integer(0)),
        ])),
        "/XFrequency must be positive",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(2)),
            ("Frequency", Value::Integer(60)),
            ("Angle", Value::Integer(0)),
            ("Width", Value::Integer(-1)),
            ("SpotFunction", good_spot.clone()),
        ])),
        "/Width must be non-negative",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(1)),
            ("XFrequency", Value::Integer(85)),
            ("Angle", Value::Integer(0)),
        ])),
        "/SpotFunction is required",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(2)),
            ("Frequency", Value::Integer(60)),
            ("Angle", Value::Integer(0)),
            ("Width", Value::Integer(1)),
            ("Uncompensated", Value::Integer(1)),
            ("SpotFunction", good_spot.clone()),
        ])),
        "/Uncompensated must be a boolean",
    );
    assert_halftone_invalid(
        &document,
        Value::Dict(dict(vec![
            ("DefaultHalftoneType", Value::Integer(9)),
            ("CY", good_spot),
        ])),
        "/DefaultHalftoneType must be an integer within 1..=5",
    );
}

#[test]
fn rejects_unresolved_halftone_reference() {
    let document = Document::new();
    let error = document
        .halftone(&Value::Ref(42, 0))
        .expect_err("missing object must fail");
    assert!(
        error
            .to_string()
            .contains("unresolved object reference 42 0 R")
    );
}

fn threshold_stream(entries: Vec<(&str, Value)>, data: Vec<u8>) -> Value {
    Value::Stream(dict(entries), StreamData::Owned(data))
}

#[test]
fn parses_type6_threshold_array_stream() {
    let document = Document::new();
    let stream = threshold_stream(
        vec![
            ("Type", Value::Name("Halftone".into())),
            ("HalftoneType", Value::Integer(6)),
            ("Width", Value::Integer(3)),
            ("Height", Value::Integer(2)),
            ("HalftoneName", Value::String("Screen".into())),
        ],
        vec![0, 64, 128, 192, 255, 32],
    );
    let HalftoneModel::Type6(model) = document.halftone(&stream).expect("type 6 parses") else {
        panic!("expected a type 6 model");
    };
    assert_eq!(
        model,
        Type6Halftone {
            width: 3,
            height: 2,
            samples: vec![0, 64, 128, 192, 255, 32],
            transfer_function: None,
            other: BTreeMap::new(),
        }
    );
    assert!(model.other.get("HalftoneName").is_none());

    // 流长与 Width×Height 不符时类型化拒绝。
    let short = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(6)),
            ("Width", Value::Integer(3)),
            ("Height", Value::Integer(2)),
        ],
        vec![0u8; 5],
    );
    assert_halftone_invalid(&document, short, "expected Width×Height = 6");
    let zero = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(6)),
            ("Width", Value::Integer(0)),
            ("Height", Value::Integer(2)),
        ],
        vec![0u8; 1],
    );
    assert_halftone_invalid(&document, zero, "must be a positive integer");
}

#[test]
fn parses_type10_threshold_array_stream() {
    let document = Document::new();
    let stream = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(10)),
            ("Xsquare", Value::Integer(2)),
            ("Ysquare", Value::Integer(3)),
        ],
        vec![7u8; 13], // 2² + 3²
    );
    let HalftoneModel::Type10(model) = document.halftone(&stream).expect("type 10 parses") else {
        panic!("expected a type 10 model");
    };
    assert_eq!(
        model,
        Type10Halftone {
            x_square: 2,
            y_square: 3,
            samples: vec![7; 13],
            transfer_function: None,
            other: BTreeMap::new(),
        }
    );

    let short = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(10)),
            ("Xsquare", Value::Integer(2)),
            ("Ysquare", Value::Integer(3)),
        ],
        vec![7u8; 12],
    );
    assert_halftone_invalid(&document, short, "expected Xsquare²+Ysquare² = 13");
}

#[test]
fn parses_type16_threshold_array_stream_with_optional_second_rectangle() {
    let document = Document::new();
    let single = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(16)),
            ("Width", Value::Integer(2)),
            ("Height", Value::Integer(2)),
        ],
        // 四个 16 位大端样本。
        vec![0x12, 0x34, 0xAB, 0xCD, 0x00, 0x01, 0xFF, 0xFF],
    );
    let HalftoneModel::Type16(model) = document.halftone(&single).expect("type 16 parses") else {
        panic!("expected a type 16 model");
    };
    assert_eq!(
        model,
        Type16Halftone {
            width: 2,
            height: 2,
            width2: None,
            height2: None,
            samples: vec![0x1234, 0xABCD, 0x0001, 0xFFFF],
            transfer_function: None,
            other: BTreeMap::new(),
        }
    );

    let dual = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(16)),
            ("Width", Value::Integer(1)),
            ("Height", Value::Integer(1)),
            ("Width2", Value::Integer(2)),
            ("Height2", Value::Integer(1)),
        ],
        vec![0, 1, 0, 2, 0, 3], // 2×(1×1 + 2×1)
    );
    let HalftoneModel::Type16(model) = document.halftone(&dual).expect("dual rect parses") else {
        panic!("expected a type 16 model");
    };
    assert_eq!(model.width2, Some(2));
    assert_eq!(model.height2, Some(1));
    assert_eq!(model.samples, vec![1, 2, 3]);

    let unpaired = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(16)),
            ("Width", Value::Integer(1)),
            ("Height", Value::Integer(1)),
            ("Width2", Value::Integer(2)),
        ],
        vec![0, 1],
    );
    assert_halftone_invalid(
        &document,
        unpaired,
        "/Width2 and /Height2 must appear together",
    );
    let short = threshold_stream(
        vec![
            ("HalftoneType", Value::Integer(16)),
            ("Width", Value::Integer(2)),
            ("Height", Value::Integer(2)),
        ],
        vec![0u8; 7],
    );
    assert_halftone_invalid(&document, short, "expected 2×cells = 8");
}

#[test]
fn threshold_halftones_accept_indirect_stream_and_keep_transfer_function() {
    let function = function_dict();
    let document = document_with_objects(vec![
        (9, function),
        (
            10,
            threshold_stream(
                vec![
                    ("HalftoneType", Value::Integer(6)),
                    ("Width", Value::Integer(1)),
                    ("Height", Value::Integer(1)),
                    ("TransferFunction", Value::Ref(9, 0)),
                    ("Custom", Value::Integer(7)),
                ],
                vec![128],
            ),
        ),
    ]);
    let HalftoneModel::Type6(model) = document
        .halftone(&Value::Ref(10, 0))
        .expect("indirect threshold stream parses")
    else {
        panic!("expected a type 6 model");
    };
    assert!(model.transfer_function.is_some());
    assert_eq!(model.other.get("Custom"), Some(&Value::Integer(7)));
}

#[test]
fn threshold_halftone_reads_through_ext_g_state_ht_entry() {
    let document = document_with_objects(vec![
        (
            10,
            threshold_stream(
                vec![
                    ("HalftoneType", Value::Integer(10)),
                    ("Xsquare", Value::Integer(1)),
                    ("Ysquare", Value::Integer(2)),
                ],
                vec![10, 20, 30, 40, 50], // 1² + 2²
            ),
        ),
    ]);
    let mut gs_dict = dict(vec![("HT", Value::Ref(10, 0))]);
    gs_dict = gs_dict.insert("Type", Value::Name("ExtGState".into()));
    let gs = document
        .ext_g_state(&Value::Dict(gs_dict))
        .expect("ExtGState should parse");
    let raw = gs.halftone.expect("/HT should be retained");
    let HalftoneModel::Type10(model) = document.halftone(&raw).expect("typed /HT") else {
        panic!("expected a type 10 model");
    };
    assert_eq!((model.x_square, model.y_square), (1, 2));
    assert_eq!(model.samples, vec![10, 20, 30, 40, 50]);
}

#[test]
fn type5_halftone_parses_colorants_and_default() {
    let document = Document::new();
    let colorant_a = dict(vec![
        ("HalftoneType", Value::Integer(1)),
        ("XFrequency", Value::Float(120.0)),
        ("Angle", Value::Integer(30)),
        ("SpotFunction", function_dict()),
    ]);
    let colorant_b = dict(vec![
        ("HalftoneType", Value::Integer(2)),
        ("Frequency", Value::Integer(60)),
        ("Angle", Value::Integer(75)),
        ("Width", Value::Integer(0)),
        ("SpotFunction", function_dict()),
    ]);
    let value = Value::Dict(dict(vec![
        ("Type", Value::Name("Halftone".into())),
        ("HalftoneType", Value::Integer(5)),
        ("HalftoneName", Value::String("Coarse".to_string())),
        ("Cyan", Value::Dict(colorant_a)),
        ("Magenta", Value::Dict(colorant_b)),
        (
            "Default",
            Value::Dict(dict(vec![
                ("HalftoneType", Value::Integer(1)),
                ("XFrequency", Value::Float(90.0)),
                ("Angle", Value::Integer(15)),
                ("SpotFunction", function_dict()),
            ])),
        ),
    ]));

    let HalftoneModel::Type5(model) = document.halftone(&value).expect("type 5 should parse")
    else {
        panic!("expected a type 5 halftone");
    };
    assert_eq!(model.colorants.len(), 2);
    assert!(matches!(
        model.colorants.get("Cyan"),
        Some(HalftoneModel::Type1(_))
    ));
    assert!(matches!(
        model.colorants.get("Magenta"),
        Some(HalftoneModel::Type2(_))
    ));
    assert!(matches!(*model.default, HalftoneModel::Type1(_)));
    assert_eq!(model.name, Some(Value::String("Coarse".to_string())));
}

#[test]
fn type5_halftone_rejects_missing_default_and_nested_type5() {
    let document = Document::new();
    let missing_default = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(5)),
        (
            "C",
            Value::Dict(dict(vec![
                ("HalftoneType", Value::Integer(1)),
                ("XFrequency", Value::Float(120.0)),
                ("Angle", Value::Integer(30)),
                ("SpotFunction", function_dict()),
            ])),
        ),
    ]));
    assert_halftone_invalid(&document, missing_default, "requires /Default");

    let nested = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(5)),
        (
            "Default",
            Value::Dict(dict(vec![
                ("HalftoneType", Value::Integer(5)),
                (
                    "Default",
                    Value::Dict(dict(vec![
                        ("HalftoneType", Value::Integer(1)),
                        ("XFrequency", Value::Float(120.0)),
                        ("Angle", Value::Integer(30)),
                        ("SpotFunction", function_dict()),
                    ])),
                ),
            ])),
        ),
    ]));
    assert_halftone_invalid(&document, nested, "must not be type 5");

    let colorant_nested = Value::Dict(dict(vec![
        ("HalftoneType", Value::Integer(5)),
        (
            "Default",
            Value::Dict(dict(vec![
                ("HalftoneType", Value::Integer(1)),
                ("XFrequency", Value::Float(120.0)),
                ("Angle", Value::Integer(30)),
                ("SpotFunction", function_dict()),
            ])),
        ),
        (
            "C",
            Value::Dict(dict(vec![
                ("HalftoneType", Value::Integer(5)),
                (
                    "Default",
                    Value::Dict(dict(vec![
                        ("HalftoneType", Value::Integer(1)),
                        ("XFrequency", Value::Float(120.0)),
                        ("Angle", Value::Integer(30)),
                        ("SpotFunction", function_dict()),
                    ])),
                ),
            ])),
        ),
    ]));
    assert_halftone_invalid(&document, colorant_nested, "must not be type 5");
}

#[test]
fn type3_and_type4_halftones_remain_unmodeled() {
    let document = Document::new();
    for kind in [3, 4] {
        let value = Value::Dict(dict(vec![
            ("HalftoneType", Value::Integer(kind)),
            ("Custom", Value::Integer(42)),
        ]));
        match document.halftone(&value).expect("postscript type should parse") {
            HalftoneModel::Unmodeled(Value::Dict(d)) => {
                assert_eq!(d.get("Custom"), Some(&Value::Integer(42)));
            }
            other => panic!("expected unmodeled halftone, got {other:?}"),
        }
    }
}
