//! Where the text of a disc menu's buttons stands, for suggesting which
//! episode a button plays. The worker that draws the menu reads it and sends
//! it with the pages ([`super::menu_pages`]); here it is only told how that
//! went, and in which language it was read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use scryer_transcode_command::menu_text::MenuLanguage;

use super::menu::{
    OpticalDiscMenu, OpticalMenuButton, OpticalMenuButtonRef, OpticalMenuStatus,
    OpticalMenuTextRead, cached_menu_blocking, menu_before_read_blocking,
};
use super::menu_match::page_linked;
use crate::AppUseCase;

/// Where the text of an import's menu buttons stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalMenuTextStatus {
    /// The import is not for a series, so nothing is matched.
    NotSeries,
    /// The disc has no menu whose pages are known.
    NoMenu,
    /// The menu is known and its text was read, but which title any of its
    /// buttons plays is not.
    NoTitles,
    /// The menu's pages have not come yet.
    NotReady,
    /// The worker that drew the menu read no text.
    Unavailable,
    /// It was read.
    Read,
    /// The worker could not read it.
    Failed,
}

/// The language most of `buttons` have, going by their pages.
fn language_of(
    menu: &OpticalDiscMenu,
    buttons: impl IntoIterator<Item = OpticalMenuButtonRef>,
) -> MenuLanguage {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for at in buttons {
        if let Some(code) = menu
            .pages
            .get(at.page as usize)
            .and_then(|page| page.language.as_deref())
        {
            *counts.entry(code).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map_or(MenuLanguage::Unknown, |(code, _)| {
            MenuLanguage::from_code(code)
        })
}

/// Whether anything was read of `button`.
fn has_text(button: &OpticalMenuButton) -> bool {
    button.text.is_some() || button.painted.iter().any(|painted| painted.text.is_some())
}

/// The language of the text that was read of `menu`'s title buttons, or
/// where none of them had any, of its buttons that lead to another page.
pub(super) fn language_read(menu: &OpticalDiscMenu) -> MenuLanguage {
    let mut read: BTreeSet<(u32, u32)> = menu
        .titles
        .iter()
        .flat_map(|title| &title.buttons)
        .filter(|at| {
            menu.pages
                .get(at.page as usize)
                .and_then(|page| page.buttons.get(at.button as usize))
                .is_some_and(has_text)
        })
        .map(|at| (at.page, at.button))
        .collect();
    if read.is_empty() {
        read = menu
            .pages
            .iter()
            .flat_map(|page| page.buttons.iter().map(move |button| (page.number, button)))
            .filter(|(page, button)| has_text(button) && page_linked(*page, button).is_some())
            .map(|(page, button)| (page, button.number))
            .collect();
    }
    language_of(
        menu,
        read.into_iter()
            .map(|(page, button)| OpticalMenuButtonRef { page, button }),
    )
}

/// What the menu says of its text.
fn status_of(menu: &OpticalDiscMenu) -> OpticalMenuTextStatus {
    match menu.status {
        OpticalMenuStatus::NotReady => return OpticalMenuTextStatus::NotReady,
        OpticalMenuStatus::Java | OpticalMenuStatus::None | OpticalMenuStatus::Unreadable => {
            return OpticalMenuTextStatus::NoMenu;
        }
        OpticalMenuStatus::Available => {}
    }
    if menu.pages.is_empty() {
        return OpticalMenuTextStatus::NoMenu;
    }
    match menu.text {
        Some(OpticalMenuTextRead::Read) if menu.titles.is_empty() => {
            OpticalMenuTextStatus::NoTitles
        }
        Some(OpticalMenuTextRead::Read) => OpticalMenuTextStatus::Read,
        Some(OpticalMenuTextRead::Failed) => OpticalMenuTextStatus::Failed,
        Some(OpticalMenuTextRead::NotAttempted) | None => OpticalMenuTextStatus::Unavailable,
    }
}

impl AppUseCase {
    /// Where the text of the menu of the import `row` stands, with the kept
    /// menu. Before a menu is kept, a disc whose navigation files say it has
    /// none, or a Java one, has no text to wait for.
    pub(crate) async fn optical_menu_text(
        &self,
        row: &scryer_domain::OpticalImport,
    ) -> (OpticalMenuTextStatus, Option<Arc<OpticalDiscMenu>>) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return (OpticalMenuTextStatus::Unavailable, None);
        };
        let (previews, id) = (self.optical_previews_state(), row.id.clone());
        let (kept, known) = tokio::task::spawn_blocking(move || {
            let kept = cached_menu_blocking(&previews, &scratch, &id)
                .ok()
                .flatten();
            // Read once for an import and then held.
            let known = match &kept {
                Some(_) => None,
                None => menu_before_read_blocking(&previews, &scratch, &id).ok(),
            };
            (kept, known)
        })
        .await
        .unwrap_or_default();
        let status = kept
            .as_deref()
            .or(known.as_ref())
            .map_or(OpticalMenuTextStatus::NotReady, status_of);
        let status = match status {
            OpticalMenuTextStatus::NotReady if self.optical_menu_is_settled(row) => {
                OpticalMenuTextStatus::NoMenu
            }
            status => status,
        };
        (status, kept)
    }
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "menu_text_tests.rs"]
pub(super) mod tests;
