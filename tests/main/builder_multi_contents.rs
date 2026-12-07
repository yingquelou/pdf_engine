//! 7.7.3.3 页面 `/Contents`：单流（默认）与流数组（追加内容流）的写→读往返。

use super::*;
use pdf_engine::core::builder::{Font, PageSize, PdfBuilder};
use pdf_engine::core::content::{ContentStream, MarkedContentProperties};
use pdf_engine::core::reader::content::Op as ReadOp;

#[test]
fn default_page_writes_a_single_contents_stream() {
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build");
    let doc = parse_buf(&buf);
    let page = super::first_page_dict(&doc);
    assert!(
        matches!(page.get("Contents"), Some(Value::Ref(_, 0))),
        "无追加内容流时 /Contents 仍是单引用: {page:?}"
    );
}

#[test]
fn appended_content_streams_write_a_contents_array_in_order() {
    let mut first = ContentStream::new();
    first
        .begin_text()
        .set_font("F1", 12.0)
        .show_text("extra-1")
        .end_text();
    let mut second = ContentStream::new();
    second
        .begin_text()
        .set_font("F1", 12.0)
        .show_text("extra-2")
        .end_text();

    let mut builder = PdfBuilder::new();
    let page = builder.page(PageSize::A4);
    builder.text(page, &Font::helvetica(12.0), 72.0, 700.0, "main");
    builder.append_content_stream(page, first);
    builder.append_content_stream(page, second);
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build");

    let doc = parse_buf(&buf);
    let page_dict = super::first_page_dict(&doc);
    let array = page_dict
        .get("Contents")
        .and_then(Value::as_array)
        .expect("/Contents 应为流数组");
    assert_eq!(array.len(), 3, "主内容流 + 2 追加流");
    for item in array.iter() {
        assert!(matches!(item, Value::Ref(_, 0)), "{item:?}");
    }

    let shown: Vec<String> = doc
        .page_content_ops(0)
        .expect("page content ops")
        .iter()
        .filter_map(|op| match op {
            ReadOp::ShowText(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
            _ => None,
        })
        .collect();
    assert_eq!(shown, ["main", "extra-1", "extra-2"], "按序连接");
}

#[test]
fn appended_content_stream_unknown_page_is_ignored() {
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    builder.append_content_stream(7, ContentStream::new());
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build");
    let doc = parse_buf(&buf);
    let page = super::first_page_dict(&doc);
    assert!(matches!(page.get("Contents"), Some(Value::Ref(_, 0))));
}

#[test]
fn property_handle_in_appended_stream_is_registered_on_the_page() {
    let mut builder = PdfBuilder::new();
    let page = builder.page(PageSize::A4);
    let handle = builder
        .add_marked_content_properties(Dict::new().insert("ActualText", Value::String("extra".into())));
    let mut extra = ContentStream::new();
    extra
        .begin_marked_content_properties("Span", MarkedContentProperties::pending_handle(handle))
        .end_marked_content();
    builder.append_content_stream(page, extra);
    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build");
    let text = String::from_utf8_lossy(&buf).into_owned();
    assert!(text.contains("/Span /MC1 BDC"), "{text}");

    let doc = parse_buf(&buf);
    let resource = doc
        .page_resource(page, "Properties", "MC1")
        .expect("resource lookup")
        .expect("MC1 on page");
    let Value::Ref(object, 0) = resource else {
        panic!("MC1 must be a generation-0 ref: {resource:?}");
    };
    assert_eq!(
        doc.get_object(object).expect("lookup").expect("object").value,
        Value::Dict(Dict::new().insert("ActualText", Value::String("extra".into())))
    );
}

/// 7.7.3 类型化页面模型：写→落盘→读回环应暴露页面对象引用、继承资源、
/// 页面边界/旋转角、内容流数组与注解列表。
#[test]
fn typed_page_model_roundtrips_through_parser() {
    use pdf_engine::core::builder::GraphicsState;
    use pdf_engine::core::reader::page_model::PageModelError;

    let mut builder = PdfBuilder::new();
    let page = builder.page(PageSize::A4);
    builder.set_graphics_state(page, &GraphicsState::new().with_fill_alpha(0.5));
    builder.text(page, &Font::helvetica(12.0), 72.0, 700.0, "PAGE");
    let mut extra = ContentStream::new();
    extra
        .begin_text()
        .set_font("F1", 12.0)
        .show_text("extra")
        .end_text();
    builder.append_content_stream(page, extra);

    let mut buf = Vec::new();
    builder.build(&mut buf).expect("build");
    let doc = parse_buf(&buf);

    let model = doc.page(0).expect("typed page model");
    assert!(model.object.is_some());
    // 内容：主流 + 追加流，均按流值给出。
    assert_eq!(model.contents.len(), 2);
    assert!(model.contents.iter().all(|c| matches!(c, Value::Stream(_, _))));
    // 资源：页面资源字典包含字体与 ExtGState。
    let resources = model.resources.as_ref().expect("/Resources");
    assert!(resources.get("Font").is_some());
    assert!(resources.get("ExtGState").is_some());
    // 边界：A4 介质框 + 缺省旋转角 0。
    assert!(model.bounds.media.width() > 0.0);
    assert_eq!(model.bounds.rotate, 0);
    // 继承条目查询：页面字典自身未声明 /Rotate 时沿父链取缺省。
    assert_eq!(model.inherited(&doc, "Rotate"), None);
    // 越界页号返回类型化错误。
    assert_eq!(doc.page(1), Err(PageModelError::PageNotFound));
}
