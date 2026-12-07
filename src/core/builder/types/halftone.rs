//! 半色调字典（ISO 32000-1 §10.5.4 Table 168–170）。
//!
//! 建模类型 1（`/XFrequency` + `/SpotFunction`）与类型 2
//! （`/Frequency`/`/Width`，可 `/Uncompensated`）的加网半色调字典，类型 5
//! 多色料半色调（`/HalftoneType 5` + 按色料条目 + 必填 `/Default`，
//! Table 134），以及半色调包装字典（`/DefaultHalftoneType` + 按色料条目）。
//! `/SpotFunction` 与 `/TransferFunction` 以 [`PdfBuilder::function`] 注册
//! 后的句柄引用，组装阶段解析为函数对象值（同一句柄只写一次）。
//!
//! [`PdfBuilder::function`]: super::super::PdfBuilder::function

use std::collections::BTreeMap;

use crate::core::types::{Dict, Value};

/// 类型 1 半色调字典（Table 169）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type1Halftone {
    /// `/XFrequency` 网点频率（cells/inch，> 0）。
    pub x_frequency: f64,
    /// `/Angle` 网点角度（度）。
    pub angle: f64,
    /// `/SpotFunction` 点增益函数句柄（须单输出）。
    pub spot_function: usize,
    /// `/TransferFunction` 传递函数句柄（可选，须单输出）。
    pub transfer_function: Option<usize>,
}

/// 类型 2 半色调字典（Table 170）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type2Halftone {
    /// `/Frequency` 网点频率（cells/inch，> 0）。
    pub frequency: f64,
    /// `/Angle` 网点角度（度）。
    pub angle: f64,
    /// `/Width` 网点直径相对单元宽度的比例（≥ 0）。
    pub width: f64,
    /// `/Uncompensated` 是否不做网点增大补偿；false 时省略条目。
    pub uncompensated: bool,
    /// `/SpotFunction` 点增益函数句柄（须单输出）。
    pub spot_function: usize,
    /// `/TransferFunction` 传递函数句柄（可选，须单输出）。
    pub transfer_function: Option<usize>,
}

/// 类型 6 半色调：8 位阈值数组流（Table 131）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type6Halftone {
    /// `/Width`：阈值数组宽度（设备像素，> 0）。
    pub width: usize,
    /// `/Height`：阈值数组高度（设备像素，> 0）。
    pub height: usize,
    /// 行主序阈值样本，长度须为 `width × height`。
    pub samples: Vec<u8>,
    /// 可选 `/TransferFunction` 函数句柄。
    pub transfer_function: Option<usize>,
}

/// 类型 10 半色调：可带非零网屏角的 8 位阈值数组流（Table 132）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type10Halftone {
    /// `/Xsquare`：上方正方形边长（设备像素，> 0）。
    pub x_square: usize,
    /// `/Ysquare`：下方正方形边长（设备像素，> 0）。
    pub y_square: usize,
    /// 阈值样本，长度须为 `Xsquare² + Ysquare²`。
    pub samples: Vec<u8>,
    /// 可选 `/TransferFunction` 函数句柄。
    pub transfer_function: Option<usize>,
}

/// 类型 16 半色调：16 位大端阈值数组流（Table 133，PDF 1.3）。
#[derive(Debug, Clone, PartialEq)]
pub struct Type16Halftone {
    /// 第一（或唯一）矩形的宽（> 0）。
    pub width: usize,
    /// 第一（或唯一）矩形的高（> 0）。
    pub height: usize,
    /// 可选第二矩形的宽（须与 `height2` 成对出现）。
    pub width2: Option<usize>,
    /// 可选第二矩形的高（须与 `width2` 成对出现）。
    pub height2: Option<usize>,
    /// 高位字节在前的 16 位阈值样本，长度（半字数）须为矩形单元数之和。
    pub samples: Vec<u16>,
    /// 可选 `/TransferFunction` 函数句柄。
    pub transfer_function: Option<usize>,
}

