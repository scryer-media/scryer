//! Commands of the Sonarr/Radarr compatibility API.
//!
//! A search command starts the per-item acquisition search the Wanted page
//! starts, once per movie or episode it names. A command is stored with the
//! user who posted it and the job runs it started, under an Arr id of its own,
//! so its poster can read it back for as long as its runs are kept.
//! Housekeeping drops a command once its runs are gone.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use scryer_domain::{LibraryPermission, MediaFacet, Title, User};

use super::{ArrCommandRecord, ArrCommandRunRow, ArrCompatScope, ArrIdKind, refusal};
use crate::{
    AcquisitionSearchRequest, AppError, AppResult, AppUseCase, JobKey, JobRun, JobRunStatus,
    WantedKind,
};

/// The most records one command may name.
pub const ARR_COMMAND_MAX_IDS: usize = 1_000;

const TITLE_SCOPE: &str = "title:";
const EPISODE_SCOPE: &str = "episode:";

/// The commands this API runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrCommandName {
    /// Radarr's search of the movies in `movieIds`.
    MoviesSearch,
    /// Sonarr's search of the episodes in `episodeIds`.
    EpisodeSearch,
}

impl ArrCommandName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MoviesSearch => "MoviesSearch",
            Self::EpisodeSearch => "EpisodeSearch",
        }
    }

    /// The display name the Arr reports beside the name.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::MoviesSearch => "Movies Search",
            Self::EpisodeSearch => "Episode Search",
        }
    }

    /// The body field that carries the ids.
    pub fn ids_field(self) -> &'static str {
        match self {
            Self::MoviesSearch => "movieIds",
            Self::EpisodeSearch => "episodeIds",
        }
    }

    /// The command `name` asks for, matched without regard to case as the
    /// Arr does.
    pub fn parse(name: &str) -> Option<Self> {
        [Self::MoviesSearch, Self::EpisodeSearch]
            .into_iter()
            .find(|command| command.as_str().eq_ignore_ascii_case(name.trim()))
    }
}

/// A command's state in the Arr's terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrCommandStatus {
    Queued,
    Started,
    Completed,
    Failed,
}

impl ArrCommandStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Started => "started",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }

    /// The Arr's `result` for a command in this state.
    pub fn result(self) -> &'static str {
        match self {
            Self::Completed => "successful",
            Self::Failed => "unsuccessful",
            Self::Queued | Self::Started => "unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrCommandView {
    pub arr_id: i64,
    pub name: ArrCommandName,
    /// The Arr ids the command names, in the order it names them.
    pub ids: Vec<i64>,
    pub status: ArrCommandStatus,
    pub queued: DateTime<Utc>,
    pub started: Option<DateTime<Utc>>,
    pub ended: Option<DateTime<Utc>>,
}

/// A command just started, with the job runs it started.
#[derive(Clone, Debug)]
pub struct ArrCommandStarted {
    pub view: ArrCommandView,
    pub run_ids: Vec<String>,
}

/// One job run of a command, as far as a command reports it.
#[derive(Clone, Debug)]
struct CommandRun {
    status: JobRunStatus,
    queued_at: DateTime<Utc>,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
    scope_key: Option<String>,
}

fn parse_time(value: Option<&str>) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value?)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

fn scope_key(progress_json: Option<&str>) -> Option<String> {
    let progress: serde_json::Value = scryer_codec::json::from_str(progress_json?).ok()?;
    progress["search"]["scopeKey"].as_str().map(str::to_owned)
}

impl CommandRun {
    fn from_row(row: &ArrCommandRunRow) -> Option<Self> {
        let queued_at = parse_time(Some(&row.created_at))?;
        Some(Self {
            status: row.status,
            queued_at,
            started_at: parse_time(row.started_at.as_deref()),
            completed_at: parse_time(row.completed_at.as_deref()),
            scope_key: scope_key(row.progress_json.as_deref()),
        })
    }

