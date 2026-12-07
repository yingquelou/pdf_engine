//! 半色调字典的类型化读端模型（ISO 32000-1 §10.5.4 Table 168–170、
//! §10.5.5 Table 129/131/132/133）。
//!
//! [`Document::halftone`] 把 `/HT` 值解析为 [`HalftoneModel`]：类型 1 与
//! 类型 2 半色调字典按字段校验并类型化；阈值数组类型 6/10/16 为流，
//! 按 Table 131/132/133 校验几何条目与样本长度并类型化；类型 5 多色料
//! 字典按 Table 134 解析为 [`Type5Halftone`]（各色料值递归解析，且不得
//! 为类型 5）。PostScript 专有的类型 3/4 与命名半色调（名称引用）保留
//! 原始值（`Unmodeled`），不猜测其语义。
//! 半色调包装字典（`/DefaultHalftoneType` + 按色料条目）解析为
//! [`CompositeHalftone`]，其色料值递归解析。

use std::collections::BTreeMap;

use crate::core::types::{Dict, Document, Value};

use super::{GraphicsStateError, invalid};

#[cfg(test)]
mod tests;

/// 类型 1 半色调字典（Table 169）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type1Halftone {
    /// `/XFrequency` 网点频率（cells/inch，> 0）。
    pub x_frequency: f64,
    /// `/Angle` 网点角度（度）。
    pub angle: f64,
    /// `/SpotFunction` 解析后的函数值（字典或流）。
    pub spot_function: Value,
    /// `/TransferFunction` 解析后的函数值（可选）。
    pub transfer_function: Option<Value>,
}

/// 类型 2 半色调字典（Table 170）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type2Halftone {
    /// `/Frequency` 网点频率（cells/inch，> 0）。
    pub frequency: f64,
    /// `/Angle` 网点角度（度）。
    pub angle: f64,
    /// `/Width` 网点直径比例（≥ 0）。
    pub width: f64,
    /// `/Uncompensated`；省略即 false。
    pub uncompensated: bool,
    /// `/SpotFunction` 解析后的函数值（字典或流）。
    pub spot_function: Value,
    /// `/TransferFunction` 解析后的函数值（可选）。
    pub transfer_function: Option<Value>,
}

/// 类型 5 多色料半色调字典（Table 134）。
///
/// 键为色料名（PDF 名称对象），值为该色料的半色调字典（可为类型 1/2/6/
/// 10/16，但不得为类型 5）；`/Default` 是必填的缺省色料半色调。
#[derive(Debug, Clone, PartialEq)]
pub struct Type5Halftone {
    /// 色料名 → 该色料的半色调模型（不含 `/Default`）。
    pub colorants: BTreeMap<String, HalftoneModel>,
    /// `/Default`：未单独列出的色料所用半色调（必填，且不得为类型 5）。
    pub default: Box<HalftoneModel>,
    /// 可选 `/HalftoneName`（Table 129）。
    pub name: Option<Value>,
}

/// 类型 6 半色调：8 位阈值数组流（Table 131）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type6Halftone {
    /// `/Width`：阈值数组宽度（设备像素，正整数）。
    pub width: usize,
    /// `/Height`：阈值数组高度（设备像素，正整数）。
    pub height: usize,
    /// 解码后的阈值样本（`Width × Height` 字节，行主序）。
    pub samples: Vec<u8>,
    /// 可选 `/TransferFunction`（函数字典/流或 `Identity` 名称）。
    pub transfer_function: Option<Value>,
    /// 未建模条目原值保留。
    pub other: BTreeMap<String, Value>,
}

/// 类型 10 半色调：可带非零网屏角的 8 位阈值数组流（Table 132）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type10Halftone {
    /// `/Xsquare`：上方正方形边长（设备像素，正整数）。
    pub x_square: usize,
    /// `/Ysquare`：下方正方形边长（设备像素，正整数）。
    pub y_square: usize,
    /// 解码后的阈值样本（`Xsquare² + Ysquare²` 字节）。
    pub samples: Vec<u8>,
    /// 可选 `/TransferFunction`。
    pub transfer_function: Option<Value>,
    /// 未建模条目原值保留。
    pub other: BTreeMap<String, Value>,
}

