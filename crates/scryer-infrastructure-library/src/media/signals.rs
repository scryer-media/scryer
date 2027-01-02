//! Dual-dialect storage for media-server watch signals.
//!
//! Three tables: the normalized per-user observations, the roster of links a
//! sweep read them through, and one sync-state row per connection. Two more
//! hold the audience read: every account's plays, linked or not, and when
//! each connection's audience was last read in full. Two more hold every
//! account's favourites and, per account, whether its last read counts.
//!
//! # The generation swap
//!
//! [`MediaServerSignalStore::replace_participant_signals`] is the only write
//! that matters, and it is the reason `sync_generation` exists. Providers
//! answer "what has this person played", never "what has this person unplayed",
//! so the absence of an item in a sweep is the only evidence that it is no
//! longer played. The swap turns that absence into a deletion:
//!
//! 1. take the participant's next generation number,
//! 2. upsert every observed row at that generation,
//! 3. delete the participant's rows still sitting at an older one.
//!
//! Upsert rather than delete-then-insert, so a row that survives a sweep keeps
//! its identity and `created_at`. All three steps run in one transaction: a
//! crash between them would otherwise leave a participant with a half-deleted
//! history that reads as "stopped watching".
//!
//! The same transaction records the link the read went through in
//! `media_server_signal_roster`. The watch gate counts a link as observed only
//! through that row, so a roster entry and the signals it vouches for are
//! committed together or not at all.
//!
//! # Provider neutrality
//!
//! Nothing here is Jellyfin-specific. `provider` is a stored column, so the
//! Emby and Plex adapters write through this same store unchanged.

use async_trait::async_trait;
use scryer_application::media_server_signals::{WatchedDiscoveryIdentities, WatchedIdentity};
use scryer_application::{
    AppError, AppResult, AudienceFavorite, AudienceFavoriteAccount, AudienceFavoriteAccountRead,
    AudienceFavoriteRead, AudiencePlay, AudienceRead, MediaServerSignalRepository,
    SignalRosterEntry, SignalRosterLink, ViewerTitleHistory,
};
use scryer_domain::{
    MediaServerProvider, MediaServerSignalKind, MediaServerSignalSyncState, NewUserMediaSignal,
    UserMediaSignal,
};
use std::collections::{HashMap, HashSet};

mod watched_identities;

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

/// How many of a user's newest plays the recently played titles are drawn from.
/// A series fills a row per episode, so this is well past the titles asked for,
/// while a long history still costs one bounded index walk.
const RECENT_PLAY_ROWS: i64 = 1000;

/// One user's recently played titles. The inner read walks
/// `idx_media_server_signals_recent_plays` from the newest play backwards and
/// never touches the table; only its bounded rows are grouped.
const RECENTLY_PLAYED_TITLES_SQL: &str =
    "SELECT scryer_title_id, MAX(last_played_at) AS last_played_at
       FROM (SELECT scryer_title_id, last_played_at
               FROM media_server_user_media_signals
              WHERE scryer_user_id = {}
                AND played = {}
                AND last_played_at >= {}
                AND scryer_title_id IS NOT NULL
              ORDER BY last_played_at DESC
              LIMIT {}) AS recent
      GROUP BY scryer_title_id
      ORDER BY MAX(last_played_at) DESC, scryer_title_id
      LIMIT {}";

/// Most favourites with no recent play one history adds.
const VIEWER_FAVORITE_ROWS: i64 = 200;

/// The titles one user marked as a favourite, played or not. The user's few
/// roster rows lead into the favourites by the prefix of their primary key, so
/// only that user's own accounts are read. The join is written as a cross join
/// because SQLite keeps that table order; left to choose, it walks every
/// account's favourites in title order to serve the sort.
const VIEWER_FAVORITE_TITLES_SQL: &str = "SELECT DISTINCT favorite.scryer_title_id
       FROM media_server_signal_roster roster
       CROSS JOIN media_server_audience_favorites favorite
      WHERE roster.scryer_user_id = {}
        AND favorite.connection_id = roster.connection_id
        AND favorite.external_account_id = roster.external_user_id
        AND favorite.scryer_title_id IS NOT NULL
      ORDER BY favorite.scryer_title_id
      LIMIT {}";

/// One user's totals for the given titles, read from
/// `idx_media_server_signals_viewer_title` without touching the table.
fn viewer_title_totals_sql(title_count: usize) -> String {
    let placeholders = vec!["{}"; title_count].join(", ");
    let movie = MediaServerSignalKind::Movie.as_storage_str();
    let episode = MediaServerSignalKind::Episode.as_storage_str();
    format!(
        "SELECT scryer_title_id,
                COUNT(DISTINCT CASE WHEN kind = '{episode}' AND played
                                    THEN scryer_episode_id END) AS finished_episodes,
                COALESCE(MAX(CASE WHEN kind = '{movie}' AND played
                                  THEN play_count END), 0) AS movie_play_count,
                COUNT(CASE WHEN is_favorite THEN 1 END) AS favorite_items
           FROM media_server_user_media_signals
          WHERE scryer_user_id = {{}}
            AND scryer_title_id IN ({placeholders})
          GROUP BY scryer_title_id"
    )
}

#[derive(Clone)]
pub struct MediaServerSignalStore {
    datastore: StoreDatastore,
}

