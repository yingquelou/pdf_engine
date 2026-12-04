//! 可选内容组（`/OCG`）的逻辑配置。
//!
//! 对应 ISO 32000-1 §8.11.2.3 Table 99 与 §8.11.4 Table 101。构建器把组
//! 写成文档级 `/OCG` 字典，在目录 `/OCProperties` 的默认配置中登记初始
//! 可见性，页面内容用 `/OC /OC<n> BDC ... EMC` 标记。

use crate::core::types::{Array, Dict, PdfTextString, Value};

/// 可选内容组（Table 99）。
///
/// 通过 [`PdfBuilder::optional_content_group`] 注册取得句柄，再用
/// [`PdfBuilder::begin_optional_content`] / [`PdfBuilder::end_optional_content`]
/// 在页面上标记内容。只有实际标记过的组才会写出 `/OCG` 对象与目录配置。
///
/// [`PdfBuilder::optional_content_group`]: super::super::PdfBuilder::optional_content_group
/// [`PdfBuilder::begin_optional_content`]: super::super::PdfBuilder::begin_optional_content
/// [`PdfBuilder::end_optional_content`]: super::super::PdfBuilder::end_optional_content
#[derive(Debug, Clone, PartialEq)]
pub struct OptionalContentGroup {
    /// `/Name`：用户界面显示名（任意 Unicode 文本）。
    pub name: String,
    /// 默认配置中的初始可见性：`true` 写入 `/ON`，`false` 写入 `/OFF`。
    pub default_visible: bool,
    /// `/Intent` 用途名称；空表示规范默认 `/View`，写出时省略。
    pub intent: Vec<String>,
}

impl OptionalContentGroup {
    /// 构造默认可见、无 `/Intent` 的组。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            default_visible: true,
            intent: Vec::new(),
        }
    }

    /// 设置默认配置中的初始可见性。
    pub fn with_visibility(mut self, visible: bool) -> Self {
        self.default_visible = visible;
        self
    }

    /// 设置单个 `/Intent` 用途名称。
    pub fn with_intent(mut self, intent: impl Into<String>) -> Self {
        self.intent = vec![intent.into()];
        self
    }

    /// 设置多个 `/Intent` 用途名称；空列表等价于省略 `/Intent`。
    pub fn with_intents(mut self, intents: &[&str]) -> Self {
        self.intent = intents.iter().map(|intent| (*intent).to_string()).collect();
        self
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("group name must not be empty".into());
        }
        for intent in &self.intent {
            if !is_valid_pdf_name(intent) {
                return Err(format!("/Intent {intent:?} must be a valid PDF name"));
            }
        }
        Ok(())
    }

    /// 校验并构造 `/OCG` 字典（Table 99）。
    pub(crate) fn to_dict(&self) -> Result<Dict, String> {
        self.validate()?;
        let mut dict = Dict::new()
            .insert("Type", Value::Name("OCG".into()))
            .insert("Name", text_string_value(&self.name));
        if !self.intent.is_empty() {
            let value = if self.intent.len() == 1 {
                Value::Name(self.intent[0].clone())
            } else {
                Value::Array(self.intent.iter().fold(Array::new(), |array, intent| {
                    array.push(Value::Name(intent.clone()))
                }))
            };
            dict = dict.insert("Intent", value);
        }
        Ok(dict)
    }
}

/// 可选内容成员字典（OCMD，§8.11.2.2 Table 99，PDF 1.5；`/VE` 自 1.6）。
///
/// 通过 [`PdfBuilder::optional_content_membership`] 注册取得句柄，再交给
/// [`ImageData::with_oc_membership`] 作为图像 XObject 的 `/OC`。只有在
/// `/OC` 中实际引用的成员字典才写出对象。
///
/// [`PdfBuilder::optional_content_membership`]: super::super::PdfBuilder::optional_content_membership
/// [`ImageData::with_oc_membership`]: super::image::ImageData::with_oc_membership
#[derive(Debug, Clone, PartialEq)]
pub struct OptionalContentMembership {
    /// `/OCGs`：参与可见性判定的可选内容组句柄；空表示成员字典不影响可见性。
    pub groups: Vec<usize>,
    /// `/P`：可见性策略，缺省 [`MembershipPolicy::AnyOn`]（Table 99）。
    pub policy: MembershipPolicy,
    /// `/VE`（PDF 1.6）：任意布尔可见性表达式；给出时优先于 `/P`。
    pub expression: Option<VisibilityExpression>,
}

impl OptionalContentMembership {
    /// 以一组 OCG 句柄和策略构造成员字典。
    pub fn new(groups: impl Into<Vec<usize>>, policy: MembershipPolicy) -> Self {
        Self {
            groups: groups.into(),
            policy,
            expression: None,
        }
    }

    /// 设置 `/VE` 可见性表达式（PDF 1.6）。
    pub fn with_expression(mut self, expression: VisibilityExpression) -> Self {
        self.expression = Some(expression);
        self
    }

