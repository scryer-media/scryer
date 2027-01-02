//! Conditions a client can act on when writing or testing a rule or changing
//! the settings of an installed rule pack.

use scryer_domain::{MediaFacet, RuleDisabledReason, RuleSet, StoredFacets, UnreadableRulePart};

use crate::{AppError, AppResult};

/// Why a rule change, a rule test or a rule pack settings change was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleRefusal {
    /// The tested listing's info hash is not a BitTorrent v1 hash.
    TestInfoHashInvalid,
    /// The tested listing's details link names no torrent on a known tracker.
    TestDetailsUrlUnsupported,
    /// One settings change names the same template's facet scope twice.
    PackFacetScopeTemplateDuplicated,
    /// A facet scope names a facet the pack's rule does not declare.
    PackFacetScopeOutsideDeclared,
    /// A submitted facet list names a facet Scryer does not know.
    FacetInvalid,
    /// None of the rule's stored facets can be read, so it cannot run until
    /// facets are chosen for it.
    FacetsUnreadable,
    /// The tags the rule is limited to cannot be read, so it cannot run.
    TagFilterUnreadable,
    /// This build cannot tell when the rule is evaluated, so it cannot run.
    EvaluationPhaseUnreadable,
}

impl crate::reason_codes::ReasonCode for RuleRefusal {
    fn code(self) -> &'static str {
        Self::code(self)
    }

    fn parse(code: &str) -> Option<Self> {
        Self::parse(code)
    }
}

impl From<UnreadableRulePart> for RuleRefusal {
    fn from(part: UnreadableRulePart) -> Self {
        match part {
            UnreadableRulePart::Facets => Self::FacetsUnreadable,
            UnreadableRulePart::TagFilter => Self::TagFilterUnreadable,
            UnreadableRulePart::EvaluationPhase => Self::EvaluationPhaseUnreadable,
        }
    }
}

impl RuleRefusal {
    pub const ALL: &'static [Self] = &[
        Self::TestInfoHashInvalid,
        Self::TestDetailsUrlUnsupported,
        Self::PackFacetScopeTemplateDuplicated,
        Self::PackFacetScopeOutsideDeclared,
        Self::FacetInvalid,
        Self::FacetsUnreadable,
        Self::TagFilterUnreadable,
        Self::EvaluationPhaseUnreadable,
    ];

    /// The stable code clients read.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TestInfoHashInvalid => "RULE_TEST_INFO_HASH_INVALID",
            Self::TestDetailsUrlUnsupported => "RULE_TEST_DETAILS_URL_UNSUPPORTED",
            Self::PackFacetScopeTemplateDuplicated => {
                "RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED"
            }
            Self::PackFacetScopeOutsideDeclared => "RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED",
            Self::FacetInvalid => "RULE_FACET_INVALID",
            Self::FacetsUnreadable => RuleDisabledReason::FACETS_UNREADABLE_CODE,
            Self::TagFilterUnreadable => RuleDisabledReason::TAG_FILTER_UNREADABLE_CODE,
            Self::EvaluationPhaseUnreadable => RuleDisabledReason::EVALUATION_PHASE_UNREADABLE_CODE,
        }
    }

    /// The refusal a code names, or `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|refusal| refusal.code() == code)
    }

    const fn message(self) -> &'static str {
        match self {
            Self::TestInfoHashInvalid => {
                "info hash must be 40 hexadecimal digits or 32 base32 characters"
            }
            Self::TestDetailsUrlUnsupported => {
                "the details link must be a torrent's page on AnimeBytes or Nyaa"
            }
            Self::PackFacetScopeTemplateDuplicated => "duplicate rule pack facet scope template ID",
            Self::PackFacetScopeOutsideDeclared => {
                "a rule can only be narrowed to facets it applies to"
            }
            Self::FacetInvalid => "a rule's facets must be movie, series or anime",
            Self::FacetsUnreadable => {
                "none of the facets this rule is limited to can be read; choose its facets first"
            }
            Self::TagFilterUnreadable => {
                "the tags this rule is limited to cannot be read, so it cannot run"
            }
            Self::EvaluationPhaseUnreadable => {
                "this version of Scryer does not know when this rule is evaluated, so it cannot run"
            }
        }
    }

    pub(crate) fn into_app_error(self) -> AppError {
        AppError::validation_refused(self, self.message())
    }
}