impl MediaServerSignalStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    /// Whether a participant's stored rows, and the roster entry for the link
    /// read through, already say exactly what this sweep read. Two reads, no
    /// write. The roster's sweep and read times are not compared: nothing
    /// decides on them.
    async fn participant_unchanged(
        &self,
        connection_id: &str,
        external_user_id: &str,
        signals: &[&NewUserMediaSignal],
        read_through: Option<&SignalRosterLink>,
    ) -> AppResult<bool> {
        let participant_args = vec![
            SqlArg::Text(connection_id.to_string()),
            SqlArg::Text(external_user_id.to_string()),
        ];
        let stored = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SIGNAL_COMPARED_COLUMNS}
                   FROM media_server_user_media_signals
                  WHERE connection_id = {{}} AND external_user_id = {{}}"
            ),
            &participant_args,
        )
        .await?
        .iter()
        .map(compared_row)
        .collect::<AppResult<HashSet<ComparedSignal>>>()?;
        if stored.len() != signals.len()
            || !signals
                .iter()
                .all(|signal| stored.contains(&compared_signal(signal)))
        {
            return Ok(false);
        }
        let Some(link) = read_through else {
            return Ok(true);
        };
        let roster = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT external_user_id, scryer_user_id, link_verified_at
               FROM media_server_signal_roster
              WHERE connection_id = {} AND link_id = {}",
            &[
                SqlArg::Text(connection_id.to_string()),
                SqlArg::Text(link.link_id.clone()),
            ],
        )
        .await?;
        let Some(row) = roster else {
            return Ok(false);
        };
        Ok(row.text("external_user_id")? == external_user_id
            && row.text("scryer_user_id")? == link.scryer_user_id
            && row
                .opt_timestamp("link_verified_at")?
                .map(|at| at.timestamp_micros())
                == link.link_verified_at.map(|at| at.timestamp_micros()))
    }
}

const SIGNAL_COLUMNS: &str = "id, connection_id, provider, external_user_id, scryer_user_id,
    provider_item_id, kind, scryer_title_id, scryer_episode_id, season_number, played,
    play_count, last_played_at, is_favorite, observed_at, sync_generation, created_at,
    updated_at";

const SIGNAL_INSERT_PREFIX: &str = "INSERT INTO media_server_user_media_signals
        (id, connection_id, provider, external_user_id, scryer_user_id, provider_item_id, kind,
         scryer_title_id, scryer_episode_id, season_number, played, play_count, last_played_at,
         is_favorite, observed_at, sync_generation, created_at, updated_at)";

/// The conflict target is the table's natural key. `id` and `created_at` are
/// deliberately absent from the update list: a row that survives a sweep is the
/// same observation, not a new one.
const SIGNAL_UPSERT_SUFFIX: &str =
    "ON CONFLICT (connection_id, external_user_id, provider_item_id) DO UPDATE SET
         provider = excluded.provider,
         scryer_user_id = excluded.scryer_user_id,
         kind = excluded.kind,
         scryer_title_id = excluded.scryer_title_id,
         scryer_episode_id = excluded.scryer_episode_id,
         season_number = excluded.season_number,
         played = excluded.played,
         play_count = excluded.play_count,
         last_played_at = excluded.last_played_at,
         is_favorite = excluded.is_favorite,
         observed_at = excluded.observed_at,
         sync_generation = excluded.sync_generation,
         updated_at = excluded.updated_at";

const SIGNAL_ROW_WIDTH: usize = 18;

const SYNC_STATE_COLUMNS: &str = "connection_id, provider, enabled, last_started_at,
    last_success_at, last_error, last_error_code, participant_count, signal_count, updated_at";

#[async_trait]
impl MediaServerSignalRepository for MediaServerSignalStore {
    async fn retain_connection_participants(
        &self,
        connection_id: &str,
        participants: &[(String, String)],
    ) -> AppResult<u64> {
        let mut args = vec![SqlArg::Text(connection_id.to_string())];
        let mut retired = String::new();
        if !participants.is_empty() {
            let predicates: Vec<_> = participants
                .iter()
                .map(|(external_id, user_id)| {
                    args.push(SqlArg::Text(external_id.clone()));
                    args.push(SqlArg::Text(user_id.clone()));
                    "(external_user_id = {} AND scryer_user_id = {})"
                })
                .collect();
            retired.push_str(" AND (scryer_user_id IS NULL OR NOT (");
            retired.push_str(&predicates.join(" OR "));
            retired.push_str("))");
        }
        let signals_sql = format!(
            "DELETE FROM media_server_user_media_signals WHERE connection_id = {{}}{retired}"
        );
        // A retired identity leaves the roster with its signals: the gate must
        // never observe a link through a read Scryer no longer holds.
        let roster_sql =
            format!("DELETE FROM media_server_signal_roster WHERE connection_id = {{}}{retired}");
        let identities_sql = format!(
            "DELETE FROM media_server_watched_identities WHERE connection_id = {{}}{retired}"
        );
        // Every sweep asks, and hardly any has someone to retire: then there
        // is nothing to write.
        let mut any_retired = false;
        for table in [
            "media_server_user_media_signals",
            "media_server_signal_roster",
            "media_server_watched_identities",
        ] {
            any_retired = SqlRuntime::fetch_optional(
                self.datastore.read_exec(),
                &format!(
                    "SELECT connection_id FROM {table} WHERE connection_id = {{}}{retired} LIMIT 1"
                ),
                &args,
            )
            .await?
            .is_some();
            if any_retired {
                break;
            }
        }
        if !any_retired {
            return Ok(0);
        }
        SqlRuntime::run_in_transaction(&self.datastore, "retain_signal_participants", move |tx| {
            let signals_sql = signals_sql.clone();
            let roster_sql = roster_sql.clone();
            let identities_sql = identities_sql.clone();
            let args = args.clone();
            Box::pin(async move {
                let removed = SqlRuntime::execute(SqlExec::Tx(tx), &signals_sql, &args).await?;
                SqlRuntime::execute(SqlExec::Tx(tx), &roster_sql, &args).await?;
                SqlRuntime::execute(SqlExec::Tx(tx), &identities_sql, &args).await?;
                Ok(removed)
            })
        })
        .await
    }

