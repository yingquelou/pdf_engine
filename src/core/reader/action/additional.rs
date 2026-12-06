//! 附加动作字典（12.6.3，`/AA`）：注解 / 页面 / 目录三类触发事件。
//!
//! ISO 32000-1 Table 194（注解）、Table 195（页面）与 Table 197（目录）
//! 列出各对象可声明的触发事件名。本模块把标准事件解析为类型化
//! [`Action`]，未知名原样保留在 `other`，与字段 `/AA`（Table 196，
//! `reader/form::FieldActions`）采用同一套解析约定。
//!
//! 通用解析入口 [`parse_additional_actions`] 只做「字典 → 事件 → 动作」
//! 的形状校验与版本无关的类型化；具体对象在 [`Document`] 上暴露的
//! 访问器负责定位字典并校验声明事件的最小 PDF 版本。

use crate::core::reader::navigation::resolve;
use crate::core::types::{Document, Value};

use super::{Action, ActionError};

fn malformed(message: impl Into<String>) -> ActionError {
    ActionError::Malformed(message.into())
}

/// 解析 `/AA` 字典的公共实现：返回「事件名 → 动作」的类型化映射与
/// 未知名原值。
///
/// `context` 只用于错误信息（如 `annotation /AA`、`page /AA`）。
/// 标准事件名由调用方按表筛选，本函数不判版本。
pub(super) fn parse_additional_actions(
    document: &Document,
    value: &Value,
    context: &str,
    standard: &[&str],
) -> Result<(Vec<(String, Action)>, Vec<(String, Value)>), ActionError> {
    let resolved = resolve(document, value).map_err(|err| malformed(err.to_string()))?;
    let dict = resolved
        .as_dict()
        .ok_or_else(|| malformed(format!("{context} is not a dictionary")))?;
    let mut typed = Vec::new();
    let mut other = Vec::new();
    for (key, entry) in &dict.0 {
        if standard.contains(&key.as_str()) {
            let action = document
                .action(entry)
                .map_err(|err| malformed(format!("{context} /{key}: {err}")))?;
            typed.push((key.clone(), action));
        } else {
            other.push((key.clone(), entry.clone()));
        }
    }
    Ok((typed, other))
}

/// 注解附加动作（12.6.3 Table 194，PDF 1.2；PO/PC/PV/PI 为 1.5）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnnotationActions {
    /// `/E`：光标进入注解活动区域。
    pub enter: Option<Action>,
    /// `/X`：光标离开注解活动区域。
    pub exit: Option<Action>,
    /// `/D`：在活动区域内按下鼠标。
    pub down: Option<Action>,
    /// `/U`：在活动区域内释放鼠标。
    pub up: Option<Action>,
    /// `/Fo`：Widget 获得输入焦点（仅 Widget 注解）。
    pub focus: Option<Action>,
    /// `/Bl`：Widget 失去输入焦点（仅 Widget 注解）。
    pub blur: Option<Action>,
    /// `/PO`：包含注解的页面被打开（PDF 1.5）。
    pub page_open: Option<Action>,
    /// `/PC`：包含注解的页面被关闭（PDF 1.5）。
    pub page_close: Option<Action>,
    /// `/PV`：包含注解的页面变为可见（PDF 1.5）。
    pub page_visible: Option<Action>,
    /// `/PI`：包含注解的页面不再可见（PDF 1.5）。
    pub page_invisible: Option<Action>,
    /// 未知名触发事件原样保留（名称与原始值）。
    pub other: Vec<(String, Value)>,
}

