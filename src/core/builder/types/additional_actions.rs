//! 附加动作字典写端（12.6.3，`/AA`）：注解 / 页面 / 目录三类触发事件。
//!
//! 标准事件按 ISO 32000-1 Table 194（注解）、Table 195（页面）与
//! Table 197（目录）逐项建模；动作值以**直接字典**写出，符合规范
//! （`/AA` 的事件值类型为 dictionary）。未知名事件不建模——写端只产出
//! 标准特性，读端保留未知名原值。

use crate::core::types::{Dict, PdfFeature, PdfVersion};
use crate::core::writer::WriteError;

use super::Action;

/// 单一附加动作事件：`事件名 → 动作字典`。
type Event = (&'static str, Action);

/// 把一组事件写成 `/AA` 字典（无事件返回 `None`）。
///
/// `page_refs` 非空时把 GoTo 动作里的 0 基页号解析为页面间接引用
/// （与注解 `/A` 同一口径）。
fn to_aa_dict(
    events: &[Event],
    refs: &super::ActionRefs<'_>,
    page_refs: &[(i64, i64)],
) -> Result<Option<Dict>, WriteError> {
    if events.is_empty() {
        return Ok(None);
    }
    let mut dict = Dict::new();
    for (key, action) in events {
        let key: &str = key;
        let action_dict = match (action, page_refs.is_empty()) {
            (Action::GoTo(dest), false) => {
                if dest.page() >= page_refs.len() {
                    return Err(WriteError::InvalidObject(format!(
                        "{key} GoTo destination references unknown page {}",
                        dest.page()
                    )));
                }
                Dict::new()
                    .insert("S", crate::core::types::Value::Name("GoTo".into()))
                    .insert(
                        "D",
                        crate::core::builder::navigation::destination_value(dest, page_refs)?,
                    )
            }
            (other, _) => other.to_dict(refs)?,
        };
        dict = dict.insert(
            key,
            crate::core::types::Value::Dict(action_dict),
        );
    }
    Ok(Some(dict))
}

/// 校验事件名与版本门禁。
fn validate_aa(
    events: &[Event],
    keys: &[&str],
    min_version: PdfVersion,
    required_feature: PdfFeature,
    version: PdfVersion,
    context: &str,
) -> Result<(), WriteError> {
    for (key, _) in events {
        if !keys.contains(key) {
            return Err(WriteError::InvalidObject(format!(
                "{context}: unsupported trigger event /{key}"
            )));
        }
    }
    if !events.is_empty() && !version.supports(required_feature) {
        return Err(WriteError::UnsupportedVersion(format!(
            "{context} requires PDF {}, got {}",
            min_version.as_str(),
            version.as_str()
        )));
    }
    Ok(())
}

/// 注解附加动作（12.6.3 Table 194，PDF 1.2；PO/PC/PV/PI 为 1.5）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnnotationActions {
    events: Vec<Event>,
}

impl AnnotationActions {
    /// Table 194 标准事件名（1.2 与 1.5 两组）。
    pub const KEYS: &'static [&'static str] = &[
        "E", "X", "D", "U", "Fo", "Bl", "PO", "PC", "PV", "PI",
    ];

    /// 构造空字典。
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一个事件；事件名须为 Table 194 的标准名（构建期校验）。
    pub fn with_event(mut self, key: &'static str, action: Action) -> Self {
        self.events.push((key, action));
        self
    }

    /// 是否有任何事件。
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// 是否声明了 PDF 1.5 专属事件。
    pub fn has_pdf_15(&self) -> bool {
        self.events
            .iter()
            .any(|(key, _)| matches!(*key, "PO" | "PC" | "PV" | "PI"))
    }

    pub(crate) fn events(&self) -> &[Event] {
        &self.events
    }

    pub(crate) fn to_dict(
        &self,
        refs: &super::ActionRefs<'_>,
        page_refs: &[(i64, i64)],
    ) -> Result<Option<Dict>, WriteError> {
        to_aa_dict(&self.events, refs, page_refs)
    }

    pub(crate) fn validate(&self, version: PdfVersion) -> Result<(), WriteError> {
        validate_aa(
            &self.events,
            Self::KEYS,
            PdfVersion::V1_2,
            PdfFeature::AdditionalActions,
            version,
            "annotation /AA",
        )?;
        if self.has_pdf_15() && version < PdfVersion::V1_5 {
            return Err(WriteError::UnsupportedVersion(format!(
                "annotation /AA multimedia triggers (PO/PC/PV/PI) require PDF 1.5, got {}",
                version.as_str()
            )));
        }
        Ok(())
    }
}

/// 页面附加动作（12.6.3 Table 195，PDF 1.2）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageActions {
    events: Vec<Event>,
}

impl PageActions {
    /// Table 195 标准事件名。
    pub const KEYS: &'static [&'static str] = &["O", "C"];

    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_event(mut self, key: &'static str, action: Action) -> Self {
        self.events.push((key, action));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub(crate) fn events(&self) -> &[Event] {
        &self.events
    }

    pub(crate) fn to_dict(
        &self,
        refs: &super::ActionRefs<'_>,
        page_refs: &[(i64, i64)],
    ) -> Result<Option<Dict>, WriteError> {
        to_aa_dict(&self.events, refs, page_refs)
    }

    pub(crate) fn validate(&self, version: PdfVersion) -> Result<(), WriteError> {
        validate_aa(
            &self.events,
            Self::KEYS,
            PdfVersion::V1_2,
            PdfFeature::AdditionalActions,
            version,
            "page /AA",
        )
    }
}

/// 目录附加动作（12.6.3 Table 197，PDF 1.4）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CatalogActions {
    events: Vec<Event>,
}

impl CatalogActions {
    /// Table 197 标准事件名。
    pub const KEYS: &'static [&'static str] = &["WC", "WS", "DS", "WP", "DP"];

    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_event(mut self, key: &'static str, action: Action) -> Self {
        self.events.push((key, action));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub(crate) fn events(&self) -> &[Event] {
        &self.events
    }

    pub(crate) fn to_dict(
        &self,
        refs: &super::ActionRefs<'_>,
        page_refs: &[(i64, i64)],
    ) -> Result<Option<Dict>, WriteError> {
        to_aa_dict(&self.events, refs, page_refs)
    }

    pub(crate) fn validate(&self, version: PdfVersion) -> Result<(), WriteError> {
        validate_aa(
            &self.events,
            Self::KEYS,
            PdfVersion::V1_4,
            PdfFeature::CatalogAdditionalActions,
            version,
            "catalog /AA",
        )
    }
}