    fn from_active(run: &JobRun) -> Self {
        Self {
            status: run.status,
            queued_at: run.started_at,
            started_at: Some(run.started_at),
            completed_at: run.completed_at,
            scope_key: scope_key(run.progress_json.as_deref()),
        }
    }

    fn state(&self) -> ArrCommandStatus {
        match self.status {
            JobRunStatus::Queued => ArrCommandStatus::Queued,
            // A paused run resumes and a cancelling one has not stopped yet:
            // both are still unfinished to a tool waiting on the command.
            JobRunStatus::Discovering
            | JobRunStatus::Running
            | JobRunStatus::Paused
            | JobRunStatus::Cancelling => ArrCommandStatus::Started,
            JobRunStatus::Completed | JobRunStatus::Warning => ArrCommandStatus::Completed,
            // A cancelled run did not do its work.
            JobRunStatus::Failed | JobRunStatus::Cancelled => ArrCommandStatus::Failed,
        }
    }
}

/// A command's state from its runs: queued until any starts, started while
/// any is unfinished, failed when any failed, otherwise completed.
/// `finished_elsewhere` says that runs not given here have already finished.
fn aggregate(runs: &[CommandRun], finished_elsewhere: bool) -> ArrCommandStatus {
    let states: Vec<ArrCommandStatus> = runs.iter().map(CommandRun::state).collect();
    let unfinished = states
        .iter()
        .any(|state| matches!(state, ArrCommandStatus::Queued | ArrCommandStatus::Started));
    if unfinished {
        let any_progress = finished_elsewhere
            || states
                .iter()
                .any(|state| !matches!(state, ArrCommandStatus::Queued));
        return if any_progress {
            ArrCommandStatus::Started
        } else {
            ArrCommandStatus::Queued
        };
    }
    if states.contains(&ArrCommandStatus::Failed) {
        ArrCommandStatus::Failed
    } else {
        ArrCommandStatus::Completed
    }
}

/// The command a run was started for, from the item its search names.
fn run_target(run: &CommandRun) -> Option<(ArrCommandName, &str)> {
    let key = run.scope_key.as_deref()?;
    if let Some(id) = key.strip_prefix(TITLE_SCOPE) {
        return Some((ArrCommandName::MoviesSearch, id));
    }
    key.strip_prefix(EPISODE_SCOPE)
        .map(|id| (ArrCommandName::EpisodeSearch, id))
}

