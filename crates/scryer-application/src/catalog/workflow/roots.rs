/// How long one root-folder stat may take before its usage reports as
/// unavailable. Generous for a healthy mount; a dead network mount never
/// answers at all.
const STORAGE_ROOT_STAT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LibraryRootFolder {
    /// The root's own id, which titles record as their root folder.
    pub root_id: String,
    pub library_id: String,
    pub library_name: String,
    pub facet: MediaFacet,
    pub path: String,
    pub normalized_path: String,
}
pub(crate) fn normalize_library_root_path(path: &str) -> String {
    scryer_domain::normalize_library_root_path(path)
}
pub(crate) fn library_path_is_under_root(path: &str, root: &str) -> bool {
    let normalized_path = normalize_library_root_path(path);
    let normalized_root = normalize_library_root_path(root);
    if normalized_path.is_empty() || normalized_root.is_empty() {
        return false;
    }

    #[cfg(windows)]
    let separator = "\\";
    #[cfg(not(windows))]
    let separator = "/";

    let descendant_prefix = if normalized_root.ends_with(separator) {
        normalized_root.clone()
    } else {
        format!("{normalized_root}{separator}")
    };

    normalized_path == normalized_root || normalized_path.starts_with(&descendant_prefix)
}
/// The folder a title records as its own, when it records one.
fn title_owned_folder_path(title: &scryer_domain::Title) -> Option<String> {
    title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// The id of `library`'s configured root that contains `path`, most specific
/// first. `None` when `path` is under none of them.
pub(crate) fn library_root_id_containing_path(library: &Library, path: &str) -> Option<String> {
    let path = path.trim();
    if path.is_empty() {
        return None;
    }
    library
        .roots
        .iter()
        .filter(|root| library_path_is_under_root(path, &root.path))
        .max_by_key(|root| normalize_library_root_path(&root.path).len())
        .map(|root| root.id.clone())
}

pub(crate) fn library_root_paths_overlap(left: &str, right: &str) -> bool {
    library_path_is_under_root(left, right) || library_path_is_under_root(right, left)
}
pub(crate) fn library_root_folders_from_libraries(
    libraries: &[Library],
    facet: Option<&MediaFacet>,
) -> Vec<LibraryRootFolder> {
    let mut roots = Vec::new();
    for library in libraries {
        if facet.is_some_and(|facet| library.facet != *facet) {
            continue;
        }

        for root in &library.roots {
            let path = root.path.trim();
            let normalized_path = normalize_library_root_path(path);
            if normalized_path.is_empty() {
                continue;
            }
            roots.push(LibraryRootFolder {
                root_id: root.id.clone(),
                library_id: library.id.clone(),
                library_name: library.name.clone(),
                facet: library.facet.clone(),
                path: path.to_string(),
                normalized_path,
            });
        }
    }
    roots
}
pub(crate) fn submission_scopes_overlap(
    title_id: &str,
    existing: &SubmissionScope,
    requested: &SubmissionScope,
    episodes: &[Episode],
) -> bool {
    let existing_submission = submission_for_scope(title_id, existing);
    if wanted_item_candidates_for_submission_scope(title_id, requested, episodes)
        .iter()
        .any(|(item, collection_id)| {
            submission_blocks_wanted_item(&existing_submission, item, collection_id.as_deref())
        })
    {
        return true;
    }

    let requested_submission = submission_for_scope(title_id, requested);
    wanted_item_candidates_for_submission_scope(title_id, existing, episodes)
        .iter()
        .any(|(item, collection_id)| {
            submission_blocks_wanted_item(&requested_submission, item, collection_id.as_deref())
        })
}
impl AppUseCase {
    /// Public root listing uses the same visibility boundary as library listings.
    pub async fn visible_root_folders_for_facet(
        &self,
        actor: &User,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<Vec<scryer_domain::RootFolderEntry>> {
        let libraries = self
            .list_libraries_for_permission(
                actor,
                Some(facet.clone()),
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        Ok(libraries
            .iter()
            .flat_map(|library| root_folder_entries_from_library_roots(&library.roots))
            .collect())
    }

    /// Return the configured root folders for a facet.
    ///
    /// Reads canonical roots from the facet's default library. Legacy
    /// `<facet>.root_folders` and `<facet>.path` settings are maintained only
    /// as compatibility mirrors and are reconciled during startup.
    pub async fn root_folders_for_facet(
        &self,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<Vec<scryer_domain::RootFolderEntry>> {
        let handler = self.facet_registry.get(facet);
        let default_path = handler.map(|h| h.default_library_path()).unwrap_or("/data");

        if let Some(library) = self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
        {
            let entries = root_folder_entries_from_library_roots(&library.roots);

            if !entries.is_empty() {
                return Ok(entries);
            }
        }

        Ok(vec![scryer_domain::RootFolderEntry {
            path: default_path.to_string(),
            is_default: true,
        }])
    }
}
impl AppUseCase {
    pub(crate) async fn resolve_title_root_folder_id_for_library(
        &self,
        library_id: &str,
        root_folder_id: Option<&str>,
    ) -> AppResult<String> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::error_reasons::catalog::LIBRARY_NOT_FOUND, format!("library {library_id}")))?;
        let root = match root_folder_id
            .map(str::trim)
            .filter(|root_folder_id| !root_folder_id.is_empty())
        {
            Some(root_folder_id) => library
                .roots
                .iter()
                .find(|root| root.id == root_folder_id)
                .ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::catalog::ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY, "rootFolderId must reference a root on the title library".to_string())
                })?,
            None => library
                .roots
                .iter()
                .find(|root| root.is_default)
                .or_else(|| library.roots.first())
                .ok_or_else(|| {
                    AppError::validation_refused(crate::error_reasons::catalog::ROOT_REQUIRED, "title library must have at least one root folder".to_string())
                })?,
        };
        Ok(root.id.clone())
    }

    /// The configured root of `library_id` that contains `path`.
    ///
    /// This is the same path-containment rule the 0.19 backfill migration used
    /// to assign root ids, and it is the invariant the library scan and the
    /// renamer maintain: a title's root id names the root its files are
    /// actually under. The most specific (longest) matching root wins, so
    /// nested roots resolve to the inner one. `None` means the path lies under
    /// no configured root of that library.
    pub(crate) async fn library_root_folder_id_containing_path(
        &self,
        library_id: &str,
        path: &str,
    ) -> AppResult<Option<String>> {
        let path = path.trim();
        if path.is_empty() {
            return Ok(None);
        }
        let Some(library) = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
        else {
            return Ok(None);
        };
        Ok(library_root_id_containing_path(&library, path))
    }

    /// The library a scan pipeline run walks, loaded once so the per-title root
    /// heal (#224) can take its equal-root early return without a query.
    /// A missing library is not an error here: the heal simply falls back to
    /// loading per title.
    pub(crate) async fn library_by_id_for_scan_root_heal(
        &self,
        library_id: &str,
    ) -> AppResult<Option<Library>> {
        self.services.catalog.libraries.get_by_id(library_id).await
    }

    /// Point `title` at the configured root that actually contains
    /// `folder_path`, returning whether the stored root id changed.
    ///
    /// The heal is evidence-based rather than a user reassignment — the files
    /// *are* under that root — so it writes the same field a completed root
    /// move writes (`update_metadata`'s `root_folder_id`) instead of moving
    /// anything. A title an in-flight location operation owns is left alone:
    /// that operation's plan was built against the root id as it stands.
    pub(crate) async fn heal_title_root_folder_id_for_folder(
        &self,
        entry: &'static crate::location::ownership_guard::GuardedEntry,
        title: &mut scryer_domain::Title,
        folder_path: &str,
    ) -> AppResult<bool> {
        let Some(library) = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await?
        else {
            return Ok(false);
        };
        self.heal_title_root_folder_id_in_library(entry, &library, title, folder_path)
            .await
    }

    /// [`Self::heal_title_root_folder_id_for_folder`] against a library the
    /// caller already holds.
    ///
    /// The library scan heals every title it touches, so it loads the library
    /// once per pipeline run and calls this: a title whose root id is already
    /// correct — the overwhelming majority — then costs no query at all.
    pub(crate) async fn heal_title_root_folder_id_in_library(
        &self,
        entry: &'static crate::location::ownership_guard::GuardedEntry,
        library: &Library,
        title: &mut scryer_domain::Title,
        folder_path: &str,
    ) -> AppResult<bool> {
        let Some(root_folder_id) = library_root_id_containing_path(library, folder_path) else {
            tracing::debug!(
                title_id = %title.id,
                folder_path = %folder_path,
                "title folder lies under no configured root of its library; leaving its root id alone"
            );
            return Ok(false);
        };
        if root_folder_id == title.root_folder_id {
            return Ok(false);
        }
        if let Some(denied) = self
            .location_ownership_denial_for_title(entry, &title.id)
            .await?
        {
            tracing::info!(
                title_id = %title.id,
                folder_path = %folder_path,
                reason = %denied.message(),
                "skipping title root-folder heal while a location operation owns the title"
            );
            return Ok(false);
        }
        self.services
            .catalog
            .titles
            .update_metadata(&title.id, None, None, None, Some(root_folder_id.clone()))
            .await?;
        tracing::info!(
            title_id = %title.id,
            folder_path = %folder_path,
            previous_root_folder_id = %title.root_folder_id,
            root_folder_id = %root_folder_id,
            "healed title root folder id to the configured root containing its folder"
        );
        title.root_folder_id = root_folder_id;
        Ok(true)
    }

    /// [`Self::heal_title_root_folder_id_for_folder`] against the folder the
    /// title already records as its own. A title with no folder has no
    /// evidence to heal from.
    pub(crate) async fn heal_title_root_folder_id_for_owned_folder(
        &self,
        entry: &'static crate::location::ownership_guard::GuardedEntry,
        title: &mut scryer_domain::Title,
    ) -> AppResult<bool> {
        let Some(folder_path) = title_owned_folder_path(title) else {
            return Ok(false);
        };
        self.heal_title_root_folder_id_for_folder(entry, title, &folder_path)
            .await
    }

    /// [`Self::heal_title_root_folder_id_for_owned_folder`] against a library
    /// the caller already holds.
    pub(crate) async fn heal_title_root_folder_id_for_owned_folder_in_library(
        &self,
        entry: &'static crate::location::ownership_guard::GuardedEntry,
        library: &Library,
        title: &mut scryer_domain::Title,
    ) -> AppResult<bool> {
        let Some(folder_path) = title_owned_folder_path(title) else {
            return Ok(false);
        };
        self.heal_title_root_folder_id_in_library(entry, library, title, &folder_path)
            .await
    }

    pub(crate) async fn title_root_folder_path_override(
        &self,
        title: &scryer_domain::Title,
    ) -> AppResult<String> {
        self.title_root_folder_path_for_parts(
            &title.root_folder_id,
            &title.library_id,
            &title.facet,
        )
        .await
    }

    pub async fn title_root_folder_path_for_parts(
        &self,
        root_folder_id: &str,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<String> {
        self.title_root_folder_path_in_library(root_folder_id, library_id, facet, None)
            .await
    }

    /// As [`Self::title_root_folder_path_for_parts`], reading `library` when the
    /// caller already holds that library's row and fetching it otherwise.
    async fn title_root_folder_path_in_library(
        &self,
        root_folder_id: &str,
        library_id: &str,
        facet: &MediaFacet,
        library: Option<scryer_domain::Library>,
    ) -> AppResult<String> {
        let root_folder_id = root_folder_id.trim();
        if root_folder_id.is_empty() {
            return Err(AppError::Repository(
                "title root folder id cannot be empty".to_string(),
            ));
        }
        let library = match library.filter(|library| library.id == library_id) {
            Some(library) => library,
            None => self
                .services
                .catalog
                .libraries
                .get_by_id(library_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::catalog::LIBRARY_NOT_FOUND,
                        format!("library {library_id}"),
                    )
                })?,
        };
        if library.facet != *facet {
            return Err(AppError::Repository(format!(
                "title root folder library {library_id} does not match title facet {}",
                facet.as_str()
            )));
        }
        library
            .roots
            .into_iter()
            .find(|root| root.id == root_folder_id)
            .map(|root| root.path)
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "title root folder id {root_folder_id} is not configured on library {library_id}"
                ))
            })
    }

    /// Root-folder path for a title as the caller may see it. The caller must
    /// hold View on the library; the path itself is only returned to callers
    /// with privileged access, and is `None` for everyone else.
    pub async fn title_root_folder_path_for_viewer(
        &self,
        actor: &User,
        root_folder_id: &str,
        library_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<Option<String>> {
        self.title_root_folder_path_for_viewer_loading(
            actor,
            root_folder_id,
            library_id,
            facet,
            || async { Ok(None) },
        )
        .await
    }

    /// As [`Self::title_root_folder_path_for_viewer`], taking the library row
    /// from `load_library` (a request's batched loader) once access is
    /// established. A `None` from it falls back to reading the row directly.
    pub async fn title_root_folder_path_for_viewer_loading<F, Fut>(
        &self,
        actor: &User,
        root_folder_id: &str,
        library_id: &str,
        facet: &MediaFacet,
        load_library: F,
    ) -> AppResult<Option<String>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = AppResult<Option<scryer_domain::Library>>>,
    {
        self.require_library_permission(actor, library_id, scryer_domain::LibraryPermission::View)
            .await?;
        if !self
            .has_privileged_library_access(actor, library_id)
            .await?
        {
            return Ok(None);
        }
        let library = load_library().await?;
        self.title_root_folder_path_in_library(root_folder_id, library_id, facet, library)
            .await
            .map(Some)
    }
}
impl AppUseCase {
    /// Return every configured library root for a facet across all libraries.
    pub(crate) async fn all_library_root_folders_for_facet(
        &self,
        facet: &scryer_domain::MediaFacet,
    ) -> AppResult<Vec<LibraryRootFolder>> {
        let libraries = self.services.catalog.libraries.list(None).await?;
        Ok(library_root_folders_from_libraries(&libraries, Some(facet)))
    }
}
impl AppUseCase {
    /// Return every configured library root across all facets and libraries.
    ///
    /// These are the roots workflows run on. A check that keeps files out of a
    /// library, or a folder from being deleted, reads
    /// [`Self::all_library_root_paths`] instead.
    pub(crate) async fn all_library_root_folders(&self) -> AppResult<Vec<LibraryRootFolder>> {
        let libraries = self.services.catalog.libraries.list(None).await?;
        Ok(library_root_folders_from_libraries(&libraries, None))
    }

