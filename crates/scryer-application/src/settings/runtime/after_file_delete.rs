/// What deleting a set of files does to monitoring when the request does not
/// say, over every library the files are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StopMonitoringDefault {
    /// Every library stops monitoring. Also the answer for no file at all,
    /// which is the built-in default.
    #[default]
    Stop,
    /// Every library keeps monitoring.
    Keep,
    /// The libraries differ; each file follows its own.
    Mixed,
}

impl StopMonitoringDefault {
    fn of(choices: impl IntoIterator<Item = AfterFileDelete>) -> Self {
        let mut choices = choices.into_iter();
        let Some(first) = choices.next() else {
            return Self::default();
        };
        if choices.any(|choice| choice != first) {
            return Self::Mixed;
        }
        match first {
            AfterFileDelete::StopMonitoring => Self::Stop,
            AfterFileDelete::KeepMonitoring => Self::Keep,
        }
    }
}

/// Scope ids whose stored value was already reported as unknown.
static UNKNOWN_AFTER_FILE_DELETE_REPORTED: LazyLock<std::sync::Mutex<HashSet<String>>> =
    LazyLock::new(|| std::sync::Mutex::new(HashSet::new()));

/// One stored value. A value this version does not know counts as unset, so
/// the next tier answers; it is logged once for its scope.
fn parse_after_file_delete(scope_id: &str, raw_value: &str) -> Option<AfterFileDelete> {
    let value = crate::catalog::release_search::normalize_setting_string_value(raw_value)?;
    let parsed = AfterFileDelete::from_stored(&value);
    if parsed.is_none()
        && UNKNOWN_AFTER_FILE_DELETE_REPORTED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(scope_id.to_string())
    {
        warn!(
            key_name = AFTER_FILE_DELETE_KEY,
            scope_id, "stored setting value is not known; using the next tier"
        );
    }
    parsed
}

impl AppUseCase {
    /// The values saved for `scope_ids`, which are library ids and facet
    /// names, in one read. A scope without a known saved value is absent.
    async fn read_after_file_delete_choices(
        &self,
        scope_ids: &[String],
    ) -> AppResult<HashMap<String, AfterFileDelete>> {
        if scope_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = self
            .services
            .config
            .settings
            .list_setting_json_explicit_for_scope_ids(
                SETTINGS_SCOPE_SYSTEM,
                AFTER_FILE_DELETE_KEY,
                scope_ids,
            )
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|(scope_id, raw_value)| {
                let choice = parse_after_file_delete(&scope_id, &raw_value)?;
                Some((scope_id, choice))
            })
            .collect())
    }

    /// What deleting a file does to monitoring in one library: the library's
    /// own choice, if it has one, and the choice in effect.
    pub(crate) async fn library_after_file_delete(
        &self,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<(Option<AfterFileDelete>, AfterFileDelete)> {
        let saved = self
            .read_after_file_delete_choices(&[
                library_id.to_string(),
                facet.as_str().to_string(),
            ])
            .await?;
        let library = saved.get(library_id).copied();
        let effective = library
            .or_else(|| saved.get(facet.as_str()).copied())
            .unwrap_or_default();
        Ok((library, effective))
    }

    /// What deleting a file does to monitoring in a facet's libraries that
    /// have no choice of their own.
    pub(crate) async fn facet_after_file_delete(
        &self,
        facet: &MediaFacet,
    ) -> AppResult<AfterFileDelete> {
        let saved = self
            .read_after_file_delete_choices(&[facet.as_str().to_string()])
            .await?;
        Ok(saved.get(facet.as_str()).copied().unwrap_or_default())
    }

    /// The choice in effect in each library that holds one of `titles`, by
    /// library id: the library's, else its facet's, else
    /// [`AfterFileDelete::StopMonitoring`]. One read for all of them.
    pub(crate) async fn after_file_delete_by_library(
        &self,
        titles: &[Title],
    ) -> AppResult<HashMap<String, AfterFileDelete>> {
        let facets = titles
            .iter()
            .map(|title| (title.library_id.clone(), title.facet.as_str().to_string()))
            .collect::<HashMap<_, _>>();
        let scope_ids = facets
            .iter()
            .flat_map(|(library_id, facet)| [library_id.clone(), facet.clone()])
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let saved = self.read_after_file_delete_choices(&scope_ids).await?;
        Ok(facets
            .into_iter()
            .map(|(library_id, facet)| {
                let choice = saved
                    .get(&library_id)
                    .or_else(|| saved.get(&facet))
                    .copied()
                    .unwrap_or_default();
                (library_id, choice)
            })
            .collect())
    }

    /// What deleting files of `title_ids` does to monitoring when the request
    /// does not say. Titles the actor cannot see are left out.
    pub async fn stop_monitoring_default_for_titles(
        &self,
        actor: &User,
        title_ids: &[String],
    ) -> AppResult<StopMonitoringDefault> {
        let title_ids = title_ids
            .iter()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if title_ids.is_empty() {
            return Ok(StopMonitoringDefault::default());
        }
        let permissions = self.library_permission_context(actor, None).await?;
        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids)
            .await?
            .into_iter()
            .filter(|title| {
                permissions.allows(&title.library_id, scryer_domain::LibraryPermission::View)
            })
            .collect::<Vec<_>>();
        Ok(StopMonitoringDefault::of(
            self.after_file_delete_by_library(&titles)
                .await?
                .into_values(),
        ))
    }

    /// [`Self::stop_monitoring_default_for_titles`] for the title that holds
    /// one media file.
    pub async fn stop_monitoring_default_for_media_file(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<StopMonitoringDefault> {
        let title_ids = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .map(|file| file.title_id)
            .into_iter()
            .collect::<Vec<_>>();
        self.stop_monitoring_default_for_titles(actor, &title_ids)
            .await
    }
}
