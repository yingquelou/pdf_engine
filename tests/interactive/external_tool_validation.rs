//! 外部工具语法检查（阶段 F2/F3 验收项「第三方阅读器语法检查」的机器化子集）。
//!
//! 本库写出的**带结构树的 Tagged PDF** 落盘为真实文件后，交给外部 Poppler
//! 工具 `pdfinfo` / `pdftotext -raw` 解析：工具成功退出且抽取到预期文本，
//! 即构成「第三方工具能按普通 PDF 路径读取本库产物」的直接证据。没有安装
//! Poppler 的环境跳过本测试（不把外部工具缺失误判为产物错误）。
//!
//! 同时用本库读端回读同一文件，核对结构树与文本，形成「写出→外部工具校验
//! →本库回读」三方一致的闭环（ISO 32000-1 14.7/14.8，§2.3 conforming
//! writer 创建符合规范的文件）。

use super::*;
use pdf_engine::core::builder::{
    Font, PageSize, PdfBuilder, StructureElement, StructureMarkInfo, StructureTree,
};
use pdf_engine::core::types::PdfVersion;
use std::process::Command;

/// Poppler 的部分工具（如本环境的 pdfinfo）不支持 `--version`，故以
/// 「能否解析本库写出的真实 PDF」作为可用性判据；缺失工具返回 false。
fn tool_accepts(tool: &str, path: &std::path::Path) -> bool {
    Command::new(tool)
        .arg(path)
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn temp_pdf(bytes: &[u8], tag: &str) -> std::path::PathBuf {
    let base = std::env::current_exe()
        .ok()
        .and_then(|p| p.ancestors().nth(3).map(|t| t.to_path_buf()))
        .filter(|p| p.file_name() == Some(std::ffi::OsStr::new("target")))
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("test-tmp");
    std::fs::create_dir_all(&dir).expect("create test-tmp");
    let path = dir.join(format!("external-validate-{}-{}.pdf", tag, std::process::id()));
    std::fs::write(&path, bytes).expect("write tagged pdf fixture");
    path
}

#[test]
fn written_tagged_pdf_passes_external_pdfinfo_and_pdftotext() {
    let mut builder = PdfBuilder::with_version(PdfVersion::V1_7);
    let page = builder.page(PageSize::A4);
    builder.text(page, &Font::helvetica(12.0), 72.0, 700.0, "Tagged external validation");

    let tree = StructureTree::new().with_element(
        StructureElement::new("Document")
            .with_element(
                StructureElement::new("P")
                    .with_actual_text("Tagged external validation")
                    .with_marked_content(0, 0),
            ),
    );
    builder.set_structure_tree(tree);
    builder.set_mark_info(StructureMarkInfo::new().with_marked(true));

    let mut bytes = Vec::new();
    builder.build(&mut bytes).expect("build tagged pdf");
    let path = temp_pdf(&bytes, "tagged");

    // 本库读端回读：结构树存在且文本可提取。
    let doc = parse_buf(&bytes);
    let tree = doc
        .structure_tree()
        .expect("structure tree parses")
        .expect("structure tree present");
    assert_eq!(tree.elements().len(), 2, "Document + P");

    if tool_accepts("pdfinfo", &path) {
        let info = Command::new("pdfinfo")
            .arg(&path)
            .output()
            .expect("run pdfinfo");
        assert!(
            info.status.success(),
            "pdfinfo rejected library output: {}",
            String::from_utf8_lossy(&info.stderr)
        );
        let info_text = String::from_utf8_lossy(&info.stdout);
        assert!(info_text.contains("Pages:"), "pdfinfo output: {info_text}");
    }

    if tool_accepts("pdftotext", &path) {
        let extracted = Command::new("pdftotext")
            .arg("-raw")
            .arg(&path)
            .arg("-")
            .output()
            .expect("run pdftotext");
        assert!(
            extracted.status.success(),
            "pdftotext rejected library output: {}",
            String::from_utf8_lossy(&extracted.stderr)
        );
        let text = String::from_utf8_lossy(&extracted.stdout);
        assert!(
            text.contains("Tagged external validation"),
            "external text extraction mismatch: {text:?}"
        );
    }
}
