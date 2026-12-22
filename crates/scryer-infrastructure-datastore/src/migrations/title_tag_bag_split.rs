//! Migrations 0399–0404 — a title's tag bag splits into its parts.
//!
//! Until 0.24.1 one JSON list on `titles.tags` carried three different things:
//! operator labels, per-title settings written as `scryer:<setting>:<value>`
//! strings, and MyAnimeList facts hydration copied in. Each migration moves
//! one part to where it is read from:
//!
//! - 0399 labels: `title_tags` and `series_movie_link_tags`, keyed by the tag
//!   registry's id, in bag order.
//! - 0400 acquisition: `titles.quality_profile_id`, `titles.release_numbering`.
//! - 0401 monitoring: monitor type, specials, inter-season movies, filler and
//!   recap policy columns.
//! - 0402 search overrides: `title_search_languages`, `title_search_aliases`
//!   and the explicit-override flag.
//! - 0403 layout: season folders, library numbering, layout applied,
//!   community layout available.
//! - 0404 anime facts: score, media type and status columns.
//!
//! Every part is read by [`parse_title_tag_bag`], which reads each setting the
//! way the code acting on it did: a duplicated setting keeps the entry that
//! code used, and an unrecognised value reads as what that code did with it.
//!
//! Not carried: entries under a `scryer:` prefix no released build reads, and
//! legacy `scryer:root-folder:` entries. A bag that is not a JSON list of strings
//! yields nothing. The labels step counts all three, logs the counts, and names
//! the first titles and series movie links affected in a warning.
//!
//! A label the registry does not define is registered as it stands, so rules
//! keep seeing exactly the labels they saw. The registry stores labels
//! verbatim and unique by exact text. A new row takes a fresh id: an id derived
//! from the label may already belong to a definition renamed since. A
//! label that fails today's label rules (a control character, more than 64
//! characters) registers like any other; the step counts those too.
//!
//! Titles are read in id order, a batch at a time, and every write is a
//! multi-row statement, so no table is loaded into memory and no write runs
//! per row. Each migration runs in its own transaction: a kill rolls it back
//! and the next start runs it again from the beginning. Pending registry
//! renames and deletions need nothing here: their registry transaction already
//! rewrote every bag, and the settings half they leave is resumed at start-up
//! by label, which this split does not change.
//!
//! The `tags` columns are left exactly as they were.

use std::collections::{HashMap, HashSet};

use scryer_application::{AppError, AppResult, normalize_user_title_tag};
use scryer_domain::{
    COMMUNITY_LAYOUT_TAG_PREFIX, Id, LIBRARY_LAYOUT_APPLIED_TAG, LIBRARY_NUMBERING_TAG_PREFIX,
    ParsedTitleTagBag, RELEASE_NUMBERING_TAG_PREFIX, SEARCH_ALIASES_TAG_PREFIX,
    SEARCH_LANGUAGES_TAG_PREFIX, TitleTagBagSource, parse_title_tag_bag,
    title_options::{
        ANIME_MEDIA_TYPE_TAG_PREFIX, ANIME_STATUS_TAG_PREFIX, FILLER_POLICY_TAG_PREFIX,
        INTER_SEASON_MOVIES_TAG_PREFIX, MAL_SCORE_TAG_PREFIX, MONITOR_SPECIALS_TAG_PREFIX,
        MONITOR_TYPE_TAG_PREFIX, QUALITY_PROFILE_TAG_PREFIX, RECAP_POLICY_TAG_PREFIX,
        SEASON_FOLDER_TAG_PREFIX,
    },
};
use sqlx::Row;

use super::MigrationProgress;

/// Titles read per batch.
const TITLE_BATCH: i64 = 1_000;
/// Rows per multi-row statement. Kept under SQLite's 500-term compound
/// select limit and well under either engine's bind limit.
const ROWS_PER_STATEMENT: usize = 200;
/// Owners named per kind of entry the split could not carry.
const NAMED_OWNERS: usize = 50;
/// Labels per registry lookup.
const LABELS_PER_LOOKUP: usize = 500;

/// One part of the bag; one migration each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleBagPart {
    Labels,
    Acquisition,
    Monitoring,
    SearchOverrides,
    Layout,
    AnimeFacts,
}

