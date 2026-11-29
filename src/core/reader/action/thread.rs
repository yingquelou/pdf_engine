//! Thread 动作读取（12.6.4.6 Table 205）。
//!
//! `/D` 目标线程支持三种形式：线程字典间接引用、目录 `/Threads` 数组
//! 的 0 基索引、线程信息字典标题；`/B` 支持 bead 间接引用或线程内的
//! 0 基索引。`/F` 缺省表示线程在当前文件。

use crate::core::reader::content::text_value;
use crate::core::reader::navigation::{catalog, resolve};
use crate::core::types::{Dict, Document, Value};

use super::{ActionError, FileSpec, malformed, parse_file_spec};

/// Thread 动作（12.6.4.6 Table 205）：跳转到文章线上的指定 bead。
#[derive(Debug, Clone, PartialEq)]
pub struct ThreadAction {
    /// `/F` 线程所在文件；缺省表示当前文件。
    pub file: Option<FileSpec>,
    /// `/D` 目标线程。
    pub thread: ThreadTarget,
    /// `/B` 目标 bead；缺省时查看器从线程首 bead 开始。
    pub bead: Option<BeadTarget>,
}

/// Thread 动作的目标线程（Table 205 `/D`）。
#[derive(Debug, Clone, PartialEq)]
pub enum ThreadTarget {
    /// 线程字典的间接引用（线程须在当前文件）。
    Reference {
        /// 对象号。
        number: i64,
        /// 生成号。
        generation: i64,
    },
    /// 目录 `/Threads` 数组中的 0 基索引。
    Index(i64),
    /// 线程信息字典的标题（`/I /T`）。
    Title(String),
}

/// Thread 动作的目标 bead（Table 205 `/B`）。
#[derive(Debug, Clone, PartialEq)]
pub enum BeadTarget {
    /// bead 字典的间接引用（线程须在当前文件）。
    Reference {
        /// 对象号。
        number: i64,
        /// 生成号。
        generation: i64,
    },
    /// bead 在线程内的 0 基索引。
    Index(i64),
}

/// 解析 Thread 动作的专有条目（`/S` 已由调用方识别）。
pub(super) fn parse_thread_action(
    document: &Document,
    dict: &Dict,
) -> Result<ThreadAction, ActionError> {
    let file = match dict.get("F") {
        None => None,
        Some(value) => Some(parse_file_spec(document, value)?),
    };
    let target_value = dict
        .get("D")
        .ok_or_else(|| malformed("Thread action is missing /D"))?;
    let thread = parse_thread_target(document, target_value)?;
    let bead = match dict.get("B") {
        None => None,
        Some(value) => Some(parse_bead_target(document, value, &thread)?),
    };
    Ok(ThreadAction { file, thread, bead })
}

fn parse_thread_target(document: &Document, value: &Value) -> Result<ThreadTarget, ActionError> {
    match value {
        Value::Ref(number, generation) => {
            if !matches!(resolve(document, value)?, Value::Dict(_)) {
                return Err(malformed(
                    "Thread action /D reference does not resolve to a thread dictionary",
                ));
            }
            Ok(ThreadTarget::Reference {
                number: *number,
                generation: *generation,
            })
        }
        Value::Integer(index) if *index >= 0 => {
            // 目录有 `/Threads` 时按 Table 205 核对索引落在数组内；缺该数组
            // 或目录不可读时保持既有宽容，不凭空拒绝索引形态。
            if let Some(count) = catalog_threads_count(document)
                && *index >= count as i64
            {
                return Err(malformed(
                    "Thread action /D index is out of range for /Threads",
                ));
            }
            Ok(ThreadTarget::Index(*index))
        }
        Value::String(_) | Value::HexString(_) => text_value(value)
            .map(ThreadTarget::Title)
            .ok_or_else(|| malformed("Thread action /D title is malformed")),
        _ => Err(malformed(
            "Thread action /D is neither a thread reference, a non-negative index nor a title",
        )),
    }
}

/// 目录 `/Threads` 数组的条目数；无目录/无该数组/形态异常时返回 `None`。
fn catalog_threads_count(document: &Document) -> Option<usize> {
    let catalog = catalog(document).ok()?;
    let threads = catalog.get("Threads")?;
    let threads = resolve(document, threads).ok()?;
    threads.as_array().map(|threads| threads.len())
}

fn parse_bead_target(
    document: &Document,
    value: &Value,
    thread: &ThreadTarget,
) -> Result<BeadTarget, ActionError> {
    match value {
        Value::Ref(number, generation) => {
            if !matches!(resolve(document, value)?, Value::Dict(_)) {
                return Err(malformed(
                    "Thread action /B reference does not resolve to a bead dictionary",
                ));
            }
            Ok(BeadTarget::Reference {
                number: *number,
                generation: *generation,
            })
        }
        Value::Integer(index) if *index >= 0 => {
            // 目标线程可解析且声明了 `/B` 数组时，按 Table 205 核对索引
            // 落在该数组内；线程不可解析或没有 `/B` 数组时保持既有宽容。
            if let Some(count) = target_thread_bead_count(document, thread)
                && *index >= count as i64
            {
                return Err(malformed(
                    "Thread action /B index is out of range for thread beads",
                ));
            }
            Ok(BeadTarget::Index(*index))
        }
        _ => Err(malformed(
            "Thread action /B is neither a bead reference nor a non-negative index",
        )),
    }
}

/// 解析目标线程字典的 `/B`（bead 数组）条目数；目标不可定位、标题目标、
/// 非数组形态均返回 `None`（保持宽容，不凭空拒绝索引形态）。
fn target_thread_bead_count(document: &Document, thread: &ThreadTarget) -> Option<usize> {
    let thread_value = match thread {
        ThreadTarget::Reference { number, .. } => {
            document.get_object(*number).ok()??.value
        }
        ThreadTarget::Index(index) => {
            let catalog_dict = catalog(document).ok()?;
            let threads = resolve(document, catalog_dict.get("Threads")?).ok()?;
            let array = threads.as_array()?;
            let entry = array.0.get(usize::try_from(*index).ok()?)?;
            resolve(document, entry).ok()?
        }
        ThreadTarget::Title(_) => return None,
    };
    let dict = thread_value.as_dict()?;
    let beads = resolve(document, dict.get("B")?).ok()?;
    beads.as_array().map(|beads| beads.len())
}
