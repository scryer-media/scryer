//! Which runs of a title's chapters are episodes, going by the disc's menu
//! or by the chapters the caller names.
//!
//! The rule prefers no split to a wrong one:
//!
//! - Only a button that leads straight to a chapter of one title says
//!   anything; a target the disc computes and a "play all" say nothing. A
//!   button to the whole title stands for its first chapter when its text
//!   names an episode, and on a Blu-ray, whose buttons name no first chapter.
//! - An episode starts where such a button leads to the start of a video
//!   object (DVD) or play item (Blu-ray) that the disc does not join
//!   seamlessly to the one before it. Buttons elsewhere are chapters inside
//!   an episode.
//! - Fewer than two such starts: the chapters whose buttons' text names one
//!   episode each start one too, wherever the title can be cut.
//! - An episode ends where the next starts. The last one ends with its video
//!   object or play item when none before it takes more than one, else with
//!   the title. What is left over is in no episode.
//! - A disc that lists the episodes as titles of their own is not split.
//! - No length is ever consulted.

#[cfg(feature = "runtime-media-analysis")]
use scryer_domain::OpticalPieceReason;
use scryer_domain::{
    OpticalChapterCut, OpticalChapterRange, OpticalPieceOrigin, OpticalSplitStatus,
};

/// How one title of a disc is split, as the mapping lists it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpticalTitleSplit {
    /// What the menu says about splitting the title; `None` for a title that
    /// is itself a part of another.
    pub status: Option<OpticalSplitStatus>,
    /// Who said where the title's parts start: on the title and on each of
    /// its parts. `None` when it is not split by chapters.
    pub origin: Option<OpticalPieceOrigin>,
    /// The chapters of a split title that are in none of its parts.
    pub unused_chapters: Vec<OpticalChapterRange>,
    /// Every chapter of the title, in order; empty for a part of a title.
    pub chapters: Vec<OpticalTitleChapter>,
}

/// One chapter of a title.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalTitleChapter {
    /// From 1.
    pub number: u32,
    /// On the title's timeline.
    pub start_seconds: f64,
    pub cut: OpticalChapterCut,
}

/// How the caller wants one title split.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalTitlePieces {
    pub title_id: String,
    /// The chapter each part starts at; none keeps the title whole.
    pub first_chapters: Vec<u32>,
    /// The last chapter of the last part; `None` for the title's own last.
    pub last_chapter: Option<u32>,
}

#[cfg(feature = "runtime-media-analysis")]
pub(super) use derived::lead_to_pieces;

#[cfg(feature = "runtime-media-analysis")]
mod derived {
    use std::collections::{BTreeSet, HashMap, HashSet};
    use std::sync::Arc;

    use scryer_domain::{DiscTitleId, Episode, OpticalImport, Title};
    use scryer_media_types::{DiscMetadata, DiscSegment, DiscTitle, ProbeStatus};

    use super::*;
    use crate::media::disc_pieces::{
        ChapterStart, add_named_pieces, chapter_starts, joined_seamlessly, video_object_end,
    };
    use crate::media::disc_segments::{filler_endings, same_segment, without_filler};
    use crate::media::disc_selection::{episode_titles, is_dvd, series_play_alls};
    use crate::optical::menu::{
        OpticalDiscMenu, OpticalMenuStatus, OpticalMenuTextRead, title_buttons,
    };
    use crate::optical::menu_match::{self, ButtonEpisodes, NamedButtons};
    use crate::optical::menu_targets::ResolvedMenuTarget;
    use crate::optical::menu_text;
    use crate::{AppError, AppResult, AppUseCase};

