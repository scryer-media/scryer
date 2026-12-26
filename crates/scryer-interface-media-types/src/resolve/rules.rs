use crate::types::Long;
use crate::types::rules::*;
use scryer_application::TorrentTracker;
use scryer_application::arr_custom_format::{
    ArrCustomFormatTranslation, ArrDiagnostic, ArrDiagnosticSeverity, ArrFormatStatus,
    ArrSourceApplication,
};

impl RuleDisabledReasonValue {
    pub fn from_domain(reason: &scryer_domain::RuleDisabledReason) -> Self {
        use scryer_domain::RuleDisabledReason;
        match reason {
            RuleDisabledReason::InputRetired => Self::InputRetired,
            RuleDisabledReason::FacetsUnreadable => Self::FacetsUnreadable,
            RuleDisabledReason::TagFilterUnreadable => Self::TagFilterUnreadable,
            RuleDisabledReason::EvaluationPhaseUnreadable => Self::EvaluationPhaseUnreadable,
            RuleDisabledReason::Unrecognized(_) => Self::Unrecognized,
        }
    }
}

impl TorrentTrackerValue {
    pub fn from_domain(tracker: TorrentTracker) -> Self {
        match tracker {
            TorrentTracker::AnimeBytes => Self::AnimeBytes,
            TorrentTracker::Nyaa => Self::Nyaa,
        }
    }
}

impl ArrSourceApplicationValue {
    pub fn into_domain(self) -> ArrSourceApplication {
        match self {
            Self::Sonarr => ArrSourceApplication::Sonarr,
            Self::Radarr => ArrSourceApplication::Radarr,
        }
    }
}

impl From<ArrDiagnostic> for ArrCustomFormatDiagnosticPayload {
    fn from(diagnostic: ArrDiagnostic) -> Self {
        Self {
            code: diagnostic.code.to_string(),
            severity: match diagnostic.severity {
                ArrDiagnosticSeverity::Error => ArrDiagnosticSeverityValue::Error,
                ArrDiagnosticSeverity::Warning => ArrDiagnosticSeverityValue::Warning,
                ArrDiagnosticSeverity::Info => ArrDiagnosticSeverityValue::Info,
            },
            message: diagnostic.message,
            location: diagnostic.location,
            format_id: diagnostic.format_id,
            specification_index: diagnostic
                .specification_index
                .and_then(|index| i32::try_from(index).ok()),
        }
    }
}

impl From<ArrCustomFormatTranslation> for ArrCustomFormatTranslationPayload {
    fn from(translation: ArrCustomFormatTranslation) -> Self {
        let diagnostics = |items: Vec<ArrDiagnostic>| items.into_iter().map(Into::into).collect();
        Self {
            rego_source: translation.rego_source,
            name: translation.name,
            description: translation.description,
            applied_facets: translation.applied_facets,
            formats: translation
                .formats
                .into_iter()
                .map(|format| ArrCustomFormatPayload {
                    id: format.id,
                    name: format.name,
                    description: format.description,
                    status: match format.status {
                        ArrFormatStatus::Translated => ArrCustomFormatStatusValue::Translated,
                        ArrFormatStatus::Disabled => ArrCustomFormatStatusValue::Disabled,
                    },
                    diagnostics: diagnostics(format.diagnostics),
                    suggested_scores: format
                        .suggested_scores
                        .into_iter()
                        .map(|(label, score)| ArrCustomFormatSuggestedScorePayload { label, score })
                        .collect(),
                    specifications: format
                        .specifications
                        .into_iter()
                        .map(|spec| ArrCustomFormatSpecificationPayload {
                            index: i32::try_from(spec.index).unwrap_or(i32::MAX),
                            implementation: spec.implementation,
                            name: spec.name,
                            negate: spec.negate,
                            required: spec.required,
                        })
                        .collect(),
                    inspection_diagnostics: diagnostics(format.inspection_diagnostics),
                })
                .collect(),
            diagnostics: diagnostics(translation.diagnostics),
            inspection_diagnostics: diagnostics(translation.inspection_diagnostics),
        }
    }
}

impl From<scryer_application::RuleBuilderValueKind> for RuleBuilderValueKind {
    fn from(kind: scryer_application::RuleBuilderValueKind) -> Self {
        use scryer_application::RuleBuilderValueKind as Kind;
        match kind {
            Kind::Flag => Self::Flag,
            Kind::Text => Self::Text,
            Kind::Choice => Self::Choice,
            Kind::Number => Self::Number,
            Kind::TextList => Self::TextList,
            Kind::NumberList => Self::NumberList,
        }
    }
}

impl From<scryer_application::RuleBuilderOutputRuleKind> for RuleBuilderOutputRuleKind {
    fn from(kind: scryer_application::RuleBuilderOutputRuleKind) -> Self {
        use scryer_application::RuleBuilderOutputRuleKind as Kind;
        match kind {
            Kind::AtLeastOne => Self::AtLeastOne,
            Kind::AtMostOne => Self::AtMostOne,
            Kind::ExactlyOne => Self::ExactlyOne,
        }
    }
}

impl From<scryer_application::RuleBuilderSchema> for RuleBuilderSchema {
    fn from(schema: scryer_application::RuleBuilderSchema) -> Self {
        let size = |value: usize| i32::try_from(value).unwrap_or(i32::MAX);
        Self {
            family: schema.family.to_string(),
            subjects: schema
                .subjects
                .into_iter()
                .map(|subject| RuleBuilderSubject {
                    id: subject.id.to_string(),
                    label_key: subject.label_key,
                    input_path: subject.input_path.map(str::to_string),
                    outputs: subject.outputs.into_iter().map(str::to_string).collect(),
                })
                .collect(),
            outputs: schema
                .outputs
                .into_iter()
                .map(|output| RuleBuilderOutput {
                    id: output.id.to_string(),
                    head: output.head.to_string(),
                    label_key: output.label_key,
                    action_label_key: output.action_label_key,
                    help_key: output.help_key,
                    value_kind: output.value_kind.into(),
                    options: output.options.map(str::to_string),
                    min: output.min.map(Long),
                    max: output.max.map(Long),
                    max_items: output.max_items.map(size),
                    max_bytes: output.max_bytes.map(size),
                    pattern: output.pattern.map(str::to_string),
                    template: output.template.to_string(),
                    per_item: output.per_item,
                    destructive: output.destructive,
                    variants: output
                        .variants
                        .map(|variants| variants.iter().map(|v| v.to_string()).collect()),
                    conflicts_with: output
                        .conflicts_with
                        .into_iter()
                        .map(str::to_string)
                        .collect(),
                    choice: output.choice.map(|choice| RuleBuilderOutputChoice {
                        action_label_key: choice.action_label_key,
                        label_key: choice.label_key,
                    }),
                })
                .collect(),
            output_rules: schema
                .output_rules
                .into_iter()
                .map(|rule| RuleBuilderOutputRule {
                    rule: rule.rule.into(),
                    of: rule
                        .of
                        .map(|of| of.into_iter().map(str::to_string).collect()),
                })
                .collect(),
        }
    }
}
