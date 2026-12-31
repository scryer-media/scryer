use std::collections::HashSet;

use crate::{
    AppError, AppResult, AppUseCase, UiCatalogViewUpdate, UiDashboardBreakpoint, UiDashboardLayout,
    UiSettings, UiSettingsFacet, UiSettingsUpdate, UiTableColumnSetting, UiTableViewMode,
    UiTourOutcome,
};
use scryer_domain::User;

/// Columns every catalog table offers. Ids outside these lists are rejected on
/// save and dropped on read, so a column removed in a later version cannot
/// block saving the rest of the settings.
const CATALOG_TABLE_COLUMNS: &[&str] = &[
    "library",
    "monitored",
    "quality",
    "profile",
    "episodes",
    "size",
    "added",
    "year",
    "runtime",
    "status",
    "root",
    "popularity",
    "resolution",
    "hdr",
    "audioCodec",
    "ratingScryer",
    "ratingImdb",
    "ratingRottenTomatoes",
    "ratingPopcornmeter",
    "ratingMetacritic",
    "ratingMetacriticUser",
    "ratingLetterboxd",
    "ratingTmdb",
    "ratingTrakt",
    "ratingMyanimelist",
    "ratingAnilist",
    "ratingAnidb",
    "ratingMdblist",
    "actions",
];
const COMPACT_TABLE_FIXED_COLUMNS: &[&str] = &["select", "name"];
const POSTER_TABLE_FIXED_COLUMNS: &[&str] = &["poster", "name"];
/// Sort keys the catalog offers besides its columns.
const CATALOG_SORT_ONLY_KEYS: &[&str] = &["name"];

/// Longest interface language code accepted, e.g. `zh-HK` or `pt-BR`.
const MAX_LANGUAGE_CODE_LEN: usize = 16;

/// Widest dashboard grid a layout may declare.
const MAX_DASHBOARD_COLUMNS: i32 = 24;
/// Most panels one dashboard layout may place.
const MAX_DASHBOARD_ITEMS: usize = 64;
/// Longest dashboard panel id accepted.
const MAX_DASHBOARD_PANEL_ID_LEN: usize = 64;
/// Largest serialized size of one dashboard panel's settings object.
const MAX_DASHBOARD_PANEL_SETTINGS_BYTES: usize = 2048;

/// Longest guided tour id accepted, e.g. `onboarding` or `release-0.23.0`.
const MAX_TOUR_ID_LEN: usize = 64;
/// Most tours one progress update may record.
const MAX_TOURS_PER_UPDATE: usize = 32;

impl AppUseCase {
    pub async fn get_my_ui_settings(&self, actor: &User) -> AppResult<UiSettings> {
        let settings = self
            .services
            .identity
            .ui_settings
            .get_by_user_id(&actor.id)
            .await?
            .unwrap_or_else(|| UiSettings::defaults_for_user(actor.id.clone()));
        Ok(without_unknown_table_columns(settings))
    }

    pub async fn set_my_ui_settings(
        &self,
        actor: &User,
        input: UiSettingsUpdate,
    ) -> AppResult<UiSettings> {
        let input = validate_ui_settings_update(input)?;
        self.ensure_adult_opt_in_allowed(actor, input.discovery_show_adult)
            .await?;
        let settings = self
            .services
            .identity
            .ui_settings
            .upsert(&actor.id, input)
            .await?;
        Ok(without_unknown_table_columns(settings))
    }

    /// Saves the catalog layout the caller chose on one device class for one facet.
    pub async fn set_my_catalog_view(
        &self,
        actor: &User,
        mut update: UiCatalogViewUpdate,
    ) -> AppResult<UiSettings> {
        if let Some(columns) = update.columns.as_mut() {
            if columns.iter().any(|column| {
                column.device_class != update.device_class || column.facet != update.facet
            }) {
                return Err(AppError::validation_refused(
                    crate::SettingsReason::CatalogViewColumnsInvalid,
                    "catalog view columns must match the saved device class and facet",
                ));
            }
            validate_table_columns(columns)?;
        }
        if let Some(sort) = update.sort.as_ref() {
            validate_catalog_sort_key(&sort.key)?;
        }
        let settings = self
            .services
            .identity
            .ui_settings
            .set_catalog_view(&actor.id, update)
            .await?;
        Ok(without_unknown_table_columns(settings))
    }

