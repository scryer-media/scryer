//! Subtitle language profiles: the ordered languages a title wants, with an
//! optional cutoff and a condition on the file's audio for each language.
//!
//! Every library uses the default profile unless it names another, and a
//! title uses its library's profile unless it names its own.

use serde::{Deserialize, Serialize};

use super::language::same_subtitle_language;
use super::wanted::{
    EmbeddedSubtitlePolicy, SubtitleLanguagePref, compute_missing_subtitles_from_streams,
};
use crate::{AppError, AppResult, AppUseCase, User};
use scryer_domain::SubtitleDownload;

/// The id of the profile every library uses until it names another. It is
/// never deleted.
pub const DEFAULT_SUBTITLE_PROFILE_ID: &str = "default";

/// The library that uses a profile whose deletion is refused.
pub const SUBTITLE_PROFILE_LIBRARY_NAME_FACT: &str = "libraryName";
/// The title that uses a profile whose deletion is refused.
pub const SUBTITLE_PROFILE_TITLE_NAME_FACT: &str = "titleName";

/// When a wanted language depends on the languages of the file's audio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleAudioCondition {
    /// Wanted whatever the audio is.
    #[default]
    Any,
    /// Not wanted when the file has audio in this language.
    SkipWhenAudioMatches,
    /// Wanted only when the file has audio in this language, as for forced
    /// subtitles. A file whose audio is not known yet does not want it.
    OnlyWhenAudioMatches,
}

/// One language of a profile. Stored as the language preference's own fields
/// plus `audio`, so a list saved before profiles reads as a profile with no
/// audio conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleProfileItem {
    #[serde(flatten)]
    pub language: SubtitleLanguagePref,
    #[serde(default)]
    pub audio: SubtitleAudioCondition,
}

impl From<SubtitleLanguagePref> for SubtitleProfileItem {
    fn from(language: SubtitleLanguagePref) -> Self {
        Self {
            language,
            audio: SubtitleAudioCondition::Any,
        }
    }
}

/// When a profile stops wanting its remaining languages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SubtitleProfileCutoff {
    /// Every language is wanted.
    #[default]
    None,
    /// Once any language of the profile is present, none is missing.
    Any,
    /// Once the language at this position is present, none is missing.
    Item(usize),
}

impl SubtitleProfileCutoff {
    /// The stored kind: `none`, `any` or `item`.
    pub fn kind(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Any => "any",
            Self::Item(_) => "item",
        }
    }

    /// The stored position, for `item` only.
    pub fn position(self) -> Option<i64> {
        match self {
            Self::Item(position) => i64::try_from(position).ok(),
            _ => None,
        }
    }

    /// Read back a stored kind and position. An unknown kind or a position
    /// that does not fit reads as no cutoff.
    pub fn from_stored(kind: &str, position: Option<i64>) -> Self {
        match (kind, position) {
            ("any", _) => Self::Any,
            ("item", Some(position)) => usize::try_from(position)
                .map(Self::Item)
                .unwrap_or_default(),
            _ => Self::None,
        }
    }
}

/// A named, ordered list of wanted subtitle languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleLanguageProfile {
    pub id: String,
    pub name: String,
    pub items: Vec<SubtitleProfileItem>,
    pub cutoff: SubtitleProfileCutoff,
}

impl SubtitleLanguageProfile {
    /// An empty default profile, for a store that holds none yet.
    pub fn empty_default() -> Self {
        Self {
            id: DEFAULT_SUBTITLE_PROFILE_ID.to_string(),
            name: "Default".to_string(),
            items: Vec::new(),
            cutoff: SubtitleProfileCutoff::None,
        }
    }

    pub fn is_default(&self) -> bool {
        self.id == DEFAULT_SUBTITLE_PROFILE_ID
    }

    /// The profile's languages, in order, whatever the audio.
    pub fn languages(&self) -> Vec<SubtitleLanguagePref> {
        self.items
            .iter()
            .map(|item| item.language.clone())
            .collect()
    }