    async fn merge_watched_identities(
        &self,
        connection_id: &str,
        external_user_id: &str,
        scryer_user_id: &str,
        seen: &[WatchedIdentity],
        seen_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        watched_identities::merge(
            &self.datastore,
            connection_id,
            external_user_id,
            scryer_user_id,
            seen,
            seen_at,
        )
        .await
    }

    async fn prune_watched_identities(
        &self,
        unseen_since: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        watched_identities::prune(&self.datastore, unseen_since).await
    }

    async fn watched_discovery_identities(
        &self,
        scryer_user_id: &str,
        movie_limit: usize,
        min_finished_episodes: i64,
        series_limit: usize,
    ) -> AppResult<WatchedDiscoveryIdentities> {
        watched_identities::for_discovery(
            &self.datastore,
            scryer_user_id,
            movie_limit,
            min_finished_episodes,
            series_limit,
        )
        .await
    }

    async fn replace_participant_signals(
        &self,
        connection_id: &str,
        external_user_id: &str,
        signals: &[NewUserMediaSignal],
        read_through: Option<&SignalRosterLink>,
    ) -> AppResult<u64> {
        let read_through = read_through.cloned();
        // A provider that lists one item twice would make the batched upsert
        // touch a row twice in one statement, which Postgres refuses outright.
        // Last write wins, matching what a per-row loop would have done.
        let mut seen = HashSet::new();
        let mut deduped: Vec<&NewUserMediaSignal> = Vec::with_capacity(signals.len());
        for signal in signals.iter().rev() {
            if seen.insert(signal.provider_item_id.clone()) {
                deduped.push(signal);
            }
        }
        deduped.reverse();

        // A sweep that read back exactly what is stored, through a link the
        // roster already names, changes nothing: it opens no write at all.
        // The swap would only rewrite every row to restamp it.
        if self
            .participant_unchanged(
                connection_id,
                external_user_id,
                &deduped,
                read_through.as_ref(),
            )
            .await?
        {
            return Ok(deduped.len() as u64);
        }

        let connection_id = connection_id.to_string();
        let external_user_id = external_user_id.to_string();
        let owned = deduped
            .into_iter()
            .cloned()
            .collect::<Vec<NewUserMediaSignal>>();

        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_media_server_participant_signals",
            move |tx| {
                let connection_id = connection_id.clone();
                let external_user_id = external_user_id.clone();
                let owned = owned.clone();
                let read_through = read_through.clone();
                Box::pin(async move {
                    let participant_args = vec![
                        SqlArg::Text(connection_id.clone()),
                        SqlArg::Text(external_user_id.clone()),
                    ];

                    // Read inside the transaction: two sweeps of the same
                    // participant must not pick the same generation and leave
                    // each other's rows looking current.
                    let generation = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT MAX(sync_generation) AS newest
                           FROM media_server_user_media_signals
                          WHERE connection_id = {} AND external_user_id = {}",
                        &participant_args,
                    )
                    .await?
                    .map(|row| row.opt_i64("newest"))
                    .transpose()?
                    .flatten()
                    .unwrap_or(0)
                        + 1;

                    let now = chrono::Utc::now();
                    let rows = owned
                        .iter()
                        .map(|signal| {
                            signal_args(&connection_id, &external_user_id, signal, generation, now)
                        })
                        .collect::<Vec<_>>();

                    SqlRuntime::execute_batch_insert(
                        tx,
                        SIGNAL_INSERT_PREFIX,
                        SIGNAL_ROW_WIDTH,
                        rows,
                        SIGNAL_UPSERT_SUFFIX,
                    )
                    .await?;

                    // Everything the sweep did not just write is gone. This is
                    // the step that makes "no longer played" expressible, and
                    // it is why an empty `signals` is a real write rather than
                    // a no-op.
                    let mut delete_args = participant_args.clone();
                    delete_args.push(SqlArg::I64(generation));
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM media_server_user_media_signals
                          WHERE connection_id = {} AND external_user_id = {}
                            AND sync_generation < {}",
                        &delete_args,
                    )
                    .await?;

                    let remaining = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT COUNT(*) AS signal_count
                           FROM media_server_user_media_signals
                          WHERE connection_id = {} AND external_user_id = {}",
                        &participant_args,
                    )
                    .await?
                    .map(|row| row.i64("signal_count"))
                    .transpose()?
                    .unwrap_or(0);

                    // Last, so a roster entry is only ever committed with the
                    // swap it vouches for: if this write fails, the swap rolls
                    // back with it.
                    if let Some(link) = read_through.as_ref() {
                        record_roster_entry(tx, &connection_id, &external_user_id, link).await?;
                    }

                    Ok(remaining.max(0) as u64)
                })
            },
        )
        .await
    }

    async fn movie_signals_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        self.signals_by_title(title_ids, MediaServerSignalKind::Movie)
            .await
    }

    async fn episode_signals_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        self.signals_by_title(title_ids, MediaServerSignalKind::Episode)
            .await
    }

    async fn viewer_title_history(
        &self,
        scryer_user_id: &str,
        since: chrono::DateTime<chrono::Utc>,
        limit: usize,
    ) -> AppResult<Vec<ViewerTitleHistory>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let limit = i64::try_from(limit)
            .unwrap_or(RECENT_PLAY_ROWS)
            .min(RECENT_PLAY_ROWS);
        let mut history = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            RECENTLY_PLAYED_TITLES_SQL,
            &[
                SqlArg::Text(scryer_user_id.to_string()),
                SqlArg::Bool(true),
                SqlArg::Timestamp(since),
                SqlArg::I64(RECENT_PLAY_ROWS),
                SqlArg::I64(limit),
            ],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(ViewerTitleHistory {
                title_id: row.text("scryer_title_id")?,
                last_played_at: Some(row.timestamp("last_played_at")?),
                finished_episodes: 0,
                movie_play_count: 0,
                is_favorite: false,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
        let mut position_by_title = history
            .iter()
            .enumerate()
            .map(|(position, title)| (title.title_id.clone(), position))
            .collect::<HashMap<_, _>>();

        for row in SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            VIEWER_FAVORITE_TITLES_SQL,
            &[
                SqlArg::Text(scryer_user_id.to_string()),
                SqlArg::I64(VIEWER_FAVORITE_ROWS),
            ],
        )
        .await?
        .iter()
        {
            let title_id = row.text("scryer_title_id")?;
            if let Some(title) = position_by_title
                .get(&title_id)
                .and_then(|position| history.get_mut(*position))
            {
                title.is_favorite = true;
                continue;
            }
            position_by_title.insert(title_id.clone(), history.len());
            history.push(ViewerTitleHistory {
                title_id,
                last_played_at: None,
                finished_episodes: 0,
                movie_play_count: 0,
                is_favorite: true,
            });
        }
        if history.is_empty() {
            return Ok(history);
        }

        let title_ids = history
            .iter()
            .map(|title| title.title_id.clone())
            .collect::<Vec<_>>();
        let (ids, per_statement) = id_list_statements(
            &title_ids,
            1,
            1,
            max_binds(&self.datastore.read_exec()),
            SIGNAL_TITLE_ID_CHUNK,
        );
        for chunk in ids.chunks(per_statement) {
            let mut args = vec![SqlArg::Text(scryer_user_id.to_string())];
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            let sql = viewer_title_totals_sql(chunk.len());
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
                .await?
                .iter()
            {
                let Some(title) = position_by_title
                    .get(&row.text("scryer_title_id")?)
                    .and_then(|position| history.get_mut(*position))
                else {
                    continue;
                };
                title.finished_episodes = row.i64("finished_episodes")?;
                title.movie_play_count = row.i64("movie_play_count")?;
                title.is_favorite |= row.i64("favorite_items")? > 0;
            }
        }
        Ok(history)
    }

    async fn favorite_signals_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        self.title_signal_rows(title_ids, "is_favorite = {}", vec![SqlArg::Bool(true)])
            .await
    }

    async fn signal_roster(&self) -> AppResult<Vec<SignalRosterEntry>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT connection_id, link_id, external_user_id, scryer_user_id, link_verified_at,
                    sweep_started_at
               FROM media_server_signal_roster
              ORDER BY connection_id, link_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(SignalRosterEntry {
                connection_id: row.text("connection_id")?,
                external_user_id: row.text("external_user_id")?,
                link: SignalRosterLink {
                    link_id: row.text("link_id")?,
                    scryer_user_id: row.text("scryer_user_id")?,
                    link_verified_at: row.opt_timestamp("link_verified_at")?,
                    sweep_started_at: row.timestamp("sweep_started_at")?,
                },
            })
        })
        .collect()
    }

    async fn replace_connection_audience(
        &self,
        connection_id: &str,
        plays: &[AudiencePlay],
        sweep_started_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        // One row per account and item; a provider that lists a pair twice
        // keeps its last entry, as the participant swap does.
        let mut seen = HashSet::new();
        let mut deduped: Vec<AudiencePlay> = Vec::with_capacity(plays.len());
        for play in plays.iter().rev() {
            if seen.insert((
                play.external_account_id.clone(),
                play.provider_item_id.clone(),
            )) {
                deduped.push(play.clone());
            }
        }
        deduped.reverse();
        let connection_id = connection_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_media_server_audience",
            move |tx| {
                let connection_id = connection_id.clone();
                let deduped = deduped.clone();
                Box::pin(async move {
                    let connection_args = vec![SqlArg::Text(connection_id.clone())];
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM media_server_audience_plays WHERE connection_id = {}",
                        &connection_args,
                    )
                    .await?;
                    let rows = deduped
                        .iter()
                        .map(|play| {
                            vec![
                                SqlArg::Text(connection_id.clone()),
                                SqlArg::Text(play.external_account_id.clone()),
                                SqlArg::Text(play.provider_item_id.clone()),
                                SqlArg::Text(play.kind.as_storage_str().to_string()),
                                SqlArg::OptText(play.scryer_title_id.clone()),
                                SqlArg::OptText(play.scryer_episode_id.clone()),
                                SqlArg::I64(play.play_count),
                                SqlArg::OptTimestamp(play.last_played_at),
                            ]
                        })
                        .collect::<Vec<_>>();
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO media_server_audience_plays
                             (connection_id, external_account_id, provider_item_id, kind,
                              scryer_title_id, scryer_episode_id, play_count, last_played_at)",
                        8,
                        rows,
                        "",
                    )
                    .await?;
                    let count = deduped.len() as i64;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO media_server_audience_reads
                             (connection_id, sweep_started_at, read_at, play_count)
                         VALUES ({}, {}, {}, {})
                         ON CONFLICT (connection_id) DO UPDATE SET
                             sweep_started_at = excluded.sweep_started_at,
                             read_at = excluded.read_at,
                             play_count = excluded.play_count",
                        &[
                            SqlArg::Text(connection_id.clone()),
                            SqlArg::Timestamp(sweep_started_at),
                            SqlArg::Timestamp(chrono::Utc::now()),
                            SqlArg::I64(count),
                        ],
                    )
                    .await?;
                    Ok(count.max(0) as u64)
                })
            },
        )
        .await
    }

    async fn clear_audience_read(&self, connection_id: &str) -> AppResult<()> {
        let args = vec![SqlArg::Text(connection_id.to_string())];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "clear_media_server_audience_read",
            move |tx| {
                let args = args.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM media_server_audience_reads WHERE connection_id = {}",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn audience_reads(&self) -> AppResult<Vec<AudienceRead>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT connection_id, sweep_started_at, read_at, play_count
               FROM media_server_audience_reads
              ORDER BY connection_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(AudienceRead {
                connection_id: row.text("connection_id")?,
                sweep_started_at: row.timestamp("sweep_started_at")?,
                read_at: row.timestamp("read_at")?,
                play_count: row.i64("play_count")?,
            })
        })
        .collect()
    }

    async fn audience_plays_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<AudiencePlay>>> {
        if title_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let exec = self.datastore.read_exec();
        let (ids, per_statement) =
            id_list_statements(title_ids, 1, 0, max_binds(&exec), SIGNAL_TITLE_ID_CHUNK);
        let mut rows = Vec::new();
        for chunk in ids.chunks(per_statement) {
            let placeholders = chunk.iter().map(|_| "{}").collect::<Vec<_>>().join(", ");
            let sql = format!(
                "SELECT connection_id, external_account_id, provider_item_id, kind,
                        scryer_title_id, scryer_episode_id, play_count, last_played_at
                   FROM media_server_audience_plays
                  WHERE scryer_title_id IN ({placeholders})
                  ORDER BY scryer_title_id, connection_id, external_account_id, provider_item_id"
            );
            let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
            rows.extend(SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?);
        }
        let mut grouped: HashMap<String, Vec<AudiencePlay>> = HashMap::new();
        for row in rows.iter() {
            let kind = MediaServerSignalKind::parse_storage(&row.text("kind")?)
                .ok_or_else(|| AppError::Repository("invalid audience play kind".into()))?;
            let play = AudiencePlay {
                connection_id: row.text("connection_id")?,
                external_account_id: row.text("external_account_id")?,
                provider_item_id: row.text("provider_item_id")?,
                kind,
                scryer_title_id: row.opt_text("scryer_title_id")?,
                scryer_episode_id: row.opt_text("scryer_episode_id")?,
                play_count: row.i64("play_count")?,
                last_played_at: row.opt_timestamp("last_played_at")?,
            };
            if let Some(title_id) = play.scryer_title_id.clone() {
                grouped.entry(title_id).or_default().push(play);
            }
        }
        Ok(grouped)
    }

    async fn replace_audience_favorites(
        &self,
        connection_id: &str,
        accounts: &[AudienceFavoriteAccount],
        sweep_started_at: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<u64> {
        // One entry per account, the last one listed winning, and one row per
        // account and item.
        let mut listed: Vec<AudienceFavoriteAccount> = Vec::with_capacity(accounts.len());
        let mut seen_accounts = HashSet::new();
        for account in accounts.iter().rev() {
            if seen_accounts.insert(account.external_account_id.clone()) {
                listed.push(account.clone());
            }
        }
        listed.reverse();
        let connection_id = connection_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_media_server_audience_favorites",
            move |tx| {
                let connection_id = connection_id.clone();
                let listed = listed.clone();
                let seen_accounts = seen_accounts.clone();
                Box::pin(async move {
                    let connection_args = vec![SqlArg::Text(connection_id.clone())];
                    let mut stored: HashMap<String, HashSet<AudienceFavorite>> = HashMap::new();
                    for row in SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT connection_id, external_account_id, provider_item_id, kind,
                                scryer_title_id, scryer_episode_id, season_number
                           FROM media_server_audience_favorites
                          WHERE connection_id = {}",
                        &connection_args,
                    )
                    .await?
                    .iter()
                    {
                        let favorite = row_to_audience_favorite(row)?;
                        stored
                            .entry(favorite.external_account_id.clone())
                            .or_default()
                            .insert(favorite);
                    }
                    let mut known_accounts: HashSet<String> = stored.keys().cloned().collect();
                    for row in SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT external_account_id
                           FROM media_server_audience_favorite_reads
                          WHERE connection_id = {}",
                        &connection_args,
                    )
                    .await?
                    .iter()
                    {
                        known_accounts.insert(row.text("external_account_id")?);
                    }

                    // An account the server no longer lists was removed
                    // there: its favourites and read state go with it.
                    let gone: Vec<String> = known_accounts
                        .into_iter()
                        .filter(|account| !seen_accounts.contains(account))
                        .collect();
                    if !gone.is_empty() {
                        let limit = max_binds(&SqlExec::Tx(tx));
                        let (ids, per_statement) =
                            id_list_statements(&gone, 1, 1, limit, SIGNAL_TITLE_ID_CHUNK);
                        for chunk in ids.chunks(per_statement) {
                            let placeholders =
                                chunk.iter().map(|_| "{}").collect::<Vec<_>>().join(", ");
                            let mut args = connection_args.clone();
                            args.extend(chunk.iter().cloned().map(SqlArg::Text));
                            for table in [
                                "media_server_audience_favorites",
                                "media_server_audience_favorite_reads",
                            ] {
                                SqlRuntime::execute(
                                    SqlExec::Tx(tx),
                                    &format!(
                                        "DELETE FROM {table}
                                          WHERE connection_id = {{}}
                                            AND external_account_id IN ({placeholders})"
                                    ),
                                    &args,
                                )
                                .await?;
                            }
                        }
                    }

                    // A read account's rows are swapped only when they
                    // changed; a failed account keeps the rows it had.
                    let now = chrono::Utc::now();
                    let mut total = 0_u64;
                    let mut inserts: Vec<Vec<SqlArg>> = Vec::new();
                    let mut reads: Vec<Vec<SqlArg>> = Vec::with_capacity(listed.len());
                    for account in &listed {
                        let account_id = account.external_account_id.clone();
                        let previous = stored.remove(&account_id).unwrap_or_default();
                        let (read_at, failure_reason) = match &account.read {
                            AudienceFavoriteAccountRead::Read {
                                favorites,
                                unplaced,
                            } => {
                                let mut items = HashSet::new();
                                let mut current: Vec<AudienceFavorite> = Vec::new();
                                for favorite in favorites.iter().rev() {
                                    if items.insert(favorite.provider_item_id.clone()) {
                                        current.push(AudienceFavorite {
                                            connection_id: connection_id.clone(),
                                            external_account_id: account_id.clone(),
                                            ..favorite.clone()
                                        });
                                    }
                                }
                                total += current.len() as u64;
                                let unchanged = current.len() == previous.len()
                                    && current.iter().all(|favorite| previous.contains(favorite));
                                if !unchanged {
                                    if !previous.is_empty() {
                                        SqlRuntime::execute(
                                            SqlExec::Tx(tx),
                                            "DELETE FROM media_server_audience_favorites
                                              WHERE connection_id = {} AND external_account_id = {}",
                                            &[
                                                SqlArg::Text(connection_id.clone()),
                                                SqlArg::Text(account_id.clone()),
                                            ],
                                        )
                                        .await?;
                                    }
                                    inserts.extend(current.iter().map(audience_favorite_args));
                                }
                                match unplaced {
                                    None => (Some(now), None),
                                    Some(reason) => (None, Some(reason.clone())),
                                }
                            }
                            AudienceFavoriteAccountRead::Failed { reason } => {
                                total += previous.len() as u64;
                                (None, Some(reason.clone()))
                            }
                        };
                        reads.push(vec![
                            SqlArg::Text(connection_id.clone()),
                            SqlArg::Text(account_id),
                            SqlArg::Timestamp(sweep_started_at),
                            SqlArg::OptTimestamp(read_at),
                            SqlArg::OptText(failure_reason),
                        ]);
                    }
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO media_server_audience_favorites
                             (connection_id, external_account_id, provider_item_id, kind,
                              scryer_title_id, scryer_episode_id, season_number)",
                        7,
                        inserts,
                        "",
                    )
                    .await?;
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO media_server_audience_favorite_reads
                             (connection_id, external_account_id, sweep_started_at, read_at,
                              failure_reason)",
                        5,
                        reads,
                        "ON CONFLICT (connection_id, external_account_id) DO UPDATE SET
                             sweep_started_at = excluded.sweep_started_at,
                             read_at = excluded.read_at,
                             failure_reason = excluded.failure_reason",
                    )
                    .await?;
                    Ok(total)
                })
            },
        )
        .await
    }

    async fn clear_audience_favorite_reads(
        &self,
        connection_id: &str,
        reason: &str,
    ) -> AppResult<()> {
        let args = vec![
            SqlArg::Text(reason.to_string()),
            SqlArg::Text(connection_id.to_string()),
            SqlArg::Text(reason.to_string()),
        ];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "clear_media_server_audience_favorite_reads",
            move |tx| {
                let args = args.clone();
                Box::pin(async move {
                    // Only accounts whose state this changes are written.
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE media_server_audience_favorite_reads
                            SET read_at = NULL, failure_reason = {}
                          WHERE connection_id = {}
                            AND (read_at IS NOT NULL OR failure_reason IS NULL
                                 OR failure_reason <> {})",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn audience_favorite_reads(&self) -> AppResult<Vec<AudienceFavoriteRead>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT connection_id, external_account_id, sweep_started_at, read_at, failure_reason
               FROM media_server_audience_favorite_reads
              ORDER BY connection_id, external_account_id",
            &[],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(AudienceFavoriteRead {
                connection_id: row.text("connection_id")?,
                external_account_id: row.text("external_account_id")?,
                sweep_started_at: row.timestamp("sweep_started_at")?,
                read_at: row.opt_timestamp("read_at")?,
                failure_reason: row.opt_text("failure_reason")?,
            })
        })
        .collect()
    }

    async fn audience_favorites_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<AudienceFavorite>>> {
        if title_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let exec = self.datastore.read_exec();
        let (ids, per_statement) =
            id_list_statements(title_ids, 1, 0, max_binds(&exec), SIGNAL_TITLE_ID_CHUNK);
        let mut grouped: HashMap<String, Vec<AudienceFavorite>> = HashMap::new();
        for chunk in ids.chunks(per_statement) {
            let placeholders = chunk.iter().map(|_| "{}").collect::<Vec<_>>().join(", ");
            let sql = format!(
                "SELECT connection_id, external_account_id, provider_item_id, kind,
                        scryer_title_id, scryer_episode_id, season_number
                   FROM media_server_audience_favorites
                  WHERE scryer_title_id IN ({placeholders})
                  ORDER BY scryer_title_id, connection_id, external_account_id, provider_item_id"
            );
            let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args)
                .await?
                .iter()
            {
                let favorite = row_to_audience_favorite(row)?;
                if let Some(title_id) = favorite.scryer_title_id.clone() {
                    grouped.entry(title_id).or_default().push(favorite);
                }
            }
        }
        Ok(grouped)
    }

    async fn signal_sync_states(&self) -> AppResult<Vec<MediaServerSignalSyncState>> {
        let sql = format!(
            "SELECT {SYNC_STATE_COLUMNS}
               FROM media_server_signal_sync_state
              ORDER BY connection_id"
        );
        SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &[])
            .await?
            .iter()
            .map(row_to_sync_state)
            .collect()
    }

    async fn upsert_signal_sync_state(&self, state: &MediaServerSignalSyncState) -> AppResult<()> {
        let args = vec![
            SqlArg::Text(state.connection_id.clone()),
            SqlArg::Text(state.provider.as_str().to_string()),
            SqlArg::Bool(state.enabled),
            SqlArg::OptTimestamp(state.last_started_at),
            SqlArg::OptTimestamp(state.last_success_at),
            SqlArg::OptText(state.last_error.clone()),
            SqlArg::OptText(state.last_error_code.clone()),
            SqlArg::I64(state.participant_count),
            SqlArg::I64(state.signal_count),
            SqlArg::Timestamp(state.updated_at),
        ];
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "upsert_media_server_signal_sync_state",
            move |tx| {
                let args = args.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO media_server_signal_sync_state
                             (connection_id, provider, enabled, last_started_at, last_success_at,
                              last_error, last_error_code, participant_count, signal_count,
                              updated_at)
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {})
                         ON CONFLICT (connection_id) DO UPDATE SET
                             provider = excluded.provider,
                             enabled = excluded.enabled,
                             last_started_at = excluded.last_started_at,
                             last_success_at = excluded.last_success_at,
                             last_error = excluded.last_error,
                             last_error_code = excluded.last_error_code,
                             participant_count = excluded.participant_count,
                             signal_count = excluded.signal_count,
                             updated_at = excluded.updated_at",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }
}