/// Refuse to run or copy a rule while part of its row cannot be read.
pub(crate) fn require_readable(rule: &RuleSet) -> AppResult<()> {
    match rule.unreadable_part() {
        Some(part) => Err(RuleRefusal::from(part).into_app_error()),
        None => Ok(()),
    }
}

/// Refuse to copy a tracked rule while part of its row cannot be read. The copy
/// form asks for facets, so facets chosen there stand in for lost ones. It
/// shows lost facets as an empty list, which would copy the rule to every
/// facet, and it has no place for tags or a phase, which the copy would lose.
pub(crate) fn require_copyable(source: &RuleSet, chose_facets: bool) -> AppResult<()> {
    let mut copied = source.clone();
    if chose_facets {
        copied.applied_facets = StoredFacets::default();
        copied.facet_scope = StoredFacets::default();
    }
    require_readable(&copied)
}

/// Read the facets a client submitted for a rule. One it does not know refuses
/// the whole list: dropping it could leave an empty list, which means every
/// facet.
pub fn parse_submitted_facets(values: &[String]) -> AppResult<Vec<MediaFacet>> {
    values
        .iter()
        .map(|value| {
            MediaFacet::parse(value).ok_or_else(|| RuleRefusal::FacetInvalid.into_app_error())
        })
        .collect()
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn codes_are_distinct_prefixed_and_read_back() {
        let codes: BTreeSet<_> = RuleRefusal::ALL.iter().map(|it| it.code()).collect();
        assert_eq!(codes.len(), RuleRefusal::ALL.len());
        for refusal in RuleRefusal::ALL {
            assert!(refusal.code().starts_with("RULE_"));
            assert_eq!(RuleRefusal::parse(refusal.code()), Some(*refusal));
        }
        assert_eq!(RuleRefusal::parse("RULE_SOMETHING_ELSE"), None);
    }

    #[test]
    fn disabled_reason_codes_are_distinct_prefixed_and_read_back() {
        let codes: BTreeSet<_> = RuleDisabledReason::ALL.iter().map(|it| it.code()).collect();
        assert_eq!(codes.len(), RuleDisabledReason::ALL.len());
        for reason in RuleDisabledReason::ALL {
            assert!(reason.code().starts_with("RULE_"));
            assert_eq!(
                RuleDisabledReason::parse(reason.code()),
                Some(reason.clone())
            );
        }
        assert_eq!(RuleDisabledReason::parse("RULE_SOMETHING_ELSE"), None);
        let kept = RuleDisabledReason::from_stored("RULE_SOMETHING_ELSE".to_string());
        assert_eq!(kept.code(), "RULE_SOMETHING_ELSE");
        assert!(!kept.is_recognized());
        assert_eq!(
            RuleDisabledReason::InputRetired.code(),
            crate::RuleReason::InputRetired.code()
        );
    }

    #[test]
    fn a_submitted_facet_list_is_read_whole_or_refused() {
        let list = |values: &[&str]| {
            parse_submitted_facets(&values.iter().map(|v| v.to_string()).collect::<Vec<_>>())
        };
        assert_eq!(list(&[]).unwrap(), []);
        assert_eq!(
            list(&["movie", "anime"]).unwrap(),
            [MediaFacet::Movie, MediaFacet::Anime]
        );
        for refused in [&["unknown"][..], &["movie", "unknown"]] {
            let error = list(refused).unwrap_err();
            assert_eq!(error.reason(), Some("RULE_FACET_INVALID"));
        }
    }
}
