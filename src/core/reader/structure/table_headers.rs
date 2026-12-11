//! 表格表头引用完整性诊断（ISO 32000-1 14.8.5.7 Table 348 `/Headers`）。
//!
//! Table 348 的 `/Headers` 条目为字节串数组，其中每个串 **shall** 是一个
//! `TH` 结构元素的元素标识符（Table 323 `/ID`）。与 [`super::content_model`]
//! 同形，本模块只做**诊断**：[`StructureTree::table_header_violations`]
//! 返回发现列表，由调用方决定是否处理，读取阶段不因此报错、不改变已有解析
//! 结果。
//!
//! 表头引用的递归展开（TH 的 `/Headers` 还须并入其指向的 TH 的 `/Headers`）
//! 属表格语义求值，不在本诊断范围；本模块只校验每个字节串是否指向存在的
//! `TH` 元素。

use super::{StandardStructureType, StructureTree};

/// 一条 `/Headers` 引用发现。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableHeaderViolation {
    /// 携带 `/Headers` 的结构元素 arena 下标（应为 `TH` 或 `TD`）。
    pub element: usize,
    /// 该 `/Headers` 数组中的下标。
    pub header_index: usize,
    /// 原始的字节串标识符（按字节保留）。
    pub id: Vec<u8>,
    /// 违反的规则。
    pub rule: TableHeaderRule,
}

/// `/Headers` 引用违反的规则。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableHeaderRule {
    /// 字节串不是任何结构元素的 `/ID`（Table 348 shall）。
    Unresolvable,
    /// 字节串指向的元素存在，但其结构类型不是 `TH`（Table 348 shall）。
    NotHeaderCell,
}

impl TableHeaderRule {
    /// 该规则是否为规范强制（shall）；本模块两条规则均为 shall。
    pub fn is_mandatory(&self) -> bool {
        matches!(self, Self::Unresolvable | Self::NotHeaderCell)
    }
}

impl StructureTree {
    /// 全树扫描表格单元的 `/Headers` 引用完整性（Table 348）。
    ///
    /// 只对结构类型为 `TH` 或 `TD` 且能解析出 Table 348 标准属性的元素做
    /// 校验；未映射到标准名的元素、属性解析失败或没有 `/Headers` 的元素
    /// 跳过。发现顺序为「元素 arena 下标 → `/Headers` 数组下标」。
    pub fn table_header_violations(&self) -> Vec<TableHeaderViolation> {
        let mut violations = Vec::new();
        for (index, _element) in self.elements().iter().enumerate() {
            let Some(kind) = self.standard_type(index) else {
                continue;
            };
            if !matches!(kind, StandardStructureType::TableHeader | StandardStructureType::TableData)
            {
                continue;
            }
            let Ok(attributes) = self.standard_attributes(index) else {
                continue;
            };
            let Some(table) = attributes.table else {
                continue;
            };
            for (header_index, id) in table.headers.iter().enumerate() {
                let rule = match self.element_by_id(id) {
                    None => Some(TableHeaderRule::Unresolvable),
                    Some(target) => {
                        // `element_by_id` 从 `id_tree` 取到的是本 `elements`
                        // 切片内的元素，指针相等即可定位其 arena 下标。
                        let target_index = self
                            .elements()
                            .iter()
                            .position(|candidate| std::ptr::eq(candidate, target));
                        match target_index.and_then(|i| self.standard_type(i)) {
                            Some(StandardStructureType::TableHeader) => None,
                            Some(_) => Some(TableHeaderRule::NotHeaderCell),
                            None => None,
                        }
                    }
                };
                if let Some(rule) = rule {
                    violations.push(TableHeaderViolation {
                        element: index,
                        header_index,
                        id: id.clone(),
                        rule,
                    });
                }
            }
        }
        violations
    }
}