impl MediaServerSignalStore {
    /// Both batched reads are the same query with a different `kind`, grouped
    /// by the title that owns the observation. A title with no rows is simply
    /// absent from the map: an empty vector would claim "asked and nobody
    /// watched it", which is not what a missing row means.
    ///
    /// A favourite nobody played is stored as an unplayed favourite row. It
    /// says nothing about plays, so the watch reads leave it out and see
    /// exactly the rows they saw before favourites were read.
    async fn signals_by_title(
        &self,
        title_ids: &[String],
        kind: MediaServerSignalKind,
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        self.title_signal_rows(
            title_ids,
            "kind = {} AND (played = {} OR is_favorite = {})",
            vec![
                SqlArg::Text(kind.as_storage_str().to_string()),
                SqlArg::Bool(true),
                SqlArg::Bool(false),
            ],
        )
        .await
    }

    /// Rows matching `filter` (bound by `filter_args`, ahead of the ids) for
    /// the titles, grouped by title, one statement per id chunk.
    async fn title_signal_rows(
        &self,
        title_ids: &[String],
        filter: &str,
        filter_args: Vec<SqlArg>,
    ) -> AppResult<HashMap<String, Vec<UserMediaSignal>>> {
        if title_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let exec = self.datastore.read_exec();
        let (ids, per_statement) = id_list_statements(
            title_ids,
            1,
            filter_args.len(),
            max_binds(&exec),
            SIGNAL_TITLE_ID_CHUNK,
        );
        let mut grouped: HashMap<String, Vec<UserMediaSignal>> = HashMap::new();
        for chunk in ids.chunks(per_statement) {
            let placeholders = chunk.iter().map(|_| "{}").collect::<Vec<_>>().join(", ");
            let sql = format!(
                "SELECT {SIGNAL_COLUMNS}
                   FROM media_server_user_media_signals
                  WHERE {filter}
                    AND scryer_title_id IN ({placeholders})
                  ORDER BY scryer_title_id, external_user_id, provider_item_id"
            );
            let mut args = filter_args.clone();
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
            for row in rows.iter() {
                let signal = row_to_signal(row)?;
                // The `IN` clause already excludes NULLs; the guard is here so
                // an unmapped row can never be filed under an empty title id.
                if let Some(title_id) = signal.scryer_title_id.clone() {
                    grouped.entry(title_id).or_default().push(signal);
                }
            }
        }
        Ok(grouped)
    }
}