    /// Replaces the caller's dashboard layout for one breakpoint. Panel ids are
    /// opaque here: the web owns the panel registry.
    pub async fn set_my_dashboard_layout(
        &self,
        actor: &User,
        layout: UiDashboardLayout,
    ) -> AppResult<UiSettings> {
        validate_dashboard_layout(&layout)?;
        let settings = self
            .services
            .identity
            .ui_settings
            .set_dashboard_layout(&actor.id, layout)
            .await?;
        Ok(without_unknown_table_columns(settings))
    }

    /// Forgets the caller's dashboard layout for one breakpoint, or for every
    /// breakpoint when `breakpoint` is `None`, so the web falls back to its default.
    pub async fn reset_my_dashboard_layout(
        &self,
        actor: &User,
        breakpoint: Option<UiDashboardBreakpoint>,
    ) -> AppResult<UiSettings> {
        let settings = self
            .services
            .identity
            .ui_settings
            .reset_dashboard_layouts(&actor.id, breakpoint)
            .await?
            .unwrap_or_else(|| UiSettings::defaults_for_user(actor.id.clone()));
        Ok(without_unknown_table_columns(settings))
    }

    /// Records that the caller finished or skipped the named guided tours, so
    /// the web does not offer them again.
    pub async fn record_my_ui_tours(
        &self,
        actor: &User,
        tour_ids: Vec<String>,
        outcome: UiTourOutcome,
    ) -> AppResult<UiSettings> {
        let tour_ids = validate_tour_ids(tour_ids)?;
        let settings = self
            .services
            .identity
            .ui_settings
            .record_tours(&actor.id, &tour_ids, outcome)
            .await?;
        Ok(without_unknown_table_columns(settings))
    }
}

/// Trims, de-duplicates and checks tour ids. Tour ids are opaque here: the web
/// owns the tour registry.
fn validate_tour_ids(tour_ids: Vec<String>) -> AppResult<Vec<String>> {
    let mut seen = HashSet::new();
    let mut accepted = Vec::with_capacity(tour_ids.len());
    for tour_id in tour_ids {
        let tour_id = tour_id.trim().to_string();
        if tour_id.is_empty()
            || tour_id.len() > MAX_TOUR_ID_LEN
            || !tour_id.starts_with(|ch: char| ch.is_ascii_lowercase() || ch.is_ascii_digit())
            || !tour_id.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'.'
            })
        {
            return Err(AppError::validation_refused(
                crate::SettingsReason::UiTourIdInvalid,
                format!(
                    "tour ids must be 1 to {MAX_TOUR_ID_LEN} lowercase letters, digits, dots or hyphens"
                ),
            ));
        }
        if seen.insert(tour_id.clone()) {
            accepted.push(tour_id);
        }
    }
    if accepted.is_empty() || accepted.len() > MAX_TOURS_PER_UPDATE {
        return Err(AppError::validation_refused(
            crate::SettingsReason::UiTourCountOutOfRange,
            format!("a tour progress update must name 1 to {MAX_TOURS_PER_UPDATE} tours"),
        ));
    }
    Ok(accepted)
}

