//! 12.6.3 附加动作写端测试：注解 Table 194、页面 Table 195 与目录
//! Table 197 的事件名校验与 PDF 版本门禁（均在零字节写出前完成）。

use super::*;

fn named() -> Action {
    Action::Named(ActionNamedAction::NextPage)
}

#[test]
fn additional_actions_reject_unknown_event_keys() {
    let mut b = PdfBuilder::new();
    let p0 = b.page(PageSize::A4);
    b.add_annotation(
        p0,
        PdfAnnotation::new(AnnotationKind::Link, [10.0, 10.0, 20.0, 20.0])
            .with_additional_actions(AnnotationActions::new().with_event("ZZ", named())),
    );
    let mut out = Vec::new();
    let error = b.build(&mut out).expect_err("unknown annotation event");
    assert!(matches!(error, WriteError::InvalidObject(_)));
    assert!(out.is_empty(), "failed build must not emit bytes");
}

#[test]
fn additional_actions_version_gates_are_enforced() {
    // 注解 1.2 事件在低版本被拒。
    let mut b = PdfBuilder::with_version(PdfVersion::V1_1);
    let p0 = b.page(PageSize::A4);
    b.add_annotation(
        p0,
        PdfAnnotation::new(AnnotationKind::Link, [10.0, 10.0, 20.0, 20.0])
            .with_additional_actions(AnnotationActions::new().with_event("E", named())),
    );
    let mut out = Vec::new();
    let error = b.build(&mut out).expect_err("annotation /AA needs 1.2");
    assert!(matches!(error, WriteError::UnsupportedVersion(_)));
    assert!(out.is_empty());

    // 目录 1.4 事件在 1.3 被拒。
    let mut b = PdfBuilder::with_version(PdfVersion::V1_3);
    b.page(PageSize::A4);
    b.set_catalog_actions(CatalogActions::new().with_event("WC", named()));
    let mut out = Vec::new();
    let error = b.build(&mut out).expect_err("catalog /AA needs 1.4");
    assert!(matches!(error, WriteError::UnsupportedVersion(_)));
    assert!(out.is_empty());
}
