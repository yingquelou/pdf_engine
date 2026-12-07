//! `/HT` 半色调字典：Type 1/Type 2 色料条目（`XFrequency`/`Angle`/
//! `Frequency`/`Width`/`Uncompensated`）写出、共享函数句柄的内联解析与两处
//! 取值一致，以及多输出函数、非法频率/默认类型/色料名与未知句柄的构建期
//! 拒绝。

use super::super::*;
use super::{as_bool, as_number, assert_build_error, ext_g_state, one_output_function};

#[test]
fn halftone_dictionary_is_written_with_resolved_functions() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    let halftone = HalftoneDictionary::new(1)
        .with_colorant(
            "C",
            Halftone::Type1(Type1Halftone {
                x_frequency: 65.0,
                angle: 15.0,
                spot_function: spot,
                transfer_function: None,
            }),
        )
        .with_colorant(
            "M",
            Halftone::Type2(Type2Halftone {
                frequency: 133.3,
                angle: 75.0,
                width: 0.5,
                uncompensated: true,
                spot_function: spot,
                transfer_function: None,
            }),
        );
    b.set_graphics_state(p, &GraphicsState::new().with_halftone(halftone));
    let doc = b.assemble_document().expect("assemble");

    let (_, gs) = ext_g_state(&doc, 0, "GS1");
    let ht = gs
        .get("HT")
        .expect("/HT")
        .as_dict()
        .expect("/HT dictionary");
    assert_eq!(
        ht.get("DefaultHalftoneType").and_then(Value::as_integer),
        Some(1)
    );

    let cyan = ht
        .get("C")
        .expect("/C")
        .as_dict()
        .expect("type 1 dictionary");
    assert_eq!(
        cyan.get("HalftoneType").and_then(Value::as_integer),
        Some(1)
    );
    assert_eq!(
        as_number(cyan.get("XFrequency").expect("/XFrequency")),
        65.0
    );
    assert_eq!(as_number(cyan.get("Angle").expect("/Angle")), 15.0);
    assert!(!cyan.0.contains_key("Uncompensated"));

    let magenta = ht
        .get("M")
        .expect("/M")
        .as_dict()
        .expect("type 2 dictionary");
    assert_eq!(
        magenta.get("HalftoneType").and_then(Value::as_integer),
        Some(2)
    );
    assert_eq!(
        as_number(magenta.get("Frequency").expect("/Frequency")),
        133.3
    );
    assert_eq!(as_number(magenta.get("Width").expect("/Width")), 0.5);
    assert_eq!(
        as_bool(magenta.get("Uncompensated").expect("/Uncompensated")),
        Some(true)
    );

    // 两个色料共享同一函数句柄：Type 2 函数内联写出，两处值一致。
    let cyan_function = cyan.get("SpotFunction").expect("/SpotFunction");
    let magenta_function = magenta.get("SpotFunction").expect("/SpotFunction");
    assert_eq!(magenta_function, cyan_function);
    let inline = cyan_function.as_dict().expect("inline function dictionary");
    assert_eq!(
        inline.get("FunctionType").and_then(Value::as_integer),
        Some(2)
    );
    assert_eq!(
        numbers(inline.get("Domain").expect("/Domain")),
        vec![0.0, 1.0]
    );
}

#[test]
fn halftone_functions_require_single_output() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let handle = b.function(&Function::Exponential(
        ExponentialFunction::new(vec![0.0, 1.0], 1.0)
            .with_c0(vec![0.0, 0.0, 0.0])
            .with_c1(vec![1.0, 1.0, 1.0]),
    ));
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone(HalftoneDictionary::new(1).with_colorant(
            "C",
            Halftone::Type1(Type1Halftone {
                x_frequency: 65.0,
                angle: 15.0,
                spot_function: handle,
                transfer_function: None,
            }),
        )),
    );
    assert_build_error(&mut b, "/HT function must produce 1 output");
}

