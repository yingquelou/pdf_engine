//! 备用可选内容配置字典（ISO 32000-1 §8.11.4.3，Table 100 `/Configs`、
//! Table 101 配置字典条目、Table 103 用法应用字典）。
//!
//! `/D` 默认配置由 [`super::parse`] 处理；本模块只解析 `/Configs` 数组里的
//! 备用配置及其 `/AS` 用法应用字典。所有几何/状态类取值都做类型校验，
//! 未建模条目保留在 `other`，不丢数据。

use std::collections::BTreeMap;

use crate::core::types::{Dict, Document, PdfTextString, Value};

use super::error::{Result, invalid};
use super::model::BaseState;

/// 用法应用字典的事件（Table 103 `/Event`，shall 为 View/Print/Export）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageEvent {
    View,
    Print,
    Export,
}

/// 用法应用字典（Table 103）。
#[derive(Debug, Clone, PartialEq)]
pub struct UsageApplication {
    /// `/Event`：应用时机。
    pub event: UsageEvent,
    /// `/OCGs`：受自动状态管理的 OCG 对象号，缺省为空。
    pub ocgs: Vec<i64>,
    /// `/Category`：须查阅的用法字典类别名（Table 102）。
    pub category: Vec<String>,
    /// 未建模条目原值保留。
    pub other: BTreeMap<String, Value>,
}

impl UsageApplication {
    /// 按 `/OCGs` 顺序给出受该应用影响的 OCG 对象号。
    pub fn groups(&self) -> &[i64] {
        &self.ocgs
    }
}

/// 一个备用可选内容配置字典（Table 101）。
#[derive(Debug, Clone, PartialEq)]
pub struct AlternateConfiguration {
    /// `/Name`：供 UI 展示的配置名（PDF 文本串解码）。
    pub name: Option<String>,
    /// `/Creator`：创建该配置的应用名。
    pub creator: Option<String>,
    /// `/BaseState`：缺省 `/ON`。
    pub base_state: BaseState,
    /// `/ON` 中的 OCG 对象号。
    pub on: Vec<i64>,
    /// `/OFF` 中的 OCG 对象号。
    pub off: Vec<i64>,
    /// `/Intent` 名字（缺省为 `View`；空名册不臆造）。
    pub intent: Vec<String>,
    /// `/AS` 用法应用字典。
    pub applications: Vec<UsageApplication>,
    /// `/Order` 中出现的 OCG 对象号（嵌套数组展平）。
    pub order: Vec<i64>,
    /// `/ListMode`：AllPages 或 VisiblePages。
    pub list_mode: Option<String>,
    /// `/RBGroups`：单选按钮组，每组是若干 OCG 对象号。
    pub radio_groups: Vec<Vec<i64>>,
    /// 未建模条目原值保留。
    pub other: BTreeMap<String, Value>,
}

impl AlternateConfiguration {
    /// 该配置下某个 OCG 的有效可见性（`/ON` 优先于 `/OFF`）。
    pub fn is_visible(&self, object: i64) -> Option<bool> {
        self.on.contains(&object)
            .then_some(true)
            .or_else(|| self.off.contains(&object).then_some(false))
            .or(match self.base_state {
                BaseState::On => Some(true),
                BaseState::Off => Some(false),
                BaseState::Unchanged => None,
            })
    }
}

const CONFIG_KEYS: [&str; 11] = [
    "Name",
    "Creator",
    "BaseState",
    "ON",
    "OFF",
    "Intent",
    "AS",
    "Order",
    "ListMode",
    "RBGroups",
    "Type",
];

/// 解析 `/OCProperties /Configs` 数组；条目缺省时为空数组。
pub(super) fn parse_configs(document: &Document, dict: &Dict) -> Result<Vec<AlternateConfiguration>> {
    let Some(value) = dict.get("Configs") else {
        return Ok(Vec::new());
    };
    let value = document.resolve_optional_content_value(value)?;
    let array = value
        .as_array()
        .ok_or_else(|| invalid("/OCProperties /Configs must be an array"))?;
    let mut configs = Vec::with_capacity(array.len());
    for item in array.iter() {
        let value = document.resolve_optional_content_value(item)?;
        let dict = value
            .as_dict()
            .ok_or_else(|| invalid("/OCProperties /Configs entries must be dictionaries"))?;
        configs.push(parse_config(document, dict)?);
    }
    Ok(configs)
}