    /// The path of every library root that must stay protected: the roots
    /// workflows run on, and those of libraries whose facet cannot be read.
    pub(crate) async fn all_library_root_paths(&self) -> AppResult<Vec<String>> {
        let mut paths = self
            .all_library_root_folders()
            .await?
            .into_iter()
            .map(|root| root.path)
            .collect::<Vec<_>>();
        paths.extend(self.unreadable_library_root_paths().await?);
        Ok(paths)
    }

    /// The roots of the libraries whose stored facet cannot be read.
    pub(crate) async fn unreadable_library_root_paths(&self) -> AppResult<Vec<String>> {
        Ok(self
            .services
            .catalog
            .libraries
            .list_unreadable()
            .await?
            .into_iter()
            .flat_map(|library| library.root_paths)
            .collect())
    }
}
impl AppUseCase {
    /// Return one usage row per (library, root) pair the caller holds
    /// privileged access to.
    ///
    /// Root paths say where media lives on disk, so only libraries in
    /// [`AppUseCase::privileged_library_ids`] contribute rows; an actor with no
    /// privileged library is refused.
    /// Rows are deduplicated by normalized path within each library, and each
    /// unique filesystem path is stat'ed at most once per call even when several
    /// libraries share it. `used_bytes` and `total_bytes` are `None` when the
    /// filesystem cannot be inspected (a failed stat, or a non-unix build).
    pub async fn storage_root_usage(&self, actor: &User) -> AppResult<Vec<StorageRootUsage>> {
        let privileged = self
            .require_privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let libraries = self
            .list_libraries_for_permission(actor, None, scryer_domain::LibraryPermission::View)
            .await?
            .into_iter()
            .filter(|library| privileged.contains(&library.id))
            .collect::<Vec<_>>();
        let roots = library_root_folders_from_libraries(&libraries, None);

        let mut seen = HashSet::new();
        let mut unique_paths: HashMap<String, String> = HashMap::new();
        let mut dedup_roots = Vec::new();
        for root in roots {
            if !seen.insert((root.library_id.clone(), root.normalized_path.clone())) {
                continue;
            }
            unique_paths
                .entry(root.normalized_path.clone())
                .or_insert_with(|| root.path.clone());
            dedup_roots.push(root);
        }

        // Each unique root is answered from the capacity sampler's cache while
        // it is current. Otherwise it is read off the async runtime, each
        // behind its own timeout: a dead network mount (an unresponsive NFS or
        // SMB server) blocks the call indefinitely, and one such mount must not
        // hang the dashboard or blank the healthy roots beside it.
        let mut stats = tokio::task::JoinSet::new();
        for (normalized, path) in unique_paths {
            let capacity = self.runtime.health.storage_capacity.clone();
            stats.spawn(async move {
                let space = capacity
                    .current_or_refresh(&path, STORAGE_ROOT_STAT_TIMEOUT)
                    .await;
                // Read from the sample that call left: no further disk call.
                let caveat = capacity.caveat(&path);
                (normalized, space, caveat)
            });
        }
        let mut usage_by_path: HashMap<String, Option<(i64, i64)>> = HashMap::new();
        let mut caveat_by_path = HashMap::new();
        while let Some(joined) = stats.join_next().await {
            if let Ok((normalized, space, caveat)) = joined {
                if let Some(caveat) = caveat {
                    caveat_by_path.insert(normalized.clone(), caveat);
                }
                usage_by_path.insert(normalized, space.and_then(library_root_filesystem_usage));
            }
        }

        Ok(dedup_roots
            .into_iter()
            .map(|root| {
                let usage = usage_by_path.get(&root.normalized_path).copied().flatten();
                StorageRootUsage {
                    root_id: root.root_id,
                    path: root.path,
                    library_id: root.library_id,
                    library_name: root.library_name,
                    facet: root.facet,
                    used_bytes: usage.map(|(used, _)| used),
                    total_bytes: usage.map(|(_, total)| total),
                    capacity_caveat: caveat_by_path.get(&root.normalized_path).copied(),
                }
            })
            .collect())
    }