    /// The languages wanted for a file whose audio is in `audio_languages`
    /// (empty when not known yet), in profile order, with each item's
    /// position.
    fn wanted_for_audio(&self, audio_languages: &[String]) -> Vec<(usize, SubtitleLanguagePref)> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                let audio_matches = audio_languages
                    .iter()
                    .any(|audio| same_subtitle_language(audio, &item.language.code));
                match item.audio {
                    SubtitleAudioCondition::Any => true,
                    SubtitleAudioCondition::SkipWhenAudioMatches => !audio_matches,
                    SubtitleAudioCondition::OnlyWhenAudioMatches => audio_matches,
                }
            })
            .map(|(position, item)| (position, item.language.clone()))
            .collect()
    }

    /// The languages this profile still wants for a file, given its audio,
    /// the subtitles recorded for it and its embedded subtitle streams.
    pub fn missing_for_file(
        &self,
        audio_languages: &[String],
        existing: &[SubtitleDownload],
        embedded: &[crate::SubtitleStreamDetail],
        policy: EmbeddedSubtitlePolicy,
    ) -> Vec<SubtitleLanguagePref> {
        let wanted = self.wanted_for_audio(audio_languages);
        let languages = wanted
            .iter()
            .map(|(_, language)| language.clone())
            .collect::<Vec<_>>();
        let missing =
            compute_missing_subtitles_from_streams(&languages, existing, embedded, policy);
        let present = |position: usize| {
            wanted
                .iter()
                .find(|(at, _)| *at == position)
                .is_some_and(|(_, language)| !missing.contains(language))
        };
        let cut = match self.cutoff {
            SubtitleProfileCutoff::None => false,
            SubtitleProfileCutoff::Any => missing.len() < languages.len(),
            SubtitleProfileCutoff::Item(position) => present(position),
        };
        if cut { Vec::new() } else { missing }
    }
}

/// A profile with its languages normalized as the settings page saves them
/// (codes canonical, repeats dropped, an Exclude or Require row beside an
/// Accept row for the same language and kind dropped) and its cutoff moved
/// with the language it names, or cleared when that language went.
pub fn normalize_profile(profile: SubtitleLanguageProfile) -> SubtitleLanguageProfile {
    let cutoff_language = match profile.cutoff {
        SubtitleProfileCutoff::Item(position) => profile
            .items
            .get(position)
            .map(|item| item.language.clone()),
        _ => None,
    };
    let languages = crate::settings::runtime::normalize_subtitle_languages(profile.languages());
    let items = languages
        .into_iter()
        .map(|language| {
            let audio = profile
                .items
                .iter()
                .find(|item| {
                    crate::subtitles::normalize_subtitle_language_code(&item.language.code)
                        .is_some_and(|code| code == language.code)
                        && item.language.hearing_impaired == language.hearing_impaired
                        && item.language.forced == language.forced
                })
                .map(|item| item.audio)
                .unwrap_or_default();
            SubtitleProfileItem { language, audio }
        })
        .collect::<Vec<_>>();
    let cutoff = match (profile.cutoff, cutoff_language) {
        (SubtitleProfileCutoff::Item(_), Some(language)) => {
            let code = crate::subtitles::normalize_subtitle_language_code(&language.code);
            items
                .iter()
                .position(|item| {
                    Some(&item.language.code) == code.as_ref()
                        && item.language.hearing_impaired == language.hearing_impaired
                        && item.language.forced == language.forced
                })
                .map_or(SubtitleProfileCutoff::None, SubtitleProfileCutoff::Item)
        }
        (SubtitleProfileCutoff::Item(_), None) => SubtitleProfileCutoff::None,
        (cutoff, _) => cutoff,
    };
    SubtitleLanguageProfile {
        items,
        cutoff,
        ..profile
    }
}

/// Which profile a title uses: its own, else its library's, else the
/// default. A named profile that no longer exists falls back the same way.
pub fn resolve_profile_id<'a>(
    title_profile: Option<&'a str>,
    library_profile: Option<&'a str>,
    exists: impl Fn(&str) -> bool,
) -> &'a str {
    title_profile
        .filter(|id| exists(id))
        .or(library_profile.filter(|id| exists(id)))
        .unwrap_or(DEFAULT_SUBTITLE_PROFILE_ID)
}

