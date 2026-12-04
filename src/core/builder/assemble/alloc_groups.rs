//! 对象号分配（三）：可选内容组、渐变与图案——只为实际被引用的句柄分配
//! 对象号，并在此完成组参数校验。

use crate::core::builder::{Action, ImageData, ImageMask, ImageOc, PdfBuilder};
use crate::core::writer::WriteError;

use super::plan::{FormPlan, GroupPlan};

impl PdfBuilder {
    /// 分配可选内容组、渐变与图案的对象号；顺序与拆分前一致。
    pub(super) fn allocate_group_objects(
        &self,
        forms: &FormPlan,
        num: &mut i64,
    ) -> Result<GroupPlan, WriteError> {
        // 可选内容组：只为页面实际标记过的组分配对象号（注册但未使用
        // 的组不写出，与 Form XObject 一致）。句柄在 `begin_optional_content`
        // 中已校验上界，此处再校验组参数。
        let mut used_ocgs: std::collections::BTreeSet<usize> = self
            .pages
            .iter()
            .flat_map(|p| p.optional_content.iter().copied())
            .collect();
        // 图像字典 `/OC`（Table 89）与交替图像字典 `/OC`（Table 91）：
        // 直接 OCG 句柄并入 `used_ocgs`，OCMD 句柄单独收集并展开其引用。
        let mut used_ocmds: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        for page in &self.pages {
            for image in page.images.iter().chain(page.thumbnail.iter()) {
                collect_image_ocgs(
                    image,
                    self.optional_content_groups.len(),
                    self.optional_content_memberships.len(),
                    &mut used_ocgs,
                    &mut used_ocmds,
                )?;
            }
        }
        // 表单级 `/OC` 与表单自有 `/Properties` 引用的组同样需要写出。
        for &handle in &forms.used_forms {
            let form = &self.forms[handle];
            if let Some(group) = form.optional_content
                && group >= self.optional_content_groups.len()
            {
                return Err(WriteError::InvalidObject(format!(
                    "form XObject: /OC references unknown optional content group handle {group}"
                )));
            }
            if let Some(resources) = &form.resources {
                for &group in &resources.optional_content {
                    if group >= self.optional_content_groups.len() {
                        return Err(WriteError::InvalidObject(format!(
                            "form XObject: /Properties references unknown optional content group handle {group}"
                        )));
                    }
                    used_ocgs.insert(group);
                }
                for image in &resources.images {
                    collect_image_ocgs(
                        image,
                        self.optional_content_groups.len(),
                        self.optional_content_memberships.len(),
                        &mut used_ocgs,
                        &mut used_ocmds,
                    )?;
                }
            }
            if let Some(group) = form.optional_content {
                used_ocgs.insert(group);
            }
        }
        // Set-OCG-State 动作（12.6.4.12）引用的组即使未被页面标记也须写出；
        // 句柄上界已由 `action_requirements` 校验。
        for action in self.used_actions() {
            let Action::SetOcgState(state) = action else {
                continue;
            };
            for sequence in state.sequences() {
                used_ocgs.extend(sequence.groups().iter().copied());
            }
        }
        // 备用配置（Table 101）引用的组同样需要写出；句柄越界与条目形态
        // 在对象号分配前校验，失败保持零字节。
        for config in &self.optional_content_configurations {
            config.validate(self.optional_content_groups.len()).map_err(|message| {
                WriteError::InvalidObject(format!("optional content configuration: {message}"))
            })?;
            used_ocgs.extend(config.on.iter().copied());
            used_ocgs.extend(config.off.iter().copied());
            for group in &config.radio_groups {
                used_ocgs.extend(group.iter().copied());
            }
        }
        // OCMD（§8.11.2.2）：被图像 /OC 引用的成员字典须写出；其 /OCGs 与
        // /VE 引用的组在分配 OCG 对象号前展开并校验，失败保持零字节。
        for &handle in &used_ocmds {
            let membership = &self.optional_content_memberships[handle];
            // §8.11.2.2：`/VE` 自 PDF 1.6 引入。
            if membership.expression.is_some() && self.version < crate::core::types::PdfVersion::V1_6 {
                return Err(WriteError::UnsupportedVersion(format!(
                    "OCMD /VE requires PDF 1.6, got {}",
                    self.version.as_str()
                )));
            }
            membership
                .validate(self.optional_content_groups.len())
                .map_err(|message| {
                    WriteError::InvalidObject(format!("optional content membership: {message}"))
                })?;
            used_ocgs.extend(membership.groups.iter().copied());
            if let Some(expression) = &membership.expression {
                collect_expression_groups(expression, &mut used_ocgs);
            }
        }
        let mut ocg_nums = vec![0i64; self.optional_content_groups.len()];
        for &handle in &used_ocgs {
            self.optional_content_groups[handle]
                .validate()
                .map_err(|message| {
                    WriteError::InvalidObject(format!("optional content group: {message}"))
                })?;
            ocg_nums[handle] = *num;
            *num += 1;
        }
        let mut ocmd_nums = vec![0i64; self.optional_content_memberships.len()];
        for &handle in &used_ocmds {
            ocmd_nums[handle] = *num;
            *num += 1;
        }

        // 渐变与着色图案：只为页面实际引用的句柄分配对象号。图案字典
        // 内联引用其渐变，因此图案内部的渐变不额外占用独立对象。
        let mut used_shadings: std::collections::BTreeSet<usize> = self
            .pages
            .iter()
            .flat_map(|p| p.shadings.iter().copied())
            .collect();
        for form in &self.forms {
            if let Some(resources) = &form.resources {
                for &handle in &resources.shadings {
                    if handle >= self.shadings.len() {
                        return Err(WriteError::InvalidObject(format!(
                            "form XObject: /Shading references unknown shading handle {handle}"
                        )));
                    }
                    used_shadings.insert(handle);
                }
            }
        }
        let mut shading_nums = vec![0i64; self.shadings.len()];
        for &handle in &used_shadings {
            self.shadings[handle]
                .validate()
                .map_err(|message| WriteError::InvalidObject(format!("shading: {message}")))?;
            shading_nums[handle] = *num;
            *num += 1;
        }
        let mut used_patterns: std::collections::BTreeSet<usize> = self
            .pages
            .iter()
            .flat_map(|p| p.patterns.iter().copied())
            .collect();
        for form in &self.forms {
            if let Some(resources) = &form.resources {
                for &handle in &resources.patterns {
                    if handle >= self.patterns.len() {
                        return Err(WriteError::InvalidObject(format!(
                            "form XObject: /Pattern references unknown pattern handle {handle}"
                        )));
                    }
                    used_patterns.insert(handle);
                }
            }
        }
        let mut pattern_nums = vec![0i64; self.patterns.len()];
        for &handle in &used_patterns {
            self.patterns[handle]
                .validate()
                .map_err(WriteError::InvalidObject)?;
            pattern_nums[handle] = *num;
            *num += 1;
        }

        Ok(GroupPlan {
            used_ocgs,
            ocg_nums,
            used_ocmds,
            ocmd_nums,
            used_shadings,
            shading_nums,
            used_patterns,
            pattern_nums,
        })
    }
}

