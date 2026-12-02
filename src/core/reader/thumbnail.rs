//! 页面缩略图（12.3.4 Thumbnail Images、7.7.3.4 Table 30 `/Thumb`）。
//!
//! `/Thumb` 是页面字典中的图像 XObject（可选、不参与页面属性继承、PDF
//! 1.0 起可用）。图像字典按 Table 89 解析，但 12.3.4 规定只有
//! `/Width` `/Height` `/ColorSpace` `/BitsPerComponent` `/Decode` 有意义，
//! 其余条目应被忽略；颜色空间限于 DeviceGray、DeviceRGB 或基于它们的
//! Indexed 空间。

use std::fmt;

use crate::core::reader::color_space::ColorSpaceModel;
use crate::core::reader::image::{ImageError, ImageModel};
use crate::core::reader::page_content::PageContentError;
use crate::core::types::{Dict, Document, Value};

#[cfg(test)]
mod tests;

/// 页面缩略图解析的失败原因。
#[derive(Debug)]
pub enum ThumbnailError {
    /// 页面节点或页面树无法解析。
    Page(PageContentError),
    /// `/Thumb` 图像 XObject 解析失败。
    Image(ImageError),
    /// 条目本身不满足 12.3.4 的约束。
    Invalid(String),
}

impl fmt::Display for ThumbnailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Page(error) => write!(f, "{error}"),
            Self::Image(error) => write!(f, "page /Thumb: {error}"),
            Self::Invalid(message) => write!(f, "invalid page thumbnail: {message}"),
        }
    }
}

impl std::error::Error for ThumbnailError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Page(error) => Some(error),
            Self::Image(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<PageContentError> for ThumbnailError {
    fn from(error: PageContentError) -> Self {
        Self::Page(error)
    }
}

fn invalid(message: impl Into<String>) -> ThumbnailError {
    ThumbnailError::Invalid(message.into())
}

impl Document {
    /// 解析 `page_index`（0 基）页面字典的 `/Thumb` 缩略图图像。
    ///
    /// 页面无 `/Thumb` 时返回 `None`；条目须为图像 XObject（间接引用或
    /// 直接流），且按 12.3.4 要求不得是图像蒙版，颜色空间须为
    /// DeviceGray、DeviceRGB 或基于二者的 Indexed。
    pub fn page_thumbnail(&self, page_index: usize) -> Result<Option<ImageModel>, ThumbnailError> {
        let page = self.locate_page_node(page_index)?;
        let dict = page
            .as_dict()
            .ok_or_else(|| invalid("page node is not a dictionary"))?;
        let Some(value) = dict.get("Thumb") else {
            return Ok(None);
        };
        // 12.3.4 明示缩略图只有下列条目有意义，其余（如 `/SMask`、`/Mask`、
        // `/Alternates`、`/OC`、`/Metadata`）应被忽略。先剥掉被忽略的条目再
        // 交给通用图像解析器，避免缩略图因无意义的条目形态异常而被误拒绝。
        let image = self
            .image(&self.thumbnail_image_value(value)?)
            .map_err(ThumbnailError::Image)?;
        if image.image_mask {
            return Err(invalid("page /Thumb must not be an image mask"));
        }
        if !thumbnail_color_space_supported(image.color_space.as_ref()) {
            return Err(invalid(
                "page /Thumb color space must be DeviceGray, DeviceRGB \
                 or Indexed based on them",
            ));
        }
        Ok(Some(image))
    }

    /// 按 12.3.4 剥掉缩略图无意义条目，保留五个有效条目及流解码所需键。
    fn thumbnail_image_value(&self, value: &Value) -> Result<Value, ThumbnailError> {
        let resolved = match value {
            Value::Ref(num, _) => match self.get_object(*num) {
                Ok(Some(object)) => object.value,
                // 未解析的引用交回通用图像解析器，给出与既有行为一致的
                // 类型化 `ImageError`。
                Ok(None) | Err(_) => return Ok(value.clone()),
            },
            _ => value.clone(),
        };
        let Value::Stream(dict, data) = resolved else {
            // 非流值交回通用图像解析器给出类型化错误。
            return Ok(resolved);
        };
        const MEANINGFUL: [&str; 11] = [
            "Type",
            "Subtype",
            "Width",
            "Height",
            "ColorSpace",
            "BitsPerComponent",
            "Decode",
            "Length",
            "Filter",
            "DecodeParms",
            // 12.3.4 禁止缩略图是图像蒙版；保留该键以便给出针对性的拒绝。
            "ImageMask",
        ];
        let mut clean = Dict::new();
        for (key, entry) in &dict.0 {
            if MEANINGFUL.contains(&key.as_str()) {
                clean = clean.insert(key.clone(), entry.clone());
            }
        }
        Ok(Value::Stream(clean, data))
    }
}

/// 12.3.4：缩略图颜色空间限于 DeviceGray、DeviceRGB 或基于二者的 Indexed。
fn thumbnail_color_space_supported(space: Option<&ColorSpaceModel>) -> bool {
    match space {
        Some(ColorSpaceModel::DeviceGray | ColorSpaceModel::DeviceRGB) => true,
        Some(ColorSpaceModel::Indexed(indexed)) => matches!(
            indexed.base.as_ref(),
            ColorSpaceModel::DeviceGray | ColorSpaceModel::DeviceRGB
        ),
        _ => false,
    }
}