/// 类型 5 多色料半色调字典（Table 134）。
///
/// 各色料值须为其它类型的半色调（不得为类型 5）；`/Default` 必填。
#[derive(Debug, Clone, PartialEq)]
pub struct Type5Halftone {
    /// 色料名 → 该色料的半色调（不含 `Default`）。
    pub colorants: BTreeMap<String, Halftone>,
    /// `/Default`：未单独列出的色料所用半色调。
    pub default: Box<Halftone>,
    /// 可选 `/HalftoneName`。
    pub name: Option<String>,
}

impl Type5Halftone {
    /// 创建类型 5 半色调，`default` 为必填的 `/Default` 半色调。
    pub fn new(default: Halftone) -> Self {
        Self {
            colorants: BTreeMap::new(),
            default: Box::new(default),
            name: None,
        }
    }

    /// 为色料 `name` 设置独立半色调（不得为类型 5）。
    pub fn with_colorant(mut self, name: impl Into<String>, halftone: Halftone) -> Self {
        self.colorants.insert(name.into(), halftone);
        self
    }

    /// 设置可选 `/HalftoneName`。
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 所有半色调（色料 + 缺省），用于函数句柄收集与校验。
    fn all_halftones(&self) -> impl Iterator<Item = &Halftone> {
        self.colorants.values().chain(std::iter::once(&*self.default))
    }
}

/// 已建模的单个半色调字典。
#[derive(Debug, Clone, PartialEq)]
pub enum Halftone {
    /// 类型 1。
    Type1(Type1Halftone),
    /// 类型 2。
    Type2(Type2Halftone),
    /// 类型 6：8 位阈值数组流。
    Type6(Type6Halftone),
    /// 类型 10：8 位阈值数组流（可带非零网屏角）。
    Type10(Type10Halftone),
    /// 类型 16：16 位大端阈值数组流。
    Type16(Type16Halftone),
}

/// `/HT` 的值：半色调包装字典或直接半色调（阈值数组流）。
#[derive(Debug, Clone, PartialEq)]
pub enum HalftoneValue {
    /// 包装字典（Table 168）：默认类型 + 按色料覆盖。
    Dictionary(HalftoneDictionary),
    /// 类型 5 多色料半色调（Table 134）。
    Type5(Type5Halftone),
    /// 直接半色调字典/流（类型 1/2 字典与 6/10/16 阈值流）。
    Single(Halftone),
}

impl HalftoneValue {
    pub(crate) fn function_handles(&self) -> Box<dyn Iterator<Item = usize> + '_> {
        match self {
            Self::Dictionary(dict) => Box::new(dict.function_handles()),
            Self::Type5(t5) => Box::new(
                t5.all_halftones()
                    .flat_map(|halftone| halftone.function_handles().into_iter().flatten()),
            ),
            Self::Single(halftone) => Box::new(halftone.function_handles().into_iter().flatten()),
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::Dictionary(dict) => dict.validate(),
            Self::Type5(t5) => t5.validate(),
            Self::Single(halftone) => halftone.validate(),
        }
    }

    pub(crate) fn to_value(
        &self,
        resolve: &mut impl FnMut(usize) -> Option<Value>,
        resolve_stream: &mut impl FnMut(&Halftone) -> Option<i64>,
    ) -> Result<Value, String> {
        match self {
            Self::Dictionary(dict) => dict.to_value(resolve, resolve_stream),
            Self::Type5(t5) => t5.to_value(resolve, resolve_stream),
            Self::Single(halftone) => halftone.to_value(resolve, resolve_stream),
        }
    }
}

/// 半色调包装字典（Table 168）：默认类型 + 按色料覆盖。
#[derive(Debug, Clone, PartialEq)]
pub struct HalftoneDictionary {
    /// `/DefaultHalftoneType`（当前仅支持 1 或 2）。
    pub default_type: u8,
    /// 色料名 → 半色调字典覆盖。
    pub colorants: BTreeMap<String, Halftone>,
}