/// The part a migration hook id converts, if it is one of these.
pub fn part_for_hook_id(hook_id: &str) -> Option<TitleBagPart> {
    Some(match hook_id {
        "convert_title_tag_labels" => TitleBagPart::Labels,
        "convert_title_acquisition_options" => TitleBagPart::Acquisition,
        "convert_title_monitoring_options" => TitleBagPart::Monitoring,
        "convert_title_search_overrides" => TitleBagPart::SearchOverrides,
        "convert_title_layout_options" => TitleBagPart::Layout,
        "convert_title_anime_facts" => TitleBagPart::AnimeFacts,
        _ => return None,
    })
}

impl TitleBagPart {
    fn name(self) -> &'static str {
        match self {
            Self::Labels => "labels",
            Self::Acquisition => "acquisition",
            Self::Monitoring => "monitoring",
            Self::SearchOverrides => "search overrides",
            Self::Layout => "layout",
            Self::AnimeFacts => "anime facts",
        }
    }

    /// What the entries this part reads start with. Empty for the labels,
    /// which are every entry without a reserved prefix.
    fn entry_prefixes(self) -> &'static [&'static str] {
        match self {
            Self::Labels => &[],
            Self::Acquisition => &[QUALITY_PROFILE_TAG_PREFIX, RELEASE_NUMBERING_TAG_PREFIX],
            Self::Monitoring => &[
                MONITOR_TYPE_TAG_PREFIX,
                MONITOR_SPECIALS_TAG_PREFIX,
                INTER_SEASON_MOVIES_TAG_PREFIX,
                FILLER_POLICY_TAG_PREFIX,
                RECAP_POLICY_TAG_PREFIX,
            ],
            Self::SearchOverrides => &[SEARCH_LANGUAGES_TAG_PREFIX, SEARCH_ALIASES_TAG_PREFIX],
            Self::Layout => &[
                SEASON_FOLDER_TAG_PREFIX,
                LIBRARY_NUMBERING_TAG_PREFIX,
                LIBRARY_LAYOUT_APPLIED_TAG,
                COMMUNITY_LAYOUT_TAG_PREFIX,
            ],
            Self::AnimeFacts => &[
                MAL_SCORE_TAG_PREFIX,
                ANIME_MEDIA_TYPE_TAG_PREFIX,
                ANIME_STATUS_TAG_PREFIX,
            ],
        }
    }

    /// Whether the stored text can hold anything this part reads. A bag that
    /// cannot is not decoded: most titles have nothing for most parts. JSON
    /// may spell any character as an escape, so text with one is always
    /// decoded.
    fn may_read(self, raw: &str) -> bool {
        self == Self::Labels
            || raw.contains('\\')
            || self
                .entry_prefixes()
                .iter()
                .any(|prefix| raw.contains(prefix))
    }

    /// The typed columns this part fills on `titles`, in write order.
    fn title_columns(self) -> &'static [&'static str] {
        match self {
            Self::Labels => &[],
            Self::Acquisition => &["quality_profile_id", "release_numbering"],
            Self::Monitoring => &[
                "monitor_type",
                "monitor_specials",
                "inter_season_movies",
                "filler_policy",
                "recap_policy",
            ],
            Self::SearchOverrides => &["search_languages_override"],
            Self::Layout => &[
                "use_season_folders",
                "library_numbering",
                "library_layout_applied",
                "community_layout_available",
            ],
            Self::AnimeFacts => &["anime_mal_score", "anime_media_type", "anime_status"],
        }
    }

    /// The values for [`Self::title_columns`], or `None` when the title has
    /// nothing of its own for this part and the column defaults already say so.
    fn title_values(self, parsed: &ParsedTitleTagBag) -> Option<Vec<Val>> {
        let options = &parsed.options;
        let values = match self {
            Self::Labels => return None,
            Self::Acquisition => {
                if options.quality_profile_id.is_none() && options.release_numbering.is_none() {
                    return None;
                }
                vec![
                    Val::Text(options.quality_profile_id.clone()),
                    Val::Text(
                        options
                            .release_numbering
                            .map(|numbering| numbering.as_str().to_owned()),
                    ),
                ]
            }
            Self::Monitoring => {
                if options.monitor_type.is_none()
                    && options.monitor_specials.is_none()
                    && options.inter_season_movies.is_none()
                    && options.filler_policy.is_none()
                    && options.recap_policy.is_none()
                {
                    return None;
                }
                vec![
                    Val::Text(options.monitor_type.map(|kind| kind.code().to_owned())),
                    Val::Bool(options.monitor_specials),
                    Val::Bool(options.inter_season_movies),
                    Val::Text(options.filler_policy.map(|policy| policy.code().to_owned())),
                    Val::Text(options.recap_policy.map(|policy| policy.code().to_owned())),
                ]
            }
            Self::SearchOverrides => {
                options.search_languages.as_ref()?;
                vec![Val::Bool(Some(true))]
            }
            Self::Layout => {
                if options.use_season_folders.is_none()
                    && options.library_numbering.is_none()
                    && !options.library_layout_applied
                    && !options.community_layout_available
                {
                    return None;
                }
                vec![
                    Val::Bool(options.use_season_folders),
                    Val::Text(
                        options
                            .library_numbering
                            .map(|numbering| numbering.as_str().to_owned()),
                    ),
                    Val::Bool(Some(options.library_layout_applied)),
                    Val::Bool(Some(options.community_layout_available)),
                ]
            }
            Self::AnimeFacts => {
                if parsed.anime_facts.is_empty() {
                    return None;
                }
                vec![
                    Val::F64(parsed.anime_facts.mal_score),
                    Val::Text(
                        parsed
                            .anime_facts
                            .media_type
                            .map(|value| value.code().to_owned()),
                    ),
                    Val::Text(
                        parsed
                            .anime_facts
                            .status
                            .map(|value| value.code().to_owned()),
                    ),
                ]
            }
        };
        Some(values)
    }
}

