//! The paged list of a library's media files, or of one title's, and the
//! values its filters offer.
//!
//! Every filter, order, page and total is the store's. This module decides
//! which libraries the caller may read and what a caller without privileged
//! access is shown of a file.

use std::collections::{BTreeSet, HashMap, HashSet};

use scryer_domain::{LibraryPermission, MediaFacet, ProfileSlot, User};

use crate::types::file_name_only;
use crate::{AppError, AppResult, AppUseCase, MediaFileRole, SortDirection, VideoCodec};

/// The most values one filter list may name.
pub const MAX_MEDIA_FILE_FILTER_VALUES: usize = 500;

/// The most values the filter options offer for one filter.
pub const MAX_MEDIA_FILE_FILTER_OPTIONS: usize = 500;

/// Why a request naming or listing media files was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaFileRequestRefusal {
    /// A season was given without the title it belongs to.
    SeasonWithoutTitle,
    /// One filter names more values than a single read accepts.
    TooManyFilterValues,
    /// A bulk delete names no file.
    NoFileChosen,
    /// A bulk delete names more files than one request accepts.
    TooManyFilesChosen,
    /// A bulk delete names files of more than one facet.
    FilesSpanFacets,
    /// Every file a bulk delete names is excluded from it.
    NoFileDeletable,
}

impl MediaFileRequestRefusal {
    pub const ALL: &'static [Self] = &[
        Self::SeasonWithoutTitle,
        Self::TooManyFilterValues,
        Self::NoFileChosen,
        Self::TooManyFilesChosen,
        Self::FilesSpanFacets,
        Self::NoFileDeletable,
    ];

    /// The stable code sent for this refusal.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SeasonWithoutTitle => "MEDIA_FILES_SEASON_WITHOUT_TITLE",
            Self::TooManyFilterValues => "MEDIA_FILES_TOO_MANY_FILTER_VALUES",
            Self::NoFileChosen => "MEDIA_FILES_NONE_CHOSEN",
            Self::TooManyFilesChosen => "MEDIA_FILES_TOO_MANY_CHOSEN",
            Self::FilesSpanFacets => "MEDIA_FILES_SPAN_FACETS",
            Self::NoFileDeletable => "MEDIA_FILES_NONE_DELETABLE",
        }
    }

    /// The refusal a code names; `None` for a code this enum does not own.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|refusal| refusal.as_str() == code)
    }

    fn message(self) -> &'static str {
        match self {
            Self::SeasonWithoutTitle => "A season can only be chosen together with its title.",
            Self::TooManyFilterValues => "A filter names too many values.",
            Self::NoFileChosen => "At least one media file is required.",
            Self::TooManyFilesChosen => "Too many media files were chosen for one delete.",
            Self::FilesSpanFacets => "The chosen media files belong to more than one facet.",
            Self::NoFileDeletable => "None of the chosen media files can be deleted.",
        }
    }

    pub(crate) fn into_error(self) -> AppError {
        AppError::validation_refused(self.as_str(), self.message())
    }
}

/// What the media file page is ordered by. Every order ends with the file id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibraryMediaFileSortKey {
    /// Title sort name, then season, episode and file path.
    #[default]
    Title,
    Size,
    /// Quality tier, lowest first when ascending; an unknown quality is the
    /// lowest.
    Quality,
    /// Release group, case-blind; a file without one comes first when
    /// ascending.
    ReleaseGroup,
    /// When the file was cataloged.
    Added,
}

/// The files a caller asked about, narrowed to what it may read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryMediaFileScope {
    pub facet: MediaFacet,
    /// The libraries read. Never empty when a store is asked.
    pub library_ids: Vec<String>,
    /// The libraries among `library_ids` whose release groups the caller may
    /// see. A file of any other library reads as having none.
    pub release_group_library_ids: Vec<String>,
    pub title_id: Option<String>,
}

impl LibraryMediaFileScope {
    /// Whether every file in scope shows its release group.
    pub fn shows_every_release_group(&self) -> bool {
        self.library_ids
            .iter()
            .all(|library_id| self.release_group_library_ids.contains(library_id))
    }
}

/// Conditions on the listed files, all of which must hold. An empty list
/// keeps every file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryMediaFileFilter {
    /// Keep files covering an episode of this season.
    pub season_number: Option<i32>,
    /// Text the title's name or the file's name contains, case-blind.
    pub search: Option<String>,
    pub quality_labels: Vec<String>,
    pub release_groups: Vec<String>,
    pub roles: Vec<MediaFileRole>,
    /// Keep series files linked to no episode and no film of the series.
    pub unassigned_only: bool,
}

