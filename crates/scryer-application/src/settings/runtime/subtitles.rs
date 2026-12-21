const SUBTITLES_ENABLED_KEY: &str = "subtitles.enabled";
const SUBTITLES_AUTO_DOWNLOAD_ON_IMPORT_KEY: &str = "subtitles.auto_download_on_import";
const SUBTITLES_MINIMUM_SCORE_SERIES_KEY: &str = "subtitles.minimum_score_series";
const SUBTITLES_MINIMUM_SCORE_MOVIE_KEY: &str = "subtitles.minimum_score_movie";
const SUBTITLES_SEARCH_INTERVAL_HOURS_KEY: &str = "subtitles.search_interval_hours";
const SUBTITLES_INCLUDE_AI_TRANSLATED_KEY: &str = "subtitles.include_ai_translated";
const SUBTITLES_INCLUDE_MACHINE_TRANSLATED_KEY: &str = "subtitles.include_machine_translated";
const SUBTITLES_SYNC_ENABLED_KEY: &str = "subtitles.sync_enabled";
const SUBTITLES_SYNC_THRESHOLD_SERIES_KEY: &str = "subtitles.sync_threshold_series";
const SUBTITLES_SYNC_THRESHOLD_MOVIE_KEY: &str = "subtitles.sync_threshold_movie";
/// Every download is checked but those matched by the hash of the file they
/// are for. A threshold at or below the minimum score would skip everything
/// good enough to be downloaded.
const DEFAULT_SYNC_THRESHOLD_SERIES: i64 = 99;
const DEFAULT_SYNC_THRESHOLD_MOVIE: i64 = 98;
const SUBTITLES_SYNC_MAX_OFFSET_SECONDS_KEY: &str = "subtitles.sync_max_offset_seconds";
/// Whether image-based embedded tracks (PGS, VobSub) satisfy a wanted
/// language. On by default, as before the setting existed.
const SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY: &str =
    "subtitles.count_embedded_image_subtitles";
