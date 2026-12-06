//! 文档目录 `/OpenAction`（7.7.2 Table 28，PDF 1.1）写端。
//!
//! 值是「打开时显示的目标」（显式目标或命名目标）或「打开时执行的
//! 动作」；经 [`PdfBuilder::set_open_action`] 写入目录，目标页号在装配时
//! 解析为页面间接引用，动作以直接字典写出。

use crate::core::builder::navigation::destination_value;
use crate::core::reader::navigation::{Destination, OutlineDestination};
use crate::core::types::{PdfFeature, PdfVersion, Value};
use crate::core::writer::WriteError;

use super::{Action, ActionRefs};

/// 文档打开时显示的目标或执行的动作。
#[derive(Debug, Clone, PartialEq)]
pub enum OpenAction {
    /// 显式目标（页面与视图参数）。
    Destination(Destination),
    /// 命名目标（名称树中的名字）。
    Named(String),
    /// 动作字典。
    Action(Action),
}

impl OpenAction {
    pub(crate) fn validate(&self, version: PdfVersion) -> Result<(), WriteError> {
        if !version.supports(PdfFeature::LegacyNamedDestinations) {
            return Err(WriteError::UnsupportedVersion(format!(
                "catalog /OpenAction requires PDF {}, got {}",
                PdfFeature::LegacyNamedDestinations.min_version().as_str(),
                version.as_str()
            )));
        }
        Ok(())
    }

    pub(crate) fn to_value(
        &self,
        refs: &ActionRefs<'_>,
        page_refs: &[(i64, i64)],
    ) -> Result<Value, WriteError> {
        match self {
            Self::Destination(dest) => {
                if dest.page() >= page_refs.len() {
                    return Err(WriteError::InvalidObject(format!(
                        "/OpenAction destination references unknown page {}",
                        dest.page()
                    )));
                }
                Ok(destination_value(dest, page_refs)?)
            }
            Self::Named(name) => Ok(super::text_string_value(name)),
            Self::Action(action) => Ok(Value::Dict(action.to_dict(refs)?)),
        }
    }
}

/// 供读端/调用方使用的便捷映射：写端目标 → 读端目标模型。
impl From<&OpenAction> for Option<OutlineDestination> {
    fn from(value: &OpenAction) -> Self {
        match value {
            OpenAction::Destination(dest) => Some(OutlineDestination::Explicit(dest.clone())),
            OpenAction::Named(name) => Some(OutlineDestination::Named(name.clone())),
            OpenAction::Action(_) => None,
        }
    }
}

