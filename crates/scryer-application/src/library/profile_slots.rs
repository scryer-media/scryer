//! The quality profiles a library adds to its titles beside the main one, and
//! each title's own choices for them.
//!
//! Every refusal carries a reason from
//! [`crate::error_reasons::profile_slots`]. Removing an added quality profile,
//! or switching it off for a title, retires what acquisition tracked under it
//! and nothing else: the main quality profile's rows, other keys' rows, and
//! every file stay as they are.

use crate::app_usecase_discovery::QualityProfileLookup;
use crate::error_reasons::profile_slots as reasons;
use crate::{AppError, AppResult, AppUseCase};
use scryer_domain::{
    EffectiveProfileSlot, LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement,
    TitleProfileSlotOverride, User,
};

/// What an operator asks for when adding or changing a library's added
/// quality profile.
#[derive(Clone, Debug)]
pub struct LibraryProfileSlotInput {
    /// `None` adds a quality profile under a new, generated key; `Some`
    /// names an existing key to change.
    pub profile_slot: Option<String>,
    pub quality_profile_id: String,
    /// `None` places a new key after the library's others and keeps an
    /// existing key where it is.
    pub position: Option<i64>,
    pub placement: ProfileSlotPlacement,
}

/// A title's own choice for one of its library's added quality profiles.
#[derive(Clone, Debug)]
pub struct TitleProfileSlotOverrideInput {
    pub profile_slot: String,
    pub enabled: bool,
    pub quality_profile_id: Option<String>,
}

/// A library's added quality profile with the name of the profile behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryProfileSlotView {
    pub slot: LibraryProfileSlot,
    /// `None` when the quality profile no longer exists.
    pub quality_profile_name: Option<String>,
}

/// Where the quality profile a title keeps files under comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleQualityProfileOrigin {
    /// The title's main quality profile.
    Main,
    /// An added quality profile as the title's library defines it.
    Library,
    /// An added quality profile the title fills with a quality profile of
    /// its own choosing.
    Title,
}

/// One quality profile of a title, for display and for the title's own
/// choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitleQualityProfileView {
    pub profile_slot: ProfileSlot,
    /// The quality profile behind the key. For the main profile it is
    /// resolved only when the title's library adds a quality profile.
    pub quality_profile_id: Option<String>,
    pub quality_profile_name: Option<String>,
    pub origin: TitleQualityProfileOrigin,
    /// Whether the title keeps files under this quality profile now. An
    /// added profile the title switched off, or whose quality profile another
    /// of its keys already uses, is listed but not enabled.
    pub enabled: bool,
    /// Whether the title has its own choice for this added quality profile.
    pub has_title_choice: bool,
}

/// A quality profile key as a client names it: empty for the main quality
/// profile, else the generated key of an added one.
pub fn parse_quality_profile_key(key: &str) -> AppResult<ProfileSlot> {
    let key = key.trim();
    if key.is_empty() {
        return Ok(ProfileSlot::main());
    }
    parse_added_key(key)
}

fn main_only_quality_profiles() -> Vec<TitleQualityProfileView> {
    vec![TitleQualityProfileView {
        profile_slot: ProfileSlot::main(),
        quality_profile_id: None,
        quality_profile_name: None,
        origin: TitleQualityProfileOrigin::Main,
        enabled: true,
        has_title_choice: false,
    }]
}

fn parse_added_key(key: &str) -> AppResult<ProfileSlot> {
    ProfileSlot::parse_added(key.trim()).ok_or_else(|| {
        AppError::validation_refused(
            reasons::INVALID_KEY,
            "That is not the key of an added quality profile.",
        )
    })
}