/// Whether a subtitle Scryer chose below a full match is searched again for
/// a clearly better one. On by default.
const SUBTITLES_UPGRADE_ENABLED_KEY: &str = "subtitles.upgrade_enabled";
/// For how many days after its download such a subtitle is searched again.
const SUBTITLES_UPGRADE_WINDOW_DAYS_KEY: &str = "subtitles.upgrade_window_days";
/// Whether a downloaded text subtitle goes through a plugin's cleanup rules
/// before it is written. Off by default.
const SUBTITLES_CLEAN_DOWNLOADED_KEY: &str = "subtitles.clean_downloaded_subtitles";
/// Whether text subtitles are made from image subtitles without an operator
/// asking. Off by default; with it off, generation is refused outright.
pub(crate) const SUBTITLES_OCR_ENABLED_KEY: &str = "subtitles.ocr_enabled";
/// Local time of day the nightly OCR run starts, `HH:MM`.
pub(crate) const SUBTITLES_OCR_BACKLOG_TIME_KEY: &str = "subtitles.ocr_backlog_time";
/// How many hours the nightly OCR run may work.
pub(crate) const SUBTITLES_OCR_BACKLOG_HOURS_KEY: &str = "subtitles.ocr_backlog_hours";
pub(crate) const DEFAULT_SUBTITLE_OCR_BACKLOG_TIME: &str = "01:00";
pub(crate) const DEFAULT_SUBTITLE_OCR_BACKLOG_HOURS: i32 = 5;
/// The longest nightly OCR run an operator can set.
pub(crate) const MAX_SUBTITLE_OCR_BACKLOG_HOURS: i32 = 24;
pub(crate) const DEFAULT_SUBTITLE_UPGRADE_WINDOW_DAYS: i32 = 7;
/// The longest upgrade window an operator can set.
pub(crate) const MAX_SUBTITLE_UPGRADE_WINDOW_DAYS: i32 = 30;
#[derive(Debug, Clone)]
pub struct SubtitleSettings {
    pub enabled: bool,
    pub languages: Vec<SubtitleLanguagePref>,
    pub auto_download_on_import: bool,
    pub minimum_score_series: i32,
    pub minimum_score_movie: i32,
    pub search_interval_hours: i32,
    pub include_ai_translated: bool,
    pub include_machine_translated: bool,
    pub sync_enabled: bool,
    pub sync_threshold_series: i32,
    pub sync_threshold_movie: i32,
    pub sync_max_offset_seconds: i32,
    pub count_embedded_image_subtitles: bool,
    /// Whether subtitles Scryer chose below a full match are searched again.
    pub upgrade_enabled: bool,
    /// Days after a download during which it is searched again.
    pub upgrade_window_days: i32,
    /// Whether downloaded and uploaded text subtitles are cleaned before
    /// they are written.
    pub clean_downloaded_subtitles: bool,
    /// Whether text subtitles are made from image subtitles automatically.
    pub ocr_enabled: bool,
    /// Local `HH:MM` the nightly OCR run starts.
    pub ocr_backlog_time: String,
    /// Hours the nightly OCR run may work, 1 to 24.
    pub ocr_backlog_hours: i32,
}
#[derive(Debug, Clone)]
pub struct UpdateSubtitleSettings {
    pub enabled: bool,
    pub languages: Vec<SubtitleLanguagePref>,
    /// Positions in `languages` that a client sent with only the old
    /// hearing-impaired flag, set false, and so arrive as Exclude. Such a
    /// language keeps a stored Accept for the same code and forced choice,
    /// so that a client from before Accept existed, saving what it read,
    /// changes nothing.
    pub legacy_exclude_positions: Vec<usize>,
    pub auto_download_on_import: bool,
    pub minimum_score_series: i32,
    pub minimum_score_movie: i32,
    pub search_interval_hours: i32,
    pub include_ai_translated: bool,
    pub include_machine_translated: bool,
    pub sync_enabled: bool,
    pub sync_threshold_series: i32,
    pub sync_threshold_movie: i32,
    pub sync_max_offset_seconds: i32,
    /// `None` keeps the saved value, for clients that predate the setting.
    pub count_embedded_image_subtitles: Option<bool>,
    /// `None` keeps the saved value.
    pub upgrade_enabled: Option<bool>,
    /// `None` keeps the saved value; otherwise 1 to 30.
    pub upgrade_window_days: Option<i32>,
    /// `None` keeps the saved value.
    pub clean_downloaded_subtitles: Option<bool>,
    /// `None` keeps the saved value.
    pub ocr_enabled: Option<bool>,
    /// `None` keeps the saved value; otherwise a 24-hour `HH:MM`.
    pub ocr_backlog_time: Option<String>,
    /// `None` keeps the saved value; otherwise 1 to 24.
    pub ocr_backlog_hours: Option<i32>,
}
pub(crate) fn normalize_subtitle_languages(
    languages: Vec<SubtitleLanguagePref>,
) -> Vec<SubtitleLanguagePref> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::with_capacity(languages.len());

    for language in languages {
        let Some(code) = normalize_subtitle_language_code(&language.code) else {
            continue;
        };
        let key = format!(
            "{}:{:?}:{}",
            code, language.hearing_impaired, language.forced
        );
        if seen.insert(key) {
            normalized.push(SubtitleLanguagePref {
                code,
                hearing_impaired: language.hearing_impaired,
                forced: language.forced,
            });
        }
    }

    // Accept covers both kinds, so an Exclude or Require entry beside an
    // Accept entry for the same language and kind adds nothing.
    let accepted = normalized
        .iter()
        .filter(|language| language.hearing_impaired == SubtitleHearingImpaired::Accept)
        .map(|language| (language.code.clone(), language.forced))
        .collect::<HashSet<_>>();
    normalized.retain(|language| {
        language.hearing_impaired == SubtitleHearingImpaired::Accept
            || !accepted.contains(&(language.code.clone(), language.forced))
    });
    normalized
}
/// A 24-hour `HH:MM` local time, zero-padded.
fn normalize_ocr_backlog_time(value: &str) -> AppResult<String> {
    let (hour, minute) =
        crate::scripts::schedule::parse_local_time_of_day(value).map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_OCR_BACKLOG_TIME_INVALID,
                "the nightly OCR start time must be a time between 00:00 and 23:59",
            )
        })?;
    Ok(format!("{hour:02}:{minute:02}"))
}
impl AppUseCase {
    async fn load_subtitle_settings(&self) -> AppResult<SubtitleSettings> {
        Ok(SubtitleSettings {
            enabled: self
                .read_setting_bool_value(SUBTITLES_ENABLED_KEY, None)
                .await?
                .unwrap_or(false),
            // The default language profile's languages, whatever their
            // audio conditions: the list released clients read and send.
            languages: self.default_subtitle_profile().await?.languages(),
            auto_download_on_import: self
                .read_setting_bool_value(SUBTITLES_AUTO_DOWNLOAD_ON_IMPORT_KEY, None)
                .await?
                .unwrap_or(false),
            minimum_score_series: self
                .read_setting_i64_value(SUBTITLES_MINIMUM_SCORE_SERIES_KEY, None)
                .await?
                .and_then(|value| i32::try_from(value).ok())
                .filter(|value| (0..=100).contains(value))
                .unwrap_or(90),
            minimum_score_movie: self
                .read_setting_i64_value(SUBTITLES_MINIMUM_SCORE_MOVIE_KEY, None)
                .await?
                .and_then(|value| i32::try_from(value).ok())
                .filter(|value| (0..=100).contains(value))
                .unwrap_or(70),
            search_interval_hours: self
                .read_setting_i64_value(SUBTITLES_SEARCH_INTERVAL_HOURS_KEY, None)
                .await?
                .unwrap_or(6) as i32,
            include_ai_translated: self
                .read_setting_bool_value(SUBTITLES_INCLUDE_AI_TRANSLATED_KEY, None)
                .await?
                .unwrap_or(false),
            include_machine_translated: self
                .read_setting_bool_value(SUBTITLES_INCLUDE_MACHINE_TRANSLATED_KEY, None)
                .await?
                .unwrap_or(false),
            sync_enabled: self
                .read_setting_bool_value(SUBTITLES_SYNC_ENABLED_KEY, None)
                .await?
                .unwrap_or(true),
            sync_threshold_series: self
                .read_setting_i64_value(SUBTITLES_SYNC_THRESHOLD_SERIES_KEY, None)
                .await?
                .unwrap_or(DEFAULT_SYNC_THRESHOLD_SERIES) as i32,
            sync_threshold_movie: self
                .read_setting_i64_value(SUBTITLES_SYNC_THRESHOLD_MOVIE_KEY, None)
                .await?
                .unwrap_or(DEFAULT_SYNC_THRESHOLD_MOVIE) as i32,
            sync_max_offset_seconds: self
                .read_setting_i64_value(SUBTITLES_SYNC_MAX_OFFSET_SECONDS_KEY, None)
                .await?
                .unwrap_or(60) as i32,
            count_embedded_image_subtitles: self
                .read_setting_bool_value(SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY, None)
                .await?
                .unwrap_or(true),
            upgrade_enabled: self
                .read_setting_bool_value(SUBTITLES_UPGRADE_ENABLED_KEY, None)
                .await?
                .unwrap_or(true),
            upgrade_window_days: self
                .read_setting_i64_value(SUBTITLES_UPGRADE_WINDOW_DAYS_KEY, None)
                .await?
                .and_then(|value| i32::try_from(value).ok())
                .filter(|value| (1..=MAX_SUBTITLE_UPGRADE_WINDOW_DAYS).contains(value))
                .unwrap_or(DEFAULT_SUBTITLE_UPGRADE_WINDOW_DAYS),
            clean_downloaded_subtitles: self.clean_downloaded_subtitles().await?,
            ocr_enabled: self.subtitle_ocr_enabled().await?,
            ocr_backlog_time: self.subtitle_ocr_backlog_time().await?,
            ocr_backlog_hours: self.subtitle_ocr_backlog_hours().await?,
        })
    }
}
impl AppUseCase {
    /// The profile every library uses until it names another.
    pub(crate) async fn default_subtitle_profile(
        &self,
    ) -> AppResult<crate::subtitles::profiles::SubtitleLanguageProfile> {
        use crate::subtitles::profiles::{
            DEFAULT_SUBTITLE_PROFILE_ID, SubtitleLanguageProfile, normalize_profile,
        };
        Ok(self
            .services
            .workflow
            .subtitle_wanted
            .get_subtitle_profile(DEFAULT_SUBTITLE_PROFILE_ID)
            .await?
            .map_or_else(SubtitleLanguageProfile::empty_default, normalize_profile))
    }

