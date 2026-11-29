//! Form XObject 字典（`/Subtype /Form`）的类型化读端模型（ISO 32000-1 §8.10.2，Table 95）。
//!
//! [`Document::form_xobject`] 把一个 XObject 值解析为 [`FormXObject`]：
//! `value` 可为指向流对象的间接引用，也可为直接的流值。字典形状按
//! Table 95 校验：`/Type`（出现时须为 `/XObject`）、`/Subtype`（须为
//! `/Form`）、`/FormType`（缺省 1，仅允许 1）、`/BBox`（必需，四个有限
//! 数，按 7.9.5 归一化）、`/Matrix`（缺省单位矩阵，六个有限数）。
//! `/Resources`、`/Group`、`/Ref`、`/Metadata`、`/PieceInfo`、
//! `/LastModified`、`/StructParent`、`/StructParents`、`/OPI`、`/OC`、
//! `/Name` 等条目原样保留在 [`FormXObject::other`] 或专用字段中，不解释
//! 其语义；`/StructParent` 与 `/StructParents` 不得同时出现。
//!
//! 本模块只建模字典条目，不展开内容流、不求值 `/OC` 可见性。内容流可
//! 继续经 [`Document::page_content_ops`] / `parse_content_stream` 解析。

use std::collections::BTreeMap;
use std::fmt;

use crate::core::types::{Dict, Document, Value};

use super::ParseError;
use super::page_content::PageContentError;
use super::page_box::Rectangle;

#[cfg(test)]
mod tests;

type Result<T> = std::result::Result<T, FormXObjectError>;

/// Form XObject 解析的失败原因。
#[derive(Debug)]
pub enum FormXObjectError {
    /// XObject 引用的对象无法解析。
    Parse(ParseError),
    /// 页面定位失败（仅用于按页取表单的便捷 API）。
    PageContent(PageContentError),
    /// 字典本身不满足 Table 95。
    Invalid(String),
}

impl fmt::Display for FormXObjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(error) => write!(f, "{error}"),
            Self::PageContent(error) => write!(f, "{error}"),
            Self::Invalid(message) => write!(f, "invalid form XObject: {message}"),
        }
    }
}