fn validate_dashboard_layout(layout: &UiDashboardLayout) -> AppResult<()> {
    if !(1..=MAX_DASHBOARD_COLUMNS).contains(&layout.columns) {
        return Err(AppError::validation_refused(
            crate::SettingsReason::DashboardLayoutColumnsOutOfRange,
            format!("dashboard layout columns must be between 1 and {MAX_DASHBOARD_COLUMNS}"),
        ));
    }
    if layout.items.len() > MAX_DASHBOARD_ITEMS {
        return Err(AppError::validation_refused(
            crate::SettingsReason::DashboardLayoutTooManyItems,
            format!("a dashboard layout may hold at most {MAX_DASHBOARD_ITEMS} panels"),
        ));
    }
    let mut seen = HashSet::new();
    for item in &layout.items {
        let panel_id = item.panel_id.as_str();
        if panel_id.is_empty()
            || panel_id.len() > MAX_DASHBOARD_PANEL_ID_LEN
            || !panel_id
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(AppError::validation_refused(
                crate::SettingsReason::DashboardPanelIdInvalid,
                format!(
                    "dashboard panel ids must be 1 to {MAX_DASHBOARD_PANEL_ID_LEN} lowercase letters, digits or hyphens"
                ),
            ));
        }
        if !seen.insert(panel_id) {
            return Err(AppError::validation_refused(
                crate::SettingsReason::DashboardPanelIdDuplicated,
                format!("dashboard panel {panel_id:?} appears more than once"),
            ));
        }
        if item.x < 0 || item.y < 0 {
            return Err(AppError::validation_refused(
                crate::SettingsReason::DashboardItemPositionOutOfRange,
                format!("dashboard panel {panel_id:?} must not start at a negative position"),
            ));
        }
        if item.w < 1 || item.h < 1 {
            return Err(AppError::validation_refused(
                crate::SettingsReason::DashboardItemSizeOutOfRange,
                format!("dashboard panel {panel_id:?} must be at least one cell wide and tall"),
            ));
        }
        if i64::from(item.x) + i64::from(item.w) > i64::from(layout.columns) {
            return Err(AppError::validation_refused(
                crate::SettingsReason::DashboardItemExceedsColumns,
                format!(
                    "dashboard panel {panel_id:?} extends past column {}",
                    layout.columns
                ),
            ));
        }
        if let Some(panel_settings) = item.settings.as_ref() {
            validate_dashboard_panel_settings(panel_id, panel_settings)?;
        }
    }
    Ok(())
}

/// Accepts a panel's settings when they are a JSON object whose serialized
/// form fits [`MAX_DASHBOARD_PANEL_SETTINGS_BYTES`]. What the keys mean is the
/// web's concern.
fn validate_dashboard_panel_settings(
    panel_id: &str,
    panel_settings: &serde_json::Value,
) -> AppResult<()> {
    let fits = panel_settings.is_object()
        && scryer_codec::json::to_vec(panel_settings)
            .is_ok_and(|serialized| serialized.len() <= MAX_DASHBOARD_PANEL_SETTINGS_BYTES);
    if fits {
        return Ok(());
    }
    Err(AppError::validation_refused_with_facts(
        crate::SettingsReason::DashboardPanelSettingsInvalid,
        format!(
            "dashboard panel {panel_id:?} settings must be a JSON object of at most {MAX_DASHBOARD_PANEL_SETTINGS_BYTES} bytes"
        ),
        vec![
            crate::RefusalFact::new("panelId", panel_id),
            crate::RefusalFact::new("maxBytes", MAX_DASHBOARD_PANEL_SETTINGS_BYTES.to_string()),
        ],
    ))
}

fn validate_ui_settings_update(mut input: UiSettingsUpdate) -> AppResult<UiSettingsUpdate> {
    input.highlight_color = normalize_optional_hex_color(input.highlight_color, "highlightColor")?;
    input.secondary_color = normalize_optional_hex_color(input.secondary_color, "secondaryColor")?;
    if let Some(language) = input.language.take() {
        input.language = Some(normalize_optional_language(language)?);
    }
    if let Some(columns) = input.table_columns.as_mut() {
        validate_table_columns(columns)?;
    }
    input.hidden_facets = normalize_hidden_facets(&input.hidden_facets);
    if input.hidden_facets.len() >= UiSettingsFacet::ALL.len() {
        return Err(AppError::validation_refused(
            crate::SettingsReason::UiAllFacetsHidden,
            "at least one facet must stay visible",
        ));
    }
    Ok(input)
}