    /// Save `languages` as the default profile's list. A language kept from
    /// the list before keeps its audio condition, and the cutoff stays on
    /// the language it named. A language at one of `legacy_exclude_positions`
    /// keeps a stored Accept (see [`UpdateSubtitleSettings`]). Returns
    /// whether the profile changed.
    pub(crate) async fn save_default_subtitle_languages(
        &self,
        mut languages: Vec<SubtitleLanguagePref>,
        legacy_exclude_positions: &[usize],
    ) -> AppResult<bool> {
        use crate::subtitles::profiles::{
            SubtitleLanguageProfile, SubtitleProfileCutoff, SubtitleProfileItem, normalize_profile,
        };
        let current = self.default_subtitle_profile().await?;
        for &position in legacy_exclude_positions {
            let Some(language) = languages.get_mut(position) else {
                continue;
            };
            if language.hearing_impaired != SubtitleHearingImpaired::Exclude {
                continue;
            }
            let code = normalize_subtitle_language_code(&language.code);
            let accepted = current.items.iter().any(|item| {
                item.language.hearing_impaired == SubtitleHearingImpaired::Accept
                    && item.language.forced == language.forced
                    && Some(&item.language.code) == code.as_ref()
            });
            if accepted {
                language.hearing_impaired = SubtitleHearingImpaired::Accept;
            }
        }
        let languages = normalize_subtitle_languages(languages);
        if languages == current.languages() {
            return Ok(false);
        }
        let items = languages
            .into_iter()
            .map(|language| SubtitleProfileItem {
                audio: current
                    .items
                    .iter()
                    .find(|item| item.language == language)
                    .map(|item| item.audio)
                    .unwrap_or_default(),
                language,
            })
            .collect::<Vec<_>>();
        let cutoff = match current.cutoff {
            SubtitleProfileCutoff::Item(position) => current
                .items
                .get(position)
                .and_then(|named| {
                    items
                        .iter()
                        .position(|item| item.language == named.language)
                })
                .map_or(SubtitleProfileCutoff::None, SubtitleProfileCutoff::Item),
            cutoff => cutoff,
        };
        let profile = normalize_profile(SubtitleLanguageProfile {
            items,
            cutoff,
            ..current
        });
        self.services
            .workflow
            .subtitle_wanted
            .save_subtitle_profile(&profile)
            .await?;
        Ok(true)
    }

