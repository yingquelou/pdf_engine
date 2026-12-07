//! PatternType 2 着色图案字典：以渐变填充图案空间。

use super::dict::Shading;
use super::validate::ensure_finite;
use crate::core::types::Dict;

/// PatternType 2 着色图案：以渐变填充图案空间。
#[derive(Debug, Clone, PartialEq)]
pub struct ShadingPattern {
    pub shading: Shading,
    /// 从图案空间到默认坐标系的变换矩阵。
    pub matrix: Option<[f64; 6]>,
    /// `/ExtGState`（§8.7.4.2、11.6.7）：着色图案绘制时临时生效的
    /// 图形状态参数字典（直接写出，不为图案新建资源槽）。
    pub ext_g_state: Option<Dict>,
}

impl ShadingPattern {
    pub fn new(shading: Shading) -> Self {
        Self {
            shading,
            matrix: None,
            ext_g_state: None,
        }
    }

    pub fn with_matrix(mut self, matrix: [f64; 6]) -> Self {
        self.matrix = Some(matrix);
        self
    }

    /// 设置 `/ExtGState`（§8.7.4.2）：绘制着色图案时临时生效的图形状态
    /// 参数字典；按规范以直接字典写出。
    pub fn with_ext_g_state(mut self, ext_g_state: Dict) -> Self {
        self.ext_g_state = Some(ext_g_state);
        self
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if let Some(matrix) = self.matrix {
            ensure_finite(&matrix, "shading pattern Matrix")?;
        }
        self.shading.validate()
    }
}