impl AppUseCase {
    async fn profile_slot_library(&self, library_id: &str) -> AppResult<scryer_domain::Library> {
        self.services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    reasons::LIBRARY_NOT_FOUND,
                    format!("Library {library_id} was not found."),
                )
            })
    }

    /// Refuse a facet's file name template that could not tell an added
    /// quality profile's files from the main profile's, while a library of
    /// that facet keeps them in the same folder, and any template that puts
    /// the quality profile directly after a dot. Reads nothing while no
    /// library adds a quality profile.
    pub(crate) async fn ensure_rename_template_names_quality_profile(
        &self,
        template: &str,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<()> {
        if crate::library::rename::rename_template_names_quality_profile(template) {
            if crate::library::rename::rename_template_quality_profile_follows_dot(template) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT,
                    "The file name template must not put {quality_profile} directly after a \
                     dot: the added quality profile's file would read as a subtitle or \
                     companion of the main profile's file. Separate it with a space or a \
                     dash instead.",
                ));
            }
            return Ok(());
        }
        if self.added_profile_keys().await?.is_empty() {
            return Ok(());
        }
        let same_folder_libraries = self
            .services
            .library
            .quality_profile_slots
            .list_all_library_profile_slots()
            .await?
            .into_iter()
            .filter(|slot| slot.placement == scryer_domain::ProfileSlotPlacement::SameFolder)
            .map(|slot| slot.library_id)
            .collect::<std::collections::BTreeSet<_>>();
        if same_folder_libraries.is_empty() {
            return Ok(());
        }
        let libraries = self
            .services
            .catalog
            .libraries
            .list(Some(facet.clone()))
            .await?;
        match libraries
            .iter()
            .find(|library| same_folder_libraries.contains(&library.id))
        {
            Some(library) => Err(AppError::validation_refused(
                crate::error_reasons::library::TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED,
                format!(
                    "The library \"{}\" keeps an added quality profile's files in the same folder \
                     as the main profile's, so the file name template must include \
                     {{quality_profile}}.",
                    library.name
                ),
            )),
            None => Ok(()),
        }
    }

    /// Refuse keeping an added quality profile's files in the main profile's
    /// folder while the facet's file name template cannot tell the two
    /// apart, so such a library never exists with an unsuitable template.
    async fn ensure_same_folder_template_names_quality_profile(
        &self,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<()> {
        let template = self.resolve_rename_template(facet).await?;
        if crate::library::rename::rename_template_names_quality_profile(&template)
            && !crate::library::rename::rename_template_quality_profile_follows_dot(&template)
        {
            return Ok(());
        }
        Err(AppError::validation_refused(
            reasons::SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE,
            "An added quality profile's files are kept in the same folder as the main \
             profile's, so the file name template must include {quality_profile}, not \
             directly after a dot. Change the template first.",
        ))
    }

    async fn profile_slot_title(&self, title_id: &str) -> AppResult<scryer_domain::Title> {
        self.services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(
                    reasons::TITLE_NOT_FOUND,
                    format!("Title {title_id} was not found."),
                )
            })
    }

    /// Refuses an id the quality profile catalog does not hold.
    async fn require_known_quality_profile(&self, quality_profile_id: &str) -> AppResult<()> {
        let catalog = self
            .services
            .config
            .quality_profiles
            .list_quality_profiles(crate::SETTINGS_SCOPE_SYSTEM, None)
            .await?;
        if crate::settings::runtime::quality_profile_by_id(&catalog, quality_profile_id)?.is_none()
        {
            return Err(AppError::validation_refused(
                reasons::UNKNOWN_PROFILE,
                format!("No quality profile has the id '{quality_profile_id}'."),
            ));
        }
        Ok(())
    }

    /// The id of the main quality profile a library's titles resolve to
    /// without a title tag, or `None` when none is configured.
    async fn library_main_quality_profile_id(
        &self,
        library: &scryer_domain::Library,
    ) -> AppResult<Option<String>> {
        match self
            .resolve_quality_profile_resolution(QualityProfileLookup {
                title_tags: &[],
                library_id: Some(library.id.as_str()),
                imdb_id: None,
                tvdb_id: None,
                category_hint: Some(library.facet.as_str()),
            })
            .await
        {
            Ok(resolution) => Ok(Some(resolution.profile_id)),
            Err(error)
                if error.validation_reason()
                    == Some(crate::error_reasons::catalog::NO_QUALITY_PROFILE_NOT_CONFIGURED) =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    pub async fn list_library_profile_slots(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<Vec<LibraryProfileSlot>> {
        let library = self.profile_slot_library(library_id).await?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        self.services
            .library
            .quality_profile_slots
            .list_library_profile_slots(&library.id)
            .await
    }

    /// [`Self::list_library_profile_slots`] with the name of each quality
    /// profile, from one read of the profile catalog.
    pub async fn list_library_profile_slot_views(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<Vec<LibraryProfileSlotView>> {
        let slots = self.list_library_profile_slots(actor, library_id).await?;
        self.library_profile_slot_views(slots).await
    }

    pub(crate) async fn library_profile_slot_views(
        &self,
        slots: Vec<LibraryProfileSlot>,
    ) -> AppResult<Vec<LibraryProfileSlotView>> {
        if slots.is_empty() {
            return Ok(Vec::new());
        }
        let catalog = self.load_quality_profiles().await?;
        slots
            .into_iter()
            .map(|slot| {
                let quality_profile_name = crate::settings::runtime::quality_profile_by_id(
                    &catalog,
                    &slot.quality_profile_id,
                )?
                .map(|profile| profile.name.clone());
                Ok(LibraryProfileSlotView {
                    slot,
                    quality_profile_name,
                })
            })
            .collect()
    }

    /// Each visible title's quality profiles: the main one first, then every
    /// added quality profile its library defines, in the library's order,
    /// including those the title switched off. Titles the actor cannot see
    /// are left out.
    ///
    /// Reads nothing while no library adds a quality profile. Otherwise one
    /// read of the titles, one of their library profiles and choices, and
    /// the cached profile catalog and settings; the main profile is resolved
    /// only for titles whose library adds one.
    pub async fn title_quality_profiles(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, Vec<TitleQualityProfileView>>> {
        let mut ids = title_ids.to_vec();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        if self.added_profile_keys().await?.is_empty() {
            return Ok(ids
                .into_iter()
                .map(|title_id| (title_id, main_only_quality_profiles()))
                .collect());
        }
        let titles = self.get_titles_by_ids(actor, &ids).await?;
        let visible_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let mut rows = self
            .services
            .library
            .quality_profile_slots
            .title_profile_slot_rows(&visible_ids)
            .await?;
        let catalog = if rows.is_empty() {
            Vec::new()
        } else {
            self.load_quality_profiles().await?
        };
        let profile_name = |profile_id: &str| -> AppResult<Option<String>> {
            Ok(
                crate::settings::runtime::quality_profile_by_id(&catalog, profile_id)?
                    .map(|profile| profile.name.clone()),
            )
        };
        let mut by_title = std::collections::HashMap::with_capacity(titles.len());
        for title in titles {
            let Some(crate::ports::TitleProfileSlotRows {
                mut library_slots,
                title_choices,
            }) = rows.remove(&title.id)
            else {
                by_title.insert(title.id.clone(), main_only_quality_profiles());
                continue;
            };
            library_slots.sort_by(|left, right| {
                (left.position, &left.profile_slot).cmp(&(right.position, &right.profile_slot))
            });
            let effective = scryer_domain::effective_profile_slots(&library_slots, &title_choices);
            let main = match self.resolve_quality_profile_for_title(&title).await {
                Ok(profile) => Some(profile),
                Err(error) => {
                    tracing::debug!(
                        title_id = title.id.as_str(),
                        error = %error,
                        "the main quality profile could not be resolved for display"
                    );
                    None
                }
            };
            let mut views = Vec::with_capacity(library_slots.len() + 1);
            views.push(TitleQualityProfileView {
                profile_slot: ProfileSlot::main(),
                quality_profile_id: main.as_ref().map(|profile| profile.id.clone()),
                quality_profile_name: main.map(|profile| profile.name),
                origin: TitleQualityProfileOrigin::Main,
                enabled: true,
                has_title_choice: false,
            });
            for slot in library_slots {
                let choice = title_choices
                    .iter()
                    .find(|choice| choice.profile_slot == slot.profile_slot);
                let chosen_profile = choice.and_then(|choice| choice.quality_profile_id.clone());
                let origin = if chosen_profile.is_some() {
                    TitleQualityProfileOrigin::Title
                } else {
                    TitleQualityProfileOrigin::Library
                };
                let quality_profile_id = chosen_profile.unwrap_or(slot.quality_profile_id);
                let enabled = effective.iter().any(|effective| {
                    matches!(
                        effective,
                        EffectiveProfileSlot::Added { profile_slot, .. }
                            if profile_slot == &slot.profile_slot
                    )
                });
                views.push(TitleQualityProfileView {
                    quality_profile_name: profile_name(&quality_profile_id)?,
                    quality_profile_id: Some(quality_profile_id),
                    profile_slot: slot.profile_slot,
                    origin,
                    enabled,
                    has_title_choice: choice.is_some(),
                });
            }
            by_title.insert(title.id.clone(), views);
        }
        Ok(by_title)
    }

    /// Add a quality profile to a library's titles, or change the one behind
    /// an existing key.
    pub async fn set_library_profile_slot(
        &self,
        actor: &User,
        library_id: &str,
        input: LibraryProfileSlotInput,
    ) -> AppResult<LibraryProfileSlot> {
        let library = self.profile_slot_library(library_id).await?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        if input.placement == ProfileSlotPlacement::SecondRoot {
            return Err(AppError::validation_refused(
                reasons::SECOND_ROOT_UNAVAILABLE,
                "Keeping an added quality profile's files under a second root folder is not available yet.",
            ));
        }
        let quality_profile_id = input.quality_profile_id.trim().to_string();
        self.require_known_quality_profile(&quality_profile_id)
            .await?;
        if self
            .library_main_quality_profile_id(&library)
            .await?
            .is_some_and(|main| main == quality_profile_id)
        {
            return Err(AppError::validation_refused(
                reasons::SAME_AS_MAIN_PROFILE,
                "That quality profile is already the library's main quality profile.",
            ));
        }
        let existing = self
            .services
            .library
            .quality_profile_slots
            .list_library_profile_slots(&library.id)
            .await?;
        // Keys are generated, never chosen: naming one changes the quality
        // profile behind a key the library already adds.
        let profile_slot = match input.profile_slot.as_deref() {
            Some(key) => {
                let key = parse_added_key(key)?;
                if !existing.iter().any(|slot| slot.profile_slot == key) {
                    return Err(AppError::validation_refused(
                        reasons::UNKNOWN_KEY,
                        "The library does not add a quality profile under that key.",
                    ));
                }
                key
            }
            None => ProfileSlot::new_added(),
        };
        if existing.iter().any(|slot| {
            slot.profile_slot != profile_slot && slot.quality_profile_id == quality_profile_id
        }) {
            return Err(AppError::validation_refused(
                reasons::DUPLICATE_PROFILE,
                "The library already adds that quality profile.",
            ));
        }
        let current = existing
            .iter()
            .find(|slot| slot.profile_slot == profile_slot);
        if input.placement == ProfileSlotPlacement::SameFolder
            && current.is_none_or(|slot| slot.placement != ProfileSlotPlacement::SameFolder)
        {
            self.ensure_same_folder_template_names_quality_profile(&library.facet)
                .await?;
        }
        let position = input.position.unwrap_or_else(|| match current {
            Some(slot) => slot.position,
            None => existing
                .iter()
                .map(|slot| slot.position + 1)
                .max()
                .unwrap_or(0),
        });
        let slot = LibraryProfileSlot {
            library_id: library.id.clone(),
            profile_slot,
            quality_profile_id,
            position,
            placement: input.placement,
        };
        self.services
            .library
            .quality_profile_slots
            .upsert_library_profile_slot(&slot)
            .await?;
        self.runtime.acquisition.added_profile_keys.invalidate();
        self.runtime.acquisition.target_cache.mark_everything();
        Ok(slot)
    }

    /// Remove an added quality profile from a library. What acquisition
    /// tracked under it for the library's titles is retired; files are not
    /// touched.
    pub async fn remove_library_profile_slot(
        &self,
        actor: &User,
        library_id: &str,
        profile_slot: &str,
    ) -> AppResult<bool> {
        let library = self.profile_slot_library(library_id).await?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        let profile_slot = parse_added_key(profile_slot)?;
        // The store retires the key's acquisition state in the same
        // transaction that removes the key.
        let removed = self
            .services
            .library
            .quality_profile_slots
            .delete_library_profile_slot(&library.id, &profile_slot)
            .await;
        self.runtime.acquisition.added_profile_keys.invalidate();
        self.runtime.acquisition.target_cache.mark_everything();
        removed
    }

    pub async fn list_title_profile_slot_overrides(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<Vec<TitleProfileSlotOverride>> {
        let title = self.profile_slot_title(title_id).await?;
        self.require_library_management_permission(actor, &title.library_id)
            .await?;
        self.services
            .library
            .quality_profile_slots
            .list_title_profile_slot_overrides(&title.id)
            .await
    }

    /// Set a title's own choice for one of its library's added quality
    /// profiles. Switching it off retires what acquisition tracked under it
    /// for the title.
    pub async fn set_title_profile_slot_override(
        &self,
        actor: &User,
        title_id: &str,
        input: TitleProfileSlotOverrideInput,
    ) -> AppResult<TitleProfileSlotOverride> {
        let title = self.profile_slot_title(title_id).await?;
        self.require_library_management_permission(actor, &title.library_id)
            .await?;
        let profile_slot = parse_added_key(&input.profile_slot)?;
        let slots = &self.services.library.quality_profile_slots;
        let library_slots = slots.list_library_profile_slots(&title.library_id).await?;
        let Some(library_slot) = library_slots
            .iter()
            .find(|slot| slot.profile_slot == profile_slot)
        else {
            return Err(AppError::validation_refused(
                reasons::UNKNOWN_KEY,
                "The title's library does not add a quality profile under that key.",
            ));
        };
        if input.enabled && library_slot.placement == ProfileSlotPlacement::SameFolder {
            self.ensure_same_folder_template_names_quality_profile(&title.facet)
                .await?;
        }
        let quality_profile_id = input
            .quality_profile_id
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty());
        // A profile switched off acquires nothing, so the quality profile it
        // keeps for later is checked only when it is switched on. A saved
        // choice gone stale never stops switching the profile off.
        if input.enabled
            && let Some(quality_profile_id) = quality_profile_id.as_deref()
        {
            self.require_known_quality_profile(quality_profile_id)
                .await?;
            let main = self.resolve_quality_profile_for_title(&title).await?;
            if main.id == quality_profile_id {
                return Err(AppError::validation_refused(
                    reasons::SAME_AS_MAIN_PROFILE,
                    "That quality profile is already the title's main quality profile.",
                ));
            }
            let effective = slots
                .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
                .await?
                .remove(&title.id)
                .unwrap_or_default();
            if effective.iter().any(|slot| match slot {
                EffectiveProfileSlot::Added {
                    profile_slot: other,
                    quality_profile_id: other_profile,
                    ..
                } => other != &profile_slot && other_profile == quality_profile_id,
                EffectiveProfileSlot::Main => false,
            }) {
                return Err(AppError::validation_refused(
                    reasons::DUPLICATE_PROFILE,
                    "The title already keeps files under that quality profile.",
                ));
            }
        }
        let choice = TitleProfileSlotOverride {
            title_id: title.id.clone(),
            profile_slot: profile_slot.clone(),
            enabled: input.enabled,
            quality_profile_id,
        };
        // Switching the key off retires its acquisition state for the title
        // in the same transaction that stores the choice.
        slots.upsert_title_profile_slot_override(&choice).await?;
        self.forget_title_profile_slots(&title.id);
        Ok(choice)
    }

    /// Drop a title's own choice, so the library's stands again.
    pub async fn remove_title_profile_slot_override(
        &self,
        actor: &User,
        title_id: &str,
        profile_slot: &str,
    ) -> AppResult<bool> {
        let title = self.profile_slot_title(title_id).await?;
        self.require_library_management_permission(actor, &title.library_id)
            .await?;
        let profile_slot = parse_added_key(profile_slot)?;
        let removed = self
            .services
            .library
            .quality_profile_slots
            .delete_title_profile_slot_override(&title.id, &profile_slot)
            .await;
        self.forget_title_profile_slots(&title.id);
        removed
    }

    /// The library's added quality profiles under `keys`, each once, for an
    /// approval that switches them off on the title it creates. A key that
    /// is not one of the library's added quality profiles, including the
    /// main quality profile's, is refused. Reads nothing for an empty list,
    /// else the library's added profiles once.
    pub(crate) async fn library_added_profile_keys(
        &self,
        library_id: &str,
        keys: &[String],
    ) -> AppResult<Vec<ProfileSlot>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut seen = std::collections::HashSet::with_capacity(keys.len());
        let mut parsed: Vec<ProfileSlot> = Vec::with_capacity(keys.len());
        for key in keys {
            let key = parse_added_key(key)?;
            if seen.insert(key.clone()) {
                parsed.push(key);
            }
        }
        let library_keys = self
            .services
            .library
            .quality_profile_slots
            .list_library_profile_slots(library_id)
            .await?
            .into_iter()
            .map(|slot| slot.profile_slot)
            .collect::<std::collections::HashSet<_>>();
        if parsed.iter().any(|key| !library_keys.contains(key)) {
            return Err(AppError::validation_refused(
                reasons::UNKNOWN_KEY,
                "The request's library does not add a quality profile under that key.",
            ));
        }
        Ok(parsed)
    }

    /// A title's own choice changes which quality profiles it keeps and which
    /// profile each one judges with: its targets are derived again, missing
    /// and cutoff alike, on the next walk.
    fn forget_title_profile_slots(&self, title_id: &str) {
        self.runtime.acquisition.added_profile_keys.invalidate();
        self.runtime.acquisition.target_cache.mark_title(title_id);
    }
}