    pub(crate) fn validate(&self, group_count: usize) -> Result<(), String> {
        for &handle in &self.groups {
            if handle >= group_count {
                return Err(format!(
                    "OCMD /OCGs references unknown optional content group handle {handle}"
                ));
            }
        }
        if let Some(expression) = &self.expression {
            expression.validate(group_count)?;
        }
        Ok(())
    }

    /// 校验并构造 `/OCMD` 字典（Table 99）。
    pub(crate) fn to_dict(&self, ocg_nums: &[i64]) -> Result<Dict, String> {
        self.validate(ocg_nums.len())?;
        let mut dict = Dict::new().insert("Type", Value::Name("OCMD".into()));
        if !self.groups.is_empty() {
            let array = self
                .groups
                .iter()
                .map(|&handle| Value::Ref(ocg_nums[handle], 0))
                .collect();
            dict = dict.insert("OCGs", Value::Array(Array(array)));
        }
        // 规范默认 AnyOn；单 OCG + AnyOn 时省略 /P，减少冗余对象。
        let default = self.policy == MembershipPolicy::AnyOn && self.expression.is_none();
        if !default {
            dict = dict.insert("P", Value::Name(self.policy.as_name().into()));
        }
        if let Some(expression) = &self.expression {
            dict = dict.insert("VE", expression.to_value(ocg_nums)?);
        }
        Ok(dict)
    }
}

/// OCMD `/P` 可见性策略（Table 99）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MembershipPolicy {
    AllOn,
    AnyOn,
    AnyOff,
    AllOff,
}

impl MembershipPolicy {
    pub(crate) fn as_name(self) -> &'static str {
        match self {
            Self::AllOn => "AllOn",
            Self::AnyOn => "AnyOn",
            Self::AnyOff => "AnyOff",
            Self::AllOff => "AllOff",
        }
    }
}

/// OCMD `/VE` 可见性表达式（§8.11.2.2，PDF 1.6）。
#[derive(Debug, Clone, PartialEq)]
pub enum VisibilityExpression {
    /// OCG 句柄（叶节点）。
    Group(usize),
    /// `And`/`Or` 表达式；至少一个操作数。
    And(Vec<VisibilityExpression>),
    Or(Vec<VisibilityExpression>),
    /// `Not` 表达式；恰好一个操作数。
    Not(Box<VisibilityExpression>),
}

impl VisibilityExpression {
    /// 构造 `And` 表达式。
    pub fn and(operands: impl IntoIterator<Item = Self>) -> Self {
        Self::And(operands.into_iter().collect())
    }

    /// 构造 `Or` 表达式。
    pub fn or(operands: impl IntoIterator<Item = Self>) -> Self {
        Self::Or(operands.into_iter().collect())
    }

    /// 构造 `Not` 表达式。
    pub fn not(operand: Self) -> Self {
        Self::Not(Box::new(operand))
    }

    fn validate(&self, group_count: usize) -> Result<(), String> {
        match self {
            Self::Group(handle) => {
                if *handle >= group_count {
                    return Err(format!(
                        "OCMD /VE references unknown optional content group handle {handle}"
                    ));
                }
                Ok(())
            }
            Self::And(items) | Self::Or(items) => {
                if items.is_empty() {
                    return Err("OCMD /VE And/Or requires at least one operand".into());
                }
                for item in items {
                    item.validate(group_count)?;
                }
                Ok(())
            }
            Self::Not(item) => item.validate(group_count),
        }
    }

    fn to_value(&self, ocg_nums: &[i64]) -> Result<Value, String> {
        self.validate(ocg_nums.len())?;
        Ok(match self {
            Self::Group(handle) => Value::Ref(ocg_nums[*handle], 0),
            Self::And(items) | Self::Or(items) => {
                let operator = if matches!(self, Self::And(_)) {
                    "And"
                } else {
                    "Or"
                };
                let mut array = Array::new().push(Value::Name(operator.into()));
                for item in items {
                    array = array.push(item.to_value(ocg_nums)?);
                }
                Value::Array(array)
            }
            Self::Not(item) => Value::Array(
                Array::new()
                    .push(Value::Name("Not".into()))
                    .push(item.to_value(ocg_nums)?),
            ),
        })
    }
}

/// 文本字符串统一用 UTF-16BE/PDFDocEncoding 编码后的大写十六进制写出，
/// 避免非 ASCII 名称按 UTF-8 直写违反规范。
pub(crate) fn text_string_value(text: &str) -> Value {
    let bytes = PdfTextString::from(text).encode();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02X}");
    }
    Value::HexString(hex)
}

fn is_valid_pdf_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().all(|byte| {
            (0x21..=0x7E).contains(&byte)
                && !matches!(
                    byte,
                    b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%' | b'#'
                )
        })
}

/// 默认配置的可见性初值（Table 101 `/BaseState`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigurationBaseState {
    On,
    Off,
    Unchanged,
}

impl ConfigurationBaseState {
    pub(crate) fn as_name(self) -> &'static str {
        match self {
            Self::On => "ON",
            Self::Off => "OFF",
            Self::Unchanged => "Unchanged",
        }
    }
}

