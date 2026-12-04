//! 14.8.5 标准属性 owners（List/PrintField/Table）的写出→解析往返。

use super::*;

#[test]
fn builder_standard_structure_attributes_roundtrip_through_parser() {
    use pdf_engine::core::builder::{
        ListAttributes, ListNumbering, PageSize, PdfBuilder, PrintFieldAttributes,
        PrintFieldChecked, PrintFieldRole, StructureAttribute, StructureElement, StructureMarkInfo,
        StructureTree, TableAttributes, TableScope,
    };
    use pdf_engine::core::reader::structure::{
        ListNumbering as ReaderListNumbering, PrintFieldChecked as ReaderChecked,
        PrintFieldRole as ReaderRole, TableScope as ReaderTableScope,
    };
    use pdf_engine::core::types::{PdfFeature, PdfVersion};

    let mut builder = PdfBuilder::with_version(PdfVersion::V1_7);
    builder.page(PageSize::A4);
    builder.page(PageSize::A4);

    let tree = StructureTree::new().with_element(
        StructureElement::new("Document")
            .with_id("doc")
            .with_element(
                StructureElement::new("L")
                    .with_id("list")
                    .with_attribute(StructureAttribute::list(ListAttributes::new(
                        ListNumbering::LowerAlpha,
                    )))
                    .with_element(StructureElement::new("Lbl").with_marked_content(0, 0))
                    .with_element(StructureElement::new("LI").with_marked_content(0, 1)),
            )
            .with_element(
                StructureElement::new("Form")
                    .with_id("field")
                    .with_attribute(StructureAttribute::print_field(
                        PrintFieldAttributes::new(PrintFieldRole::RadioButton)
                            .with_checked(PrintFieldChecked::On)
                            .with_description("Choice"),
                    ))
                    .with_marked_content(0, 2),
            )
            .with_element(
                StructureElement::new("Table")
                    .with_id("table")
                    .with_attribute(StructureAttribute::table(
                        TableAttributes::new().with_summary("Revenue by quarter"),
                    ))
                    .with_element(
                        StructureElement::new("TR").with_element(
                            StructureElement::new("TH")
                                .with_id("head")
                                .with_attribute(StructureAttribute::table(
                                    TableAttributes::new()
                                        .with_row_span(2)
                                        .with_scope(TableScope::Column),
                                ))
                                .with_marked_content(1, 0),
                        ),
                    )
                    .with_element(
                        StructureElement::new("TR").with_element(
                            StructureElement::new("TD")
                                .with_attribute(StructureAttribute::table(
                                    TableAttributes::new().with_col_span(2).with_header("head"),
                                ))
                                .with_marked_content(1, 1),
                        ),
                    ),
            ),
    );
    builder.set_structure_tree(tree);
    builder.set_mark_info(StructureMarkInfo::new().with_marked(true));

    let mut buf = Vec::new();
    builder
        .build(&mut buf)
        .expect("build standard structure attributes");
    let doc = parse_buf(&buf);

    let tree = doc
        .structure_tree()
        .expect("parse structure tree")
        .expect("structure tree present");
    let types: Vec<&str> = tree
        .elements()
        .iter()
        .map(|element| element.structure_type.as_str())
        .collect();
    assert_eq!(
        types,
        [
            "Document", "L", "Lbl", "LI", "Form", "Table", "TR", "TH", "TR", "TD"
        ]
    );

    let document = tree
        .standard_attributes(0)
        .expect("document standard attributes");
    assert!(document.list.is_none() && document.print_field.is_none() && document.table.is_none());
    assert!(document.other.is_empty());

    let list = tree
        .standard_attributes(1)
        .expect("list standard attributes")
        .list
        .expect("List attributes");
    assert_eq!(list.numbering, ReaderListNumbering::LowerAlpha);

    // 14.8.5.3 的继承解析不在本切片内：子元素自身不报告 List 属性。
    let label = tree
        .standard_attributes(2)
        .expect("label standard attributes");
    assert!(label.list.is_none());

    let field = tree
        .standard_attributes(4)
        .expect("form standard attributes")
        .print_field
        .expect("PrintField attributes");
    assert_eq!(field.role, Some(ReaderRole::RadioButton));
    assert_eq!(field.checked, ReaderChecked::On);
    assert_eq!(field.description.as_deref(), Some("Choice"));

    let table = tree
        .standard_attributes(5)
        .expect("table standard attributes")
        .table
        .expect("Table attributes");
    assert_eq!(table.row_span, 1);
    assert_eq!(table.col_span, 1);
    assert!(table.headers.is_empty());
    assert_eq!(table.scope, None);
    assert_eq!(table.summary.as_deref(), Some("Revenue by quarter"));

    let header = tree
        .standard_attributes(7)
        .expect("header standard attributes")
        .table
        .expect("TH Table attributes");
    assert_eq!(header.row_span, 2);
    assert_eq!(header.col_span, 1);
    assert_eq!(header.scope, Some(ReaderTableScope::Column));

    let cell = tree
        .standard_attributes(9)
        .expect("cell standard attributes")
        .table
        .expect("TD Table attributes");
    assert_eq!(cell.row_span, 1);
    assert_eq!(cell.col_span, 2);
    assert_eq!(cell.headers, vec![b"head".to_vec()]);
    assert_eq!(cell.scope, None);

    let features: Vec<PdfFeature> = doc.features.borrow().iter().copied().collect();
    for feature in [
        PdfFeature::StandardStructureAttributes,
        PdfFeature::PrintFieldAttributes,
        PdfFeature::TableHeaderAttributes,
        PdfFeature::TableSummary,
    ] {
        assert!(
            features.contains(&feature),
            "缺少特性 {feature}: {features:?}"
        );
    }
}

/// Table 349 的 `/Headers` 是字节串数组：非 ASCII 字节应写出为十六进制串
/// 并由读端逐字节还原（表头元素的 `/ID` 同样为字节串）。
#[test]
fn builder_table_headers_accept_arbitrary_bytes() {
    use pdf_engine::core::builder::{
        PageSize, PdfBuilder, StructureAttribute, StructureElement, StructureTree, TableAttributes,
    };

    let header_id: Vec<u8> = vec![0x00, 0x7F, 0x80, 0xFE, 0xFF];
    let mut builder = PdfBuilder::new();
    builder.page(PageSize::A4);
    builder.set_structure_tree(
        StructureTree::new().with_element(
            StructureElement::new("Table")
                .with_element(
                    StructureElement::new("TH")
                        .with_id(header_id.clone())
                        .with_attribute(StructureAttribute::table(TableAttributes::new())),
                )
                .with_element(
                    StructureElement::new("TD")
                        .with_attribute(StructureAttribute::table(
                            TableAttributes::new().with_header(header_id.clone()),
                        )),
                ),
        ),
    );

    let mut buf = Vec::new();
    builder
        .build(&mut buf)
        .expect("build table with binary header IDs");
    let doc = parse_buf(&buf);
    let tree = doc
        .structure_tree()
        .expect("structure tree")
        .expect("tree present");
    assert_eq!(tree.elements()[0].structure_type.as_str(), "Table");
    let th = &tree.elements()[1];
    let td = &tree.elements()[2];
    assert_eq!(th.id.as_deref(), Some(header_id.as_slice()));
    let attrs = tree
        .standard_attributes(2)
        .expect("TD standard attributes")
        .table
        .expect("table attributes");
    assert_eq!(attrs.headers, vec![header_id]);
}
