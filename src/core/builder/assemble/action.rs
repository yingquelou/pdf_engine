//! 动作字典写端校验与版本门禁（12.6 / 12.7.5）。
//!
//! 注解动作（含 Hide 目标与表单动作取值）的校验在对象写出前完成；
//! 版本门禁按特性表统一判定，并把所需特性交回主流程登记。

use crate::core::builder::{Action, AnnotationKind, MovieActionTarget, PdfBuilder};
use crate::core::types::PdfFeature;
use crate::core::writer::WriteError;

impl PdfBuilder {
    /// 注解与大纲实际引用到的全部动作（含 Link `/PA` 与父条目动作），按
    /// 实际写出顺序：注解按注册顺序，大纲按子项先于父项且同一动作句柄只
    /// 出现一次。Link `/PA` 只允许 URI 动作，不消费 media clip section
    /// 目标；section 目标对象分配依赖此顺序与注解/大纲写出顺序对齐。
    pub(super) fn used_actions(&self) -> Vec<&Action> {
        let mut actions = Vec::new();
        for entry in &self.annotations {
            if let Some(action) = entry.annot.action() {
                actions.push(action);
            }
            if let Some(action) = entry.annot.link().pressed_action() {
                actions.push(action);
            }
            if let Some(aa) = entry.annot.additional_actions() {
                actions.extend(aa.events().iter().map(|(_, action)| action));
            }
        }
        for page in &self.pages {
            if let Some(aa) = &page.additional_actions {
                actions.extend(aa.events().iter().map(|(_, action)| action));
            }
        }
        if let Some(aa) = &self.catalog_actions {
            actions.extend(aa.events().iter().map(|(_, action)| action));
        }
        actions.extend(self.navigation.outline_actions());
        actions
    }

    /// 校验全部注解动作并返回其版本特性需求。
    ///
    /// 非法取值返回 [`WriteError::InvalidObject`]，版本不足返回
    /// [`WriteError::UnsupportedVersion`]；两者都在任何对象写出前发生。
    pub(super) fn action_requirements(&self) -> Result<Vec<PdfFeature>, WriteError> {
        let mut features = Vec::new();
        let thread_beads = self.navigation.article_thread_bead_counts();
        // 12.6.3 附加动作字典：注解 / 页面（1.2）与目录（1.4）
        // 的触发事件版本门禁；/media 多媒体事件额外要求 1.5。
        for entry in &self.annotations {
            if let Some(aa) = entry.annot.additional_actions() {
                aa.validate(self.version)?;
                features.push(PdfFeature::AdditionalActions);
            }
        }
        for page in &self.pages {
            if let Some(aa) = &page.additional_actions {
                aa.validate(self.version)?;
                features.push(PdfFeature::AdditionalActions);
            }
        }
        if let Some(aa) = &self.catalog_actions {
            aa.validate(self.version)?;
            features.push(PdfFeature::CatalogAdditionalActions);
        }
        // 目录 `/OpenAction`（7.7.2 Table 28，PDF 1.1）。
        if let Some(open) = self.navigation.open_action() {
            open.validate(self.version)?;
        }
        for action in self.used_actions() {
            validate_action(
                action,
                self.annotations.len(),
                self.optional_content_groups.len(),
                self.sounds.len(),
                &thread_beads,
                self.forms.len(),
                self.embedded.len(),
            )?;
            // Movie 动作的 `/Annotation` 目标必须是 Movie 注解。
            if let Action::Movie(movie) = action
                && let MovieActionTarget::Annotation(handle) = movie.target()
                && self
                    .annotations
                    .get(*handle)
                    .is_some_and(|entry| entry.annot.kind() != AnnotationKind::Movie)
            {
                return Err(WriteError::InvalidObject(format!(
                    "Movie action /Annotation references annotation handle {handle} which is not a Movie annotation"
                )));
            }
            // Rendition 动作的 `/AN` 目标必须是 Screen 注解（Table 214）。
            if let Action::Rendition(rendition) = action
                && let Some(handle) = rendition.annotation()
                && self
                    .annotations
                    .get(handle)
                    .is_some_and(|entry| entry.annot.kind() != AnnotationKind::Screen)
            {
                return Err(WriteError::InvalidObject(format!(
                    "Rendition action /AN references annotation handle {handle} which is not a Screen annotation"
                )));
            }
            // GoTo3DView 动作的 `/TA` 目标必须是带 artwork 的 3D 注解，
            // `/V` 相对目标 artwork 的 `/VA` 视图表校验（Table 216）。
            if let Action::GoTo3DView(action) = action {
                let handle = action.target();
                let entry = self.annotations.get(handle).ok_or_else(|| {
                    WriteError::InvalidObject(format!(
                        "GoTo3DView action /TA references unknown annotation handle {handle}"
                    ))
                })?;
                if entry.annot.kind() != AnnotationKind::ThreeD {
                    return Err(WriteError::InvalidObject(format!(
                        "GoTo3DView action /TA references annotation handle {handle} which is not a 3D annotation"
                    )));
                }
                let artwork_handle = entry.annot.three_d().ok_or_else(|| {
                    WriteError::InvalidObject(format!(
                        "GoTo3DView action /TA references annotation handle {handle} without a 3D artwork"
                    ))
                })?;
                let artwork = self.three_d_artworks.get(artwork_handle).ok_or_else(|| {
                    WriteError::InvalidObject(format!(
                        "GoTo3DView action /TA annotation handle {handle} references unknown 3D artwork handle {artwork_handle}"
                    ))
                })?;
                action
                    .selection()
                    .validate(artwork.views(), "GoTo3DView action /V")
                    .map_err(WriteError::InvalidObject)?;
            }
            for feature in action_features(action) {
                if !features.contains(&feature) {
                    features.push(feature);
                }
            }
        }
        for feature in &features {
            if !self.version.supports(*feature) {
                return Err(WriteError::UnsupportedVersion(format!(
                    "{} require PDF {}, got {}",
                    feature,
                    feature.min_version().as_str(),
                    self.version.as_str()
                )));
            }
        }
        Ok(features)
    }
}