    /// The managed bytes of each library in `library_ids` the actor holds
    /// privileged access to, from the catalog alone: the figure each
    /// library's own catalog reports, read in one pass. A library the actor
    /// may not manage, or with no tracked media file, is left out.
    pub async fn library_managed_bytes(
        &self,
        actor: &User,
        library_ids: &[String],
    ) -> AppResult<Vec<crate::LibraryManagedBytes>> {
        let privileged = self
            .require_privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let library_ids = library_ids
            .iter()
            .filter(|library_id| privileged.contains(*library_id))
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if library_ids.is_empty() {
            return Ok(Vec::new());
        }
        self.services
            .catalog
            .titles
            .list_library_managed_bytes(&library_ids)
            .await
    }

    /// The managed bytes under each storage root in `roots`, given as
    /// `(library_id, root_id)` and answered in the same order, with each
    /// library's whole figure beside it: `(root_bytes, library_bytes)`. Read
    /// from the catalog alone, in one pass. A root of a library the actor may
    /// not manage, or with no tracked media file, holds `(0, 0)`.
    pub async fn storage_root_managed_bytes(
        &self,
        actor: &User,
        roots: &[(String, String)],
    ) -> AppResult<Vec<(i64, i64)>> {
        let privileged = self
            .require_privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let library_ids = roots
            .iter()
            .map(|(library_id, _)| library_id)
            .filter(|library_id| privileged.contains(*library_id))
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if library_ids.is_empty() {
            return Ok(vec![(0, 0); roots.len()]);
        }
        let rows = self
            .services
            .catalog
            .titles
            .list_library_root_managed_bytes(&library_ids)
            .await?;
        Ok(storage_root_managed_bytes(&rows, roots))
    }
}