/// 备用可选内容配置字典（Table 101，PDF 1.5）。
///
/// 通过 [`PdfBuilder::optional_content_configuration`] 登记，写出到目录
/// `/OCProperties /Configs`。`/ON` `/OFF` `/RBGroups` 使用
/// [`PdfBuilder::optional_content_group`] 返回的组句柄，构建期统一解析为
/// `/OCG` 对象引用。
#[derive(Debug, Clone, PartialEq)]
pub struct OptionalContentConfiguration {
    /// `/Name`：配置名（非空）。
    pub name: String,
    /// `/Creator`：创建者名，缺省不写。
    pub creator: Option<String>,
    /// `/BaseState`，缺省 `/ON`。
    pub base_state: ConfigurationBaseState,
    /// `/ON` 中的组句柄。
    pub on: Vec<usize>,
    /// `/OFF` 中的组句柄。
    pub off: Vec<usize>,
    /// `/Intent` 用途名；空表示省略。
    pub intent: Vec<String>,
    /// `/ListMode`：AllPages 或 VisiblePages。
    pub list_mode: Option<String>,
    /// `/RBGroups`：单选组，每组是若干组句柄。
    pub radio_groups: Vec<Vec<usize>>,
}

impl OptionalContentConfiguration {
    /// 以配置名构造，其余条目取规范缺省。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            creator: None,
            base_state: ConfigurationBaseState::On,
            on: Vec::new(),
            off: Vec::new(),
            intent: Vec::new(),
            list_mode: None,
            radio_groups: Vec::new(),
        }
    }

    /// 设置 `/Creator`。
    pub fn with_creator(mut self, creator: impl Into<String>) -> Self {
        self.creator = Some(creator.into());
        self
    }

    /// 设置 `/BaseState`。
    pub fn with_base_state(mut self, base_state: ConfigurationBaseState) -> Self {
        self.base_state = base_state;
        self
    }

    /// 设置 `/ON` 组句柄。
    pub fn with_on(mut self, on: &[usize]) -> Self {
        self.on = on.to_vec();
        self
    }

    /// 设置 `/OFF` 组句柄。
    pub fn with_off(mut self, off: &[usize]) -> Self {
        self.off = off.to_vec();
        self
    }

    /// 设置 `/Intent` 用途名（可为多个）。
    pub fn with_intents(mut self, intents: &[&str]) -> Self {
        self.intent = intents.iter().map(|name| (*name).to_string()).collect();
        self
    }

    /// 设置 `/ListMode`。
    pub fn with_list_mode(mut self, mode: impl Into<String>) -> Self {
        self.list_mode = Some(mode.into());
        self
    }

    /// 追加一个 `/RBGroups` 单选组。
    pub fn with_radio_group(mut self, group: &[usize]) -> Self {
        self.radio_groups.push(group.to_vec());
        self
    }

    pub(crate) fn validate(&self, group_count: usize) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("configuration /Name must not be empty".into());
        }
        for name in &self.intent {
            if !is_valid_pdf_name(name) {
                return Err(format!("/Intent {name:?} must be a valid PDF name"));
            }
        }
        if let Some(mode) = &self.list_mode
            && mode != "AllPages"
            && mode != "VisiblePages"
        {
            return Err(format!(
                "/ListMode {mode:?} must be AllPages or VisiblePages"
            ));
        }
        for handle in self
            .on
            .iter()
            .chain(self.off.iter())
            .chain(self.radio_groups.iter().flatten())
        {
            if *handle >= group_count {
                return Err(format!(
                    "configuration /ON, /OFF or /RBGroups references unknown optional content group handle {handle}"
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn to_dict(&self, ocg_nums: &[i64]) -> Result<Dict, String> {
        self.validate(ocg_nums.len())?;
        let refs = |handles: &[usize]| -> Array {
            handles
                .iter()
                .fold(Array::new(), |array, &handle| {
                    array.push(Value::Ref(ocg_nums[handle], 0))
                })
        };
        let mut dict = Dict::new()
            .insert("Name", text_string_value(&self.name))
            .insert("BaseState", Value::Name(self.base_state.as_name().into()))
            .insert("ON", Value::Array(refs(&self.on)))
            .insert("OFF", Value::Array(refs(&self.off)));
        if let Some(creator) = &self.creator {
            dict = dict.insert("Creator", text_string_value(creator));
        }
        if !self.intent.is_empty() {
            let intent = if self.intent.len() == 1 {
                Value::Name(self.intent[0].clone())
            } else {
                Value::Array(self.intent.iter().fold(Array::new(), |array, name| {
                    array.push(Value::Name(name.clone()))
                }))
            };
            dict = dict.insert("Intent", intent);
        }
        if let Some(mode) = &self.list_mode {
            dict = dict.insert("ListMode", Value::Name(mode.clone()));
        }
        if !self.radio_groups.is_empty() {
            let groups = self.radio_groups.iter().fold(Array::new(), |array, group| {
                array.push(Value::Array(refs(group)))
            });
            dict = dict.insert("RBGroups", Value::Array(groups));
        }
        Ok(dict)
    }
}