impl Halftone {
    /// 引用的全部函数句柄（spot 在前、transfer 在后）。
    pub(crate) fn function_handles(&self) -> [Option<usize>; 2] {
        match self {
            Self::Type1(t1) => [Some(t1.spot_function), t1.transfer_function],
            Self::Type2(t2) => [Some(t2.spot_function), t2.transfer_function],
            Self::Type6(t) => [None, t.transfer_function],
            Self::Type10(t) => [None, t.transfer_function],
            Self::Type16(t) => [None, t.transfer_function],
        }
    }

    /// 类型号（1、2、6、10 或 16）。
    pub fn halftone_type(&self) -> u8 {
        match self {
            Self::Type1(_) => 1,
            Self::Type2(_) => 2,
            Self::Type6(_) => 6,
            Self::Type10(_) => 10,
            Self::Type16(_) => 16,
        }
    }

    /// 阈值数组流的字典与原始字节；加网半色调（类型 1/2）返回 `None`。
    pub(crate) fn threshold_stream(&self) -> Option<(Dict, Vec<u8>)> {
        let mut dict = Dict::new()
            .insert("Type", Value::Name("Halftone".into()))
            .insert("HalftoneType", Value::Integer(self.halftone_type().into()));
        let bytes = match self {
            Self::Type1(_) | Self::Type2(_) => return None,
            Self::Type6(t) => {
                dict = dict
                    .insert("Width", Value::Integer(t.width as i64))
                    .insert("Height", Value::Integer(t.height as i64));
                t.samples.clone()
            }
            Self::Type10(t) => {
                dict = dict
                    .insert("Xsquare", Value::Integer(t.x_square as i64))
                    .insert("Ysquare", Value::Integer(t.y_square as i64));
                t.samples.clone()
            }
            Self::Type16(t) => {
                dict = dict
                    .insert("Width", Value::Integer(t.width as i64))
                    .insert("Height", Value::Integer(t.height as i64));
                if let (Some(w2), Some(h2)) = (t.width2, t.height2) {
                    dict = dict
                        .insert("Width2", Value::Integer(w2 as i64))
                        .insert("Height2", Value::Integer(h2 as i64));
                }
                let mut bytes = Vec::with_capacity(t.samples.len() * 2);
                for sample in &t.samples {
                    bytes.extend_from_slice(&sample.to_be_bytes());
                }
                bytes
            }
        };
        Some((dict, bytes))
    }

    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Type1(t1) => {
                positive("type 1 /XFrequency", t1.x_frequency)?;
                finite("type 1 /Angle", t1.angle)?;
            }
            Self::Type2(t2) => {
                positive("type 2 /Frequency", t2.frequency)?;
                finite("type 2 /Angle", t2.angle)?;
                non_negative("type 2 /Width", t2.width)?;
            }
            Self::Type6(t) => {
                positive_usize("type 6 /Width", t.width)?;
                positive_usize("type 6 /Height", t.height)?;
                let expected = t
                    .width
                    .checked_mul(t.height)
                    .ok_or_else(|| "type 6 sample count overflow".to_string())?;
                if t.samples.len() != expected {
                    return Err(format!(
                        "type 6 samples: expected Width×Height = {expected}, got {}",
                        t.samples.len()
                    ));
                }
            }
            Self::Type10(t) => {
                positive_usize("type 10 /Xsquare", t.x_square)?;
                positive_usize("type 10 /Ysquare", t.y_square)?;
                let expected = t
                    .x_square
                    .checked_mul(t.x_square)
                    .and_then(|v| v.checked_add(t.y_square.checked_mul(t.y_square)?))
                    .ok_or_else(|| "type 10 sample count overflow".to_string())?;
                if t.samples.len() != expected {
                    return Err(format!(
                        "type 10 samples: expected Xsquare²+Ysquare² = {expected}, got {}",
                        t.samples.len()
                    ));
                }
            }
            Self::Type16(t) => {
                positive_usize("type 16 /Width", t.width)?;
                positive_usize("type 16 /Height", t.height)?;
                match (t.width2, t.height2) {
                    (None, None) => {}
                    (Some(w2), Some(h2)) => {
                        positive_usize("type 16 /Width2", w2)?;
                        positive_usize("type 16 /Height2", h2)?;
                    }
                    _ => {
                        return Err("type 16 /Width2 and /Height2 must appear together".into());
                    }
                }
                let mut cells = t
                    .width
                    .checked_mul(t.height)
                    .ok_or_else(|| "type 16 cell count overflow".to_string())?;
                if let (Some(w2), Some(h2)) = (t.width2, t.height2) {
                    cells = cells
                        .checked_add(w2.checked_mul(h2).ok_or_else(|| {
                            "type 16 cell count overflow".to_string()
                        })?)
                        .ok_or_else(|| "type 16 cell count overflow".to_string())?;
                }
                if t.samples.len() != cells {
                    return Err(format!(
                        "type 16 samples: expected cells = {cells}, got {}",
                        t.samples.len()
                    ));
                }
            }
        }
        Ok(())
    }

    /// 写成半色调值；函数句柄经 `resolve` 解析，阈值流句柄经 `resolve_stream`
    /// 解析为预写出的流对象号。
    pub(crate) fn to_value(
        &self,
        resolve: &mut impl FnMut(usize) -> Option<Value>,
        resolve_stream: &mut impl FnMut(&Halftone) -> Option<i64>,
    ) -> Result<Value, String> {
        self.validate()?;
        if self.threshold_stream().is_some() {
            let num = resolve_stream(self)
                .ok_or_else(|| "threshold halftone stream object was not allocated".to_string())?;
            return Ok(Value::Ref(num, 0));
        }
        let mut dict = Dict::new()
            .insert("Type", Value::Name("Halftone".into()))
            .insert("HalftoneType", Value::Integer(self.halftone_type().into()));
        match self {
            Self::Type1(t1) => {
                dict = dict
                    .insert("XFrequency", Value::Float(t1.x_frequency))
                    .insert("Angle", Value::Float(t1.angle));
                dict = insert_function(dict, "SpotFunction", Some(t1.spot_function), resolve)?;
                dict = insert_function(dict, "TransferFunction", t1.transfer_function, resolve)?;
            }
            Self::Type2(t2) => {
                dict = dict
                    .insert("Frequency", Value::Float(t2.frequency))
                    .insert("Angle", Value::Float(t2.angle))
                    .insert("Width", Value::Float(t2.width));
                if t2.uncompensated {
                    dict = dict.insert("Uncompensated", Value::Bool(true));
                }
                dict = insert_function(dict, "SpotFunction", Some(t2.spot_function), resolve)?;
                dict = insert_function(dict, "TransferFunction", t2.transfer_function, resolve)?;
            }
            Self::Type6(_) | Self::Type10(_) | Self::Type16(_) => unreachable!(),
        }
        Ok(Value::Dict(dict))
    }
}