/// 类型 16 半色调：16 位大端阈值数组流（Table 133，PDF 1.3）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type16Halftone {
    /// `/Width`：第一（或唯一）矩形的宽（正整数）。
    pub width: usize,
    /// `/Height`：第一（或唯一）矩形的高（正整数）。
    pub height: usize,
    /// `/Width2`：可选第二矩形的宽（须与 `/Height2` 成对出现）。
    pub width2: Option<usize>,
    /// `/Height2`：可选第二矩形的高（须与 `/Width2` 成对出现）。
    pub height2: Option<usize>,
    /// 解码后的 16 位阈值样本（高位字节在前）。
    pub samples: Vec<u16>,
    /// 可选 `/TransferFunction`。
    pub transfer_function: Option<Value>,
    /// 未建模条目原值保留。
    pub other: BTreeMap<String, Value>,
}

/// 半色调包装字典（Table 168）。
#[derive(Debug, Clone, PartialEq)]
pub struct CompositeHalftone {
    /// `/DefaultHalftoneType`（1–5；省略为 `None`）。
    pub default_type: Option<u8>,
    /// 色料名 → 半色调值（类型 1/2 已类型化，其余保留原值）。
    pub colorants: BTreeMap<String, HalftoneModel>,
    /// 包装字典中不建模的其余条目（`/DefaultColorant`、
    /// `*HalftoneType`、`/DefaultDecode`、`/Duplex` 等），原值保留。
    pub other: BTreeMap<String, Value>,
}

/// `/HT` 值的类型化模型。
#[derive(Debug, Clone, PartialEq)]
pub enum HalftoneModel {
    /// 类型 1 半色调字典。
    Type1(Type1Halftone),
    /// 类型 2 半色调字典。
    Type2(Type2Halftone),
    /// 类型 5 多色料半色调字典（Table 134）。
    Type5(Type5Halftone),
    /// 类型 6 阈值数组流。
    Type6(Type6Halftone),
    /// 类型 10 阈值数组流。
    Type10(Type10Halftone),
    /// 类型 16 阈值数组流。
    Type16(Type16Halftone),
    /// 半色调包装字典。
    Composite(CompositeHalftone),
    /// 不建模的形态（PostScript 专有类型 3/4 字典、色料数组、命名半色调
    /// 引用），保留解析后的原始值以便透传。
    Unmodeled(Value),
}

impl Document {
    /// 解析 `/HT` 半色调值。
    ///
    /// `value` 可为字典、流、间接引用或名称（命名半色调引用解析为
    /// [`HalftoneModel::Unmodeled`]）。类型 1/2 的必需条目缺失或数值
    /// 非法时返回类型化错误。
    pub fn halftone(&self, value: &Value) -> Result<HalftoneModel, GraphicsStateError> {
        let resolved = self.resolve_graphics_state_value(value)?;
        match &resolved {
            Value::Name(_) => return Ok(HalftoneModel::Unmodeled(resolved)),
            // 阈值数组类型 6/10/16 以流承载（Table 131/132/133），
            // 流字典与 /HT 的其它字典形态走同一解析入口。
            Value::Dict(_) | Value::Stream(_, _) => {}
            _ => {
                return Err(invalid(format!(
                    "halftone must be a dictionary, stream or name, got {}",
                    resolved.type_name()
                )));
            }
        }
        self.parse_halftone_dict(&resolved, &resolved)
    }

    /// 解析单个半色调字典；`written` 是未解析的原始值（供
    /// `Unmodeled` 保留写出形态，例如间接引用）。
    fn parse_halftone_dict(
        &self,
        value: &Value,
        written: &Value,
    ) -> Result<HalftoneModel, GraphicsStateError> {
        let resolved = self.resolve_graphics_state_value(value)?;
        let dict = resolved
            .as_dict()
            .ok_or_else(|| invalid("halftone must be a dictionary"))?;
        match dict.get("HalftoneType") {
            Some(type_value) => {
                let kind = integer(self, type_value)?
                    .and_then(|value| u8::try_from(value).ok())
                    .ok_or_else(|| invalid("halftone /HalftoneType must be an integer"))?;
                match kind {
                    1 => self.parse_type1(dict).map(HalftoneModel::Type1),
                    2 => self.parse_type2(dict).map(HalftoneModel::Type2),
                    5 => self.parse_type5(dict).map(HalftoneModel::Type5),
                    6 => self
                        .parse_type6(dict, &resolved)
                        .map(HalftoneModel::Type6),
                    10 => self
                        .parse_type10(dict, &resolved)
                        .map(HalftoneModel::Type10),
                    16 => self
                        .parse_type16(dict, &resolved)
                        .map(HalftoneModel::Type16),
                    // 类型 3/4 只在 PostScript 中定义，PDF（Table 129）
                    // 不列出；保留原值透传。
                    3 | 4 => Ok(HalftoneModel::Unmodeled(written.clone())),
                    other => Err(invalid(format!(
                        "halftone /HalftoneType {other} is not supported"
                    ))),
                }
            }
            None if dict.get("DefaultHalftoneType").is_some() => {
                self.parse_composite(dict).map(HalftoneModel::Composite)
            }
            None => Err(invalid(
                "halftone dictionary requires /HalftoneType or /DefaultHalftoneType",
            )),
        }
    }