/// A profile as an administrator writes it.
#[derive(Clone, Debug)]
pub struct SubtitleProfileInput {
    pub name: String,
    pub items: Vec<SubtitleProfileItem>,
    pub cutoff: SubtitleProfileCutoff,
}

/// A profile and the libraries that name it.
#[derive(Clone, Debug)]
pub struct SubtitleProfileListing {
    pub profile: SubtitleLanguageProfile,
    pub library_ids: Vec<String>,
}

/// A library that names a profile, and that profile's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibrarySubtitleProfile {
    pub library_id: String,
    pub profile_id: String,
    pub profile_name: String,
}

/// The most profiles one page holds.
pub const MAX_SUBTITLE_PROFILE_PAGE: usize = 200;

/// The parts of a page of profiles a caller reads. A part left out costs no
/// query.
#[derive(Clone, Copy, Debug, Default)]
pub struct SubtitleProfilePageParts {
    /// The libraries that name each profile of the page.
    pub library_ids: bool,
    /// How many profiles there are in all.
    pub total: bool,
    /// Every library that names a profile, whichever page the profile is on.
    pub library_profiles: bool,
}

/// One page of the profiles.
#[derive(Clone, Debug)]
pub struct SubtitleProfilePage {
    pub items: Vec<SubtitleProfileListing>,
    /// Zero when it was not asked for.
    pub total: i64,
    /// Empty when it was not asked for.
    pub library_profiles: Vec<LibrarySubtitleProfile>,
}

/// The profile one title names, if any, and the one it uses.
#[derive(Clone, Debug)]
pub struct TitleSubtitleProfile {
    pub assigned_profile_id: Option<String>,
    pub effective_profile_id: String,
    pub effective_profile_name: String,
}

fn profile_refusal(reason: crate::SubtitleReason, message: &str) -> AppError {
    AppError::validation_refused(reason, message.to_string())
}

fn profile_not_found() -> AppError {
    AppError::not_found_reason(
        crate::SubtitleReason::ProfileNotFound,
        "subtitle language profile not found",
    )
}

impl AppUseCase {
    async fn require_subtitle_profile_reader(&self, actor: &User) -> AppResult<()> {
        if self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?
            || self
                .has_any_library_permission(
                    actor,
                    scryer_domain::LibraryPermission::ManageSubtitles,
                )
                .await?
        {
            return Ok(());
        }
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await
    }

    /// One page of the profiles, the default first, then by name. `limit` is
    /// held to 1 through [`MAX_SUBTITLE_PROFILE_PAGE`].
    pub async fn list_subtitle_profile_page(
        &self,
        actor: &User,
        limit: usize,
        offset: usize,
        parts: SubtitleProfilePageParts,
    ) -> AppResult<SubtitleProfilePage> {
        self.require_subtitle_profile_reader(actor).await?;
        let repo = &self.services.workflow.subtitle_wanted;
        let profiles = repo
            .list_subtitle_profiles_page(limit.clamp(1, MAX_SUBTITLE_PROFILE_PAGE), offset)
            .await?;
        let items = if parts.library_ids {
            self.subtitle_profile_listings(profiles).await?
        } else {
            profiles
                .into_iter()
                .map(|profile| SubtitleProfileListing {
                    profile: normalize_profile(profile),
                    library_ids: Vec::new(),
                })
                .collect()
        };
        Ok(SubtitleProfilePage {
            items,
            total: if parts.total {
                repo.count_subtitle_profiles().await?
            } else {
                0
            },
            library_profiles: if parts.library_profiles {
                repo.list_named_library_subtitle_profiles().await?
            } else {
                Vec::new()
            },
        })
    }