    /// A button that leads to one title: the chapter it starts at, and the
    /// episode its text names.
    #[derive(Clone, Copy)]
    struct Leading<'a> {
        chapter: Option<u32>,
        episode: Option<&'a str>,
    }

    /// One whole title's split.
    #[derive(Debug, PartialEq)]
    struct Split {
        shown: OpticalTitleSplit,
        /// In order and apart from each other.
        pieces: Vec<OpticalChapterRange>,
    }

    /// How each whole title of a disc is split, by its id.
    #[derive(Debug, Default, PartialEq)]
    pub(crate) struct DiscSplits(HashMap<String, Split>);

    fn piece_id(title: &str, piece: &OpticalChapterRange) -> String {
        DiscTitleId::Chapters {
            parent: title.to_owned(),
            first: piece.first,
            last: piece.last,
        }
        .to_string()
    }

    impl DiscSplits {
        /// Give `disc` a title for each part.
        pub(crate) fn add_to(&self, disc: &mut DiscMetadata) {
            let ids = self.piece_ids();
            // Each was made from the title's own chapter starts, so none is
            // refused; one that were would only not be listed.
            let refused = add_named_pieces(disc, ids.iter().map(String::as_str));
            debug_assert!(refused.is_empty(), "{refused:?}");
        }

        /// The ids of every title's parts, each title's in chapter order.
        pub(crate) fn piece_ids(&self) -> Vec<String> {
            let mut titles: Vec<(&String, &Split)> = self.0.iter().collect();
            titles.sort_unstable_by_key(|(id, _)| *id);
            titles
                .into_iter()
                .flat_map(|(id, split)| split.pieces.iter().map(|piece| piece_id(id, piece)))
                .collect()
        }

        /// How many parts the title `id` is split into.
        pub(crate) fn part_count(&self, id: &str) -> usize {
            self.0.get(id).map_or(0, |split| split.pieces.len())
        }

        /// How the listed title `id` is split, or whose part it is.
        pub(crate) fn shown(&self, id: &str) -> OpticalTitleSplit {
            if let Some(split) = self.0.get(id) {
                return split.shown.clone();
            }
            let origin = match DiscTitleId::parse(id) {
                DiscTitleId::Chapters { parent, .. } => {
                    self.0.get(&parent).and_then(|split| split.shown.origin)
                }
                DiscTitleId::Whole(_) | DiscTitleId::PlayItem { .. } => None,
            };
            OpticalTitleSplit {
                origin,
                ..Default::default()
            }
        }
    }

    /// The buttons that lead to each title alone, by title id.
    fn leading<'a>(
        menu: &'a OpticalDiscMenu,
        named: &'a ButtonEpisodes,
    ) -> HashMap<&'a str, Vec<Leading<'a>>> {
        let mut found: HashMap<&str, Vec<Leading<'_>>> = HashMap::new();
        for page in &menu.pages {
            for button in &page.buttons {
                for target in &button.targets {
                    if let ResolvedMenuTarget::Titles {
                        title_ids,
                        chapter,
                        play_all: false,
                    } = &target.resolved
                        && let [id] = title_ids.as_slice()
                    {
                        found.entry(id.as_str()).or_default().push(Leading {
                            chapter: *chapter,
                            episode: named.get(&(page.number, button.number)).map(String::as_str),
                        });
                    }
                }
            }
        }
        found
    }

    /// How each whole title of `disc` is split: as `asked` says for the
    /// titles it names, as `menu` says for the others. `named` is the
    /// episode each button's text names, empty while it is not known.
    /// `floor_seconds` is what the play-alls the disc lists are judged
    /// among, as the series list judges them. A cut asked for that cannot
    /// be made is refused, with the title it is for.
    pub(crate) fn split_titles(
        disc: &DiscMetadata,
        menu: &OpticalDiscMenu,
        named: &ButtonEpisodes,
        floor_seconds: f64,
        asked: &[OpticalTitlePieces],
    ) -> Result<DiscSplits, (String, OpticalPieceReason)> {
        let mut by_id: HashMap<&str, &OpticalTitlePieces> = HashMap::with_capacity(asked.len());
        for each in asked {
            if by_id.insert(each.title_id.as_str(), each).is_some() {
                return Err((each.title_id.clone(), OpticalPieceReason::RangeInvalid));
            }
        }
        let leading = leading(menu, named);
        let listed = ListedTitles::of(disc, menu, floor_seconds, !leading.is_empty());
        let mut splits = HashMap::with_capacity(disc.titles.len());
        for title in disc.titles.iter().filter(|title| title.part_of.is_none()) {
            if splits.contains_key(&title.id) {
                continue;
            }
            let starts = chapter_starts(disc, title);
            let buttons = leading
                .get(title.id.as_str())
                .map_or(&[][..], Vec::as_slice);
            let (status, from_menu) = menu_split(disc, title, &starts, menu, buttons, &listed);
            let (origin, pieces) = match by_id.remove(title.id.as_str()) {
                Some(asked) if asked.first_chapters.is_empty() => (None, Vec::new()),
                Some(asked) => (
                    Some(OpticalPieceOrigin::Operator),
                    asked_pieces(title, &starts, asked)
                        .map_err(|reason| (title.id.clone(), reason))?,
                ),
                None if from_menu.is_empty() => (None, from_menu),
                None => (Some(OpticalPieceOrigin::Menu), from_menu),
            };
            splits.insert(
                title.id.clone(),
                Split {
                    shown: OpticalTitleSplit {
                        status: Some(status),
                        origin,
                        unused_chapters: unused(&pieces, starts.len() as u32),
                        chapters: starts
                            .iter()
                            .map(|start| OpticalTitleChapter {
                                number: start.number,
                                start_seconds: start.start_seconds,
                                cut: start.cut,
                            })
                            .collect(),
                    },
                    pieces,
                },
            );
        }
        match by_id.into_keys().min() {
            // The disc has no such title, or it is a part of one.
            Some(unknown) => Err((unknown.to_owned(), OpticalPieceReason::RangeInvalid)),
            None => Ok(DiscSplits(splits)),
        }
    }

    /// Whether what the buttons' text names could change how a title is
    /// split or where a button leads: read only then, for the series' names
    /// may have to be asked for.
    pub(crate) fn needs_names(menu: &OpticalDiscMenu, splits: &DiscSplits) -> bool {
        let named = ButtonEpisodes::new();
        let leading = leading(menu, &named);
        splits.0.iter().any(|(id, split)| {
            split.shown.status == Some(OpticalSplitStatus::StartsUnclear)
                || (split.shown.origin.is_some()
                    && leading
                        .get(id.as_str())
                        .is_some_and(|all| all.iter().any(|each| each.chapter.is_none())))
        })
    }

    /// The disc's own titles, for telling whether it lists a title's
    /// episodes on their own.
    struct ListedTitles<'a> {
        /// The titles that surely play others one after another.
        play_alls: HashSet<&'a str>,
        /// What each title plays without the filler it ends with, by its
        /// first segment.
        by_first: HashMap<&'a str, Vec<(&'a str, &'a [DiscSegment])>>,
    }

    impl<'a> ListedTitles<'a> {
        /// Nothing when the menu leads to no title, as nothing is split
        /// then.
        fn of(
            disc: &'a DiscMetadata,
            menu: &OpticalDiscMenu,
            floor_seconds: f64,
            wanted: bool,
        ) -> Self {
            if !wanted {
                return Self {
                    play_alls: HashSet::new(),
                    by_first: HashMap::new(),
                };
            }
            let offered: Vec<&DiscTitle> = episode_titles(disc, floor_seconds).collect();
            let all: Vec<&DiscTitle> = disc.titles.iter().collect();
            let filler = filler_endings(&all);
            let mut by_first: HashMap<&str, Vec<_>> = HashMap::new();
            for title in all {
                let played = without_filler(title, &filler);
                if let Some(first) = played.first() {
                    by_first
                        .entry(first.path.as_str())
                        .or_default()
                        .push((title.id.as_str(), played));
                }
            }
            Self {
                play_alls: series_play_alls(&offered, &menu.play_alls()).sure,
                by_first,
            }
        }

        /// Whether a title of its own plays exactly `segments`, which are
        /// some of `parent`'s.
        fn lists(&self, parent: &str, segments: &[DiscSegment]) -> bool {
            segments
                .first()
                .and_then(|first| self.by_first.get(first.path.as_str()))
                .is_some_and(|titles| {
                    titles.iter().any(|(id, played)| {
                        *id != parent
                            && played.len() == segments.len()
                            && played.iter().zip(segments).all(|(a, b)| same_segment(a, b))
                    })
                })
        }
    }

    /// What the menu says about splitting `title`, and into what.
    fn menu_split(
        disc: &DiscMetadata,
        title: &DiscTitle,
        starts: &[ChapterStart],
        menu: &OpticalDiscMenu,
        buttons: &[Leading<'_>],
        listed: &ListedTitles<'_>,
    ) -> (OpticalSplitStatus, Vec<OpticalChapterRange>) {
        let whole = |status| (status, Vec::new());
        let readable = match title.report.status {
            ProbeStatus::Unsupported | ProbeStatus::Encrypted | ProbeStatus::Malformed => false,
            ProbeStatus::Unknown | ProbeStatus::Complete | ProbeStatus::Incomplete => true,
        };
        if !readable || title.angle_count > 1 || starts.len() < 2 {
            return whole(OpticalSplitStatus::NotSplittable);
        }
        match menu.status {
            OpticalMenuStatus::Available => {}
            OpticalMenuStatus::Java | OpticalMenuStatus::None => {
                return whole(OpticalSplitStatus::NoMenu);
            }
            OpticalMenuStatus::Unreadable | OpticalMenuStatus::NotReady => {
                return whole(OpticalSplitStatus::MenuNotRead);
            }
        }
        if buttons.iter().all(|button| button.chapter.is_none()) {
            return whole(OpticalSplitStatus::NoChapterButtons);
        }
        if listed.play_alls.contains(title.id.as_str()) {
            return whole(OpticalSplitStatus::SeparateTitles);
        }
        // Each chapter a button leads to, with the episodes named there.
        let mut led_to: HashMap<u32, BTreeSet<&str>> = HashMap::new();
        for button in buttons {
            let chapter = match button.chapter {
                Some(chapter) => chapter,
                None if button.episode.is_some() || !is_dvd(disc) => 1,
                None => continue,
            };
            led_to.entry(chapter).or_default().extend(button.episode);
        }
        let begins = |start: &&ChapterStart| {
            start.cut == OpticalChapterCut::Clean
                && start.segment.is_ok_and(|at| !joined_seamlessly(title, at))
        };
        let clear: BTreeSet<u32> = starts
            .iter()
            .filter(|start| led_to.contains_key(&start.number))
            .filter(begins)
            .map(|start| start.number)
            .collect();
        let firsts = if clear.len() >= 2 {
            clear
        } else {
            // The chapters whose buttons name one episode, which no other
            // chapter's buttons name.
            let mut chapters_of: HashMap<&str, usize> = HashMap::new();
            for episode in led_to.values().flatten() {
                *chapters_of.entry(*episode).or_default() += 1;
            }
            let named = starts
                .iter()
                .filter(|start| start.segment.is_ok())
                .filter(|start| {
                    let mut names = led_to.get(&start.number).into_iter().flatten();
                    match (names.next(), names.next()) {
                        (Some(one), None) => chapters_of.get(one) == Some(&1),
                        _ => false,
                    }
                })
                .map(|start| start.number);
            clear.into_iter().chain(named).collect()
        };
        if firsts.len() < 2 {
            return whole(OpticalSplitStatus::StartsUnclear);
        }
        let firsts: Vec<u32> = firsts.into_iter().collect();
        let pieces = pieces(title, starts, &firsts, None);
        let segments = |piece: &OpticalChapterRange| {
            let at = |chapter: u32| starts.get(chapter as usize - 1)?.segment.ok();
            let from = at(piece.first)?;
            let to = if (piece.last as usize) < starts.len() {
                at(piece.last + 1)?
            } else {
                title.segments.len()
            };
            title.segments.get(from..to)
        };
        let mut played = Vec::with_capacity(pieces.len());
        for piece in &pieces {
            match segments(piece) {
                Some(segments) if !segments.is_empty() => played.push(segments),
                _ => return whole(OpticalSplitStatus::StartsUnclear),
            }
        }
        if played
            .iter()
            .all(|segments| listed.lists(&title.id, segments))
        {
            return whole(OpticalSplitStatus::SeparateTitles);
        }
        (OpticalSplitStatus::Split, pieces)
    }

    /// The parts of `title` that start at `firsts`, in chapter order: each
    /// up to the next. The last ends at `last`; else with its video object
    /// or play item, when no part before it takes more than one, or with the
    /// title.
    fn pieces(
        title: &DiscTitle,
        starts: &[ChapterStart],
        firsts: &[u32],
        last: Option<u32>,
    ) -> Vec<OpticalChapterRange> {
        let segment = |chapter: u32| starts.get((chapter as usize).checked_sub(1)?)?.segment.ok();
        let count = starts.len() as u32;
        let earlier_take_one = firsts.len() >= 2
            && firsts.windows(2).all(|pair| {
                matches!(
                    (segment(pair[0]), segment(pair[1])),
                    (Some(from), Some(to)) if to <= video_object_end(title, from)
                )
            });
        let end = last.unwrap_or_else(|| {
            firsts
                .last()
                .filter(|_| earlier_take_one)
                .and_then(|first| {
                    let ends = video_object_end(title, segment(*first)?);
                    (first + 1..=count)
                        .find(|chapter| segment(*chapter).is_some_and(|at| at >= ends))
                        .map(|next| next - 1)
                })
                .unwrap_or(count)
        });
        firsts
            .iter()
            .enumerate()
            .map(|(at, first)| OpticalChapterRange {
                first: *first,
                last: firsts.get(at + 1).map_or(end, |next| next - 1),
            })
            .collect()
    }

    /// The parts the caller asks for, each of which the title can be cut
    /// into.
    fn asked_pieces(
        title: &DiscTitle,
        starts: &[ChapterStart],
        asked: &OpticalTitlePieces,
    ) -> Result<Vec<OpticalChapterRange>, OpticalPieceReason> {
        let start = |chapter: u32| {
            (chapter as usize)
                .checked_sub(1)
                .and_then(|at| starts.get(at))
                .ok_or(OpticalPieceReason::RangeInvalid)
        };
        let firsts: BTreeSet<u32> = asked.first_chapters.iter().copied().collect();
        for first in &firsts {
            start(*first)?.segment?;
        }
        if let Some(last) = asked.last_chapter {
            start(last)?;
            if firsts.last().is_some_and(|first| *first > last) {
                return Err(OpticalPieceReason::RangeInvalid);
            }
            if last < starts.len() as u32 {
                start(last + 1)?.segment?;
            }
        }
        let firsts: Vec<u32> = firsts.into_iter().collect();
        let last = asked.last_chapter.unwrap_or(starts.len() as u32);
        let pieces = pieces(title, starts, &firsts, Some(last));
        // Two chapters of one cell: the part between them plays nothing.
        let mut cuts = pieces
            .iter()
            .map(|piece| piece.first)
            .chain(pieces.last().map(|piece| piece.last + 1))
            .map(|chapter| start(chapter).and_then(|start| start.segment).ok());
        let mut before = cuts.next().flatten();
        for at in cuts {
            if at.is_some() && at <= before {
                return Err(OpticalPieceReason::StartUnclear);
            }
            before = at;
        }
        Ok(pieces)
    }

    /// The chapters 1 to `count` that are in none of `pieces`, when there
    /// are any pieces.
    fn unused(pieces: &[OpticalChapterRange], count: u32) -> Vec<OpticalChapterRange> {
        if pieces.is_empty() {
            return Vec::new();
        }
        let mut left = Vec::new();
        let mut next = 1;
        for piece in pieces {
            if piece.first > next {
                left.push(OpticalChapterRange {
                    first: next,
                    last: piece.first - 1,
                });
            }
            next = piece.last + 1;
        }
        if next <= count {
            left.push(OpticalChapterRange {
                first: next,
                last: count,
            });
        }
        left
    }

    /// Lead the buttons of `menu` to the parts of the titles `splits`
    /// splits: a chapter's button to the part that holds the chapter, which
    /// is counted within it, and a button to the whole title to all of its
    /// parts, one after another, or to the first when its text names an
    /// episode. A button to a chapter in no part stays with the title.
    pub(crate) fn lead_to_pieces(
        menu: &mut OpticalDiscMenu,
        splits: &DiscSplits,
        named: &ButtonEpisodes,
    ) {
        let mut changed = false;
        for page in &mut menu.pages {
            for button in &mut page.buttons {
                let names_one = named.contains_key(&(page.number, button.number));
                for target in &mut button.targets {
                    let ResolvedMenuTarget::Titles {
                        title_ids,
                        chapter,
                        play_all: play_all @ false,
                    } = &mut target.resolved
                    else {
                        continue;
                    };
                    let [id] = title_ids.as_mut_slice() else {
                        continue;
                    };
                    let Some(split) = splits.0.get(id).filter(|split| !split.pieces.is_empty())
                    else {
                        continue;
                    };
                    let holding = |chapter: u32| {
                        split
                            .pieces
                            .iter()
                            .find(|piece| (piece.first..=piece.last).contains(&chapter))
                    };
                    match *chapter {
                        Some(at) => {
                            let Some(piece) = holding(at) else {
                                continue;
                            };
                            *id = piece_id(id, piece);
                            *chapter = Some(at - piece.first + 1);
                        }
                        None if names_one => {
                            let Some(piece) = holding(1) else {
                                continue;
                            };
                            *id = piece_id(id, piece);
                        }
                        None => {
                            let parts: Vec<String> = split
                                .pieces
                                .iter()
                                .map(|piece| piece_id(id, piece))
                                .collect();
                            *play_all = parts.len() > 1;
                            *title_ids = parts;
                        }
                    }
                    changed = true;
                }
            }
        }
        if changed {
            menu.titles = title_buttons(&menu.pages);
        }
    }

    /// A series disc with how its titles are split.
    pub(crate) struct TitleSplits {
        pub(crate) disc: DiscMetadata,
        pub(crate) menu: Arc<OpticalDiscMenu>,
        pub(crate) splits: DiscSplits,
        /// The episode each of the menu's buttons names, when it was asked
        /// for or decides a split; those that lead to another page only when
        /// it was asked for.
        pub(crate) named: NamedButtons,
    }

    impl AppUseCase {
        /// Split the titles of `disc`, the disc of the import `row` for
        /// `series`: as `asked` says for the titles it names, as `menu` says
        /// for the others. The menu's text is matched to the series'
        /// episodes only when it could change a split or a button's target,
        /// or when `names` asks for it. A cut that cannot be made is refused
        /// with its [`OpticalPieceReason`] and the title it is for.
        pub(crate) async fn optical_title_splits(
            &self,
            series: &Title,
            episodes: &tokio::sync::OnceCell<Arc<Vec<Episode>>>,
            disc: DiscMetadata,
            menu: Arc<OpticalDiscMenu>,
            asked: Vec<OpticalTitlePieces>,
            names: bool,
        ) -> AppResult<TitleSplits> {
            let floor_seconds = self.optical_episode_floor_seconds(&series.id).await?;
            let split = move |disc: DiscMetadata,
                              menu: Arc<OpticalDiscMenu>,
                              named: NamedButtons,
                              asked: Vec<OpticalTitlePieces>| {
                tokio::task::spawn_blocking(move || {
                    let splits = split_titles(&disc, &menu, &named.titles, floor_seconds, &asked);
                    (disc, menu, named, asked, splits)
                })
            };
            let failed =
                |error| AppError::Repository(format!("splitting a disc's titles: {error}"));
            let (mut disc, mut menu, mut named, asked, mut splits) =
                split(disc, menu, NamedButtons::default(), asked)
                    .await
                    .map_err(failed)?;
            let read = menu.text == Some(OpticalMenuTextRead::Read)
                && splits
                    .as_ref()
                    .is_ok_and(|splits| names || needs_names(&menu, splits));
            if read {
                let episodes = self.series_episodes(&series.id, episodes).await?.clone();
                let language = menu_text::language_read(&menu);
                let titles = self.episode_names_in(series, language).await;
                let text = menu.clone();
                let read = tokio::task::spawn_blocking(move || {
                    menu_match::button_episodes(&text, &episodes, &titles, names)
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("matching a menu's text: {error}"))
                })?;
                (disc, menu, named, _, splits) =
                    split(disc, menu, read, asked).await.map_err(failed)?;
            }
            Ok(TitleSplits {
                splits: splits.map_err(|(title, reason)| piece_refused(reason, vec![title]))?,
                disc,
                menu,
                named,
            })
        }

        /// How `menu` splits the titles of the import `row`; `None` when it
        /// is not of a series.
        async fn optical_menu_splits(
            &self,
            row: &OpticalImport,
            menu: Arc<OpticalDiscMenu>,
        ) -> AppResult<Option<TitleSplits>> {
            let Some(title_id) = row.title_id.as_deref() else {
                return Ok(None);
            };
            let Some(series) = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .filter(|title| crate::facet_definition(&title.facet).has_episodes)
            else {
                return Ok(None);
            };
            let disc = self.optical_probed_disc(row).await?;
            self.optical_title_splits(
                &series,
                &tokio::sync::OnceCell::new(),
                disc,
                menu,
                Vec::new(),
                false,
            )
            .await
            .map(Some)
        }

        /// The ids of the parts the menu of the import `row` splits its
        /// titles into; none for an import that is not of a series.
        pub(crate) async fn optical_menu_piece_ids(
            &self,
            row: &OpticalImport,
        ) -> AppResult<Vec<String>> {
            let menu = self.optical_menu_now(row).await;
            Ok(self
                .optical_menu_splits(row, menu)
                .await?
                .map(|split| split.splits.piece_ids())
                .unwrap_or_default())
        }

        /// `menu` with its buttons leading to the parts of the titles it
        /// splits, for an import of a series; as it is for any other, and
        /// when the disc cannot be read now.
        pub(crate) async fn optical_menu_on_pieces(
            &self,
            row: &OpticalImport,
            menu: OpticalDiscMenu,
        ) -> OpticalDiscMenu {
            let to_chapters = leading(&menu, &ButtonEpisodes::new())
                .values()
                .flatten()
                .any(|button| button.chapter.is_some());
            if !to_chapters {
                return menu;
            }
            let menu = Arc::new(menu);
            let split = self.optical_menu_splits(row, menu.clone()).await;
            let mut menu = OpticalDiscMenu::clone(&menu);
            match split {
                Ok(Some(split)) => lead_to_pieces(&mut menu, &split.splits, &split.named.titles),
                Ok(None) => {}
                Err(error) => tracing::debug!(
                    optical_import_id = %row.id,
                    %error,
                    "a menu's buttons lead to whole titles: the disc could not be read"
                ),
            }
            menu
        }

        /// The menu of the import `row` as it is kept now, or what its
        /// navigation files say of it; one that cannot be read says nothing.
        pub(crate) async fn optical_menu_now(&self, row: &OpticalImport) -> Arc<OpticalDiscMenu> {
            let unreadable = || Arc::new(OpticalDiscMenu::of(OpticalMenuStatus::Unreadable));
            let Some(scratch) = self.transcode_scratch().map(std::path::Path::to_path_buf) else {
                return unreadable();
            };
            let (previews, id) = (
                self.runtime.imports.optical_previews.clone(),
                row.id.clone(),
            );
            tokio::task::spawn_blocking(move || {
                crate::optical::menu::menu_before_read_blocking(&previews, &scratch, &id)
            })
            .await
            .ok()
            .and_then(Result::ok)
            .map_or_else(unreadable, Arc::new)
        }

        /// The shortest title a disc of the series lists on its length.
        pub(crate) async fn optical_episode_floor_seconds(&self, title_id: &str) -> AppResult<f64> {
            Ok(crate::media::disc_selection::episode_floor_seconds(
                &self
                    .services
                    .catalog
                    .shows
                    .shortest_episode_runtime_by_season(title_id)
                    .await?,
            ))
        }
    }
}

/// The refusal of a run of chapters: `ids` are the titles it is about.
#[cfg(feature = "runtime-media-analysis")]
pub(super) fn piece_refused(reason: OpticalPieceReason, ids: Vec<String>) -> crate::AppError {
    let message = match reason {
        OpticalPieceReason::RangeInvalid => "The disc title has no such run of chapters.",
        OpticalPieceReason::Overlap => "Two chosen parts of a disc title play the same chapters.",
        OpticalPieceReason::MultiAngle => {
            "A disc title with more than one camera angle cannot be split."
        }
        OpticalPieceReason::CutInsideClip => {
            "The disc title cannot be split there: the chapter starts inside a clip."
        }
        OpticalPieceReason::StartUnclear => {
            "The disc title cannot be split there: the disc does not say where the chapter starts."
        }
    };
    crate::AppError::validation_refused_with_facts(
        reason,
        message,
        vec![crate::RefusalFact::list(
            super::refusal::TITLE_IDS_FACT,
            ids,
        )],
    )
}

#[cfg(all(test, feature = "runtime-media-analysis", unit_test_group = "8"))]
#[path = "title_pieces_tests.rs"]
mod tests;