/// Title ids per statement once a list is too long for one.
const SIGNAL_TITLE_ID_CHUNK: usize = 900;

/// The columns a sweep's read is compared on to tell whether anything changed.
/// Bookkeeping (`id`, `observed_at`, `sync_generation`, the row timestamps) is
/// left out: it changes on every write and says nothing about the person.
const SIGNAL_COMPARED_COLUMNS: &str = "provider, scryer_user_id, provider_item_id, kind,
    scryer_title_id, scryer_episode_id, season_number, played, play_count, last_played_at,
    is_favorite";

/// One row as the change check compares it. Play times are compared to the
/// microsecond, the finest a Postgres timestamp keeps: the servers report
/// 100 ns ticks, which would otherwise never read back equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ComparedSignal {
    provider: String,
    scryer_user_id: Option<String>,
    provider_item_id: String,
    kind: String,
    scryer_title_id: Option<String>,
    scryer_episode_id: Option<String>,
    season_number: Option<i64>,
    played: bool,
    play_count: i64,
    last_played_micros: Option<i64>,
    is_favorite: bool,
}

fn compared_signal(signal: &NewUserMediaSignal) -> ComparedSignal {
    ComparedSignal {
        provider: signal.provider.as_str().to_string(),
        scryer_user_id: signal.scryer_user_id.clone(),
        provider_item_id: signal.provider_item_id.clone(),
        kind: signal.kind.as_storage_str().to_string(),
        scryer_title_id: signal.scryer_title_id.clone(),
        scryer_episode_id: signal.scryer_episode_id.clone(),
        season_number: signal.season_number,
        played: signal.played,
        play_count: signal.play_count,
        last_played_micros: signal.last_played_at.map(|at| at.timestamp_micros()),
        is_favorite: signal.is_favorite,
    }
}