fn parse_config(document: &Document, dict: &Dict) -> Result<AlternateConfiguration> {
    let name = optional_text(document, dict, "Name")?;
    let creator = optional_text(document, dict, "Creator")?;
    let base_state = match dict.get("BaseState") {
        None => BaseState::On,
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            match value.as_name() {
                Some("ON") => BaseState::On,
                Some("OFF") => BaseState::Off,
                Some("Unchanged") => BaseState::Unchanged,
                _ => {
                    return Err(invalid(
                        "/Configs /BaseState must be /ON, /OFF or /Unchanged",
                    ));
                }
            }
        }
    };
    let on = references(document, dict, "ON")?;
    let off = references(document, dict, "OFF")?;
    let intent = names(document, dict, "Intent")?;
    let applications = match dict.get("AS") {
        None => Vec::new(),
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            let array = value
                .as_array()
                .ok_or_else(|| invalid("/Configs /AS must be an array"))?;
            let mut applications = Vec::with_capacity(array.len());
            for item in array.iter() {
                let value = document.resolve_optional_content_value(item)?;
                let dict = value
                    .as_dict()
                    .ok_or_else(|| invalid("/Configs /AS entries must be dictionaries"))?;
                applications.push(parse_application(document, dict)?);
            }
            applications
        }
    };
    let order = match dict.get("Order") {
        None => Vec::new(),
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            let mut order = Vec::new();
            collect_references(&value, &mut order)?;
            order
        }
    };
    let list_mode = match dict.get("ListMode") {
        None => None,
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            let name = value
                .as_name()
                .ok_or_else(|| invalid("/Configs /ListMode must be a name"))?;
            if name != "AllPages" && name != "VisiblePages" {
                return Err(invalid("/Configs /ListMode must be /AllPages or /VisiblePages"));
            }
            Some(name.to_string())
        }
    };
    let radio_groups = match dict.get("RBGroups") {
        None => Vec::new(),
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            let array = value
                .as_array()
                .ok_or_else(|| invalid("/Configs /RBGroups must be an array of arrays"))?;
            let mut groups = Vec::with_capacity(array.len());
            for item in array.iter() {
                let item = document.resolve_optional_content_value(item)?;
                let group = item
                    .as_array()
                    .ok_or_else(|| invalid("/Configs /RBGroups entries must be arrays"))?;
                let mut objects = Vec::with_capacity(group.len());
                for member in group.iter() {
                    let (object, _) = member.as_ref().ok_or_else(|| {
                        invalid("/Configs /RBGroups members must be OCG references")
                    })?;
                    objects.push(object);
                }
                groups.push(objects);
            }
            groups
        }
    };
    let other = dict
        .0
        .iter()
        .filter(|(key, _)| !CONFIG_KEYS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Ok(AlternateConfiguration {
        name,
        creator,
        base_state,
        on,
        off,
        intent,
        applications,
        order,
        list_mode,
        radio_groups,
        other,
    })
}

fn parse_application(document: &Document, dict: &Dict) -> Result<UsageApplication> {
    let event = match dict.get("Event") {
        None => return Err(invalid("/Configs /AS /Event is required")),
        Some(value) => {
            let value = document.resolve_optional_content_value(value)?;
            match value.as_name() {
                Some("View") => UsageEvent::View,
                Some("Print") => UsageEvent::Print,
                Some("Export") => UsageEvent::Export,
                _ => {
                    return Err(invalid(
                        "/Configs /AS /Event must be /View, /Print or /Export",
                    ));
                }
            }
        }
    };
    let ocgs = references(document, dict, "OCGs")?;
    let category = names(document, dict, "Category")?;
    if dict.get("Category").is_none() {
        return Err(invalid("/Configs /AS /Category is required"));
    }
    let other = dict
        .0
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "Event" | "OCGs" | "Category"))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Ok(UsageApplication {
        event,
        ocgs,
        category,
        other,
    })
}

fn optional_text(document: &Document, dict: &Dict, key: &str) -> Result<Option<String>> {
    let Some(value) = dict.get(key) else {
        return Ok(None);
    };
    let value = document.resolve_optional_content_value(value)?;
    let text = match &value {
        Value::String(text) => Some(text.clone()),
        Value::HexString(hex) => {
            let digits: Vec<u8> = hex
                .bytes()
                .filter(|byte| !byte.is_ascii_whitespace())
                .collect();
            if digits.len().is_multiple_of(2) {
                let bytes: Vec<u8> = digits
                    .chunks_exact(2)
                    .filter_map(|pair| {
                        let high = (pair[0] as char).to_digit(16)?;
                        let low = (pair[1] as char).to_digit(16)?;
                        Some((high * 16 + low) as u8)
                    })
                    .collect();
                PdfTextString::decode(&bytes).ok().map(PdfTextString::into_string)
            } else {
                None
            }
        }
        _ => None,
    };
    text.map(Some).ok_or_else(|| {
        invalid(format!(
            "/Configs /{key} must be a text string, got {}",
            value.type_name()
        ))
    })
}

fn references(document: &Document, dict: &Dict, key: &str) -> Result<Vec<i64>> {
    let Some(value) = dict.get(key) else {
        return Ok(Vec::new());
    };
    let value = document.resolve_optional_content_value(value)?;
    let array = value
        .as_array()
        .ok_or_else(|| invalid(format!("/Configs /{key} must be an array")))?;
    let mut objects = Vec::with_capacity(array.len());
    for item in array.iter() {
        let (object, _) = item
            .as_ref()
            .ok_or_else(|| invalid(format!("/Configs /{key} entries must be OCG references")))?;
        objects.push(object);
    }
    Ok(objects)
}

fn names(document: &Document, dict: &Dict, key: &str) -> Result<Vec<String>> {
    let Some(value) = dict.get(key) else {
        return Ok(Vec::new());
    };
    let value = document.resolve_optional_content_value(value)?;
    match value {
        Value::Name(name) => Ok(vec![name]),
        Value::Array(items) => {
            let mut names = Vec::with_capacity(items.len());
            for item in items.iter() {
                let item = document.resolve_optional_content_value(item)?;
                let Some(name) = item.as_name() else {
                    return Err(invalid(format!("/Configs /{key} entries must be names")));
                };
                names.push(name.to_string());
            }
            Ok(names)
        }
        _ => Err(invalid(format!(
            "/Configs /{key} must be a name or an array of names"
        ))),
    }
}

fn collect_references(value: &Value, out: &mut Vec<i64>) -> Result<()> {
    match value {
        Value::Ref(object, _) => out.push(*object),
        Value::Array(items) => {
            for item in items.iter() {
                collect_references(item, out)?;
            }
        }
        _ => {
            return Err(invalid(
                "/Configs /Order entries must be OCG references or arrays",
            ));
        }
    }
    Ok(())
}