    fn parse_type1(&self, dict: &Dict) -> Result<Type1Halftone, GraphicsStateError> {
        let x_frequency = required_positive(self, dict, "XFrequency")?;
        let angle = required_finite(self, dict, "Angle")?;
        let spot_function = required_function(self, dict, "SpotFunction")?;
        let transfer_function = optional_function(self, dict, "TransferFunction")?;
        Ok(Type1Halftone {
            x_frequency,
            angle,
            spot_function,
            transfer_function,
        })
    }

    fn parse_type2(&self, dict: &Dict) -> Result<Type2Halftone, GraphicsStateError> {
        let frequency = required_positive(self, dict, "Frequency")?;
        let angle = required_finite(self, dict, "Angle")?;
        let width = required_non_negative(self, dict, "Width")?;
        let uncompensated = match dict.get("Uncompensated") {
            None => false,
            Some(value) => {
                let resolved = self.resolve_graphics_state_value(value)?;
                match resolved {
                    Value::Bool(flag) => flag,
                    _ => return Err(invalid("halftone /Uncompensated must be a boolean")),
                }
            }
        };
        let spot_function = required_function(self, dict, "SpotFunction")?;
        let transfer_function = optional_function(self, dict, "TransferFunction")?;
        Ok(Type2Halftone {
            frequency,
            angle,
            width,
            uncompensated,
            spot_function,
            transfer_function,
        })
    }

    /// 类型 5 多色料半色调（Table 134）：色料键均为 PDF 名称对象，
    /// 值须为其它类型的半色调字典/流（不得为类型 5），`/Default` 必填。
    fn parse_type5(&self, dict: &Dict) -> Result<Type5Halftone, GraphicsStateError> {
        let name = match dict.get("HalftoneName") {
            None => None,
            Some(value) => {
                let resolved = self.resolve_graphics_state_value(value)?;
                match resolved {
                    Value::String(ref bytes) if !bytes.is_empty() => Some(resolved.clone()),
                    _ => {
                        return Err(invalid(
                            "halftone /HalftoneName must be a non-empty byte string"
                        ));
                    }
                }
            }
        };
        let default_value = dict
            .get("Default")
            .ok_or_else(|| invalid("halftone type 5 requires /Default"))?;
        let default = self.parse_component_halftone(default_value)?;
        if matches!(default, HalftoneModel::Type5(_)) {
            return Err(invalid("halftone type 5 /Default must not be type 5"));
        }

        let mut colorants = BTreeMap::new();
        for (key, value) in &dict.0 {
            match key.as_str() {
                "Type" | "HalftoneType" | "HalftoneName" | "Default" => continue,
                _ => {}
            }
            // Table 134：色料键须为名称对象（此处 Dict 的键即 PDF 名称）。
            let component = self.parse_component_halftone(value)?;
            if matches!(component, HalftoneModel::Type5(_)) {
                return Err(invalid(format!(
                    "halftone type 5 colorant {key} must not be type 5"
                )));
            }
            colorants.insert(key.clone(), component);
        }
        Ok(Type5Halftone {
            colorants,
            default: Box::new(default),
            name,
        })
    }

    /// 解析类型 5 的单个色料半色调：须为字典/流或命名半色调引用。
    fn parse_component_halftone(
        &self,
        value: &Value,
    ) -> Result<HalftoneModel, GraphicsStateError> {
        let resolved = self.resolve_graphics_state_value(value)?;
        match &resolved {
            Value::Name(_) => Ok(HalftoneModel::Unmodeled(resolved)),
            Value::Dict(_) | Value::Stream(_, _) => {
                self.parse_halftone_dict(&resolved, &resolved)
            }
            _ => Err(invalid(
                "halftone type 5 colorant value must be a dictionary, stream or name",
            )),
        }
    }

    fn parse_type6(
        &self,
        dict: &Dict,
        stream: &Value,
    ) -> Result<Type6Halftone, GraphicsStateError> {
        let width = required_positive_integer(self, dict, "Width")?;
        let height = required_positive_integer(self, dict, "Height")?;
        let samples = self.halftone_stream_bytes(stream)?;
        let expected = checked_area(width, height)?;
        if samples.len() != expected {
            return Err(invalid(format!(
                "halftone type 6 stream has {} bytes, expected Width×Height = {expected}",
                samples.len()
            )));
        }
        Ok(Type6Halftone {
            width,
            height,
            samples,
            transfer_function: optional_transfer_function(self, dict)?,
            other: unmodeled_entries(dict, &["Type", "HalftoneType", "HalftoneName", "Width", "Height", "TransferFunction"]),
        })
    }