fn compared_row(row: &SqlRow) -> AppResult<ComparedSignal> {
    Ok(ComparedSignal {
        provider: row.text("provider")?,
        scryer_user_id: row.opt_text("scryer_user_id")?,
        provider_item_id: row.text("provider_item_id")?,
        kind: row.text("kind")?,
        scryer_title_id: row.opt_text("scryer_title_id")?,
        scryer_episode_id: row.opt_text("scryer_episode_id")?,
        season_number: row.opt_i64("season_number")?,
        played: row.bool("played")?,
        play_count: row.i64("play_count")?,
        last_played_micros: row
            .opt_timestamp("last_played_at")?
            .map(|at| at.timestamp_micros()),
        is_favorite: row.bool("is_favorite")?,
    })
}

/// Record the link a participant's read went through, in the transaction of
/// that participant's write.
async fn record_roster_entry(
    tx: &mut SqlTx<'_>,
    connection_id: &str,
    external_user_id: &str,
    link: &SignalRosterLink,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO media_server_signal_roster
             (connection_id, link_id, external_user_id, scryer_user_id,
              link_verified_at, sweep_started_at, read_at)
         VALUES ({}, {}, {}, {}, {}, {}, {})
         ON CONFLICT (connection_id, link_id) DO UPDATE SET
             external_user_id = excluded.external_user_id,
             scryer_user_id = excluded.scryer_user_id,
             link_verified_at = excluded.link_verified_at,
             sweep_started_at = excluded.sweep_started_at,
             read_at = excluded.read_at",
        &[
            SqlArg::Text(connection_id.to_string()),
            SqlArg::Text(link.link_id.clone()),
            SqlArg::Text(external_user_id.to_string()),
            SqlArg::Text(link.scryer_user_id.clone()),
            SqlArg::OptTimestamp(link.link_verified_at),
            SqlArg::Timestamp(link.sweep_started_at),
            SqlArg::Timestamp(chrono::Utc::now()),
        ],
    )
    .await?;
    Ok(())
}