    /// These profiles with the libraries that name each, read in one query.
    async fn subtitle_profile_listings(
        &self,
        profiles: Vec<SubtitleLanguageProfile>,
    ) -> AppResult<Vec<SubtitleProfileListing>> {
        let ids = profiles
            .iter()
            .map(|profile| profile.id.clone())
            .collect::<Vec<_>>();
        let mut libraries = std::collections::HashMap::<String, Vec<String>>::new();
        for (library_id, profile_id) in self
            .services
            .workflow
            .subtitle_wanted
            .list_libraries_of_subtitle_profiles(&ids)
            .await?
        {
            libraries.entry(profile_id).or_default().push(library_id);
        }
        Ok(profiles
            .into_iter()
            .map(|profile| SubtitleProfileListing {
                library_ids: libraries.remove(&profile.id).unwrap_or_default(),
                profile: normalize_profile(profile),
            })
            .collect())
    }

    /// One profile with the libraries that name it.
    pub async fn subtitle_profile_listing(
        &self,
        actor: &User,
        profile_id: &str,
    ) -> AppResult<SubtitleProfileListing> {
        self.require_subtitle_profile_reader(actor).await?;
        let profile = self
            .subtitle_profile_by_id(profile_id)
            .await?
            .ok_or_else(profile_not_found)?;
        self.subtitle_profile_listings(vec![profile])
            .await?
            .pop()
            .ok_or_else(profile_not_found)
    }

    /// One profile. The default always exists: a store that holds none yet
    /// answers with an empty one.
    async fn subtitle_profile_by_id(
        &self,
        profile_id: &str,
    ) -> AppResult<Option<SubtitleLanguageProfile>> {
        Ok(self
            .services
            .workflow
            .subtitle_wanted
            .get_subtitle_profile(profile_id)
            .await?
            .or_else(|| {
                (profile_id == DEFAULT_SUBTITLE_PROFILE_ID)
                    .then(SubtitleLanguageProfile::empty_default)
            }))
    }