    pub(crate) async fn subtitle_settings(&self) -> AppResult<SubtitleSettings> {
        self.load_subtitle_settings().await
    }

    /// Whether downloaded text subtitles are cleaned before they are written.
    pub(crate) async fn clean_downloaded_subtitles(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(SUBTITLES_CLEAN_DOWNLOADED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// Whether image subtitle OCR is on.
    pub(crate) async fn subtitle_ocr_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(SUBTITLES_OCR_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// The local `HH:MM` the nightly OCR run starts; a stored value that does
    /// not parse reads as the default.
    pub(crate) async fn subtitle_ocr_backlog_time(&self) -> AppResult<String> {
        let stored = self
            .read_setting_string_value(SUBTITLES_OCR_BACKLOG_TIME_KEY, None)
            .await?;
        Ok(stored
            .as_deref()
            .and_then(|value| normalize_ocr_backlog_time(value).ok())
            .unwrap_or_else(|| DEFAULT_SUBTITLE_OCR_BACKLOG_TIME.to_string()))
    }

    /// Hours the nightly OCR run may work.
    pub(crate) async fn subtitle_ocr_backlog_hours(&self) -> AppResult<i32> {
        Ok(self
            .read_setting_i64_value(SUBTITLES_OCR_BACKLOG_HOURS_KEY, None)
            .await?
            .and_then(|value| i32::try_from(value).ok())
            .filter(|value| (1..=MAX_SUBTITLE_OCR_BACKLOG_HOURS).contains(value))
            .unwrap_or(DEFAULT_SUBTITLE_OCR_BACKLOG_HOURS))
    }

    /// The one setting the missing-subtitle list reads besides the profiles.
    pub(crate) async fn count_embedded_image_subtitles(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY, None)
            .await?
            .unwrap_or(true))
    }
}
impl AppUseCase {
    pub async fn get_subtitle_settings(&self, actor: &User) -> AppResult<SubtitleSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.load_subtitle_settings().await
    }
}
impl AppUseCase {
    pub async fn update_subtitle_settings(
        &self,
        actor: &User,
        input: UpdateSubtitleSettings,
    ) -> AppResult<SubtitleSettings> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;