fn signal_args(
    connection_id: &str,
    external_user_id: &str,
    signal: &NewUserMediaSignal,
    generation: i64,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(scryer_domain::Id::new().0),
        SqlArg::Text(connection_id.to_string()),
        SqlArg::Text(signal.provider.as_str().to_string()),
        SqlArg::Text(external_user_id.to_string()),
        SqlArg::OptText(signal.scryer_user_id.clone()),
        SqlArg::Text(signal.provider_item_id.clone()),
        SqlArg::Text(signal.kind.as_storage_str().to_string()),
        SqlArg::OptText(signal.scryer_title_id.clone()),
        SqlArg::OptText(signal.scryer_episode_id.clone()),
        SqlArg::OptI64(signal.season_number),
        SqlArg::Bool(signal.played),
        SqlArg::I64(signal.play_count),
        SqlArg::OptTimestamp(signal.last_played_at),
        SqlArg::Bool(signal.is_favorite),
        SqlArg::Timestamp(signal.observed_at),
        SqlArg::I64(generation),
        SqlArg::Timestamp(now),
        SqlArg::Timestamp(now),
    ]
}

fn audience_favorite_args(favorite: &AudienceFavorite) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(favorite.connection_id.clone()),
        SqlArg::Text(favorite.external_account_id.clone()),
        SqlArg::Text(favorite.provider_item_id.clone()),
        SqlArg::Text(favorite.kind.as_storage_str().to_string()),
        SqlArg::OptText(favorite.scryer_title_id.clone()),
        SqlArg::OptText(favorite.scryer_episode_id.clone()),
        SqlArg::OptI64(favorite.season_number),
    ]
}