    fn validated_subtitle_profile(
        id: String,
        input: SubtitleProfileInput,
    ) -> AppResult<SubtitleLanguageProfile> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(profile_refusal(
                crate::SubtitleReason::ProfileNameRequired,
                "a subtitle language profile needs a name",
            ));
        }
        if let SubtitleProfileCutoff::Item(position) = input.cutoff
            && position >= input.items.len()
        {
            return Err(profile_refusal(
                crate::SubtitleReason::ProfileCutoffNotInProfile,
                "the cutoff names a language the profile does not list",
            ));
        }
        Ok(normalize_profile(SubtitleLanguageProfile {
            id,
            name,
            items: input.items,
            cutoff: input.cutoff,
        }))
    }

    async fn emit_subtitle_profile_changed(
        &self,
        actor: &User,
        profile_id: &str,
        action: scryer_domain::ConfigurationChangeAction,
    ) {
        self.emit_configuration_changed_event(
            actor,
            "subtitle_profile",
            Some(profile_id.to_string()),
            action,
        )
        .await;
    }

    pub async fn create_subtitle_profile(
        &self,
        actor: &User,
        input: SubtitleProfileInput,
    ) -> AppResult<SubtitleLanguageProfile> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let profile = Self::validated_subtitle_profile(scryer_domain::Id::new().0, input)?;
        self.services
            .workflow
            .subtitle_wanted
            .save_subtitle_profile(&profile)
            .await?;
        self.emit_subtitle_profile_changed(
            actor,
            &profile.id,
            scryer_domain::ConfigurationChangeAction::Saved,
        )
        .await;
        Ok(profile)
    }

    /// Replace a profile's name, languages and cutoff. The titles that use it
    /// are worked out again off the request path.
    pub async fn update_subtitle_profile(
        &self,
        actor: &User,
        profile_id: &str,
        input: SubtitleProfileInput,
    ) -> AppResult<SubtitleLanguageProfile> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        let existing = self
            .subtitle_profile_by_id(profile_id)
            .await?
            .ok_or_else(profile_not_found)?;
        let profile = Self::validated_subtitle_profile(existing.id.clone(), input)?;
        if profile == normalize_profile(existing) {
            return Ok(profile);
        }
        self.services
            .workflow
            .subtitle_wanted
            .save_subtitle_profile(&profile)
            .await?;
        self.emit_subtitle_profile_changed(
            actor,
            &profile.id,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        self.request_subtitle_missing_rebuild(None).await;
        Ok(profile)
    }

    /// Delete a profile no library or title names. One in use is refused
    /// with `SUBTITLES_PROFILE_IN_USE` and the name of a library or title
    /// that uses it, and the default with
    /// `SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE`.
    pub async fn delete_subtitle_profile(&self, actor: &User, profile_id: &str) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        if profile_id == DEFAULT_SUBTITLE_PROFILE_ID {
            return Err(profile_refusal(
                crate::SubtitleReason::ProfileDefaultNotDeletable,
                "the default subtitle language profile cannot be deleted",
            ));
        }
        let repo = &self.services.workflow.subtitle_wanted;
        self.ensure_subtitle_profile_unused(actor, profile_id)
            .await?;
        if !repo.delete_subtitle_profile(profile_id).await? {
            return Err(profile_not_found());
        }
        self.emit_subtitle_profile_changed(
            actor,
            profile_id,
            scryer_domain::ConfigurationChangeAction::Deleted,
        )
        .await;
        Ok(())
    }

    /// Refuse a profile a library or title names, with the name of the first
    /// one found. A title the actor may not view is left unnamed.
    async fn ensure_subtitle_profile_unused(
        &self,
        actor: &User,
        profile_id: &str,
    ) -> AppResult<()> {
        let repo = &self.services.workflow.subtitle_wanted;
        let catalog = &self.services.catalog;
        let user = if let Some((library_id, _)) = repo
            .list_libraries_of_subtitle_profiles(&[profile_id.to_string()])
            .await?
            .into_iter()
            .next()
        {
            catalog
                .libraries
                .get_by_id(&library_id)
                .await?
                .map(|library| {
                    crate::RefusalFact::new(SUBTITLE_PROFILE_LIBRARY_NAME_FACT, library.name)
                })
        } else if let Some(title_id) = repo.first_title_of_subtitle_profile(profile_id).await? {
            match catalog.titles.get_by_id(&title_id).await? {
                Some(title)
                    if self
                        .has_library_permission(
                            actor,
                            &title.library_id,
                            scryer_domain::LibraryPermission::View,
                        )
                        .await? =>
                {
                    Some(crate::RefusalFact::new(
                        SUBTITLE_PROFILE_TITLE_NAME_FACT,
                        title.name,
                    ))
                }
                _ => None,
            }
        } else {
            return Ok(());
        };
        Err(AppError::validation_refused_with_facts(
            crate::SubtitleReason::ProfileInUse,
            "a library or title uses this subtitle language profile",
            user.into_iter().collect(),
        ))
    }

    async fn require_existing_subtitle_profile(&self, profile_id: Option<&str>) -> AppResult<()> {
        match profile_id {
            Some(profile_id) if profile_id != DEFAULT_SUBTITLE_PROFILE_ID => {
                if self.subtitle_profile_by_id(profile_id).await?.is_none() {
                    return Err(profile_not_found());
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Name a profile for a library, or `None` for the default. Its titles
    /// are worked out again off the request path.
    pub async fn set_library_subtitle_profile(
        &self,
        actor: &User,
        library_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<()> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        if self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .is_none()
        {
            return Err(AppError::not_found_reason(
                crate::CatalogReason::LibraryNotFound,
                format!("library {library_id}"),
            ));
        }
        let profile_id = profile_id.filter(|id| *id != DEFAULT_SUBTITLE_PROFILE_ID);
        self.require_existing_subtitle_profile(profile_id).await?;
        let repo = &self.services.workflow.subtitle_wanted;
        let current = repo
            .list_library_subtitle_profiles()
            .await?
            .into_iter()
            .find(|(id, _)| id == library_id)
            .map(|(_, profile)| profile);
        if current.as_deref() == profile_id {
            return Ok(());
        }
        repo.set_library_subtitle_profile(library_id, profile_id)
            .await?;
        self.emit_configuration_changed_event(
            actor,
            "library_subtitle_profile",
            Some(library_id.to_string()),
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        self.request_subtitle_missing_rebuild(Some(library_id))
            .await;
        Ok(())
    }

    /// Name a profile for a title, or `None` for its library's.
    pub async fn set_title_subtitle_profile(
        &self,
        actor: &User,
        title_id: &str,
        profile_id: Option<&str>,
    ) -> AppResult<TitleSubtitleProfile> {
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageSubtitles,
        )
        .await?;
        self.require_existing_subtitle_profile(profile_id).await?;
        let repo = &self.services.workflow.subtitle_wanted;
        let current = repo
            .list_title_subtitle_profiles(&[title_id.to_string()])
            .await?
            .into_iter()
            .next()
            .map(|(_, profile)| profile);
        if current.as_deref() != profile_id {
            repo.set_title_subtitle_profile(title_id, profile_id)
                .await?;
            self.mark_subtitle_missing_titles(&[title_id.to_string()])
                .await;
        }
        self.resolve_title_subtitle_profile(title_id, &library_id)
            .await
    }

    /// The profile a title names and the one it uses.
    pub async fn title_subtitle_profile(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<TitleSubtitleProfile> {
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::SubtitleReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(actor, &library_id, scryer_domain::LibraryPermission::View)
            .await?;
        self.resolve_title_subtitle_profile(title_id, &library_id)
            .await
    }

    async fn resolve_title_subtitle_profile(
        &self,
        title_id: &str,
        library_id: &str,
    ) -> AppResult<TitleSubtitleProfile> {
        let repo = &self.services.workflow.subtitle_wanted;
        let assigned = repo
            .list_title_subtitle_profiles(&[title_id.to_string()])
            .await?
            .into_iter()
            .next()
            .map(|(_, profile)| profile);
        let library = repo
            .list_library_subtitle_profiles()
            .await?
            .into_iter()
            .find(|(id, _)| id == library_id)
            .map(|(_, profile)| profile);
        // At most three reads by id: the title's, the library's, the default.
        let mut known = std::collections::HashMap::new();
        for id in [assigned.as_deref(), library.as_deref()]
            .into_iter()
            .flatten()
        {
            if !known.contains_key(id)
                && let Some(profile) = repo.get_subtitle_profile(id).await?
            {
                known.insert(profile.id, profile.name);
            }
        }
        let effective = resolve_profile_id(assigned.as_deref(), library.as_deref(), |id| {
            known.contains_key(id)
        })
        .to_string();
        let effective_profile_name = match known.remove(&effective) {
            Some(name) => name,
            None => {
                self.subtitle_profile_by_id(&effective)
                    .await?
                    .ok_or_else(profile_not_found)?
                    .name
            }
        };
        Ok(TitleSubtitleProfile {
            assigned_profile_id: assigned,
            effective_profile_id: effective,
            effective_profile_name,
        })
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::subtitles::wanted::SubtitleHearingImpaired;

    fn item(code: &str, forced: bool, audio: SubtitleAudioCondition) -> SubtitleProfileItem {
        SubtitleProfileItem {
            language: SubtitleLanguagePref {
                code: code.to_string(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced,
            },
            audio,
        }
    }

    fn profile(
        items: Vec<SubtitleProfileItem>,
        cutoff: SubtitleProfileCutoff,
    ) -> SubtitleLanguageProfile {
        SubtitleLanguageProfile {
            id: "fixture".to_string(),
            name: "Fixture".to_string(),
            items,
            cutoff,
        }
    }

    fn download(language: &str) -> SubtitleDownload {
        SubtitleDownload {
            id: format!("download-{language}"),
            media_file_id: "file".to_string(),
            title_id: "title".to_string(),
            episode_id: None,
            source_kind: scryer_domain::ExternalSubtitleSourceKind::Downloaded,
            language: language.to_string(),
            provider: None,
            provider_file_id: None,
            file_path: format!("/library/file.{language}.srt"),
            score: None,
            hearing_impaired: false,
            forced: false,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: None,
            synced: false,
            downloaded_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    fn codes(missing: &[SubtitleLanguagePref]) -> Vec<&str> {
        missing
            .iter()
            .map(|language| language.code.as_str())
            .collect()
    }

    #[test]
    fn a_list_saved_before_profiles_reads_as_items_with_no_audio_condition() {
        let items: Vec<SubtitleProfileItem> = scryer_codec::json::from_str(
            r#"[{"code":"eng","hearing_impaired":true,"forced":false},
                {"code":"spa","hearing_impaired":"accept","forced":true}]"#,
        )
        .expect("legacy list");
        assert_eq!(items[0].audio, SubtitleAudioCondition::Any);
        assert_eq!(
            items[0].language.hearing_impaired,
            SubtitleHearingImpaired::Require
        );
        assert_eq!(
            items[1].language.hearing_impaired,
            SubtitleHearingImpaired::Accept
        );
        assert!(items[1].language.forced);
    }

    #[test]
    fn audio_conditions_follow_the_files_audio() {
        let profile = profile(
            vec![
                item("eng", false, SubtitleAudioCondition::SkipWhenAudioMatches),
                item("eng", true, SubtitleAudioCondition::OnlyWhenAudioMatches),
            ],
            SubtitleProfileCutoff::None,
        );
        let policy = EmbeddedSubtitlePolicy::default();
        let english = vec!["eng".to_string()];
        let french = vec!["fre".to_string()];
        let missing = profile.missing_for_file(&english, &[], &[], policy);
        assert_eq!(codes(&missing), vec!["eng"]);
        assert!(missing[0].forced, "only the forced row is wanted");
        let missing = profile.missing_for_file(&french, &[], &[], policy);
        assert_eq!(codes(&missing), vec!["eng"]);
        assert!(!missing[0].forced, "only the full row is wanted");
        // Audio not known yet: a condition on it is not met.
        let missing = profile.missing_for_file(&[], &[], &[], policy);
        assert_eq!(missing.len(), 1);
        assert!(!missing[0].forced);
    }

    #[test]
    fn a_cutoff_stops_wanting_the_rest() {
        let items = vec![
            item("eng", false, SubtitleAudioCondition::Any),
            item("spa", false, SubtitleAudioCondition::Any),
            item("fre", false, SubtitleAudioCondition::Any),
        ];
        let policy = EmbeddedSubtitlePolicy::default();
        let none = profile(items.clone(), SubtitleProfileCutoff::None);
        assert_eq!(
            codes(&none.missing_for_file(&[], &[download("spa")], &[], policy)),
            vec!["eng", "fre"]
        );
        let any = profile(items.clone(), SubtitleProfileCutoff::Any);
        assert!(
            any.missing_for_file(&[], &[download("fre")], &[], policy)
                .is_empty()
        );
        assert_eq!(any.missing_for_file(&[], &[], &[], policy).len(), 3);
        let first = profile(items, SubtitleProfileCutoff::Item(0));
        assert_eq!(
            codes(&first.missing_for_file(&[], &[download("spa")], &[], policy)),
            vec!["eng", "fre"]
        );
        assert!(
            first
                .missing_for_file(&[], &[download("eng")], &[], policy)
                .is_empty()
        );
    }

    #[test]
    fn a_title_profile_wins_then_the_library_then_the_default() {
        let exists = |id: &str| id != "gone";
        assert_eq!(resolve_profile_id(Some("t"), Some("l"), exists), "t");
        assert_eq!(resolve_profile_id(None, Some("l"), exists), "l");
        assert_eq!(resolve_profile_id(Some("gone"), Some("l"), exists), "l");
        assert_eq!(
            resolve_profile_id(Some("gone"), None, exists),
            DEFAULT_SUBTITLE_PROFILE_ID
        );
    }

    #[test]
    fn a_stored_cutoff_round_trips() {
        for cutoff in [
            SubtitleProfileCutoff::None,
            SubtitleProfileCutoff::Any,
            SubtitleProfileCutoff::Item(2),
        ] {
            assert_eq!(
                SubtitleProfileCutoff::from_stored(cutoff.kind(), cutoff.position()),
                cutoff
            );
        }
        assert_eq!(
            SubtitleProfileCutoff::from_stored("item", Some(-1)),
            SubtitleProfileCutoff::None
        );
    }
}