#[test]
fn invalid_halftone_parameters_fail_the_build() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone(HalftoneDictionary::new(1).with_colorant(
            "C",
            Halftone::Type1(Type1Halftone {
                x_frequency: 0.0,
                angle: 15.0,
                spot_function: spot,
                transfer_function: None,
            }),
        )),
    );
    assert_build_error(
        &mut b,
        "colorant C: type 1 /XFrequency must be a positive finite number",
    );

    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone(HalftoneDictionary::new(3)),
    );
    assert_build_error(
        &mut b,
        "/DefaultHalftoneType 3 is not modeled (only 1 and 2)",
    );

    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone(HalftoneDictionary::new(1).with_colorant(
            "Bad Name",
            Halftone::Type1(Type1Halftone {
                x_frequency: 65.0,
                angle: 15.0,
                spot_function: spot,
                transfer_function: None,
            }),
        )),
    );
    assert_build_error(
        &mut b,
        "halftone colorant name \"Bad Name\" is not a valid PDF name",
    );
}

#[test]
fn unknown_halftone_handle_fails_the_build() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone(HalftoneDictionary::new(1).with_colorant(
            "C",
            Halftone::Type1(Type1Halftone {
                x_frequency: 65.0,
                angle: 15.0,
                spot_function: 99,
                transfer_function: None,
            }),
        )),
    );
    assert_build_error(&mut b, "/HT references unknown function handle 99");
}

#[test]
fn threshold_halftone_type6_is_written_as_a_stream() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let halftone = Halftone::Type6(Type6Halftone {
        width: 2,
        height: 2,
        samples: vec![0, 85, 170, 255],
        transfer_function: None,
    });
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_single(halftone));
    let doc = b.assemble_document().expect("assemble");

    let (_, gs) = ext_g_state(&doc, 0, "GS1");
    let Value::Ref(num, _) = gs.get("HT").expect("/HT") else {
        panic!("/HT should reference a threshold stream");
    };
    let object = doc.get_object(*num).expect("get object").expect("exists");
    let Value::Stream(dict, _) = &object.value else {
        panic!("threshold halftone should be a stream");
    };
    assert_eq!(dict.get("Type").and_then(Value::as_name), Some("Halftone"));
    assert_eq!(dict.get("HalftoneType").and_then(Value::as_integer), Some(6));
    assert_eq!(dict.get("Width").and_then(Value::as_integer), Some(2));
    assert_eq!(dict.get("Height").and_then(Value::as_integer), Some(2));
    assert_eq!(
        &doc.decode_stream_bytes(&object.value).expect("decode")[..],
        &[0, 85, 170, 255]
    );
}

#[test]
fn threshold_halftone_type10_and_type16_are_written_as_streams() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    // 类型 10：Xsquare=1、Ysquare=2 → 1+4=5 字节。
    let t10 = Halftone::Type10(Type10Halftone {
        x_square: 1,
        y_square: 2,
        samples: vec![0, 64, 128, 192, 255],
        transfer_function: None,
    });
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_single(t10));
    // 类型 16：1×1 + 可选第二矩形 1×1 → 2 个 u16 = 4 字节。
    let t16 = Halftone::Type16(Type16Halftone {
        width: 1,
        height: 1,
        width2: Some(1),
        height2: Some(1),
        samples: vec![0x0123, 0xFEDC],
        transfer_function: None,
    });
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_single(t16));
    let doc = b.assemble_document().expect("assemble");

    for (index, expected_type, expected_len) in [(0, 10i64, 5usize), (1, 16, 4)] {
        let (_, gs) = ext_g_state(&doc, 0, if index == 0 { "GS1" } else { "GS2" });
        let Value::Ref(num, _) = gs.get("HT").expect("/HT") else {
            panic!("/HT should reference a threshold stream");
        };
        let object = doc.get_object(*num).expect("get object").expect("exists");
        let Value::Stream(dict, _) = &object.value else {
            panic!("threshold halftone should be a stream");
        };
        assert_eq!(dict.get("HalftoneType").and_then(Value::as_integer), Some(expected_type));
        let bytes = doc.decode_stream_bytes(&object.value).expect("decode");
        assert_eq!(bytes.len(), expected_len);
        if expected_type == 16 {
            assert_eq!(bytes, vec![0x01, 0x23, 0xFE, 0xDC]);
        }
    }
}

