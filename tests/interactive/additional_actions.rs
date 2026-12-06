//! 12.6.3 附加动作字典读写往返：注解（Table 194）、页面（Table 195）
//! 与文档目录（Table 197）三类触发事件。

use super::*;
use pdf_engine::core::builder::{
    Action, ActionNamedAction, AnnotationActions, AnnotationKind, CatalogActions, PageActions,
    PageSize, PdfAnnotation, PdfBuilder,
};
use pdf_engine::core::reader::action::Action as ReadAction;
use pdf_engine::core::types::PdfVersion;

/// 注解 `/AA`：Table 194 的 1.2 组（E/X/D/U/Fo/Bl）与 1.5 组
/// （PO/PC/PV/PI）写→落盘→解析逐事件还原。
#[test]
fn builder_annotation_additional_actions_roundtrip_through_parser() {
    let mut builder = PdfBuilder::new();
    let event = || Action::Named(ActionNamedAction::NextPage);
    let p0 = builder.page(PageSize::A4);
    let _ = builder.add_annotation(
        p0,
        PdfAnnotation::new(AnnotationKind::Link, [10.0, 10.0, 100.0, 100.0])
            .with_additional_actions(
                AnnotationActions::new()
                    .with_event("E", event())
                    .with_event("X", event())
                    .with_event("D", event())
                    .with_event("U", event())
                    .with_event("Fo", event())
                    .with_event("Bl", event())
                    .with_event("PO", event())
                    .with_event("PC", event())
                    .with_event("PV", event())
                    .with_event("PI", event()),
            ),
    );
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build annotation /AA");

    let doc = parse_buf(&buf);
    let annotations = doc.page_annotations(0).expect("annotations");
    assert_eq!(annotations.len(), 1);
    let actions = doc
        .annotation_actions(&annotations[0])
        .expect("parse annotation /AA")
        .expect("/AA present");
    for key in [
        "E", "X", "D", "U", "Fo", "Bl", "PO", "PC", "PV", "PI",
    ] {
        assert!(
            matches!(actions.get(key), Some(ReadAction::Named(_))),
            "event /{key} must round-trip"
        );
    }
    assert!(actions.has_standard());
    assert!(actions.has_pdf_15());
    assert!(actions.other.is_empty());
}

/// 页面 `/AA`（Table 195）与目录 `/AA`（Table 197）写→读回环。
#[test]
fn builder_page_and_catalog_additional_actions_roundtrip_through_parser() {
    let mut builder = PdfBuilder::new();
    let p0 = builder.page(PageSize::A4);
    let event = || Action::Named(ActionNamedAction::NextPage);
    builder.set_page_actions(
        p0,
        PageActions::new()
            .with_event("O", event())
            .with_event("C", event()),
    );
    builder.set_catalog_actions(
        CatalogActions::new()
            .with_event("WC", event())
            .with_event("WS", event())
            .with_event("DS", event())
            .with_event("WP", event())
            .with_event("DP", event()),
    );
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build page/catalog /AA");

    let doc = parse_buf(&buf);
    let page = doc
        .page_actions(0)
        .expect("parse page /AA")
        .expect("/AA present");
    assert!(matches!(page.open, Some(ReadAction::Named(_))));
    assert!(matches!(page.close, Some(ReadAction::Named(_))));
    assert!(page.has_standard());

    let catalog = doc
        .catalog_actions()
        .expect("parse catalog /AA")
        .expect("/AA present");
    for key in ["WC", "WS", "DS", "WP", "DP"] {
        assert!(
            matches!(catalog.get(key), Some(ReadAction::Named(_))),
            "event /{key} must round-trip"
        );
    }
    assert!(catalog.has_standard());
}

/// 版本门禁：注解多媒体事件 ≥1.5、目录 `/AA` ≥1.4，低版本零字节拒绝。
#[test]
fn builder_additional_actions_version_gates() {
    let event = || Action::Named(ActionNamedAction::NextPage);

    let mut builder = PdfBuilder::with_version(PdfVersion::V1_3);
    let p0 = builder.page(PageSize::A4);
    builder.add_annotation(
        p0,
        PdfAnnotation::new(AnnotationKind::Link, [10.0, 10.0, 100.0, 100.0])
            .with_additional_actions(AnnotationActions::new().with_event("PO", event())),
    );
    let mut buf = Vec::new();
    assert!(
        builder.build(&mut buf).is_err(),
        "annotation multimedia /AA requires 1.5"
    );
    assert!(buf.is_empty(), "failed build must not emit bytes");

    let mut builder = PdfBuilder::with_version(PdfVersion::V1_3);
    builder.page(PageSize::A4);
    builder.set_catalog_actions(CatalogActions::new().with_event("WC", event()));
    let mut buf = Vec::new();
    assert!(
        builder.build(&mut buf).is_err(),
        "catalog /AA requires 1.4"
    );
    assert!(buf.is_empty(), "failed build must not emit bytes");
}
