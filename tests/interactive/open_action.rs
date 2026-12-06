//! 目录 `/OpenAction`（7.7.2 Table 28，PDF 1.1）读写往返：
//! 显式/命名目标与动作字典三种形态。

use super::*;
use pdf_engine::core::builder::{
    Action, ActionNamedAction, OpenAction, PageSize, PdfBuilder,
};
use pdf_engine::core::reader::action::OpenAction as ReadOpenAction;
use pdf_engine::core::reader::navigation::{Destination, OutlineDestination};
use pdf_engine::core::types::PdfVersion;

#[test]
fn builder_open_action_destination_roundtrips_through_parser() {
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    builder.page(PageSize::A4);
    builder.set_open_action(OpenAction::Destination(Destination::Fit { page: 1 }));
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build /OpenAction destination");

    let doc = parse_buf(&buf);
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        ReadOpenAction::Destination(OutlineDestination::Explicit(Destination::Fit { page })) => {
            assert_eq!(page, 1);
        }
        other => panic!("unexpected open action: {other:?}"),
    }
}

#[test]
fn builder_open_action_named_and_action_roundtrip_through_parser() {
    // 命名目标形态。
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    builder.set_open_action(OpenAction::Named("intro".into()));
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build named /OpenAction");
    let doc = parse_buf(&buf);
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        ReadOpenAction::Destination(OutlineDestination::Named(name)) => {
            assert_eq!(name, "intro");
        }
        other => panic!("unexpected open action: {other:?}"),
    }

    // 动作字典形态。
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    builder.set_open_action(OpenAction::Action(Action::Named(ActionNamedAction::FirstPage)));
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build /OpenAction action");
    let doc = parse_buf(&buf);
    match doc.open_action().expect("parse /OpenAction").expect("present") {
        ReadOpenAction::Action(_) => {}
        other => panic!("unexpected open action: {other:?}"),
    }
}

#[test]
fn builder_open_action_version_gate() {
    let mut builder = PdfBuilder::with_version(PdfVersion::V1_0);
    builder.page(PageSize::A4);
    builder.set_open_action(OpenAction::Destination(Destination::Fit { page: 0 }));
    let mut buf = Vec::new();
    assert!(
        builder.build(&mut buf).is_err(),
        "/OpenAction requires PDF 1.1"
    );
    assert!(buf.is_empty(), "failed build must not emit bytes");
}