/// Hidden facets in registry order without duplicates.
fn normalize_hidden_facets(facets: &[UiSettingsFacet]) -> Vec<UiSettingsFacet> {
    UiSettingsFacet::ALL
        .into_iter()
        .filter(|facet| facets.contains(facet))
        .collect()
}

/// Accepts a short language code (letters, digits and hyphens) and clears the
/// preference when it is blank. Whether the interface has that translation is
/// the client's concern: it falls back when it does not.
fn normalize_optional_language(value: Option<String>) -> AppResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.len() > MAX_LANGUAGE_CODE_LEN
        || !value.starts_with(|ch: char| ch.is_ascii_alphabetic())
        || !value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    {
        return Err(AppError::validation_refused(
            crate::SettingsReason::LanguageOutOfRange,
            format!(
                "language must be a language code of at most {MAX_LANGUAGE_CODE_LEN} letters, digits or hyphens"
            ),
        ));
    }
    Ok(Some(value.to_string()))
}

fn normalize_optional_hex_color(
    value: Option<String>,
    field_name: &str,
) -> AppResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.len() != 7
        || !value.starts_with('#')
        || !value[1..].chars().all(|ch| ch.is_ascii_hexdigit())
    {
        return Err(AppError::validation_refused(
            crate::SettingsReason::MustRrggbbHexColor,
            format!("{field_name} must be a #RRGGBB hex color"),
        ));
    }
    Ok(Some(value.to_ascii_lowercase()))
}

fn validate_table_columns(columns: &mut [UiTableColumnSetting]) -> AppResult<()> {
    let mut seen = HashSet::new();
    for column in columns.iter() {
        validate_table_column(column)?;
        let key = (
            column.device_class,
            column.facet,
            column.table_view_mode,
            column.column_id.as_str(),
        );
        if !seen.insert(key) {
            return Err(AppError::validation_refused(
                crate::SettingsReason::UiTableColumnSettingColumnDuplicated,
                format!(
                    "duplicate UI table column setting for {} {} {} column {}",
                    column.device_class.as_str(),
                    column.facet.as_str(),
                    column.table_view_mode.as_str(),
                    column.column_id
                ),
            ));
        }
        if column.column_order < 0 {
            return Err(AppError::validation_refused(
                crate::SettingsReason::TableColumnOrderOutOfRange,
                "table column order must be greater than or equal to 0",
            ));
        }
    }

    columns.sort_by(|left, right| {
        left.device_class
            .as_str()
            .cmp(right.device_class.as_str())
            .then_with(|| left.facet.as_str().cmp(right.facet.as_str()))
            .then_with(|| {
                left.table_view_mode
                    .as_str()
                    .cmp(right.table_view_mode.as_str())
            })
            .then_with(|| left.column_order.cmp(&right.column_order))
            .then_with(|| left.column_id.cmp(&right.column_id))
    });

    Ok(())
}

fn is_known_table_column(column: &UiTableColumnSetting) -> bool {
    let fixed_columns = match column.table_view_mode {
        UiTableViewMode::Compact => COMPACT_TABLE_FIXED_COLUMNS,
        UiTableViewMode::PosterTable => POSTER_TABLE_FIXED_COLUMNS,
    };
    let column_id = column.column_id.as_str();
    fixed_columns.contains(&column_id) || CATALOG_TABLE_COLUMNS.contains(&column_id)
}

fn validate_table_column(column: &UiTableColumnSetting) -> AppResult<()> {
    if !is_known_table_column(column) {
        return Err(AppError::validation_refused(
            crate::SettingsReason::TableColumnUnsupported,
            format!(
                "unsupported {} table column {:?}",
                column.table_view_mode.as_str(),
                column.column_id
            ),
        ));
    }
    if column.facet == UiSettingsFacet::Movies && column.column_id == "episodes" {
        return Err(AppError::validation_refused(
            crate::SettingsReason::MoviesTableSettingsCannotIncludeEpisodesColumn,
            "movies table settings cannot include the episodes column",
        ));
    }
    Ok(())
}