        if input.search_interval_hours < 1 {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE,
                "subtitle search interval must be at least 1 hour".to_string(),
            ));
        }
        if !(0..=100).contains(&input.minimum_score_series)
            || !(0..=100).contains(&input.minimum_score_movie)
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE,
                "subtitle minimum score percentages must be between 0 and 100".to_string(),
            ));
        }
        if !(0..=100).contains(&input.sync_threshold_series)
            || !(0..=100).contains(&input.sync_threshold_movie)
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE,
                "subtitle sync threshold percentages must be between 0 and 100".to_string(),
            ));
        }
        if input
            .upgrade_window_days
            .is_some_and(|days| !(1..=MAX_SUBTITLE_UPGRADE_WINDOW_DAYS).contains(&days))
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE,
                "the subtitle upgrade window must be between 1 and 30 days".to_string(),
            ));
        }
        if input
            .ocr_backlog_hours
            .is_some_and(|hours| !(1..=MAX_SUBTITLE_OCR_BACKLOG_HOURS).contains(&hours))
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE,
                "the nightly OCR run must be between 1 and 24 hours".to_string(),
            ));
        }
        let ocr_backlog_time = input
            .ocr_backlog_time
            .as_deref()
            .map(normalize_ocr_backlog_time)
            .transpose()?;
        if input.sync_max_offset_seconds < 0 {
            return Err(AppError::validation_refused(
                crate::error_reasons::settings::SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE,
                "subtitle sync max offset cannot be negative".to_string(),
            ));
        }

        self.upsert_system_setting_json(
            SUBTITLES_ENABLED_KEY,
            &input.enabled,
            Some(actor.id.clone()),
        )
        .await?;
        let languages_changed = self
            .save_default_subtitle_languages(input.languages, &input.legacy_exclude_positions)
            .await?;
        let ocr_setting_changed = match input.ocr_enabled {
            Some(enabled) => self.subtitle_ocr_enabled().await? != enabled,
            None => false,
        };
        let image_setting_changed = match input.count_embedded_image_subtitles {
            Some(count) => {
                self.read_setting_bool_value(SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY, None)
                    .await?
                    .unwrap_or(true)
                    != count
            }
            None => false,
        };
        self.upsert_system_setting_json(
            SUBTITLES_AUTO_DOWNLOAD_ON_IMPORT_KEY,
            &input.auto_download_on_import,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_MINIMUM_SCORE_SERIES_KEY,
            &input.minimum_score_series,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_MINIMUM_SCORE_MOVIE_KEY,
            &input.minimum_score_movie,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_SEARCH_INTERVAL_HOURS_KEY,
            &input.search_interval_hours,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_INCLUDE_AI_TRANSLATED_KEY,
            &input.include_ai_translated,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_INCLUDE_MACHINE_TRANSLATED_KEY,
            &input.include_machine_translated,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_SYNC_ENABLED_KEY,
            &input.sync_enabled,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_SYNC_THRESHOLD_SERIES_KEY,
            &input.sync_threshold_series,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_SYNC_THRESHOLD_MOVIE_KEY,
            &input.sync_threshold_movie,
            Some(actor.id.clone()),
        )
        .await?;
        self.upsert_system_setting_json(
            SUBTITLES_SYNC_MAX_OFFSET_SECONDS_KEY,
            &input.sync_max_offset_seconds,
            Some(actor.id.clone()),
        )
        .await?;
        if let Some(count_embedded_image_subtitles) = input.count_embedded_image_subtitles {
            self.upsert_system_setting_json(
                SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY,
                &count_embedded_image_subtitles,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(upgrade_enabled) = input.upgrade_enabled {
            self.upsert_system_setting_json(
                SUBTITLES_UPGRADE_ENABLED_KEY,
                &upgrade_enabled,
                Some(actor.id.clone()),
            )
            .await?;
            // Off forgets what was being watched: turned on again, only
            // subtitles downloaded from then on are searched again.
            if !upgrade_enabled {
                self.services
                    .workflow
                    .subtitle_wanted
                    .clear_subtitle_upgrades()
                    .await?;
            }
        }
        if let Some(clean_downloaded_subtitles) = input.clean_downloaded_subtitles {
            self.upsert_system_setting_json(
                SUBTITLES_CLEAN_DOWNLOADED_KEY,
                &clean_downloaded_subtitles,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(ocr_enabled) = input.ocr_enabled {
            self.upsert_system_setting_json(
                SUBTITLES_OCR_ENABLED_KEY,
                &ocr_enabled,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(ocr_backlog_time) = ocr_backlog_time {
            self.upsert_system_setting_json(
                SUBTITLES_OCR_BACKLOG_TIME_KEY,
                &ocr_backlog_time,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(ocr_backlog_hours) = input.ocr_backlog_hours {
            self.upsert_system_setting_json(
                SUBTITLES_OCR_BACKLOG_HOURS_KEY,
                &ocr_backlog_hours,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(upgrade_window_days) = input.upgrade_window_days {
            self.upsert_system_setting_json(
                SUBTITLES_UPGRADE_WINDOW_DAYS_KEY,
                &upgrade_window_days,
                Some(actor.id.clone()),
            )
            .await?;
        }

        let changed_keys = vec![
            SUBTITLES_ENABLED_KEY.to_string(),
            SUBTITLES_AUTO_DOWNLOAD_ON_IMPORT_KEY.to_string(),
            SUBTITLES_MINIMUM_SCORE_SERIES_KEY.to_string(),
            SUBTITLES_MINIMUM_SCORE_MOVIE_KEY.to_string(),
            SUBTITLES_SEARCH_INTERVAL_HOURS_KEY.to_string(),
            SUBTITLES_INCLUDE_AI_TRANSLATED_KEY.to_string(),
            SUBTITLES_INCLUDE_MACHINE_TRANSLATED_KEY.to_string(),
            SUBTITLES_SYNC_ENABLED_KEY.to_string(),
            SUBTITLES_SYNC_THRESHOLD_SERIES_KEY.to_string(),
            SUBTITLES_SYNC_THRESHOLD_MOVIE_KEY.to_string(),
            SUBTITLES_SYNC_MAX_OFFSET_SECONDS_KEY.to_string(),
            SUBTITLES_COUNT_EMBEDDED_IMAGE_SUBTITLES_KEY.to_string(),
            SUBTITLES_UPGRADE_ENABLED_KEY.to_string(),
            SUBTITLES_UPGRADE_WINDOW_DAYS_KEY.to_string(),
            SUBTITLES_CLEAN_DOWNLOADED_KEY.to_string(),
            SUBTITLES_OCR_ENABLED_KEY.to_string(),
            SUBTITLES_OCR_BACKLOG_TIME_KEY.to_string(),
            SUBTITLES_OCR_BACKLOG_HOURS_KEY.to_string(),
        ];

        self.emit_configuration_changed_event(
            actor,
            "subtitle_settings",
            None,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        let _ = self
            .runtime
            .events
            .settings_changed_broadcast
            .send(changed_keys);
        // What every title misses follows the default profile, the image
        // setting and whether OCR serves it; it is worked out again off the
        // request path. OCR turned on marks what it can serve for the
        // nightly run; turned off, those marks are dropped.
        if languages_changed || image_setting_changed || ocr_setting_changed {
            self.request_subtitle_missing_rebuild(None).await;
        }
        self.load_subtitle_settings().await
    }
}