/// What a media file page read returns; a part not asked for costs nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LibraryMediaFileProjection {
    pub items: bool,
    pub totals: bool,
    pub quality_profile_names: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryMediaFilePageRequest {
    pub scope: LibraryMediaFileScope,
    pub filter: LibraryMediaFileFilter,
    pub sort: LibraryMediaFileSortKey,
    pub direction: SortDirection,
    pub limit: usize,
    pub offset: usize,
    pub projection: LibraryMediaFileProjection,
}

/// One media file as the page lists it. A file covering several episodes is
/// one row naming its lowest one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryMediaFileRow {
    pub id: String,
    pub title_id: String,
    pub title_name: String,
    pub title_year: Option<i32>,
    /// The title's own quality profile, read only when profile names were asked
    /// for.
    pub title_quality_profile_id: Option<String>,
    pub library_id: String,
    pub facet: MediaFacet,
    pub profile_slot: ProfileSlot,
    pub episode_id: Option<String>,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub episode_title: Option<String>,
    /// How many episodes the file covers.
    pub episode_count: i32,
    pub role: MediaFileRole,
    pub file_path: String,
    pub size_bytes: i64,
    pub quality_label: Option<String>,
    pub release_group: Option<String>,
    /// The languages of the file's audio, as its analysis found them.
    pub audio_languages: Vec<String>,
    pub video_codec: Option<VideoCodec>,
    pub video_width: Option<i32>,
    pub video_height: Option<i32>,
    pub video_hdr_format: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_channels: Option<i32>,
    pub quality_profile_name: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LibraryMediaFileTotals {
    pub count: i64,
    pub size_bytes: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryMediaFilePage {
    pub items: Vec<LibraryMediaFileRow>,
    pub totals: LibraryMediaFileTotals,
}

/// The distinct values present among a scope's files, in display order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryMediaFileFilterOptions {
    pub quality_labels: Vec<String>,
    pub release_groups: Vec<String>,
}

/// The files a caller asks to list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryMediaFileSelection {
    pub facet: MediaFacet,
    /// Empty for every library of the facet the caller may read.
    pub library_ids: Vec<String>,
    pub title_id: Option<String>,
}

/// Order and window of a media file page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryMediaFileWindow {
    pub sort: LibraryMediaFileSortKey,
    pub direction: SortDirection,
    pub limit: usize,
    pub offset: usize,
}