fn validate_catalog_sort_key(key: &str) -> AppResult<()> {
    if CATALOG_SORT_ONLY_KEYS.contains(&key)
        || (CATALOG_TABLE_COLUMNS.contains(&key) && key != "actions")
    {
        return Ok(());
    }
    Err(AppError::validation_refused(
        crate::SettingsReason::CatalogSortKeyUnsupported,
        format!("unsupported catalog sort key {key:?}"),
    ))
}

fn without_unknown_table_columns(mut settings: UiSettings) -> UiSettings {
    settings.table_columns.retain(is_known_table_column);
    settings
}

#[cfg(all(test, unit_test_group = "9"))]
mod catalog_sort_key_tests {
    use super::validate_catalog_sort_key;

    #[test]
    fn catalog_sort_keys_are_the_title_name_and_the_sortable_columns() {
        for key in ["name", "size", "added", "ratingImdb"] {
            assert!(validate_catalog_sort_key(key).is_ok(), "{key}");
        }
        for key in ["actions", "select", "poster", "NAME", "", "popularity "] {
            assert_eq!(
                validate_catalog_sort_key(key)
                    .expect_err(key)
                    .validation_reason()
                    .and_then(crate::SettingsReason::parse),
                Some(crate::SettingsReason::CatalogSortKeyUnsupported),
                "{key}"
            );
        }
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tour_id_tests {
    use super::{MAX_TOURS_PER_UPDATE, validate_tour_ids};
    use crate::{AppError, SettingsReason};

    fn reason(error: AppError) -> Option<SettingsReason> {
        error.validation_reason().and_then(SettingsReason::parse)
    }

    #[test]
    fn tour_ids_are_trimmed_and_deduplicated_in_order() {
        let accepted = validate_tour_ids(vec![
            " onboarding ".into(),
            "release-0.23.0".into(),
            "onboarding".into(),
        ])
        .expect("valid tour ids");
        assert_eq!(accepted, vec!["onboarding", "release-0.23.0"]);
    }

    #[test]
    fn malformed_tour_ids_are_refused_with_a_reason() {
        for tour_id in ["", "Onboarding", "-leading", "has space", &"a".repeat(65)] {
            let error = validate_tour_ids(vec![tour_id.to_string()]).expect_err(tour_id);
            assert_eq!(
                reason(error),
                Some(SettingsReason::UiTourIdInvalid),
                "{tour_id:?}"
            );
        }
    }

    #[test]
    fn an_update_names_between_one_and_the_most_tours() {
        let error = validate_tour_ids(Vec::new()).expect_err("no tours");
        assert_eq!(reason(error), Some(SettingsReason::UiTourCountOutOfRange));
        let too_many = (0..=MAX_TOURS_PER_UPDATE)
            .map(|index| format!("tour-{index}"))
            .collect();
        let error = validate_tour_ids(too_many).expect_err("too many tours");
        assert_eq!(reason(error), Some(SettingsReason::UiTourCountOutOfRange));
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod hidden_facet_tests {
    use super::{UiSettingsFacet, normalize_hidden_facets, validate_ui_settings_update};
    use crate::{UiSettings, UiSettingsUpdate};

    fn update_hiding(facets: Vec<UiSettingsFacet>) -> UiSettingsUpdate {
        let defaults = UiSettings::defaults_for_user("user-1");
        UiSettingsUpdate {
            theme: defaults.theme,
            palette: defaults.palette,
            style: defaults.style,
            date_time_format: defaults.date_time_format,
            highlight_color: None,
            secondary_color: None,
            high_contrast_mode: false,
            reduce_motion: false,
            hide_sponsor_button: false,
            discovery_grid_hide_owned: true,
            discovery_grid_hide_requested: false,
            discovery_hide_watched: true,
            discovery_show_adult: crate::AdultOptIn::default(),
            restore_last_catalog_filters: true,
            density: defaults.density,
            sidebar_mode: defaults.sidebar_mode,
            default_landing_view: defaults.default_landing_view,
            hidden_facets: facets,
            language: None,
            table_columns: None,
        }
    }

    #[test]
    fn hidden_facets_are_kept_in_registry_order_without_duplicates() {
        assert_eq!(
            normalize_hidden_facets(&[
                UiSettingsFacet::Anime,
                UiSettingsFacet::Movies,
                UiSettingsFacet::Anime,
            ]),
            vec![UiSettingsFacet::Movies, UiSettingsFacet::Anime]
        );
        let accepted = validate_ui_settings_update(update_hiding(vec![
            UiSettingsFacet::Anime,
            UiSettingsFacet::Anime,
        ]))
        .expect("one hidden facet");
        assert_eq!(accepted.hidden_facets, vec![UiSettingsFacet::Anime]);
        let accepted = validate_ui_settings_update(update_hiding(Vec::new())).expect("none hidden");
        assert!(accepted.hidden_facets.is_empty());
    }

    #[test]
    fn hiding_every_facet_is_refused_with_a_reason() {
        let error = validate_ui_settings_update(update_hiding(vec![
            UiSettingsFacet::Series,
            UiSettingsFacet::Anime,
            UiSettingsFacet::Movies,
        ]))
        .expect_err("every facet hidden");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SettingsReason::parse),
            Some(crate::SettingsReason::UiAllFacetsHidden)
        );
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod dashboard_layout_tests {
    use super::{MAX_DASHBOARD_PANEL_SETTINGS_BYTES, validate_dashboard_layout};
    use crate::{
        AppError, RefusalFact, SettingsReason, UiDashboardBreakpoint, UiDashboardLayout,
        UiDashboardLayoutItem,
    };

    fn layout_with(settings: Option<serde_json::Value>) -> UiDashboardLayout {
        UiDashboardLayout {
            breakpoint: UiDashboardBreakpoint::Lg,
            columns: 12,
            items: vec![UiDashboardLayoutItem {
                panel_id: "lifecycle-upcoming--a1b2c3".into(),
                x: 0,
                y: 0,
                w: 4,
                h: 3,
                settings,
            }],
        }
    }

    fn reason(error: &AppError) -> Option<SettingsReason> {
        error.validation_reason().and_then(SettingsReason::parse)
    }

    #[test]
    fn panels_without_settings_or_with_an_object_are_accepted() {
        validate_dashboard_layout(&layout_with(None)).expect("no settings");
        validate_dashboard_layout(&layout_with(Some(serde_json::json!({
            "actions": ["delete_files"],
            "name": "Soon"
        }))))
        .expect("object settings");
    }

    #[test]
    fn non_object_panel_settings_are_refused_with_a_reason() {
        for value in [
            serde_json::json!(null),
            serde_json::json!("text"),
            serde_json::json!(3),
            serde_json::json!(["delete_files"]),
        ] {
            let error = validate_dashboard_layout(&layout_with(Some(value.clone())))
                .expect_err("non-object settings");
            assert_eq!(
                reason(&error),
                Some(SettingsReason::DashboardPanelSettingsInvalid),
                "{value}"
            );
        }
    }

    #[test]
    fn oversized_panel_settings_are_refused_with_the_limit_as_a_fact() {
        let fits =
            serde_json::json!({ "name": "x".repeat(MAX_DASHBOARD_PANEL_SETTINGS_BYTES - 11) });
        assert_eq!(
            serde_json::to_vec(&fits).unwrap().len(),
            MAX_DASHBOARD_PANEL_SETTINGS_BYTES
        );
        validate_dashboard_layout(&layout_with(Some(fits))).expect("settings at the limit");

        let oversized =
            serde_json::json!({ "name": "x".repeat(MAX_DASHBOARD_PANEL_SETTINGS_BYTES - 10) });
        let error =
            validate_dashboard_layout(&layout_with(Some(oversized))).expect_err("oversized");
        assert_eq!(
            reason(&error),
            Some(SettingsReason::DashboardPanelSettingsInvalid)
        );
        assert!(error.refusal_facts().contains(&RefusalFact::new(
            "maxBytes",
            MAX_DASHBOARD_PANEL_SETTINGS_BYTES.to_string()
        )));
    }
}