/// What the labels step found that it could not carry, or carried by
/// registering a label. Logged once at the end of the step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleBagSplitCounts {
    pub titles: u64,
    pub series_movie_links: u64,
    /// Bags that are not a JSON list of strings.
    pub malformed_bags: u64,
    /// `scryer:` entries no released build reads.
    pub unknown_reserved_entries: u64,
    /// Legacy `scryer:root-folder:` entries.
    pub legacy_root_folder_entries: u64,
    /// Labels the registry did not define, now registered.
    pub registered_labels: u64,
    /// Of those, labels today's label rules would refuse.
    pub registered_outside_label_rules: u64,
    /// Titles whose bag could not be read or holds entries not carried.
    pub titles_not_fully_carried: AffectedOwners,
    /// The same for series movie links.
    pub links_not_fully_carried: AffectedOwners,
}

/// How many owners a bag problem touched, and the ids of the first of them in
/// id order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AffectedOwners {
    pub count: u64,
    /// At most [`NAMED_OWNERS`].
    pub first_ids: Vec<String>,
}

impl AffectedOwners {
    fn add(&mut self, id: &str) {
        self.count += 1;
        if self.first_ids.len() < NAMED_OWNERS {
            self.first_ids.push(id.to_owned());
        }
    }
}

impl TitleBagSplitCounts {
    /// Reads one owner's bag for the labels step, counting what it holds that
    /// is not carried.
    fn read_labels_bag(&mut self, id: &str, raw: &str, owner: LabelOwner) -> ParsedTitleTagBag {
        let decoded = decode_bag(raw);
        let malformed = decoded.is_none();
        let parsed = parse_title_tag_bag(&decoded.unwrap_or_default(), TitleTagBagSource::Stored);
        self.malformed_bags += u64::from(malformed);
        self.unknown_reserved_entries += parsed.unknown_reserved.len() as u64;
        self.legacy_root_folder_entries += parsed.legacy_root_folders as u64;
        if malformed || !parsed.unknown_reserved.is_empty() || parsed.legacy_root_folders > 0 {
            match owner {
                LabelOwner::Title => self.titles_not_fully_carried.add(id),
                LabelOwner::SeriesMovieLink => self.links_not_fully_carried.add(id),
            }
        }
        parsed
    }
}

#[derive(Clone, Debug)]
pub(super) enum Val {
    Text(Option<String>),
    Bool(Option<bool>),
    F64(Option<f64>),
    I64(i64),
    OptI64(Option<i64>),
    Now,
}

pub(super) enum SplitTx<'a, 'c> {
    Sqlite(&'a mut sqlx::Transaction<'c, sqlx::Sqlite>),
    Postgres(&'a mut sqlx::Transaction<'c, sqlx::Postgres>),
}