impl AppUseCase {
    /// Start `name` for the records `arr_ids` name. `None` when any id names
    /// nothing `scope` may read; nothing is started then. Every id is checked,
    /// and the caller's permission and the facets are checked once per
    /// library and facet, before the first search starts.
    pub async fn arr_compat_start_command(
        &self,
        actor: &User,
        name: ArrCommandName,
        arr_ids: &[i64],
        scope: &ArrCompatScope,
    ) -> AppResult<Option<ArrCommandStarted>> {
        let mut seen = HashSet::new();
        let ids: Vec<i64> = arr_ids
            .iter()
            .copied()
            .filter(|id| seen.insert(*id))
            .collect();
        if ids.is_empty() {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::CommandIdsRequired,
                format!("{} must name at least one id", name.ids_field()),
            ));
        }
        if ids.len() > ARR_COMMAND_MAX_IDS {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::CommandTooManyIds,
                format!(
                    "{} may name at most {ARR_COMMAND_MAX_IDS} ids",
                    name.ids_field()
                ),
            ));
        }
        let (titles, scope_keys): (Vec<Title>, Vec<String>) = match name {
            ArrCommandName::MoviesSearch => {
                let found = self.arr_compat_titles_by_arr_ids(&ids, scope).await?;
                if found.len() != ids.len() {
                    return Ok(None);
                }
                found
                    .into_iter()
                    .map(|(_, title)| {
                        let key = format!("{TITLE_SCOPE}{}", title.id);
                        (title, key)
                    })
                    .unzip()
            }
            ArrCommandName::EpisodeSearch => {
                let found = self.arr_compat_episodes_by_arr_ids(&ids, scope).await?;
                if found.len() != ids.len() {
                    return Ok(None);
                }
                found
                    .into_iter()
                    .map(|episode| {
                        let key = format!("{EPISODE_SCOPE}{}", episode.episode_id);
                        (episode.title, key)
                    })
                    .unzip()
            }
        };
        let mut libraries: Vec<&str> = titles.iter().map(|t| t.library_id.as_str()).collect();
        libraries.sort_unstable();
        libraries.dedup();
        for library_id in libraries {
            self.require_library_permission(actor, library_id, LibraryPermission::ManageTitles)
                .await?;
        }
        let mut facets: Vec<&MediaFacet> = Vec::new();
        for title in &titles {
            if !facets.contains(&&title.facet) {
                facets.push(&title.facet);
            }
        }
        for facet in facets {
            self.ensure_facet_enabled(facet, "Search").await?;
        }

        let mut run_ids = Vec::with_capacity(scope_keys.len());
        for key in scope_keys {
            let run = self
                .start_acquisition_search_job(
                    actor,
                    AcquisitionSearchRequest {
                        automatic: false,
                        wanted_kind: WantedKind::Missing,
                        facet: None,
                        library_ids: Vec::new(),
                        title_id: None,
                        season_number: None,
                        wanted_item_id: Some(key),
                        // The scope key names the quality profile.
                        profile_slot: None,
                    },
                )
                .await?;
            if !run_ids.contains(&run.id) {
                run_ids.push(run.id);
            }
        }
        let arr_id = self
            .arr_compat()
            .create_command(&actor.id, &run_ids)
            .await?;
        let rows = self.arr_compat().command_runs(&run_ids).await?;
        let runs: Vec<CommandRun> = rows.iter().filter_map(CommandRun::from_row).collect();
        let status = aggregate(&runs, false);
        Ok(Some(ArrCommandStarted {
            view: command_view(arr_id, name, ids, &runs, status),
            run_ids,
        }))
    }

    /// The command `arr_id` names, when `actor` posted it, any of its runs is
    /// still kept and every item it searches that still exists lies in
    /// `scope`. Whose runs they are does not matter: a command for an item
    /// another user is already searching reports that search.
    pub async fn arr_compat_command(
        &self,
        actor: &User,
        arr_id: i64,
        scope: &ArrCompatScope,
    ) -> AppResult<Option<ArrCommandView>> {
        let Some(record) = self.arr_compat().command(arr_id).await? else {
            return Ok(None);
        };
        if record.actor_user_id != actor.id {
            return Ok(None);
        }
        let rows = self.arr_compat().command_runs(&record.run_ids).await?;
        if rows.is_empty() {
            return Ok(None);
        }
        let runs: Vec<CommandRun> = rows.iter().filter_map(CommandRun::from_row).collect();
        let status = aggregate(&runs, false);
        let mut views = self
            .command_views(vec![(arr_id, runs, status)], scope)
            .await?;
        Ok(views.pop())
    }

    /// The commands `actor` posted that still have a waiting or running
    /// search, read from the active runs, and whose items that still exist
    /// all lie in `scope`. `commands` holds the commands this process
    /// started, by Arr id.
    pub async fn arr_compat_active_commands(
        &self,
        actor: &User,
        commands: &HashMap<i64, ArrCommandRecord>,
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<ArrCommandView>> {
        let active: HashMap<String, JobRun> = self
            .runtime
            .jobs
            .job_run_tracker
            .list_active()
            .await
            .into_iter()
            .filter(|run| run.job_key == JobKey::AcquisitionSearch)
            .map(|run| (run.id.clone(), run))
            .collect();
        let mut commands: Vec<(i64, Vec<CommandRun>, ArrCommandStatus)> = commands
            .iter()
            .filter(|(_, record)| record.actor_user_id == actor.id)
            .filter_map(|(arr_id, record)| {
                let runs: Vec<CommandRun> = record
                    .run_ids
                    .iter()
                    .filter_map(|id| active.get(id))
                    .map(CommandRun::from_active)
                    .collect();
                if runs.is_empty() {
                    return None;
                }
                let status = aggregate(&runs, runs.len() < record.run_ids.len());
                Some((*arr_id, runs, status))
            })
            .collect();
        commands.sort_by_key(|(arr_id, _, _)| *arr_id);
        self.command_views(commands, scope).await
    }

    /// The ids of the searches waiting or running now.
    pub async fn arr_compat_active_search_run_ids(&self) -> HashSet<String> {
        self.runtime
            .jobs
            .job_run_tracker
            .list_active()
            .await
            .into_iter()
            .filter(|run| run.job_key == JobKey::AcquisitionSearch)
            .map(|run| run.id)
            .collect()
    }

    /// Views of commands from their runs, with the ids each names read in one
    /// batch per kind. A command whose runs name no item is left out, and so
    /// is one naming an item that exists outside `scope`: in another library,
    /// one the caller may no longer read, or another facet's.
    async fn command_views(
        &self,
        commands: Vec<(i64, Vec<CommandRun>, ArrCommandStatus)>,
        scope: &ArrCompatScope,
    ) -> AppResult<Vec<ArrCommandView>> {
        let mut titles = Vec::new();
        let mut episodes = Vec::new();
        for (_, runs, _) in &commands {
            for (name, id) in runs.iter().filter_map(run_target) {
                match name {
                    ArrCommandName::MoviesSearch => titles.push(id.to_owned()),
                    ArrCommandName::EpisodeSearch => episodes.push(id.to_owned()),
                }
            }
        }
        titles.sort_unstable();
        titles.dedup();
        episodes.sort_unstable();
        episodes.dedup();
        let out_of_scope = self
            .arr_compat_items_out_of_scope(&titles, &episodes, scope)
            .await?;
        let title_ids = self.arr_compat().arr_ids(ArrIdKind::Title, &titles).await?;
        let episode_ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::Episode, &episodes)
            .await?;
        Ok(commands
            .into_iter()
            .filter_map(|(arr_id, runs, status)| {
                if runs
                    .iter()
                    .filter_map(run_target)
                    .any(|(name, id)| match name {
                        ArrCommandName::MoviesSearch => out_of_scope.0.contains(id),
                        ArrCommandName::EpisodeSearch => out_of_scope.1.contains(id),
                    })
                {
                    return None;
                }
                let mut name = None;
                let mut ids = Vec::new();
                for (run_name, id) in runs.iter().filter_map(run_target) {
                    name.get_or_insert(run_name);
                    let arr = match run_name {
                        ArrCommandName::MoviesSearch => title_ids.get(id),
                        ArrCommandName::EpisodeSearch => episode_ids.get(id),
                    };
                    if let Some(arr) = arr
                        && !ids.contains(arr)
                    {
                        ids.push(*arr);
                    }
                }
                Some(command_view(arr_id, name?, ids, &runs, status))
            })
            .collect())
    }

    /// The ids among the titles `title_ids`, then among the episodes
    /// `episode_ids`, that name a record existing outside `scope`. One read
    /// of the episodes and one of their titles and the named titles together.
    async fn arr_compat_items_out_of_scope(
        &self,
        title_ids: &[String],
        episode_ids: &[String],
        scope: &ArrCompatScope,
    ) -> AppResult<(HashSet<String>, HashSet<String>)> {
        let episodes = if episode_ids.is_empty() {
            Vec::new()
        } else {
            self.arr_compat().episodes_by_ids(episode_ids).await?
        };
        let mut wanted: Vec<String> = title_ids.to_vec();
        wanted.extend(episodes.iter().map(|episode| episode.title_id.clone()));
        wanted.sort_unstable();
        wanted.dedup();
        if wanted.is_empty() {
            return Ok((HashSet::new(), HashSet::new()));
        }
        let outside: HashSet<String> = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(&wanted, super::ARR_COMPAT_TITLE_PROJECTION)
            .await?
            .into_iter()
            .filter(|title| !scope.allows(title))
            .map(|title| title.id)
            .collect();
        let titles = title_ids
            .iter()
            .filter(|id| outside.contains(*id))
            .cloned()
            .collect();
        let episodes = episodes
            .into_iter()
            .filter(|episode| outside.contains(&episode.title_id))
            .map(|episode| episode.id)
            .collect();
        Ok((titles, episodes))
    }
}

