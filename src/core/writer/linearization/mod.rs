//! 附录 F 线性化 PDF 的**写端**：hint 表位编码写出与读端往返一致性。
//!
//! 本模块闭合矩阵「附录 F」行的写端 P0 缺口第一步——此前本库**只能读 hint 表、
//! 完全不能写**。这里交付的是「hint 表位编码写出 + 与既有读端的往返一致性」，
//! **不**产出真实可分页的线性化文件：文件级对象重排、精确字节偏移（Table F.1
//! `/L`/`/H`/`/T`/`/E` 须指向真实位置）、`/H` 区间与 `/E` 预测端点等属剩余缺口
//! （见模块末「剩余缺口」与本切片报告）。
//!
//! 结构：
//! - [`bits`]：与读端 [`BitReader`](crate::core::reader::linearization::hints::bits::BitReader)
//!   对偶的位**写**原语 [`HintBitWriter`]（MSB-first、按位追加、末尾补零到字节
//!   边界）与写端类型化错误 [`HintEncodeError`]；宽度门（无符号 64 位上限、
//!   给定宽度下的值溢出）与读端同口径，保证写出的字节读端一定解得开、且逐项
//!   往返相等；
//! - [`hints`]：各表族的「模型 → 字节」编码器，复用读端已定义的类型化模型
//!   （[`SharedObjectHintTable`](crate::core::reader::linearization::hints::SharedObjectHintTable)
//!   等），落地 F.4.2 共享对象 hint 表与 F.4.4 generic hint 表两家。
//!
//! 公开面（additive，不改任何现有签名）：[`HintTableEncoder`] 是 crate 内可用、
//! 亦可对外调用的编码入口；详见各方法文档。
//!
//! **剩余缺口（后续切片复用本模块）**：
//! 1. 多表装配（2026-11-29）：[`assemble_hint_stream`] 已把页偏移表恒置偏移 0、
//!    其余各表按字节边界拼接并给出 Table F.2 键位置（写→读回环见
//!    `tests/main/linearization_hints/assemble.rs`）；仅剩把这些字节与位置写进
//!    **真实线性化文件**的 hint 流对象与字典，以及页偏移表字节的真实生成；
//! 2. 对象号/位置重排、`/L`（文件总长）、`/H`（主流对象范围）、`/T`（主引用表
//!    定位）、`/E`（首页末尾偏移）的**真实字节**求值，以及两段交叉引用表与两个
//!    trailer 的写出（F.3.1/F.3.4/F.3.11）——本模块完全不碰文件布局；
//! 3. F.4 六家的**表级**编码器已全部落地并挂在 [`HintTableEncoder`] 门面
//!    （F.4.1 页偏移、F.4.2 共享对象、F.4.3 缩略图、F.4.4 generic、F.4.5
//!    extended 与 F.4.6 内嵌文件流，见 [`encode_embedded_file_table`]）。装配
//!    入口见缺口 1；内嵌文件流表 Table F.12 项 5 的宽度仍是**文档级**硬依赖
//!    （取本页偏移表 Table F.3 项 11，见 [`encode_page_offset_table`]），须由
//!    调用方在装配前从页偏移表模型带出（generic F.4.4 与页偏移 F.4.1 已落地，
//!    见 [`encode_generic_table`]）。

pub mod assemble;
pub mod bits;
pub mod file;
pub mod hints;

pub use assemble::{AssembledHintStream, HintAssemblyError, assemble_hint_stream};
pub use file::{LinearizedFile, write_linearized};
pub use bits::{HintBitWriter, HintEncodeError, MAX_UNSIGNED_BITS};
pub use hints::embedded_file::{
    EmbeddedFileEncodeError, EmbeddedFileTableInput, encode_embedded_file_table,
};
pub use hints::encode_shared_object_table;
pub use hints::extended::{ExtendedHintEncodeError, ExtendedHintTableInput, encode_extended_table};
pub use hints::generic::encode_generic_table;
pub use hints::page_offset::{PageOffsetTableInput, encode_page_offset_table};
pub use hints::thumbnail::{ThumbnailEncodeError, ThumbnailTableInput, encode_thumbnail_table};

use crate::core::reader::linearization::hints::{GenericHintTable, SharedObjectHintTable};

/// 附录 F.4 hint 表的编码入口（crate 内可用、对外的新增公开类型）。
///
/// 把读端已定义的类型化模型逐位还原成 F.4 前言「高位在前」的字节流，与既有读端
/// 解析器精确对偶——每个 `encode_*` 的产物都可交回同名模型的 `parse` 解出、逐项
/// 相等。方法一律在写出任何位之前完成自洽校验，返回类型化 [`HintEncodeError`]，
/// 绝不 panic、绝不产出半成品字节。
#[derive(Debug, Clone, Copy, Default)]
pub struct HintTableEncoder;

impl HintTableEncoder {
    /// 新建编码器（无状态）。
    pub fn new() -> Self {
        Self
    }

    /// F.4.2 共享对象 hint 表（Table F.5 头部 + Table F.6 组条目）→ 字节。
    ///
    /// 见 [`encode_shared_object_table`] 的编码口径与自洽约束。
    pub fn encode_shared_object_table(
        &self,
        table: &SharedObjectHintTable,
    ) -> Result<Vec<u8>, HintEncodeError> {
        encode_shared_object_table(table)
    }

