//! Who is shown adult titles.
//!
//! Two switches, both off until someone turns them on: an administrator allows
//! adult content on the instance, and then each user opts in for themselves.
//! Adult titles are shown only while both are on. [`effective_adult_titles`]
//! is the one place the two meet; everything that suggests, searches for or
//! adds titles asks [`AppUseCase::adult_titles_for`] or
//! [`AppUseCase::adult_titles_with`] and follows the [`AdultTitles`] it gets.
//!
//! A user's own choice is kept while the instance does not allow adult
//! content. It has no effect then, and applies again once the instance does.

use crate::settings::keys::ADULT_CONTENT_ALLOWED_KEY;
use crate::{AdultTitles, AppError, AppResult, AppUseCase, UiSettings};
use scryer_domain::User;

/// What one user chose about adult titles. It says nothing about whether they
/// are shown, which also takes the instance's switch, so it is not a `bool`:
/// only the store and the settings form read the saved choice itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AdultOptIn(bool);

impl AdultOptIn {
    /// The choice as the store or the settings form holds it.
    pub const fn from_saved(opted_in: bool) -> Self {
        Self(opted_in)
    }

    /// The choice to store, or to show back in the settings form. Never a
    /// reason to show an adult title.
    pub const fn saved_choice(self) -> bool {
        self.0
    }
}

/// Why a change to the adult choice was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdultContentRefusal {
    /// A user opted in while the instance does not allow adult content.
    NotAllowedOnInstance,
}

impl AdultContentRefusal {
    pub const ALL: &'static [Self] = &[Self::NotAllowedOnInstance];

    /// The stable code clients read.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NotAllowedOnInstance => "SETTINGS_ADULT_CONTENT_NOT_ALLOWED",
        }
    }

    /// The refusal a code names, or `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|refusal| refusal.code() == code)
    }

    fn into_app_error(self) -> AppError {
        let message = match self {
            Self::NotAllowedOnInstance => {
                "an administrator has not allowed adult content on this instance"
            }
        };
        AppError::validation_refused(self.code(), message)
    }
}

/// The rule: adult titles are shown only where the instance allows them and
/// the user opted in.
const fn effective_adult_titles(allowed_on_instance: bool, opt_in: AdultOptIn) -> AdultTitles {
    if allowed_on_instance && opt_in.0 {
        AdultTitles::Include
    } else {
        AdultTitles::LeaveOut
    }
}

impl AppUseCase {
    /// Whether an administrator allows adult content on this instance. This is
    /// the single place the default lives. It never shows anyone an adult
    /// title by itself.
    pub async fn adult_content_allowed(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(ADULT_CONTENT_ALLOWED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Whether `actor` is shown adult titles. Read it once per request.
    pub(crate) async fn adult_titles_for(&self, actor: &User) -> AppResult<AdultTitles> {
        let settings = self.get_my_ui_settings(actor).await?;
        self.adult_titles_with(&settings).await
    }

    /// [`Self::adult_titles_for`] over settings the caller already read. A
    /// user who did not opt in costs no read of the instance setting.
    pub(crate) async fn adult_titles_with(&self, settings: &UiSettings) -> AppResult<AdultTitles> {
        let opt_in = settings.discovery_show_adult;
        let allowed = opt_in.0 && self.adult_content_allowed().await?;
        Ok(effective_adult_titles(allowed, opt_in))
    }

    /// Refuses a save that opts `actor` in while the instance does not allow
    /// adult content. A choice saved earlier may be sent back unchanged, so
    /// saving another preference never fails over it.
    pub(super) async fn ensure_adult_opt_in_allowed(
        &self,
        actor: &User,
        requested: AdultOptIn,
    ) -> AppResult<()> {
        if !requested.0 || self.adult_content_allowed().await? {
            return Ok(());
        }
        if self.get_my_ui_settings(actor).await?.discovery_show_adult == requested {
            return Ok(());
        }
        Err(AdultContentRefusal::NotAllowedOnInstance.into_app_error())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adult_titles_need_both_switches() {
        for (allowed, opted_in, expected) in [
            (false, false, AdultTitles::LeaveOut),
            (false, true, AdultTitles::LeaveOut),
            (true, false, AdultTitles::LeaveOut),
            (true, true, AdultTitles::Include),
        ] {
            assert_eq!(
                effective_adult_titles(allowed, AdultOptIn::from_saved(opted_in)),
                expected,
                "instance {allowed}, user {opted_in}"
            );
        }
    }

    #[test]
    fn nobody_is_opted_in_by_default() {
        assert_eq!(AdultOptIn::default(), AdultOptIn::from_saved(false));
        assert_eq!(
            UiSettings::defaults_for_user("viewer").discovery_show_adult,
            AdultOptIn::default()
        );
    }

    #[test]
    fn refusal_codes_are_settings_codes_and_read_back() {
        for refusal in AdultContentRefusal::ALL.iter().copied() {
            let code = refusal.code();
            assert!(code.starts_with("SETTINGS_"));
            assert_eq!(AdultContentRefusal::parse(code), Some(refusal));
            assert!(!crate::error_reasons::settings::ALL.contains(&code));
            assert_eq!(refusal.into_app_error().validation_reason(), Some(code));
        }
        assert_eq!(AdultContentRefusal::parse("SETTINGS_SOMETHING_ELSE"), None);
    }
}
