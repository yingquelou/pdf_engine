//! 类型化页面模型（ISO 32000-1 §7.7.3 Table 30）：公开页面对象引用、
//! 原始字典、继承资源、继承边界与旋转角、内容流与注解列表。
//!
//! `Document::page(index)` 把页面树中第 `index`（0 基）个页面整理为
//! [`PageModel`]，沿 `/Parent` 链解析可继承条目（`/Resources`、
//! `/MediaBox`、`/CropBox`、`/Rotate`，深度 64 + 环检测与既有页面 API
//! 同款），其余条目保留在原始字典中供调用方解释。

use crate::core::types::{Dict, Document, Value};

use super::content::ContentStreamError;
use super::page_box::{PageBounds, PageBoxError};
use super::navigation::resolve;
use super::page_content::{PageContentError, resolve_page_resources};

/// 读取页面模型时的错误。
#[derive(Debug, Clone, PartialEq)]
pub enum PageModelError {
    /// 页号越界或页面树畸形。
    PageNotFound,
    /// 页面字典或可继承条目畸形（含 `/Parent` 环/深度越界）。
    Malformed(String),
    /// 页面边界条目畸形。
    Bounds(PageBoxError),
    /// 内容流解码失败。
    Content(ContentStreamError),
}

impl std::fmt::Display for PageModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PageNotFound => write!(f, "page not found"),
            Self::Malformed(message) => write!(f, "malformed page: {message}"),
            Self::Bounds(error) => write!(f, "page bounds: {error}"),
            Self::Content(error) => write!(f, "page content: {error}"),
        }
    }
}

impl std::error::Error for PageModelError {}

impl From<PageContentError> for PageModelError {
    fn from(error: PageContentError) -> Self {
        match error {
            PageContentError::PageNotFound => Self::PageNotFound,
            PageContentError::MalformedContent => Self::Malformed("malformed content".into()),
            PageContentError::ContentStream(error) => Self::Content(error),
            PageContentError::ContentTooLarge => Self::Malformed("content too large".into()),
        }
    }
}

impl From<PageBoxError> for PageModelError {
    fn from(error: PageBoxError) -> Self {
        Self::Bounds(error)
    }
}

/// 类型化页面模型（§7.7.3 Table 30）。
#[derive(Debug, Clone, PartialEq)]
pub struct PageModel {
    /// 页面对象在页面树中的间接引用（直接嵌入页面为 `None`）。
    pub object: Option<(i64, i64)>,
    /// 页面字典原文（含全部未建模条目）。
    pub dict: Dict,
    /// 沿 `/Parent` 链解析后的 `/Resources` 字典。
    pub resources: Option<Dict>,
    /// 页面边界（`/MediaBox`/`/CropBox`/…）与 `/Rotate`，含继承。
    pub bounds: PageBounds,
    /// `/Contents`（单流或流数组）解引用后的流值列表。
    pub contents: Vec<Value>,
    /// `/Annots` 数组条目（原值，未解引用）。
    pub annotations: Vec<Value>,
}

impl PageModel {
    /// 沿 `/Parent` 链查找可继承条目（如 `/Resources`），返回页面字典
    /// 存在的最近声明值（已解引用）；整条链缺失返回 `None`。
    pub fn inherited(&self, document: &Document, key: &str) -> Option<Value> {
        let mut current = self.dict.clone();
        let mut visited = std::collections::HashSet::new();
        for _ in 0..=64 {
            if let Some(value) = current.get(key) {
                return resolve(document, value).ok();
            }
            let parent = current.get("Parent")?;
            if let Some(reference) = parent.as_ref()
                && !visited.insert(reference)
            {
                return None;
            }
            let parent = resolve(document, parent).ok()?;
            current = parent.as_dict()?.clone();
        }
        None
    }
}

