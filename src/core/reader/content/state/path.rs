//! 当前路径几何模型（ISO 32000-1 §8.5）：内容流状态机累积的子路径与
//! 裁剪路径。
//!
//! 点坐标在操作符施加时按当前 CTM 变换到用户空间（与 §8.5.2 的「路径
//! 定义在用户空间、绘制时再经 CTM」一致：本层保存构造时刻的 CTM 快照
//! 变换结果，供上层读取几何，不参与渲染）。裁剪路径按 §8.5.4 的
//! `W`/`W*` 累积：新裁剪域是旧域与当前路径的交集，这里按声明顺序
//! 保存段列与填充规则，不计算交集几何。

/// 用户空间中的二维点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathPoint {
    pub x: f64,
    pub y: f64,
}

/// 当前路径的一段。
#[derive(Debug, Clone, PartialEq)]
pub enum PathSegment {
    /// `m`：新子路径起点。
    MoveTo(PathPoint),
    /// `l`：直线到点。
    LineTo(PathPoint),
    /// `c`：三次贝塞尔（两个控制点与终点）。
    CurveTo {
        control1: PathPoint,
        control2: PathPoint,
        end: PathPoint,
    },
    /// `v`：起点作为第一控制点（`c` 的缩写）。
    CurveToInitial {
        control2: PathPoint,
        end: PathPoint,
    },
    /// `y`：终点作为第二控制点（`c` 的缩写）。
    CurveToFinal {
        control1: PathPoint,
        end: PathPoint,
    },
    /// `h`：闭合当前子路径（回到起点）。
    Close,
    /// `re`：完整矩形子路径（x, y, w, h，闭合）。
    Rectangle {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
}

/// 一条子路径：若干段的有序序列。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Subpath {
    pub segments: Vec<PathSegment>,
}

impl Subpath {
    /// 子路径起点（`m` 的目标或 `re` 的左下角）。
    pub fn start(&self) -> Option<PathPoint> {
        self.segments.first().and_then(|segment| match segment {
            PathSegment::MoveTo(point) => Some(*point),
            PathSegment::Rectangle { x, y, .. } => Some(PathPoint { x: *x, y: *y }),
            _ => None,
        })
    }
}

/// 当前路径：若干子路径。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CurrentPath {
    pub subpaths: Vec<Subpath>,
}

impl CurrentPath {
    /// 当前是否为空（尚未声明任何子路径）。
    pub fn is_empty(&self) -> bool {
        self.subpaths.is_empty()
    }

    /// 开始新子路径（`m`）。
    pub fn move_to(&mut self, point: PathPoint) {
        self.subpaths.push(Subpath {
            segments: vec![PathSegment::MoveTo(point)],
        });
    }

    /// 向最后一条子路径追加一段；无当前子路径时按规范 `l`/`c`/`v`/`y`/`h`
    /// 的行为视为从原点开始的新子路径。
    pub fn append(&mut self, segment: PathSegment) {
        if self.subpaths.is_empty() {
            self.subpaths.push(Subpath::default());
        }
        self.subpaths
            .last_mut()
            .expect("subpath just ensured")
            .segments
            .push(segment);
    }

    /// 清空当前路径（任一绘制操作符或 `n` 之后，§8.5.3）。
    pub fn clear(&mut self) {
        self.subpaths.clear();
    }
}

/// 一次 `W`/`W*` 声明的裁剪路径快照。
#[derive(Debug, Clone, PartialEq)]
pub struct ClipPath {
    /// 裁剪所用的当前路径（构造时刻的子路径几何）。
    pub path: CurrentPath,
    /// 填充规则：`false` 非零环绕（`W`），`true` 奇偶（`W*`）。
    pub even_odd: bool,
}

/// 按 CTM `[a b c d e f]`（行向量约定）变换一个点。
pub(super) fn transform_point(matrix: &[f64; 6], x: f64, y: f64) -> PathPoint {
    PathPoint {
        x: matrix[0] * x + matrix[2] * y + matrix[4],
        y: matrix[1] * x + matrix[3] * y + matrix[5],
    }
}