/// Each root's `(root_bytes, library_bytes)`, in the order of `roots`, from
/// the rows `list_library_root_managed_bytes` read. A root holds the bytes of
/// the titles that record it. A library with one root gives that root its
/// whole figure, so titles recording a root the library no longer has are
/// counted there; with several roots there is no telling where such titles
/// lie, and they count toward the library's figure alone.
pub(crate) fn storage_root_managed_bytes(
    rows: &[crate::LibraryRootManagedBytes],
    roots: &[(String, String)],
) -> Vec<(i64, i64)> {
    let mut root_count: HashMap<&str, usize> = HashMap::new();
    for (library_id, _) in roots {
        *root_count.entry(library_id.as_str()).or_default() += 1;
    }
    let mut by_root: HashMap<(&str, &str), i64> = HashMap::new();
    let mut by_library: HashMap<&str, i64> = HashMap::new();
    for row in rows {
        let library_id = row.library_id.as_str();
        let total = by_library.entry(library_id).or_default();
        *total = total.saturating_add(row.managed_bytes);
        if let Some(root_id) = row.root_folder_id.as_deref() {
            let own = by_root.entry((library_id, root_id)).or_default();
            *own = own.saturating_add(row.managed_bytes);
        }
    }
    roots
        .iter()
        .map(|(library_id, root_id)| {
            let library = by_library.get(library_id.as_str()).copied().unwrap_or(0);
            let own = if root_count.get(library_id.as_str()) == Some(&1) {
                library
            } else {
                by_root
                    .get(&(library_id.as_str(), root_id.as_str()))
                    .copied()
                    .unwrap_or(0)
            };
            (own, library)
        })
        .collect()
}