impl Type5Halftone {
    pub(crate) fn validate(&self) -> Result<(), String> {
        for (name, halftone) in &self.colorants {
            if !is_valid_pdf_name(name) {
                return Err(format!(
                    "halftone colorant name {name:?} is not a valid PDF name"
                ));
            }
            if halftone.halftone_type() == 5 {
                return Err(format!("halftone type 5 colorant {name} must not be type 5"));
            }
            halftone
                .validate()
                .map_err(|message| format!("colorant {name}: {message}"))?;
        }
        if self.default.halftone_type() == 5 {
            return Err("halftone type 5 /Default must not be type 5".to_string());
        }
        self.default
            .validate()
            .map_err(|message| format!("default: {message}"))?;
        if let Some(name) = &self.name {
            if name.is_empty() {
                return Err("halftone /HalftoneName must be non-empty".to_string());
            }
        }
        Ok(())
    }

    pub(crate) fn to_value(
        &self,
        resolve: &mut impl FnMut(usize) -> Option<Value>,
        resolve_stream: &mut impl FnMut(&Halftone) -> Option<i64>,
    ) -> Result<Value, String> {
        self.validate()?;
        let mut dict = Dict::new()
            .insert("Type", Value::Name("Halftone".into()))
            .insert("HalftoneType", Value::Integer(5));
        if let Some(name) = &self.name {
            dict = dict.insert("HalftoneName", Value::String(name.clone()));
        }
        for (name, halftone) in &self.colorants {
            dict = dict.insert(name.clone(), halftone.to_value(resolve, resolve_stream)?);
        }
        dict = dict.insert("Default", self.default.to_value(resolve, resolve_stream)?);
        Ok(Value::Dict(dict))
    }
}

