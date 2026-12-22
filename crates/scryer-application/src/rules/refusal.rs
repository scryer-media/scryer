//! Conditions a client can act on when testing a rule or changing the settings
//! of an installed rule pack.

use crate::AppError;

/// Why a rule test or a rule pack settings change was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleRefusal {
    /// The tested listing's info hash is not a BitTorrent v1 hash.
    TestInfoHashInvalid,
    /// One settings change names the same template's facet scope twice.
    PackFacetScopeTemplateDuplicated,
    /// A facet scope names a facet the pack's rule does not declare.
    PackFacetScopeOutsideDeclared,
}

impl RuleRefusal {
    pub const ALL: &'static [Self] = &[
        Self::TestInfoHashInvalid,
        Self::PackFacetScopeTemplateDuplicated,
        Self::PackFacetScopeOutsideDeclared,
    ];

    /// The stable code clients read.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TestInfoHashInvalid => "RULE_TEST_INFO_HASH_INVALID",
            Self::PackFacetScopeTemplateDuplicated => {
                "RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED"
            }
            Self::PackFacetScopeOutsideDeclared => "RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED",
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
            Self::PackFacetScopeTemplateDuplicated => "duplicate rule pack facet scope template ID",
            Self::PackFacetScopeOutsideDeclared => {
                "a rule can only be narrowed to facets it applies to"
            }
        }
    }

    pub(crate) fn into_app_error(self) -> AppError {
        AppError::validation_refused(self.code(), self.message())
    }
}

#[cfg(test)]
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
}