fn distinct_non_empty(values: Vec<String>) -> Vec<String> {
    values
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl AppUseCase {
    /// The scope `actor` may read of `selection`; `None` when that is nothing.
    async fn library_media_file_scope(
        &self,
        actor: &User,
        selection: LibraryMediaFileSelection,
    ) -> AppResult<Option<LibraryMediaFileScope>> {
        let mut library_ids = self
            .authorized_library_ids(
                actor,
                Some(selection.facet.clone()),
                LibraryPermission::View,
            )
            .await?;
        let requested = selection
            .library_ids
            .iter()
            .map(|library_id| library_id.trim())
            .filter(|library_id| !library_id.is_empty())
            .collect::<HashSet<_>>();
        if !requested.is_empty() {
            library_ids.retain(|library_id| requested.contains(library_id.as_str()));
        }
        if library_ids.is_empty() {
            return Ok(None);
        }
        let privileged = self
            .privileged_library_ids(actor, Some(selection.facet.clone()))
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let release_group_library_ids = library_ids
            .iter()
            .filter(|library_id| privileged.contains(*library_id))
            .cloned()
            .collect();
        Ok(Some(LibraryMediaFileScope {
            facet: selection.facet,
            library_ids,
            release_group_library_ids,
            title_id: selection
                .title_id
                .map(|title_id| title_id.trim().to_string())
                .filter(|title_id| !title_id.is_empty()),
        }))
    }

    /// One page of the media files in `selection`, across the libraries
    /// `actor` may read. A title or library it may not read lists nothing.
    ///
    /// A caller without privileged access to a file's library is shown the
    /// file's name in place of its path and no release group, as elsewhere;
    /// filtering and ordering by release group see the same.
    pub async fn library_media_files_page(
        &self,
        actor: &User,
        selection: LibraryMediaFileSelection,
        mut filter: LibraryMediaFileFilter,
        window: LibraryMediaFileWindow,
        projection: LibraryMediaFileProjection,
    ) -> AppResult<LibraryMediaFilePage> {
        filter.quality_labels = distinct_non_empty(filter.quality_labels);
        filter.release_groups = distinct_non_empty(filter.release_groups);
        filter.search = filter
            .search
            .map(|search| search.trim().to_string())
            .filter(|search| !search.is_empty());
        if filter.quality_labels.len() > MAX_MEDIA_FILE_FILTER_VALUES
            || filter.release_groups.len() > MAX_MEDIA_FILE_FILTER_VALUES
        {
            return Err(MediaFileRequestRefusal::TooManyFilterValues.into_error());
        }
        let names_a_title = selection
            .title_id
            .as_deref()
            .is_some_and(|title_id| !title_id.trim().is_empty());
        if filter.season_number.is_some() && !names_a_title {
            return Err(MediaFileRequestRefusal::SeasonWithoutTitle.into_error());
        }
        let Some(scope) = self.library_media_file_scope(actor, selection).await? else {
            return Ok(LibraryMediaFilePage::default());
        };
        let privileged = scope
            .release_group_library_ids
            .iter()
            .cloned()
            .collect::<HashSet<_>>();
        let library_ids = scope.library_ids.clone();
        let mut page = self
            .services
            .library
            .media_files
            .library_media_files_page(&LibraryMediaFilePageRequest {
                scope,
                filter,
                sort: window.sort,
                direction: window.direction,
                limit: window.limit,
                offset: window.offset,
                projection,
            })
            .await?;
        if projection.quality_profile_names {
            self.name_library_media_file_profiles(actor, &library_ids, &mut page.items)
                .await?;
        }
        for row in &mut page.items {
            if !privileged.contains(&row.library_id) {
                row.file_path = file_name_only(&row.file_path).to_string();
                row.release_group = None;
            }
        }
        Ok(page)
    }

    /// Names the quality profile each row is filed under. The main profile
    /// resolves from one read of the settings; the profiles a library adds
    /// are read once, for the titles on the page that use one.
    async fn name_library_media_file_profiles(
        &self,
        actor: &User,
        library_ids: &[String],
        rows: &mut [LibraryMediaFileRow],
    ) -> AppResult<()> {
        if rows.is_empty() {
            return Ok(());
        }
        let names = self.title_catalog_profile_names(library_ids).await?;
        let added_title_ids = rows
            .iter()
            .filter(|row| !row.profile_slot.is_main())
            .map(|row| row.title_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let added = if added_title_ids.is_empty() {
            HashMap::new()
        } else {
            self.title_quality_profiles(actor, &added_title_ids).await?
        };
        for row in rows {
            row.quality_profile_name = if row.profile_slot.is_main() {
                names
                    .name_for_scopes(
                        row.title_quality_profile_id.as_deref(),
                        &row.library_id,
                        &row.facet,
                    )
                    .map(str::to_string)
            } else {
                added
                    .get(&row.title_id)
                    .and_then(|profiles| {
                        profiles
                            .iter()
                            .find(|profile| profile.profile_slot == row.profile_slot)
                    })
                    .and_then(|profile| profile.quality_profile_name.clone())
            };
        }
        Ok(())
    }

    /// The quality labels and release groups present among the files of
    /// `selection` that `actor` may read.
    pub async fn library_media_file_filter_options(
        &self,
        actor: &User,
        selection: LibraryMediaFileSelection,
    ) -> AppResult<LibraryMediaFileFilterOptions> {
        let Some(scope) = self.library_media_file_scope(actor, selection).await? else {
            return Ok(LibraryMediaFileFilterOptions::default());
        };
        self.services
            .library
            .media_files
            .library_media_file_filter_options(&scope, MAX_MEDIA_FILE_FILTER_OPTIONS)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusal_codes_are_distinct_and_read_back() {
        let codes = MediaFileRequestRefusal::ALL
            .iter()
            .map(|refusal| refusal.as_str())
            .collect::<HashSet<_>>();
        assert_eq!(codes.len(), MediaFileRequestRefusal::ALL.len());
        for refusal in MediaFileRequestRefusal::ALL {
            assert_eq!(
                MediaFileRequestRefusal::parse(refusal.as_str()),
                Some(*refusal)
            );
            assert!(refusal.as_str().starts_with("MEDIA_FILES_"));
        }
        assert_eq!(MediaFileRequestRefusal::parse("MEDIA_FILES_OTHER"), None);
    }
}
