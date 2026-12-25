use crate::lists::*;

impl CanonicalTagCategoryValue {
    pub(crate) fn from_application(
        value: scryer_application::lists::vocabulary::CanonicalTagCategory,
    ) -> Self {
        use scryer_application::lists::vocabulary::CanonicalTagCategory;
        match value {
            CanonicalTagCategory::Genre => Self::Genre,
            CanonicalTagCategory::Theme => Self::Theme,
        }
    }
}