#[cfg(test)]
mod storage_root_managed_bytes_tests {
    use super::*;

    fn row(library: &str, root: Option<&str>, bytes: i64) -> crate::LibraryRootManagedBytes {
        crate::LibraryRootManagedBytes {
            library_id: library.into(),
            root_folder_id: root.map(str::to_string),
            managed_bytes: bytes,
        }
    }

    fn root(library: &str, root: &str) -> (String, String) {
        (library.into(), root.into())
    }

    #[test]
    fn each_root_holds_its_own_titles_and_a_lone_root_its_whole_library() {
        let rows = [
            row("movies", Some("main"), 2_000),
            row("movies", Some("second"), 50),
            row("movies", Some("gone"), 7),
            row("series", Some("tv"), 3_000),
            row("series", Some("gone"), 5),
            row("series", None, 1),
        ];
        let roots = [
            root("movies", "main"),
            root("movies", "second"),
            root("series", "tv"),
            root("anime", "empty"),
        ];
        assert_eq!(
            storage_root_managed_bytes(&rows, &roots),
            vec![(2_000, 2_057), (50, 2_057), (3_006, 3_006), (0, 0)]
        );
    }
}

/// Used and total bytes of a probed filesystem, or `None` when a figure does
/// not fit an `i64`. It is the *available* figure that excludes the blocks
/// reserved for root, so the used figure reported here (total minus available)
/// includes them.
fn library_root_filesystem_usage(space: crate::helpers::FilesystemSpace) -> Option<(i64, i64)> {
    let used = space.total_bytes.saturating_sub(space.available_bytes);
    Some((
        i64::try_from(used).ok()?,
        i64::try_from(space.total_bytes).ok()?,
    ))
}
impl AppUseCase {
    /// Return the configured root folders for a concrete library.
    ///
    /// If a stale title points at a missing or empty library, fall back to the
    /// facet default roots so existing data remains importable.
    pub(crate) async fn root_folders_for_library(
        &self,
        library_id: &str,
        fallback_facet: &scryer_domain::MediaFacet,
    ) -> AppResult<Vec<scryer_domain::RootFolderEntry>> {
        if let Some(library) = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
        {
            if library.facet != *fallback_facet {
                warn!(
                    library_id = %library.id,
                    library_facet = library.facet.as_str(),
                    title_facet = fallback_facet.as_str(),
                    "library facet does not match title facet; falling back to facet default roots"
                );
                return self.root_folders_for_facet(fallback_facet).await;
            }

            let entries = root_folder_entries_from_library_roots(&library.roots);
            if !entries.is_empty() {
                return Ok(entries);
            }
            warn!(
                library_id = %library.id,
                facet = library.facet.as_str(),
                "library has no roots; falling back to facet default roots"
            );
        } else {
            warn!(
                library_id,
                facet = fallback_facet.as_str(),
                "library is missing; falling back to facet default roots"
            );
        }

        self.root_folders_for_facet(fallback_facet).await
    }
}

#[cfg(test)]
mod tests {
    use super::library_path_is_under_root;

    #[test]
    fn root_containment_handles_unix_root() {
        assert!(library_path_is_under_root("/media/movies", "/"));
    }

    #[test]
    fn root_containment_handles_windows_drive_root() {
        assert!(library_path_is_under_root("C:\\Media\\Movies", "C:\\"));
    }

    #[test]
    fn root_containment_handles_unc_share_root() {
        assert!(library_path_is_under_root(
            "\\\\server\\share\\Movies",
            "\\\\server\\share\\"
        ));
    }
}