    fn parse_type10(
        &self,
        dict: &Dict,
        stream: &Value,
    ) -> Result<Type10Halftone, GraphicsStateError> {
        let x_square = required_positive_integer(self, dict, "Xsquare")?;
        let y_square = required_positive_integer(self, dict, "Ysquare")?;
        let samples = self.halftone_stream_bytes(stream)?;
        let expected = checked_area(x_square, x_square)?
            .checked_add(checked_area(y_square, y_square)?)
            .ok_or_else(|| invalid("halftone type 10 sample count overflow"))?;
        if samples.len() != expected {
            return Err(invalid(format!(
                "halftone type 10 stream has {} bytes, expected Xsquare²+Ysquare² = {expected}",
                samples.len()
            )));
        }
        Ok(Type10Halftone {
            x_square,
            y_square,
            samples,
            transfer_function: optional_transfer_function(self, dict)?,
            other: unmodeled_entries(dict, &["Type", "HalftoneType", "HalftoneName", "Xsquare", "Ysquare", "TransferFunction"]),
        })
    }

    fn parse_type16(
        &self,
        dict: &Dict,
        stream: &Value,
    ) -> Result<Type16Halftone, GraphicsStateError> {
        let width = required_positive_integer(self, dict, "Width")?;
        let height = required_positive_integer(self, dict, "Height")?;
        let (width2, height2) = match (dict.get("Width2"), dict.get("Height2")) {
            (None, None) => (None, None),
            (Some(w), Some(h)) => (
                Some(positive_integer(self, w, "Width2")?),
                Some(positive_integer(self, h, "Height2")?),
            ),
            _ => {
                return Err(invalid(
                    "halftone /Width2 and /Height2 must appear together"
                ));
            }
        };
        let mut cells = checked_area(width, height)?;
        if let (Some(w2), Some(h2)) = (width2, height2) {
            cells = cells
                .checked_add(checked_area(w2, h2)?)
                .ok_or_else(|| invalid("halftone type 16 cell count overflow"))?;
        }
        let expected = cells
            .checked_mul(2)
            .ok_or_else(|| invalid("halftone type 16 sample count overflow"))?;
        let bytes = self.halftone_stream_bytes(stream)?;
        if bytes.len() != expected {
            return Err(invalid(format!(
                "halftone type 16 stream has {} bytes, expected 2×cells = {expected}",
                bytes.len()
            )));
        }
        let samples = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        Ok(Type16Halftone {
            width,
            height,
            width2,
            height2,
            samples,
            transfer_function: optional_transfer_function(self, dict)?,
            other: unmodeled_entries(dict, &["Type", "HalftoneType", "HalftoneName", "Width", "Height", "Width2", "Height2", "TransferFunction"]),
        })
    }

    fn halftone_stream_bytes(&self, value: &Value) -> Result<Vec<u8>, GraphicsStateError> {
        self.decode_stream_bytes(value)
            .map_err(|error| invalid(format!("halftone stream: {error}")))
    }

    fn parse_composite(&self, dict: &Dict) -> Result<CompositeHalftone, GraphicsStateError> {
        let default_type = match dict.get("DefaultHalftoneType") {
            None => None,
            Some(value) => {
                let kind = integer(self, value)?
                    .and_then(|value| u8::try_from(value).ok())
                    .filter(|kind| (1..=5).contains(kind))
                    .ok_or_else(|| {
                        invalid("halftone /DefaultHalftoneType must be an integer within 1..=5")
                    })?;
                Some(kind)
            }
        };
        let mut colorants = BTreeMap::new();
        let mut other = BTreeMap::new();
        for (key, value) in &dict.0 {
            match key.as_str() {
                "DefaultHalftoneType" | "Type" => {}
                "DefaultColorant" | "DefaultDecode" | "Duplex" | "DefaultDuplex" => {
                    other.insert(key.clone(), value.clone());
                }
                _ if key.ends_with("HalftoneType") => {
                    other.insert(key.clone(), value.clone());
                }
                _ => {
                    let resolved = self.resolve_graphics_state_value(value)?;
                    if resolved.as_dict().is_some() {
                        colorants.insert(key.clone(), self.parse_halftone_dict(value, value)?);
                    } else {
                        colorants.insert(key.clone(), HalftoneModel::Unmodeled(value.clone()));
                    }
                }
            }
        }
        Ok(CompositeHalftone {
            default_type,
            colorants,
            other,
        })
    }
}

