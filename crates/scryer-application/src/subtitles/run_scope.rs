//! What a recorded subtitle run works on, as its `operation_type` keeps it.

const EPISODE_SEARCH: &str = "episode_subtitle_search";
const GENERATION: &str = "subtitle_generation";

/// The scope of a subtitle run that works in one library. It is written into
/// the run when it is recorded, so who may see the run is decided from the
/// library it was started in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SubtitleRunScope {
    /// A search for chosen episodes of one title.
    EpisodeSearch {
        library_id: String,
        title_id: String,
    },
    /// A text subtitle made from an image subtitle of one media file.
    Generation {
        library_id: String,
        media_file_id: String,
    },
}

impl SubtitleRunScope {
    /// The library the run works in.
    pub(crate) fn library_id(&self) -> &str {
        match self {
            Self::EpisodeSearch { library_id, .. } | Self::Generation { library_id, .. } => {
                library_id
            }
        }
    }

    /// The scope as a run stores it.
    pub(crate) fn to_stored(&self) -> String {
        let (kind, library_id, subject) = match self {
            Self::EpisodeSearch {
                library_id,
                title_id,
            } => (EPISODE_SEARCH, library_id, title_id),
            Self::Generation {
                library_id,
                media_file_id,
            } => (GENERATION, library_id, media_file_id),
        };
        format!("{kind}:{library_id}:{subject}")
    }

    /// The scope a stored `operation_type` names. One that names no library,
    /// or a kind this build does not know, has none.
    pub(crate) fn from_stored(stored: &str) -> Option<Self> {
        let (kind, scope) = stored.split_once(':')?;
        let (library_id, subject) = scope.split_once(':')?;
        if library_id.is_empty() || subject.is_empty() {
            return None;
        }
        let library_id = library_id.to_string();
        let subject = subject.to_string();
        match kind {
            EPISODE_SEARCH => Some(Self::EpisodeSearch {
                library_id,
                title_id: subject,
            }),
            GENERATION => Some(Self::Generation {
                library_id,
                media_file_id: subject,
            }),
            _ => None,
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn a_stored_run_scope_reads_back_and_one_without_a_library_has_none() {
        let search = SubtitleRunScope::EpisodeSearch {
            library_id: "library-a".to_string(),
            title_id: "title-1".to_string(),
        };
        assert_eq!(
            search.to_stored(),
            "episode_subtitle_search:library-a:title-1"
        );
        let generation = SubtitleRunScope::Generation {
            library_id: "library-b".to_string(),
            media_file_id: "file-1".to_string(),
        };
        assert_eq!(
            generation.to_stored(),
            "subtitle_generation:library-b:file-1"
        );
        for scope in [search, generation] {
            assert_eq!(
                SubtitleRunScope::from_stored(&scope.to_stored()),
                Some(scope)
            );
        }
        for stored in [
            "subtitle_generation:file-1",
            "subtitle_generation::file-1",
            "subtitle_generation:library-b:",
            "subtitle_missing_search",
            "unknown_kind:library-a:file-1",
            "",
        ] {
            assert_eq!(SubtitleRunScope::from_stored(stored), None, "{stored}");
        }
    }
}