#[test]
fn invalid_threshold_halftones_fail_the_build() {
    // 几何非正。
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone_single(Halftone::Type6(Type6Halftone {
            width: 0,
            height: 2,
            samples: vec![0; 2],
            transfer_function: None,
        })),
    );
    let mut out = Vec::new();
    assert!(b.build(&mut out).is_err());
    assert!(out.is_empty());

    // 样本长度不符。
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone_single(Halftone::Type6(Type6Halftone {
            width: 2,
            height: 2,
            samples: vec![0; 3],
            transfer_function: None,
        })),
    );
    let mut out = Vec::new();
    assert!(b.build(&mut out).is_err());
    assert!(out.is_empty());

    // /Width2 与 /Height2 不配对。
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    b.set_graphics_state(
        p,
        &GraphicsState::new().with_halftone_single(Halftone::Type16(Type16Halftone {
            width: 1,
            height: 1,
            width2: Some(1),
            height2: None,
            samples: vec![0],
            transfer_function: None,
        })),
    );
    let mut out = Vec::new();
    assert!(b.build(&mut out).is_err());
    assert!(out.is_empty());
}

#[test]
fn type5_halftone_writes_colorants_and_default() {
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    let colorant = |frequency| {
        Halftone::Type1(Type1Halftone {
            x_frequency: frequency,
            angle: 15.0,
            spot_function: spot,
            transfer_function: None,
        })
    };
    let halftone = Type5Halftone::new(colorant(90.0))
        .with_colorant("Cyan", colorant(120.0))
        .with_colorant("Magenta", colorant(133.0))
        .with_name("Coarse");
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_type5(halftone));
    let doc = b.assemble_document().expect("assemble");

    let (_, gs) = ext_g_state(&doc, 0, "GS1");
    let ht = gs
        .get("HT")
        .expect("/HT")
        .as_dict()
        .expect("/HT dictionary");
    assert_eq!(
        ht.get("HalftoneType").and_then(Value::as_integer),
        Some(5)
    );
    assert!(matches!(
        ht.get("HalftoneName"),
        Some(Value::String(name)) if name == "Coarse"
    ));
    let cyan = ht.get("Cyan").expect("/Cyan").as_dict().expect("dictionary");
    assert_eq!(
        as_number(cyan.get("XFrequency").expect("/XFrequency")),
        120.0
    );
    let default = ht
        .get("Default")
        .expect("/Default")
        .as_dict()
        .expect("dictionary");
    assert_eq!(
        as_number(default.get("XFrequency").expect("/XFrequency")),
        90.0
    );
}

#[test]
fn type5_halftone_rejects_invalid_names() {
    // 非法色料名（含 PDF 名称定界符）在构建期零字节拒绝。
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    let invalid = Type5Halftone::new(Halftone::Type1(Type1Halftone {
        x_frequency: 90.0,
        angle: 15.0,
        spot_function: spot,
        transfer_function: None,
    }))
    .with_colorant(
        "C/M",
        Halftone::Type1(Type1Halftone {
            x_frequency: 120.0,
            angle: 30.0,
            spot_function: spot,
            transfer_function: None,
        }),
    );
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_type5(invalid));
    let mut out = Vec::new();
    assert!(b.build(&mut out).is_err());
    assert!(out.is_empty());

    // 空 HalftoneName 同样拒绝。
    let mut b = PdfBuilder::new();
    let p = b.page(PageSize::A4);
    let spot = b.function(&one_output_function());
    let invalid = Type5Halftone::new(Halftone::Type1(Type1Halftone {
        x_frequency: 90.0,
        angle: 15.0,
        spot_function: spot,
        transfer_function: None,
    }))
    .with_name("");
    b.set_graphics_state(p, &GraphicsState::new().with_halftone_type5(invalid));
    let mut out = Vec::new();
    assert!(b.build(&mut out).is_err());
    assert!(out.is_empty());
}