impl std::error::Error for FormXObjectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Parse(error) => Some(error),
            Self::PageContent(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<ParseError> for FormXObjectError {
    fn from(error: ParseError) -> Self {
        Self::Parse(error)
    }
}

impl From<PageContentError> for FormXObjectError {
    fn from(error: PageContentError) -> Self {
        Self::PageContent(error)
    }
}

fn invalid(message: impl Into<String>) -> FormXObjectError {
    FormXObjectError::Invalid(message.into())
}

/// 单位变换矩阵 `[1 0 0 1 0 0]`。
pub fn identity_matrix() -> [f64; 6] {
    [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
}

/// 解析后的 Form XObject 字典（Table 95）。
#[derive(Debug, Clone, PartialEq)]
pub struct FormXObject {
    /// `/BBox`（必需，按 7.9.5 归一化）。
    pub bbox: Rectangle,
    /// `/Matrix`（缺省单位矩阵）。
    pub matrix: [f64; 6],
    /// `/Resources` 原始值（间接引用已解一层），省略即 `None`。
    pub resources: Option<Value>,
    /// `/Group` 原始值（间接引用已解一层）。
    pub group: Option<Value>,
    /// `/StructParent`（PDF 1.3）。
    pub struct_parent: Option<i64>,
    /// `/StructParents`（PDF 1.3），与 `struct_parent` 互斥。
    pub struct_parents: Option<i64>,
    /// 其余不建模条目（`/Ref`、`/Metadata`、`/PieceInfo`、
    /// `/LastModified`、`/OPI`、`/OC`、`/Name` 等）原值保留。
    pub other: BTreeMap<String, Value>,
}

impl Document {
    /// 解析一个 Form XObject 值。
    ///
    /// `value` 可为指向流对象的间接引用，也可为直接的 `Value::Stream`。
    pub fn form_xobject(&self, value: &Value) -> Result<FormXObject> {
        let resolved = self.resolve_form_value(value)?;
        let stream = match &resolved {
            Value::Stream(dict, _) => dict,
            Value::Dict(_) => return Err(invalid("form XObject must be a stream")),
            other => {
                return Err(invalid(format!(
                    "form XObject must be a stream, got {}",
                    other.type_name()
                )));
            }
        };
        self.parse_form(stream)
    }

    /// 解析页面 `page_index`（0 基）`/Resources /XObject` 中名为 `name`
    /// 的 Form XObject；资源不存在时返回 `None`。
    ///
    /// 资源名按 7.3.5 解码 `#xx` 转义后匹配（与 `page_resource` 一致）。
    pub fn page_form_xobject(&self, page_index: usize, name: &str) -> Result<Option<FormXObject>> {
        let value = self.page_resource(page_index, "XObject", name)?;
        match value {
            None => Ok(None),
            Some(value) => self.form_xobject(&value).map(Some),
        }
    }

    pub(crate) fn resolve_form_value(&self, value: &Value) -> Result<Value> {
        match value {
            Value::Ref(num, generation) => {
                let object = self.get_object(*num)?.ok_or_else(|| {
                    invalid(format!("unresolved object reference {num} {generation} R"))
                })?;
                Ok(object.value)
            }
            _ => Ok(value.clone()),
        }
    }

    fn parse_form(&self, dict: &Dict) -> Result<FormXObject> {
        if let Some(value) = dict.get("Type") {
            match self.resolve_form_value(value)? {
                Value::Name(name) if name == "XObject" => {}
                Value::Name(name) => {
                    return Err(invalid(format!(
                        "form /Type must be /XObject, got /{name}"
                    )));
                }
                _ => return Err(invalid("form /Type must be a name")),
            }
        }

        match dict.get("Subtype") {
            None => return Err(invalid("/Subtype is required")),
            Some(value) => match self.resolve_form_value(value)? {
                Value::Name(name) if name == "Form" => {}
                Value::Name(name) => {
                    return Err(invalid(format!(
                        "XObject /Subtype must be /Form, got /{name}"
                    )));
                }
                _ => return Err(invalid("XObject /Subtype must be a name")),
            },
        }

        if let Some(value) = dict.get("FormType") {
            match self.resolve_form_value(value)?.as_integer() {
                Some(1) => {}
                Some(other) => {
                    return Err(invalid(format!("form /FormType must be 1, got {other}")));
                }
                None => return Err(invalid("form /FormType must be an integer")),
            }
        }

        let bbox = match dict.get("BBox") {
            None => return Err(invalid("/BBox is required")),
            Some(value) => parse_rectangle(self, value)?,
        };

        let matrix = match dict.get("Matrix") {
            None => identity_matrix(),
            Some(value) => parse_matrix(self, value)?,
        };

        let resources = match dict.get("Resources") {
            None => None,
            Some(value) => Some(self.resolve_form_value(value)?),
        };
        let group = match dict.get("Group") {
            None => None,
            Some(value) => Some(self.resolve_form_value(value)?),
        };

        let struct_parent = match dict.get("StructParent") {
            None => None,
            Some(value) => match self.resolve_form_value(value)?.as_integer() {
                Some(number) => Some(number),
                None => return Err(invalid("form /StructParent must be an integer")),
            },
        };
        let struct_parents = match dict.get("StructParents") {
            None => None,
            Some(value) => match self.resolve_form_value(value)?.as_integer() {
                Some(number) => Some(number),
                None => return Err(invalid("form /StructParents must be an integer")),
            },
        };
        if struct_parent.is_some() && struct_parents.is_some() {
            return Err(invalid(
                "form /StructParent and /StructParents are mutually exclusive",
            ));
        }

        const FORM_ENTRIES: [&str; 8] = [
            "Type",
            "Subtype",
            "FormType",
            "BBox",
            "Matrix",
            "Resources",
            "Group",
            "StructParent",
        ];
        let mut other = BTreeMap::new();
        for (key, value) in &dict.0 {
            if !FORM_ENTRIES.contains(&key.as_str()) && key != "StructParents" {
                other.insert(key.clone(), value.clone());
            }
        }

        Ok(FormXObject {
            bbox,
            matrix,
            resources,
            group,
            struct_parent,
            struct_parents,
            other,
        })
    }
}

/// 把 `/BBox` 值解析为 [`Rectangle`]：四个有限数，按 7.9.5 归一化。
fn parse_rectangle(document: &Document, value: &Value) -> Result<Rectangle> {
    let resolved = document.resolve_form_value(value)?;
    let array = resolved
        .as_array()
        .ok_or_else(|| invalid(format!("/BBox must be an array, got {}", resolved.type_name())))?;
    if array.len() != 4 {
        return Err(invalid(format!(
            "/BBox must have exactly 4 numbers, got {}",
            array.len()
        )));
    }
    let mut numbers = [0.0; 4];
    for (slot, item) in numbers.iter_mut().zip(array.iter()) {
        let item = document.resolve_form_value(item)?;
        let number = match &item {
            Value::Float(v) => *v,
            Value::Integer(v) => *v as f64,
            _ => return Err(invalid("/BBox entries must be numbers")),
        };
        if !number.is_finite() {
            return Err(invalid("/BBox entries must be finite"));
        }
        *slot = number;
    }
    Ok(Rectangle::new(numbers[0], numbers[1], numbers[2], numbers[3]))
}

/// 把 `/Matrix` 值解析为六个有限数。
fn parse_matrix(document: &Document, value: &Value) -> Result<[f64; 6]> {
    let resolved = document.resolve_form_value(value)?;
    let array = resolved.as_array().ok_or_else(|| {
        invalid(format!(
            "/Matrix must be an array, got {}",
            resolved.type_name()
        ))
    })?;
    if array.len() != 6 {
        return Err(invalid(format!(
            "/Matrix must have exactly 6 numbers, got {}",
            array.len()
        )));
    }
    let mut matrix = [0.0; 6];
    for (slot, item) in matrix.iter_mut().zip(array.iter()) {
        let item = document.resolve_form_value(item)?;
        let number = match &item {
            Value::Float(v) => *v,
            Value::Integer(v) => *v as f64,
            _ => return Err(invalid("/Matrix entries must be numbers")),
        };
        if !number.is_finite() {
            return Err(invalid("/Matrix entries must be finite"));
        }
        *slot = number;
    }
    Ok(matrix)
}