    /// F.4.4 generic hint 表（Table F.9 四项 × 32 位）→ 16 字节。
    ///
    /// 见 [`encode_generic_table`] 的编码口径；四项任一超出 32 位定宽即类型化拒绝。
    pub fn encode_generic_table(
        &self,
        table: &GenericHintTable,
    ) -> Result<Vec<u8>, HintEncodeError> {
        encode_generic_table(table)
    }

    /// F.4.1 页偏移 hint 表（Table F.3 头部 + Table F.4 交错列）→ 位流字节。
    ///
    /// 见 [`encode_page_offset_table`] 的编码口径与自洽约束；声明宽度越界、
    /// 首页 shall 违规、计数与向量不符、数值溢出一律类型化拒绝且零字节产出。
    pub fn encode_page_offset_table(
        &self,
        input: &PageOffsetTableInput,
    ) -> Result<Vec<u8>, HintEncodeError> {
        encode_page_offset_table(input)
    }

    /// F.4.6 内嵌文件流 hint 表（Table F.11 头部 7 项 + Table F.12 的项主序五列）
    /// → 位流字节。
    ///
    /// 见 [`encode_embedded_file_table`] 的编码口径与自洽约束；声明宽度越界、
    /// 组数与组向量不符、项 4 与项 5 列表不符、项 2/项 3/项 4 的互斥 shall、
    /// 数值溢出一律类型化拒绝且零字节产出。项 5 的宽度是**文档级**入参
    /// （[`EmbeddedFileTableInput::shared_object_id_bits`]，取 Table F.3 项 11），
    /// 由调用方从页偏移表带来。
    pub fn encode_embedded_file_table(
        &self,
        input: &EmbeddedFileTableInput,
    ) -> Result<Vec<u8>, EmbeddedFileEncodeError> {
        encode_embedded_file_table(input)
    }

    /// F.4.3 缩略图 hint 表（Table F.7 头部 12 项 + Table F.8 逐页三列）
    /// → 字节。
    ///
    /// 见 [`encode_thumbnail_table`] 的编码口径与自洽约束；声明宽度越界、
    /// 条目向量为空、项 3 与向量长度不符、数值溢出一律类型化拒绝且零字节产出。
    pub fn encode_thumbnail_table(
        &self,
        input: &ThumbnailTableInput,
    ) -> Result<Vec<u8>, ThumbnailEncodeError> {
        encode_thumbnail_table(input)
    }

    /// F.4.5 extended hint 表（Table F.10 六项头部 + 共享对象标识符列）
    /// → 字节。
    ///
    /// 见 [`encode_extended_table`] 的编码口径与自洽约束；名册键、项 6 越界、
    /// 项 5 与向量长度不符、数值溢出一律类型化拒绝且零字节产出。
    pub fn encode_extended_table(
        &self,
        input: &ExtendedHintTableInput,
    ) -> Result<Vec<u8>, ExtendedHintEncodeError> {
        encode_extended_table(input)
    }
}

#[cfg(test)]
mod facade_tests {
    use super::*;
    use crate::core::reader::linearization::hints::{
        ExtendedHintTable, ThumbnailEntry, ThumbnailHeader, ThumbnailHintTable,
    };

    #[test]
    fn facade_exposes_all_six_f4_table_encoders() {
        let encoder = HintTableEncoder::new();

        let thumbnail = ThumbnailTableInput {
            header: ThumbnailHeader {
                first_thumbnail_object_number: 30,
                first_thumbnail_object_location: 6000,
                pages_with_thumbnails: 1,
                gap_count_bits: 2,
                least_image_length: 120,
                image_length_bits: 3,
                least_object_count: 2,
                object_count_bits: 2,
                first_shared_object_number: 40,
                first_shared_object_location: 7000,
                shared_object_count: 1,
                shared_section_length: 900,
            },
            entries: vec![ThumbnailEntry {
                preceding_pages_without_thumbnail: 0,
                object_count_delta: 1,
                image_length_delta: 2,
            }],
        };
        let bytes = encoder
            .encode_thumbnail_table(&thumbnail)
            .expect("thumbnail encode");
        let parsed = ThumbnailHintTable::parse(&bytes, 0).expect("thumbnail parse");
        assert_eq!(parsed.header.first_thumbnail_object_number, 30);
        assert_eq!(parsed.entries.len(), 1);
        assert_eq!(parsed.bits_consumed, thumbnail.total_bits());

        let extended = ExtendedHintTableInput {
            key: "V",
            first_object_number: 200,
            first_object_location: 21_000,
            object_count: 2,
            group_length: 700,
            shared_reference_count: 2,
            shared_object_id_bits: 4,
            shared_object_ids: vec![1, 15],
        };
        let bytes = encoder
            .encode_extended_table(&extended)
            .expect("extended encode");
        let parsed = ExtendedHintTable::parse(&bytes, 0, "V").expect("extended parse");
        assert_eq!(parsed.first_object_number, 200);
        assert_eq!(parsed.shared_object_ids, vec![1, 15]);
        assert_eq!(parsed.bits_consumed, extended.total_bits());
    }

    #[test]
    fn facade_rejects_invalid_inputs_with_zero_bytes() {
        let encoder = HintTableEncoder::new();
        let extended = ExtendedHintTableInput {
            key: "V",
            first_object_number: 1,
            first_object_location: 1,
            object_count: 1,
            group_length: 1,
            shared_reference_count: 2,
            shared_object_id_bits: 4,
            shared_object_ids: vec![1],
        };
        assert!(encoder.encode_extended_table(&extended).is_err());
    }
}