/// Every statement below is built from this file's own table, column and
/// placeholder text; each stored value is bound, never spliced in.
impl SplitTx<'_, '_> {
    pub(super) fn placeholder(&self, index: usize) -> String {
        match self {
            Self::Sqlite(_) => format!("?{index}"),
            Self::Postgres(_) => format!("${index}"),
        }
    }

    pub(super) async fn count(&mut self, table: &'static str) -> AppResult<u64> {
        let sql = format!("SELECT COUNT(*) AS row_count FROM {table}");
        let count: i64 = match self {
            Self::Sqlite(tx) => sqlx::query(sqlx::AssertSqlSafe(sql))
                .fetch_one(&mut ***tx)
                .await
                .map_err(repo_err)?
                .try_get("row_count")
                .map_err(repo_err)?,
            Self::Postgres(tx) => sqlx::query(sqlx::AssertSqlSafe(sql))
                .fetch_one(&mut ***tx)
                .await
                .map_err(repo_err)?
                .try_get("row_count")
                .map_err(repo_err)?,
        };
        Ok(u64::try_from(count).unwrap_or(0))
    }

    /// The next batch of `(id, bag text)` after `after`, in id order.
    async fn bag_batch(
        &mut self,
        table: &'static str,
        after: &str,
    ) -> AppResult<Vec<(String, String)>> {
        match self {
            Self::Sqlite(tx) => {
                let sql =
                    format!("SELECT id, tags FROM {table} WHERE id > ?1 ORDER BY id LIMIT ?2");
                let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
                    .bind(after)
                    .bind(TITLE_BATCH)
                    .fetch_all(&mut ***tx)
                    .await
                    .map_err(repo_err)?;
                rows.iter()
                    .map(|row| {
                        let id: String = row.try_get("id").map_err(repo_err)?;
                        let tags: Option<String> = row.try_get("tags").map_err(repo_err)?;
                        Ok((id, tags.unwrap_or_default()))
                    })
                    .collect()
            }
            Self::Postgres(tx) => {
                let sql = format!(
                    "SELECT id, tags::text AS tags FROM {table} WHERE id > $1 ORDER BY id LIMIT $2"
                );
                let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
                    .bind(after)
                    .bind(TITLE_BATCH)
                    .fetch_all(&mut ***tx)
                    .await
                    .map_err(repo_err)?;
                rows.iter()
                    .map(|row| {
                        let id: String = row.try_get("id").map_err(repo_err)?;
                        let tags: Option<String> = row.try_get("tags").map_err(repo_err)?;
                        Ok((id, tags.unwrap_or_default()))
                    })
                    .collect()
            }
        }
    }

    pub(super) async fn execute(&mut self, sql: String, values: Vec<Val>) -> AppResult<()> {
        match self {
            Self::Sqlite(tx) => {
                let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
                for value in values {
                    query = match value {
                        Val::Text(text) => query.bind(text),
                        Val::Bool(flag) => query.bind(flag),
                        Val::F64(number) => query.bind(number),
                        Val::I64(number) => query.bind(number),
                        Val::OptI64(number) => query.bind(number),
                        Val::Now => query.bind(chrono::Utc::now().to_rfc3339()),
                    };
                }
                query.execute(&mut ***tx).await.map_err(repo_err)?;
            }
            Self::Postgres(tx) => {
                let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
                for value in values {
                    query = match value {
                        Val::Text(text) => query.bind(text),
                        Val::Bool(flag) => query.bind(flag),
                        Val::F64(number) => query.bind(number),
                        Val::I64(number) => query.bind(number),
                        Val::OptI64(number) => query.bind(number),
                        Val::Now => query.bind(chrono::Utc::now()),
                    };
                }
                query.execute(&mut ***tx).await.map_err(repo_err)?;
            }
        }
        Ok(())
    }