fn command_view(
    arr_id: i64,
    name: ArrCommandName,
    ids: Vec<i64>,
    runs: &[CommandRun],
    status: ArrCommandStatus,
) -> ArrCommandView {
    let queued = runs
        .iter()
        .map(|run| run.queued_at)
        .min()
        .unwrap_or_else(Utc::now);
    let started = (status != ArrCommandStatus::Queued)
        .then(|| {
            runs.iter()
                .filter(|run| run.status != JobRunStatus::Queued)
                .filter_map(|run| run.started_at)
                .min()
        })
        .flatten();
    let ended = matches!(
        status,
        ArrCommandStatus::Completed | ArrCommandStatus::Failed
    )
    .then(|| runs.iter().filter_map(|run| run.completed_at).max())
    .flatten();
    ArrCommandView {
        arr_id,
        name,
        ids,
        status,
        queued,
        started,
        ended,
    }
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use super::*;

    fn run(status: JobRunStatus) -> CommandRun {
        CommandRun {
            status,
            queued_at: Utc::now(),
            started_at: None,
            completed_at: None,
            scope_key: None,
        }
    }

    #[test]
    fn a_command_is_queued_until_any_run_starts() {
        use JobRunStatus::*;
        let status = |runs: &[JobRunStatus], elsewhere| {
            aggregate(
                &runs.iter().copied().map(run).collect::<Vec<_>>(),
                elsewhere,
            )
        };
        assert_eq!(status(&[Queued, Queued], false), ArrCommandStatus::Queued);
        assert_eq!(status(&[Queued], true), ArrCommandStatus::Started);
        assert_eq!(status(&[Queued, Running], false), ArrCommandStatus::Started);
        assert_eq!(
            status(&[Queued, Completed], false),
            ArrCommandStatus::Started
        );
        assert_eq!(status(&[Failed, Running], false), ArrCommandStatus::Started);
        assert_eq!(
            status(&[Completed, Failed], false),
            ArrCommandStatus::Failed
        );
        assert_eq!(
            status(&[Completed, Warning], false),
            ArrCommandStatus::Completed
        );
    }

    #[test]
    fn command_names_match_without_regard_to_case() {
        assert_eq!(
            ArrCommandName::parse("episodesearch"),
            Some(ArrCommandName::EpisodeSearch)
        );
        assert_eq!(
            ArrCommandName::parse("MoviesSearch"),
            Some(ArrCommandName::MoviesSearch)
        );
        assert_eq!(ArrCommandName::parse("RefreshMonitoredDownloads"), None);
    }

    #[test]
    fn a_run_names_its_command_from_the_item_it_searches() {
        let mut movie = run(JobRunStatus::Queued);
        movie.scope_key = scope_key(Some(r#"{"search":{"scopeKey":"title:t-1"}}"#));
        assert_eq!(
            run_target(&movie),
            Some((ArrCommandName::MoviesSearch, "t-1"))
        );
        let mut episode = run(JobRunStatus::Queued);
        episode.scope_key = scope_key(Some(r#"{"search":{"scopeKey":"episode:e-1"}}"#));
        assert_eq!(
            run_target(&episode),
            Some((ArrCommandName::EpisodeSearch, "e-1"))
        );
    }
}