impl HalftoneDictionary {
    /// 创建包装字典，默认半色调类型为 `default_type`（1 或 2）。
    pub fn new(default_type: u8) -> Self {
        Self {
            default_type,
            colorants: BTreeMap::new(),
        }
    }

    /// 为色料 `name`（如 `"C"`、`"Magenta"`）设置覆盖半色调。
    pub fn with_colorant(mut self, name: impl Into<String>, halftone: Halftone) -> Self {
        self.colorants.insert(name.into(), halftone);
        self
    }

    /// 引用的全部函数句柄（去重由组装阶段的缓存完成）。
    pub(crate) fn function_handles(&self) -> impl Iterator<Item = usize> + '_ {
        self.colorants
            .values()
            .flat_map(|halftone| halftone.function_handles().into_iter().flatten())
    }

    /// 校验默认类型、色料名与半色调参数；非法时返回可读原因。
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !matches!(self.default_type, 1 | 2) {
            return Err(format!(
                "/DefaultHalftoneType {} is not modeled (only 1 and 2)",
                self.default_type
            ));
        }
        for (name, halftone) in &self.colorants {
            if !is_valid_pdf_name(name) {
                return Err(format!(
                    "halftone colorant name {name:?} is not a valid PDF name"
                ));
            }
            halftone
                .validate()
                .map_err(|message| format!("colorant {name}: {message}"))?;
        }
        Ok(())
    }

    /// 写成 `/HT` 包装字典值。
    pub(crate) fn to_value(
        &self,
        resolve: &mut impl FnMut(usize) -> Option<Value>,
        resolve_stream: &mut impl FnMut(&Halftone) -> Option<i64>,
    ) -> Result<Value, String> {
        let mut dict = Dict::new().insert(
            "DefaultHalftoneType",
            Value::Integer(self.default_type.into()),
        );
        for (name, halftone) in &self.colorants {
            dict = dict.insert(name.clone(), halftone.to_value(resolve, resolve_stream)?);
        }
        Ok(Value::Dict(dict))
    }
}

fn insert_function(
    mut dict: Dict,
    key: &str,
    handle: Option<usize>,
    resolve: &mut impl FnMut(usize) -> Option<Value>,
) -> Result<Dict, String> {
    let Some(handle) = handle else {
        return Ok(dict);
    };
    let value = resolve(handle)
        .ok_or_else(|| format!("/{key} references unknown function handle {handle}"))?;
    dict = dict.insert(key.to_string(), value);
    Ok(dict)
}

fn positive_usize(what: &str, value: usize) -> Result<(), String> {
    if value == 0 {
        return Err(format!("{what} must be positive"));
    }
    Ok(())
}

fn positive(what: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{what} must be a positive finite number"));
    }
    Ok(())
}

fn non_negative(what: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() || value < 0.0 {
        return Err(format!("{what} must be a non-negative finite number"));
    }
    Ok(())
}

fn finite(what: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() {
        return Err(format!("{what} must be finite"));
    }
    Ok(())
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