fn row_to_audience_favorite(row: &SqlRow) -> AppResult<AudienceFavorite> {
    let kind = MediaServerSignalKind::parse_storage(&row.text("kind")?)
        .ok_or_else(|| AppError::Repository("invalid audience favourite kind".into()))?;
    Ok(AudienceFavorite {
        connection_id: row.text("connection_id")?,
        external_account_id: row.text("external_account_id")?,
        provider_item_id: row.text("provider_item_id")?,
        kind,
        scryer_title_id: row.opt_text("scryer_title_id")?,
        scryer_episode_id: row.opt_text("scryer_episode_id")?,
        season_number: row.opt_i64("season_number")?,
    })
}

fn row_to_signal(row: &SqlRow) -> AppResult<UserMediaSignal> {
    let provider = MediaServerProvider::parse(&row.text("provider")?)
        .ok_or_else(|| AppError::Repository("invalid media server signal provider".into()))?;
    let kind = MediaServerSignalKind::parse_storage(&row.text("kind")?)
        .ok_or_else(|| AppError::Repository("invalid media server signal kind".into()))?;
    Ok(UserMediaSignal {
        id: row.text("id")?,
        connection_id: row.text("connection_id")?,
        provider,
        external_user_id: row.text("external_user_id")?,
        scryer_user_id: row.opt_text("scryer_user_id")?,
        provider_item_id: row.text("provider_item_id")?,
        kind,
        scryer_title_id: row.opt_text("scryer_title_id")?,
        scryer_episode_id: row.opt_text("scryer_episode_id")?,
        season_number: row.opt_i64("season_number")?,
        played: row.bool("played")?,
        play_count: row.i64("play_count")?,
        last_played_at: row.opt_timestamp("last_played_at")?,
        is_favorite: row.bool("is_favorite")?,
        observed_at: row.timestamp("observed_at")?,
        sync_generation: row.i64("sync_generation")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn row_to_sync_state(row: &SqlRow) -> AppResult<MediaServerSignalSyncState> {
    let provider = MediaServerProvider::parse(&row.text("provider")?)
        .ok_or_else(|| AppError::Repository("invalid media server signal provider".into()))?;
    Ok(MediaServerSignalSyncState {
        connection_id: row.text("connection_id")?,
        provider,
        enabled: row.bool("enabled")?,
        last_started_at: row.opt_timestamp("last_started_at")?,
        last_success_at: row.opt_timestamp("last_success_at")?,
        last_error: row.opt_text("last_error")?,
        last_error_code: row.opt_text("last_error_code")?,
        participant_count: row.i64("participant_count")?,
        signal_count: row.i64("signal_count")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

#[cfg(test)]
mod viewer_history_tests;