    /// Registry ids for `labels` the registry defines.
    async fn registered_label_ids(
        &mut self,
        labels: &[String],
    ) -> AppResult<HashMap<String, String>> {
        let mut ids = HashMap::with_capacity(labels.len());
        for chunk in labels.chunks(LABELS_PER_LOOKUP) {
            let placeholders = (1..=chunk.len())
                .map(|index| self.placeholder(index))
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT id, label FROM title_tag_definitions WHERE label IN ({placeholders})"
            );
            let pairs = match self {
                Self::Sqlite(tx) => {
                    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
                    for label in chunk {
                        query = query.bind(label);
                    }
                    let rows = query.fetch_all(&mut ***tx).await.map_err(repo_err)?;
                    rows.iter()
                        .map(|row| {
                            Ok((
                                row.try_get::<String, _>("label").map_err(repo_err)?,
                                row.try_get::<String, _>("id").map_err(repo_err)?,
                            ))
                        })
                        .collect::<AppResult<Vec<_>>>()?
                }
                Self::Postgres(tx) => {
                    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
                    for label in chunk {
                        query = query.bind(label);
                    }
                    let rows = query.fetch_all(&mut ***tx).await.map_err(repo_err)?;
                    rows.iter()
                        .map(|row| {
                            Ok((
                                row.try_get::<String, _>("label").map_err(repo_err)?,
                                row.try_get::<String, _>("id").map_err(repo_err)?,
                            ))
                        })
                        .collect::<AppResult<Vec<_>>>()?
                }
            };
            ids.extend(pairs);
        }
        Ok(ids)
    }

    /// `INSERT INTO table (columns) VALUES (...), (...) <suffix>`, a chunk of
    /// rows per statement.
    pub(super) async fn insert_rows(
        &mut self,
        table: &'static str,
        columns: &[&str],
        rows: Vec<Vec<Val>>,
        suffix: &str,
    ) -> AppResult<()> {
        let column_list = columns.join(", ");
        let mut rows = rows.into_iter().peekable();
        while rows.peek().is_some() {
            let chunk = rows.by_ref().take(ROWS_PER_STATEMENT).collect::<Vec<_>>();
            let mut index = 0;
            let tuples = chunk
                .iter()
                .map(|row| {
                    let placeholders = row
                        .iter()
                        .map(|_| {
                            index += 1;
                            self.placeholder(index)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("({placeholders})")
                })
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!("INSERT INTO {table} ({column_list}) VALUES {tuples} {suffix}");
            self.execute(sql, chunk.into_iter().flatten().collect())
                .await?;
        }
        Ok(())
    }

    /// Sets `columns` on each `(id, values)` title, a chunk per statement.
    async fn update_titles(
        &mut self,
        columns: &[&str],
        rows: Vec<(String, Vec<Val>)>,
    ) -> AppResult<()> {
        let assignments = columns
            .iter()
            .map(|column| format!("{column} = split_values.{column}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut rows = rows.into_iter().peekable();
        while rows.peek().is_some() {
            let chunk = rows.by_ref().take(ROWS_PER_STATEMENT).collect::<Vec<_>>();
            let mut index = 0;
            let mut selects = Vec::with_capacity(chunk.len());
            for (row_index, (_, values)) in chunk.iter().enumerate() {
                index += 1;
                let mut parts = vec![if row_index == 0 {
                    format!("{} AS title_id", self.placeholder(index))
                } else {
                    self.placeholder(index)
                }];
                for (column, _) in columns.iter().zip(values) {
                    index += 1;
                    parts.push(if row_index == 0 {
                        format!("{} AS {column}", self.placeholder(index))
                    } else {
                        self.placeholder(index)
                    });
                }
                selects.push(format!("SELECT {}", parts.join(", ")));
            }
            let sql = format!(
                "UPDATE titles SET {assignments}
                   FROM ({}) AS split_values
                  WHERE titles.id = split_values.title_id",
                selects.join(" UNION ALL ")
            );
            let values = chunk
                .into_iter()
                .flat_map(|(id, values)| std::iter::once(Val::Text(Some(id))).chain(values))
                .collect();
            self.execute(sql, values).await?;
        }
        Ok(())
    }
}

/// The bag's entries, or `None` when the stored text is not a JSON list of
/// strings. NULL and blank text are an empty bag.
fn decode_bag(raw: &str) -> Option<Vec<String>> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Some(Vec::new());
    }
    scryer_codec::json::from_str::<Vec<String>>(raw).ok()
}

pub async fn convert_title_bag_part_sqlite(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    part: TitleBagPart,
    progress: &MigrationProgress,
) -> AppResult<TitleBagSplitCounts> {
    convert_title_bag_part(&mut SplitTx::Sqlite(tx), part, progress).await
}

pub async fn convert_title_bag_part_postgres(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    part: TitleBagPart,
    progress: &MigrationProgress,
) -> AppResult<TitleBagSplitCounts> {
    convert_title_bag_part(&mut SplitTx::Postgres(tx), part, progress).await
}

async fn convert_title_bag_part(
    tx: &mut SplitTx<'_, '_>,
    part: TitleBagPart,
    progress: &MigrationProgress,
) -> AppResult<TitleBagSplitCounts> {
    let mut counts = TitleBagSplitCounts::default();
    let title_total = tx.count("titles").await?;
    let link_total = if part == TitleBagPart::Labels {
        tx.count("series_movie_links").await?
    } else {
        0
    };
    progress
        .begin_rows(usize::try_from(title_total.saturating_add(link_total)).unwrap_or(usize::MAX));

    let mut after = String::new();
    loop {
        let batch = tx.bag_batch("titles", &after).await?;
        let Some((last_id, _)) = batch.last() else {
            break;
        };
        after = last_id.clone();
        let batch_len = batch.len();
        let parsed = batch
            .into_iter()
            .filter(|(_, raw)| part.may_read(raw))
            .map(|(id, raw)| {
                let bag = if part == TitleBagPart::Labels {
                    counts.read_labels_bag(&id, &raw, LabelOwner::Title)
                } else {
                    // The labels step has already reported an unreadable bag.
                    let bag = decode_bag(&raw).unwrap_or_default();
                    parse_title_tag_bag(&bag, TitleTagBagSource::Stored)
                };
                (id, bag)
            })
            .collect::<Vec<_>>();
        counts.titles += batch_len as u64;
        match part {
            TitleBagPart::Labels => {
                let owners = parsed
                    .into_iter()
                    .map(|(id, bag)| (id, bag.labels))
                    .collect::<Vec<_>>();
                write_labels(tx, &owners, LabelOwner::Title, &mut counts).await?;
            }
            TitleBagPart::SearchOverrides => write_search_overrides(tx, &parsed).await?,
            TitleBagPart::Acquisition
            | TitleBagPart::Monitoring
            | TitleBagPart::Layout
            | TitleBagPart::AnimeFacts => {
                let rows = parsed
                    .iter()
                    .filter_map(|(id, bag)| {
                        part.title_values(bag).map(|values| (id.clone(), values))
                    })
                    .collect::<Vec<_>>();
                tx.update_titles(part.title_columns(), rows).await?;
            }
        }
        progress.advance_rows(batch_len);
    }

    if part == TitleBagPart::Labels {
        let mut after = String::new();
        loop {
            let batch = tx.bag_batch("series_movie_links", &after).await?;
            let Some((last_id, _)) = batch.last() else {
                break;
            };
            after = last_id.clone();
            let batch_len = batch.len();
            counts.series_movie_links += batch_len as u64;
            let owners = batch
                .into_iter()
                .map(|(id, raw)| {
                    let labels = counts
                        .read_labels_bag(&id, &raw, LabelOwner::SeriesMovieLink)
                        .labels;
                    (id, labels)
                })
                .collect::<Vec<_>>();
            write_labels(tx, &owners, LabelOwner::SeriesMovieLink, &mut counts).await?;
            progress.advance_rows(batch_len);
        }
        tracing::info!(
            titles = counts.titles,
            series_movie_links = counts.series_movie_links,
            malformed_bags = counts.malformed_bags,
            unknown_reserved_entries = counts.unknown_reserved_entries,
            legacy_root_folder_entries = counts.legacy_root_folder_entries,
            registered_labels = counts.registered_labels,
            registered_outside_label_rules = counts.registered_outside_label_rules,
            "title tag bags split: labels"
        );
        let titles = &counts.titles_not_fully_carried;
        let links = &counts.links_not_fully_carried;
        if titles.count + links.count > 0 {
            tracing::warn!(
                titles = titles.count,
                first_title_ids = ?titles.first_ids,
                series_movie_links = links.count,
                first_series_movie_link_ids = ?links.first_ids,
                malformed_bags = counts.malformed_bags,
                unknown_reserved_entries = counts.unknown_reserved_entries,
                legacy_root_folder_entries = counts.legacy_root_folder_entries,
                "some stored title tags name no label or setting and were not carried; the old tags columns still hold them"
            );
        }
    } else {
        tracing::info!(
            titles = counts.titles,
            part = part.name(),
            "title tag bags split"
        );
    }
    Ok(counts)
}

#[derive(Clone, Copy, Debug)]
enum LabelOwner {
    Title,
    SeriesMovieLink,
}

impl LabelOwner {
    fn table(self) -> &'static str {
        match self {
            Self::Title => "title_tags",
            Self::SeriesMovieLink => "series_movie_link_tags",
        }
    }

    fn owner_column(self) -> &'static str {
        match self {
            Self::Title => "title_id",
            Self::SeriesMovieLink => "series_movie_link_id",
        }
    }
}

