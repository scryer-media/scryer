use crate::{
    AppError, AppResult, AppUseCase, SavedFilter, SavedFilterDraft, SavedFilterScope,
    SavedFilterUpdate,
};
use scryer_domain::User;

/// Most saved filters one user may keep in one scope.
pub const MAX_SAVED_FILTERS_PER_SCOPE: usize = 200;
/// Longest saved filter name, in characters.
pub const MAX_SAVED_FILTER_NAME_CHARS: usize = 120;
/// Largest serialized size of a saved filter's conditions.
pub const MAX_SAVED_FILTER_CONDITIONS_BYTES: usize = 64 * 1024;
/// Largest serialized size of a saved filter's remembered view.
pub const MAX_SAVED_FILTER_VIEW_BYTES: usize = 8 * 1024;

impl AppUseCase {
    /// The caller's saved filters, ordered by name: those saved on one scope,
    /// or every one when `scope` is `None`. Any of them applies on any page.
    pub async fn list_my_saved_filters(
        &self,
        actor: &User,
        scope: Option<SavedFilterScope>,
    ) -> AppResult<Vec<SavedFilter>> {
        self.services
            .identity
            .ui_settings
            .list_saved_filters(&actor.id, scope)
            .await
    }

    /// Saves a new named filter for the caller. Making it the default replaces
    /// the scope's previous default.
    pub async fn create_my_saved_filter(
        &self,
        actor: &User,
        mut draft: SavedFilterDraft,
    ) -> AppResult<SavedFilter> {
        draft.name = validate_saved_filter_name(&draft.name)?;
        validate_saved_filter_conditions(&draft.conditions)?;
        if let Some(view) = draft.view.as_ref() {
            validate_saved_filter_view(view)?;
        }
        let repository = &self.services.identity.ui_settings;
        let count = repository
            .count_saved_filters(&actor.id, draft.scope)
            .await?;
        if count >= MAX_SAVED_FILTERS_PER_SCOPE {
            return Err(AppError::validation_refused_with_count(
                crate::SettingsReason::SavedFilterLimitReached,
                format!("a scope holds at most {MAX_SAVED_FILTERS_PER_SCOPE} saved filters"),
                i64::try_from(count).unwrap_or(i64::MAX),
            ));
        }
        repository.create_saved_filter(&actor.id, draft).await
    }

    /// Renames a saved filter or replaces its conditions or view.
    pub async fn update_my_saved_filter(
        &self,
        actor: &User,
        id: &str,
        mut update: SavedFilterUpdate,
    ) -> AppResult<SavedFilter> {
        if let Some(name) = update.name.as_deref() {
            update.name = Some(validate_saved_filter_name(name)?);
        }
        if let Some(conditions) = update.conditions.as_ref() {
            validate_saved_filter_conditions(conditions)?;
        }
        if let Some(Some(view)) = update.view.as_ref() {
            validate_saved_filter_view(view)?;
        }
        self.services
            .identity
            .ui_settings
            .update_saved_filter(&actor.id, id, update)
            .await?
            .ok_or_else(saved_filter_not_found)
    }

    pub async fn delete_my_saved_filter(&self, actor: &User, id: &str) -> AppResult<()> {
        let deleted = self
            .services
            .identity
            .ui_settings
            .delete_saved_filter(&actor.id, id)
            .await?;
        if deleted {
            Ok(())
        } else {
            Err(saved_filter_not_found())
        }
    }

    /// Makes one of the caller's saved filters, saved on any scope, the
    /// default of `scope`, or clears that default when `id` is `None`.
    pub async fn set_my_default_saved_filter(
        &self,
        actor: &User,
        scope: SavedFilterScope,
        id: Option<&str>,
    ) -> AppResult<()> {
        let applied = self
            .services
            .identity
            .ui_settings
            .set_default_saved_filter(&actor.id, scope, id)
            .await?;
        if applied {
            Ok(())
        } else {
            Err(saved_filter_not_found())
        }
    }
}

fn saved_filter_not_found() -> AppError {
    AppError::not_found_reason(crate::SettingsReason::SavedFilterNotFound, "saved filter")
}

fn validate_saved_filter_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::validation_refused(
            crate::SettingsReason::SavedFilterNameRequired,
            "a saved filter needs a name",
        ));
    }
    if name.chars().count() > MAX_SAVED_FILTER_NAME_CHARS {
        return Err(AppError::validation_refused(
            crate::SettingsReason::SavedFilterNameTooLong,
            format!("saved filter names are at most {MAX_SAVED_FILTER_NAME_CHARS} characters"),
        ));
    }
    Ok(name.to_string())
}

fn validate_saved_filter_conditions(conditions: &serde_json::Value) -> AppResult<()> {
    validate_saved_filter_object(conditions, MAX_SAVED_FILTER_CONDITIONS_BYTES)
}

fn validate_saved_filter_view(view: &serde_json::Value) -> AppResult<()> {
    validate_saved_filter_object(view, MAX_SAVED_FILTER_VIEW_BYTES)
}

fn validate_saved_filter_object(value: &serde_json::Value, max_bytes: usize) -> AppResult<()> {
    if !value.is_object() {
        return Err(AppError::validation_refused(
            crate::SettingsReason::SavedFilterInvalid,
            "saved filter conditions and views must be JSON objects",
        ));
    }
    if value.to_string().len() > max_bytes {
        return Err(AppError::validation_refused(
            crate::SettingsReason::SavedFilterTooLarge,
            format!("saved filter data is limited to {max_bytes} bytes"),
        ));
    }
    Ok(())
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_bounded() {
        assert_eq!(
            validate_saved_filter_name("  Late night  ").unwrap(),
            "Late night"
        );
        assert_eq!(
            validate_saved_filter_name("   ")
                .unwrap_err()
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::SavedFilterNameRequired)
        );
        let long = "n".repeat(MAX_SAVED_FILTER_NAME_CHARS + 1);
        assert_eq!(
            validate_saved_filter_name(&long)
                .unwrap_err()
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::SavedFilterNameTooLong)
        );
        let at_limit = "é".repeat(MAX_SAVED_FILTER_NAME_CHARS);
        assert!(validate_saved_filter_name(&at_limit).is_ok());
    }

    #[test]
    fn data_must_be_a_bounded_object() {
        assert!(validate_saved_filter_conditions(&serde_json::json!({"tags": ["x"]})).is_ok());
        assert_eq!(
            validate_saved_filter_conditions(&serde_json::json!(["x"]))
                .unwrap_err()
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::SavedFilterInvalid)
        );
        let big = serde_json::json!({ "q": "x".repeat(MAX_SAVED_FILTER_VIEW_BYTES) });
        assert!(validate_saved_filter_conditions(&big).is_ok());
        assert_eq!(
            validate_saved_filter_view(&big)
                .unwrap_err()
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::SavedFilterTooLarge)
        );
    }
}