impl Document {
    /// 读取第 `page_index`（0 基）个页面的类型化模型。
    ///
    /// 页面几何经 [`Document::page_bounds`] 解析（含继承），内容流与注解
    /// 列表只做解引用与形状校验，不解释内容流操作符或注解语义。
    pub fn page(&self, page_index: usize) -> Result<PageModel, PageModelError> {
        let (value, object) = self.locate_page_node_with_ref(page_index)
            .map_err(|_| PageModelError::PageNotFound)?;
        let dict = value
            .as_dict()
            .ok_or_else(|| PageModelError::Malformed("page node is not a dictionary".into()))?;

        let bounds = self.page_bounds(page_index)?;
        let resources = resolve_page_resources(self, dict)
            .and_then(|value| value.as_dict().cloned());
        let contents = match dict.get("Contents") {
            None => Vec::new(),
            Some(value) => {
                let resolved = resolve(self, value)
                    .map_err(|_| PageModelError::Malformed("unresolved /Contents".into()))?;
                match resolved {
                    Value::Stream(_, _) => vec![resolved],
                    Value::Array(array) => {
                        let mut streams = Vec::with_capacity(array.0.len());
                        for entry in &array.0 {
                            let stream = resolve(self, entry).map_err(|_| {
                                PageModelError::Malformed("unresolved /Contents entry".into())
                            })?;
                            if !matches!(stream, Value::Stream(_, _)) {
                                return Err(PageModelError::Malformed(
                                    "/Contents entry is not a stream".into(),
                                ));
                            }
                            streams.push(stream);
                        }
                        streams
                    }
                    _ => {
                        return Err(PageModelError::Malformed(
                            "/Contents must be a stream or array".into(),
                        ));
                    }
                }
            }
        };
        let annotations = match dict.get("Annots") {
            None => Vec::new(),
            Some(value) => {
                let resolved = resolve(self, value)
                    .map_err(|_| PageModelError::Malformed("unresolved /Annots".into()))?;
                match resolved {
                    Value::Array(array) => array.0.clone(),
                    _ => {
                        return Err(PageModelError::Malformed(
                            "/Annots must be an array".into(),
                        ));
                    }
                }
            }
        };

        Ok(PageModel {
            object,
            dict: dict.clone(),
            resources,
            bounds,
            contents,
            annotations,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::core::types::{Array, Dict, Object, StreamData, Trailer};

    use super::*;

    fn document_with_inherited_page() -> Document {
        let mut doc = Document::new();
        doc.set_object(Object::new(
            1,
            0,
            Value::Dict(
                Dict::new()
                    .insert("Type", Value::Name("Catalog".into()))
                    .insert("Pages", Value::Ref(2, 0)),
            ),
        ));
        let resources = Dict::new().insert(
            "Font",
            Value::Dict(Dict::new().insert("F1", Value::Name("InheritedFont".into()))),
        );
        doc.set_object(Object::new(
            2,
            0,
            Value::Dict(
                Dict::new()
                    .insert("Type", Value::Name("Pages".into()))
                    .insert("Kids", Value::Array(Array::new().push(Value::Ref(3, 0))))
                    .insert("Count", Value::Integer(1))
                    .insert("Resources", Value::Dict(resources))
                    .insert(
                        "MediaBox",
                        Value::Array(
                            Array::new()
                                .push(Value::Integer(0))
                                .push(Value::Integer(0))
                                .push(Value::Integer(612))
                                .push(Value::Integer(792)),
                        ),
                    )
                    .insert("Rotate", Value::Integer(90)),
            ),
        ));
        doc.set_object(Object::new(
            3,
            0,
            Value::Dict(
                Dict::new()
                    .insert("Type", Value::Name("Page".into()))
                    .insert("Parent", Value::Ref(2, 0))
                    .insert(
                        "Contents",
                        Value::Stream(Dict::new(), StreamData::Owned(b"BT ET".to_vec())),
                    )
                    .insert(
                        "Annots",
                        Value::Array(Array::new().push(Value::Dict(
                            Dict::new().insert("Subtype", Value::Name("Text".into())),
                        ))),
                    ),
            ),
        ));
        doc.trailer = Trailer {
            dict: Dict::new()
                .insert("Root", Value::Ref(1, 0))
                .insert("Size", Value::Integer(4)),
        };
        doc
    }

    #[test]
    fn page_model_exposes_inherited_attributes_and_entries() {
        let doc = document_with_inherited_page();
        let page = doc.page(0).expect("page model");
        assert_eq!(page.object, Some((3, 0)));
        assert_eq!(page.bounds.rotate, 90);
        let font = page
            .resources
            .as_ref()
            .and_then(|r| r.get("Font"))
            .and_then(Value::as_dict)
            .and_then(|d| d.get("F1"))
            .and_then(Value::as_name);
        assert_eq!(font, Some("InheritedFont"));
        assert_eq!(page.contents.len(), 1);
        assert!(matches!(page.contents[0], Value::Stream(_, _)));
        assert_eq!(page.annotations.len(), 1);
        assert_eq!(
            page.inherited(&doc, "Rotate"),
            Some(Value::Integer(90))
        );
        assert_eq!(page.bounds.media.width(), 612.0);
        assert_eq!(page.bounds.media.height(), 792.0);
    }

    #[test]
    fn page_model_rejects_out_of_range_and_malformed_contents() {
        let doc = document_with_inherited_page();
        assert_eq!(doc.page(1), Err(PageModelError::PageNotFound));

        let bad = document_with_inherited_page();
        bad.set_object(Object::new(
            3,
            0,
            Value::Dict(
                Dict::new()
                    .insert("Type", Value::Name("Page".into()))
                    .insert("Parent", Value::Ref(2, 0))
                    .insert("Contents", Value::Integer(42)),
            ),
        ));
        assert!(matches!(
            bad.page(0),
            Err(PageModelError::Malformed(_))
        ));
    }
}