async fn write_labels(
    tx: &mut SplitTx<'_, '_>,
    owners: &[(String, Vec<String>)],
    owner: LabelOwner,
    counts: &mut TitleBagSplitCounts,
) -> AppResult<()> {
    let mut seen = HashSet::new();
    let labels = owners
        .iter()
        .flat_map(|(_, labels)| labels)
        .filter(|label| seen.insert(label.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if labels.is_empty() {
        return Ok(());
    }
    let mut ids = tx.registered_label_ids(&labels).await?;
    let mut new_definitions = Vec::new();
    for label in labels {
        if ids.contains_key(&label) {
            continue;
        }
        counts.registered_labels += 1;
        if normalize_user_title_tag(&label).as_deref() != Ok(label.as_str()) {
            counts.registered_outside_label_rules += 1;
        }
        let id = Id::new().0;
        new_definitions.push(vec![
            Val::Text(Some(id.clone())),
            Val::Text(Some(label.clone())),
            Val::Now,
            Val::Now,
        ]);
        ids.insert(label, id);
    }
    tx.insert_rows(
        "title_tag_definitions",
        &["id", "label", "created_at", "updated_at"],
        new_definitions,
        "ON CONFLICT (label) DO NOTHING",
    )
    .await?;

    let mut memberships = Vec::new();
    for (owner_id, labels) in owners {
        for (position, label) in labels.iter().enumerate() {
            let Some(tag_id) = ids.get(label) else {
                continue;
            };
            memberships.push(vec![
                Val::Text(Some(owner_id.clone())),
                Val::Text(Some(tag_id.clone())),
                Val::I64(i64::try_from(position).unwrap_or(i64::MAX)),
            ]);
        }
    }
    tx.insert_rows(
        owner.table(),
        &[owner.owner_column(), "tag_id", "position"],
        memberships,
        "ON CONFLICT DO NOTHING",
    )
    .await
}

async fn write_search_overrides(
    tx: &mut SplitTx<'_, '_>,
    parsed: &[(String, ParsedTitleTagBag)],
) -> AppResult<()> {
    let flagged = parsed
        .iter()
        .filter_map(|(id, bag)| {
            TitleBagPart::SearchOverrides
                .title_values(bag)
                .map(|values| (id.clone(), values))
        })
        .collect::<Vec<_>>();
    tx.update_titles(TitleBagPart::SearchOverrides.title_columns(), flagged)
        .await?;

    let mut languages = Vec::new();
    let mut aliases = Vec::new();
    for (id, bag) in parsed {
        for (position, language) in bag.options.search_languages.iter().flatten().enumerate() {
            languages.push(vec![
                Val::Text(Some(id.clone())),
                Val::I64(i64::try_from(position).unwrap_or(i64::MAX)),
                Val::Text(Some(language.clone())),
            ]);
        }
        for (position, alias) in bag.options.search_aliases.iter().enumerate() {
            aliases.push(vec![
                Val::Text(Some(id.clone())),
                Val::I64(i64::try_from(position).unwrap_or(i64::MAX)),
                Val::Text(Some(alias.clone())),
            ]);
        }
    }
    tx.insert_rows(
        "title_search_languages",
        &["title_id", "position", "language"],
        languages,
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    tx.insert_rows(
        "title_search_aliases",
        &["title_id", "position", "alias"],
        aliases,
        "ON CONFLICT DO NOTHING",
    )
    .await
}

pub(super) fn repo_err(error: impl std::fmt::Display) -> AppError {
    AppError::Repository(error.to_string())
}

#[cfg(test)]
#[path = "title_tag_bag_split_tests.rs"]
mod tests;