/// 动作所需的版本特性（12.7.5.2–12.7.5.4）。
pub(super) fn action_features(action: &Action) -> Vec<PdfFeature> {
    match action {
        Action::SubmitForm {
            fields, url_type, ..
        } => {
            let mut features = vec![PdfFeature::FormDataActions];
            if !fields.is_empty() {
                features.push(PdfFeature::FormActionFieldNames);
            }
            if url_type.is_some() {
                features.push(PdfFeature::SubmitFormUrlType);
            }
            features
        }
        Action::ResetForm { fields, .. } => {
            let mut features = vec![PdfFeature::FormDataActions];
            if !fields.is_empty() {
                features.push(PdfFeature::FormActionFieldNames);
            }
            features
        }
        Action::ImportData { .. } => vec![PdfFeature::FormDataActions],
        Action::Sound(_) => vec![PdfFeature::SoundObjects],
        Action::Movie(_) => vec![PdfFeature::MovieObjects],
        Action::Rendition(_) => vec![PdfFeature::Renditions],
        Action::Hide(_) => vec![PdfFeature::HideAction],
        Action::GoToE(_) => vec![PdfFeature::EmbeddedGoToAction],
        Action::SetOcgState(_) => vec![PdfFeature::SetOcgState],
        Action::Transition(_) => vec![PdfFeature::TransitionAction],
        Action::GoTo3DView(_) => vec![PdfFeature::GoTo3DViewAction],
        Action::Thread(_) => vec![PdfFeature::ThreadAction],
        _ => Vec::new(),
    }
}

fn validate_action(
    action: &Action,
    annotation_count: usize,
    ocg_count: usize,
    sound_count: usize,
    thread_beads: &[usize],
    form_count: usize,
    embedded_count: usize,
) -> Result<(), WriteError> {
    match action {
        Action::Sound(sound) => sound.validate(sound_count)?,
        Action::Movie(movie) => movie.validate(annotation_count)?,
        Action::Rendition(rendition) => {
            rendition.validate(annotation_count, form_count, embedded_count)?
        }
        Action::Hide(hide) => hide.validate(annotation_count)?,
        Action::GoToE(action) => action.validate()?,
        Action::SetOcgState(state) => state.validate(ocg_count)?,
        Action::Transition(transition) => transition.validate()?,
        Action::GoTo3DView(action) => action.validate(annotation_count)?,
        Action::Thread(thread) => thread.validate(thread_beads)?,
        Action::SubmitForm {
            url,
            fields,
            flags,
            url_type,
        } => {
            validate_url(url)?;
            validate_fields(fields, "SubmitForm")?;
            validate_flags(*flags, 0x2FFF, "SubmitForm")?;
            if let Some(name) = url_type
                && name.is_empty()
            {
                return Err(WriteError::InvalidObject(
                    "SubmitForm action /URLType must not be empty".into(),
                ));
            }
        }
        Action::ResetForm { fields, flags } => {
            validate_fields(fields, "ResetForm")?;
            validate_flags(*flags, 0x1, "ResetForm")?;
        }
        Action::ImportData { file } if file.trim().is_empty() => {
            return Err(WriteError::InvalidObject(
                "ImportData action /F must not be empty".into(),
            ));
        }
        _ => {}
    }
    Ok(())
}

fn validate_url(url: &str) -> Result<(), WriteError> {
    if url.is_empty() || !url.bytes().all(|byte| (0x21..=0x7E).contains(&byte)) {
        return Err(WriteError::InvalidObject(
            "SubmitForm action /F URL must be non-empty printable ASCII".into(),
        ));
    }
    Ok(())
}

fn validate_fields(fields: &[String], context: &str) -> Result<(), WriteError> {
    let mut seen = std::collections::HashSet::new();
    for field in fields {
        if field.trim().is_empty() {
            return Err(WriteError::InvalidObject(format!(
                "{context} action /Fields name must not be empty"
            )));
        }
        if !seen.insert(field.as_str()) {
            return Err(WriteError::InvalidObject(format!(
                "{context} action /Fields name {field:?} is duplicated"
            )));
        }
    }
    Ok(())
}

fn validate_flags(flags: u32, defined: u32, context: &str) -> Result<(), WriteError> {
    if flags & !defined != 0 {
        return Err(WriteError::InvalidObject(format!(
            "{context} action /Flags has undefined bits set (0x{:X})",
            flags & !defined
        )));
    }
    Ok(())
}