/// 收集图像 XObject 及其软蒙版、显式蒙版、交替图像引用的 OCG/OCMD 句柄，
/// 并校验句柄上界。
fn collect_image_ocgs(
    image: &ImageData,
    group_count: usize,
    membership_count: usize,
    used: &mut std::collections::BTreeSet<usize>,
    used_ocmds: &mut std::collections::BTreeSet<usize>,
) -> Result<(), WriteError> {
    if let Some(oc) = image.oc {
        collect_image_oc(oc, group_count, membership_count, "image XObject", used, used_ocmds)?;
    }
    if let Some(smask) = &image.smask {
        collect_image_ocgs(smask, group_count, membership_count, used, used_ocmds)?;
    }
    if let Some(ImageMask::Explicit(mask)) = &image.mask {
        collect_image_ocgs(mask, group_count, membership_count, used, used_ocmds)?;
    }
    for alternate in &image.alternates {
        if let Some(oc) = alternate.oc {
            collect_image_oc(oc, group_count, membership_count, "alternate image", used, used_ocmds)?;
        }
        collect_image_ocgs(&alternate.image, group_count, membership_count, used, used_ocmds)?;
    }
    Ok(())
}

fn collect_image_oc(
    oc: ImageOc,
    group_count: usize,
    membership_count: usize,
    where_: &str,
    used: &mut std::collections::BTreeSet<usize>,
    used_ocmds: &mut std::collections::BTreeSet<usize>,
) -> Result<(), WriteError> {
    match oc {
        ImageOc::Group(handle) => {
            if handle >= group_count {
                return Err(WriteError::InvalidObject(format!(
                    "{where_}: /OC references unknown optional content group handle {handle}"
                )));
            }
            used.insert(handle);
        }
        ImageOc::Membership(handle) => {
            if handle >= membership_count {
                return Err(WriteError::InvalidObject(format!(
                    "{where_}: /OC references unknown optional content membership handle {handle}"
                )));
            }
            used_ocmds.insert(handle);
        }
    }
    Ok(())
}

/// 递归收集 `/VE` 表达式引用的 OCG 句柄。
fn collect_expression_groups(
    expression: &crate::core::builder::VisibilityExpression,
    used: &mut std::collections::BTreeSet<usize>,
) {
    use crate::core::builder::VisibilityExpression as E;
    match expression {
        E::Group(handle) => {
            used.insert(*handle);
        }
        E::And(items) | E::Or(items) => {
            for item in items {
                collect_expression_groups(item, used);
            }
        }
        E::Not(item) => collect_expression_groups(item, used),
    }
}