impl AnnotationActions {
    /// 本表在 Table 194 中列出的标准事件名。
    pub const KEYS: &'static [&'static str] = &[
        "E", "X", "D", "U", "Fo", "Bl", "PO", "PC", "PV", "PI",
    ];

    /// PDF 1.5 才引入的四个事件名（其余为 1.2）。
    pub const PDF_15_KEYS: &'static [&'static str] = &["PO", "PC", "PV", "PI"];

    /// 是否存在任何标准事件（未知名 `other` 不计入版本门禁）。
    pub fn has_standard(&self) -> bool {
        self.enter.is_some()
            || self.exit.is_some()
            || self.down.is_some()
            || self.up.is_some()
            || self.focus.is_some()
            || self.blur.is_some()
            || self.page_open.is_some()
            || self.page_close.is_some()
            || self.page_visible.is_some()
            || self.page_invisible.is_some()
    }

    /// 是否声明了 PDF 1.5 专属事件。
    pub fn has_pdf_15(&self) -> bool {
        self.page_open.is_some()
            || self.page_close.is_some()
            || self.page_visible.is_some()
            || self.page_invisible.is_some()
    }

    /// 按事件名取类型化动作。
    pub fn get(&self, key: &str) -> Option<&Action> {
        match key {
            "E" => self.enter.as_ref(),
            "X" => self.exit.as_ref(),
            "D" => self.down.as_ref(),
            "U" => self.up.as_ref(),
            "Fo" => self.focus.as_ref(),
            "Bl" => self.blur.as_ref(),
            "PO" => self.page_open.as_ref(),
            "PC" => self.page_close.as_ref(),
            "PV" => self.page_visible.as_ref(),
            "PI" => self.page_invisible.as_ref(),
            _ => None,
        }
    }

    pub(super) fn from_entries(typed: Vec<(String, Action)>, other: Vec<(String, Value)>) -> Self {
        let mut result = Self { other, ..Self::default() };
        for (key, action) in typed {
            let slot = match key.as_str() {
                "E" => &mut result.enter,
                "X" => &mut result.exit,
                "D" => &mut result.down,
                "U" => &mut result.up,
                "Fo" => &mut result.focus,
                "Bl" => &mut result.blur,
                "PO" => &mut result.page_open,
                "PC" => &mut result.page_close,
                "PV" => &mut result.page_visible,
                "PI" => &mut result.page_invisible,
                _ => continue,
            };
            *slot = Some(action);
        }
        result
    }
}

/// 页面附加动作（12.6.3 Table 195，PDF 1.2）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageActions {
    /// `/O`：页面被打开。
    pub open: Option<Action>,
    /// `/C`：页面被关闭。
    pub close: Option<Action>,
    /// 未知名触发事件原样保留。
    pub other: Vec<(String, Value)>,
}

impl PageActions {
    /// Table 195 的标准事件名。
    pub const KEYS: &'static [&'static str] = &["O", "C"];

    /// 是否存在标准事件。
    pub fn has_standard(&self) -> bool {
        self.open.is_some() || self.close.is_some()
    }

    pub(super) fn from_entries(typed: Vec<(String, Action)>, other: Vec<(String, Value)>) -> Self {
        let mut result = Self { other, ..Self::default() };
        for (key, action) in typed {
            match key.as_str() {
                "O" => result.open = Some(action),
                "C" => result.close = Some(action),
                _ => {}
            }
        }
        result
    }
}

/// 文档目录附加动作（12.6.3 Table 197，PDF 1.4）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CatalogActions {
    /// `/WC`：文档关闭前（will close）。
    pub will_close: Option<Action>,
    /// `/WS`：文档保存前（will save）。
    pub will_save: Option<Action>,
    /// `/DS`：文档保存后（did save）。
    pub did_save: Option<Action>,
    /// `/WP`：文档打印前（will print）。
    pub will_print: Option<Action>,
    /// `/DP`：文档打印后（did print）。
    pub did_print: Option<Action>,
    /// 未知名触发事件原样保留。
    pub other: Vec<(String, Value)>,
}

impl CatalogActions {
    /// Table 197 的标准事件名。
    pub const KEYS: &'static [&'static str] = &["WC", "WS", "DS", "WP", "DP"];

    /// 是否存在标准事件。
    pub fn has_standard(&self) -> bool {
        self.will_close.is_some()
            || self.will_save.is_some()
            || self.did_save.is_some()
            || self.will_print.is_some()
            || self.did_print.is_some()
    }

    /// 按事件名取类型化动作。
    pub fn get(&self, key: &str) -> Option<&Action> {
        match key {
            "WC" => self.will_close.as_ref(),
            "WS" => self.will_save.as_ref(),
            "DS" => self.did_save.as_ref(),
            "WP" => self.will_print.as_ref(),
            "DP" => self.did_print.as_ref(),
            _ => None,
        }
    }

    pub(super) fn from_entries(typed: Vec<(String, Action)>, other: Vec<(String, Value)>) -> Self {
        let mut result = Self { other, ..Self::default() };
        for (key, action) in typed {
            let slot = match key.as_str() {
                "WC" => &mut result.will_close,
                "WS" => &mut result.will_save,
                "DS" => &mut result.did_save,
                "WP" => &mut result.will_print,
                "DP" => &mut result.did_print,
                _ => continue,
            };
            *slot = Some(action);
        }
        result
    }
}