fn checked_area(width: usize, height: usize) -> Result<usize, GraphicsStateError> {
    width
        .checked_mul(height)
        .ok_or_else(|| invalid("halftone geometry overflow"))
}

fn positive_integer(
    document: &Document,
    value: &Value,
    key: &str,
) -> Result<usize, GraphicsStateError> {
    let resolved = document.resolve_graphics_state_value(value)?;
    match resolved {
        Value::Integer(value) if value > 0 => usize::try_from(value)
            .map_err(|_| invalid(format!("halftone /{key} is too large"))),
        Value::Float(value) if value.is_finite() && value.fract() == 0.0 && value > 0.0 => {
            usize::try_from(value as u64)
                .map_err(|_| invalid(format!("halftone /{key} is too large")))
        }
        _ => Err(invalid(format!("halftone /{key} must be a positive integer"))),
    }
}

fn required_positive_integer(
    document: &Document,
    dict: &Dict,
    key: &str,
) -> Result<usize, GraphicsStateError> {
    let value = dict
        .get(key)
        .ok_or_else(|| invalid(format!("halftone /{key} is required")))?;
    positive_integer(document, value, key)
}

fn optional_transfer_function(
    document: &Document,
    dict: &Dict,
) -> Result<Option<Value>, GraphicsStateError> {
    let Some(value) = dict.get("TransferFunction") else {
        return Ok(None);
    };
    let resolved = document.resolve_graphics_state_value(value)?;
    match &resolved {
        Value::Dict(_) | Value::Stream(_, _) | Value::Name(_) => Ok(Some(resolved)),
        _ => Err(invalid(
            "halftone /TransferFunction must be a function or name",
        )),
    }
}

fn unmodeled_entries(dict: &Dict, modeled: &[&str]) -> BTreeMap<String, Value> {
    dict.0
        .iter()
        .filter(|(key, _)| !modeled.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn integer(document: &Document, value: &Value) -> Result<Option<i64>, GraphicsStateError> {
    let resolved = document.resolve_graphics_state_value(value)?;
    Ok(match resolved {
        Value::Integer(value) => Some(value),
        Value::Float(value) if value.is_finite() && value.fract() == 0.0 => Some(value as i64),
        _ => None,
    })
}

fn number(document: &Document, value: &Value) -> Result<Option<f64>, GraphicsStateError> {
    let resolved = document.resolve_graphics_state_value(value)?;
    Ok(match resolved {
        Value::Integer(value) => Some(value as f64),
        Value::Float(value) if value.is_finite() => Some(value),
        _ => None,
    })
}

fn required_positive(
    document: &Document,
    dict: &Dict,
    key: &str,
) -> Result<f64, GraphicsStateError> {
    let value = required_number(document, dict, key)?;
    if value <= 0.0 {
        return Err(invalid(format!("halftone /{key} must be positive")));
    }
    Ok(value)
}

fn required_non_negative(
    document: &Document,
    dict: &Dict,
    key: &str,
) -> Result<f64, GraphicsStateError> {
    let value = required_number(document, dict, key)?;
    if value < 0.0 {
        return Err(invalid(format!("halftone /{key} must be non-negative")));
    }
    Ok(value)
}

fn required_finite(document: &Document, dict: &Dict, key: &str) -> Result<f64, GraphicsStateError> {
    required_number(document, dict, key)
}

fn required_number(document: &Document, dict: &Dict, key: &str) -> Result<f64, GraphicsStateError> {
    let value = dict
        .get(key)
        .ok_or_else(|| invalid(format!("halftone /{key} is required")))?;
    number(document, value)?
        .ok_or_else(|| invalid(format!("halftone /{key} must be a finite number")))
}

fn required_function(
    document: &Document,
    dict: &Dict,
    key: &str,
) -> Result<Value, GraphicsStateError> {
    optional_function(document, dict, key)?
        .ok_or_else(|| invalid(format!("halftone /{key} is required")))
}

fn optional_function(
    document: &Document,
    dict: &Dict,
    key: &str,
) -> Result<Option<Value>, GraphicsStateError> {
    let Some(value) = dict.get(key) else {
        return Ok(None);
    };
    let resolved = document.resolve_graphics_state_value(value)?;
    match &resolved {
        Value::Dict(_) | Value::Stream(_, _) => {}
        _ => {
            return Err(invalid(format!(
                "halftone /{key} must be a function dictionary or stream"
            )));
        }
    }
    Ok(Some(resolved))
}
