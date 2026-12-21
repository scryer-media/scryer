//! Each user's recent toast notifications, kept in memory so the web
//! client's notification flyout survives a reload and follows the user to
//! another browser or device. A restart empties it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use std::time::SystemTime;

use tokio::sync::broadcast;

/// Toasts kept per user; recording one more drops the oldest.
pub const TOAST_HISTORY_CAPACITY: usize = 100;
/// Longest key kept; a longer one is cut.
pub const TOAST_KEY_MAX_CHARS: usize = 256;
/// Longest title or description kept; a longer one is cut.
pub const TOAST_TEXT_MAX_CHARS: usize = 4096;
/// Longest link or poster address kept; a longer one is dropped, not cut.
pub const TOAST_LINK_MAX_CHARS: usize = 2048;
const CHANGE_CHANNEL_CAPACITY: usize = 64;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToastTone {
    Success,
    Error,
    Warning,
    Info,
    Neutral,
}

/// The catalog title a toast was about, shown as the toast's poster card.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ToastTitleCard {
    /// The title's name.
    pub name: String,
    /// The title's year.
    pub year: Option<i32>,
    /// The title's poster.
    pub poster_url: Option<String>,
    /// The release the toast reported, in full.
    pub release_name: Option<String>,
    /// The app path of the title's page.
    pub title_path: Option<String>,
    /// The app path of the activity row the toast reported.
    pub activity_path: Option<String>,
}

/// One toast that left the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastHistoryEntry {
    /// The client's key for the toast. Recording the same key again replaces this entry.
    pub key: String,
    /// The toast's kind, which sets its icon.
    pub tone: ToastTone,
    /// The toast's headline.
    pub title: String,
    /// The toast's second line, when it had one.
    pub description: Option<String>,
    /// The title the toast was about, when it showed one.
    pub card: Option<ToastTitleCard>,
    /// When the server recorded the toast.
    pub dismissed_at: SystemTime,
    /// Whether the user has seen the entry in the notification flyout.
    pub seen: bool,
}

/// The signed-in user's recent toasts.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ToastHistory {
    /// Newest first, at most 100.
    pub entries: Vec<ToastHistoryEntry>,
    /// Entries not yet seen.
    pub unseen_count: usize,
}

/// A toast to add to the signed-in user's history.
#[derive(Clone, Debug)]
pub struct RecordToastInput {
    /// The client's key for the toast. Recording the same key again replaces its entry.
    pub key: String,
    /// The toast's kind, which sets its icon.
    pub tone: ToastTone,
    /// The toast's headline. A blank title is not recorded.
    pub title: String,
    /// The toast's second line.
    pub description: Option<String>,
    /// The title the toast was about. A card without a name is dropped.
    pub card: Option<ToastTitleCard>,
}

#[derive(Clone)]
pub struct ToastHistoryStore {
    inner: Arc<Inner>,
}

struct Inner {
    users: Mutex<HashMap<String, VecDeque<ToastHistoryEntry>>>,
    /// Carries the id of the user whose history changed.
    changes: broadcast::Sender<String>,
}

impl Default for ToastHistoryStore {
    fn default() -> Self {
        Self::new()
    }
}

fn clip(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((end, _)) => text[..end].to_string(),
        None => text.to_string(),
    }
}

fn optional_text(text: Option<String>, max_chars: usize) -> Option<String> {
    text.map(|text| clip(text.trim(), max_chars))
        .filter(|text| !text.is_empty())
}

/// An in-app path such as `/movies/example`; never another origin.
fn app_path(path: Option<String>) -> Option<String> {
    let path = path?.trim().to_string();
    let valid = path.starts_with('/')
        && !path.starts_with("//")
        && !path.starts_with("/\\")
        && path.chars().count() <= TOAST_LINK_MAX_CHARS
        && !path.chars().any(char::is_control);
    valid.then_some(path)
}

/// An http(s) address or an in-app path.
fn poster_address(url: Option<String>) -> Option<String> {
    let url = url?.trim().to_string();
    let lower = url.to_ascii_lowercase();
    let valid = (lower.starts_with("https://") || lower.starts_with("http://"))
        && url.chars().count() <= TOAST_LINK_MAX_CHARS
        && !url.chars().any(char::is_control);
    if valid {
        Some(url)
    } else {
        app_path(Some(url))
    }
}

fn title_card(card: Option<ToastTitleCard>) -> Option<ToastTitleCard> {
    let card = card?;
    let name = clip(card.name.trim(), TOAST_TEXT_MAX_CHARS);
    if name.is_empty() {
        return None;
    }
    Some(ToastTitleCard {
        name,
        year: card.year,
        poster_url: poster_address(card.poster_url),
        release_name: optional_text(card.release_name, TOAST_TEXT_MAX_CHARS),
        title_path: app_path(card.title_path),
        activity_path: app_path(card.activity_path),
    })
}

fn history_of(entries: Option<&VecDeque<ToastHistoryEntry>>) -> ToastHistory {
    let Some(entries) = entries else {
        return ToastHistory::default();
    };
    ToastHistory {
        unseen_count: entries.iter().filter(|entry| !entry.seen).count(),
        entries: entries.iter().cloned().collect(),
    }
}

impl ToastHistoryStore {
    pub fn new() -> Self {
        let (changes, _) = broadcast::channel(CHANGE_CHANNEL_CAPACITY);
        Self {
            inner: Arc::new(Inner {
                users: Mutex::new(HashMap::new()),
                changes,
            }),
        }
    }

    fn users(&self) -> MutexGuard<'_, HashMap<String, VecDeque<ToastHistoryEntry>>> {
        self.inner
            .users
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn changed(&self, user_id: &str) {
        // No receiver just means no flyout is open anywhere.
        let _ = self.inner.changes.send(user_id.to_string());
    }

    /// Receives the id of each user whose history changes.
    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.inner.changes.subscribe()
    }

    pub fn history(&self, user_id: &str) -> ToastHistory {
        history_of(self.users().get(user_id))
    }

    pub fn record(&self, user_id: &str, input: RecordToastInput, now: SystemTime) -> ToastHistory {
        let title = clip(input.title.trim(), TOAST_TEXT_MAX_CHARS);
        if title.is_empty() {
            return self.history(user_id);
        }
        let entry = ToastHistoryEntry {
            key: clip(&input.key, TOAST_KEY_MAX_CHARS),
            tone: input.tone,
            title,
            description: optional_text(input.description, TOAST_TEXT_MAX_CHARS),
            card: title_card(input.card),
            dismissed_at: now,
            seen: false,
        };
        let history = {
            let mut users = self.users();
            let entries = users.entry(user_id.to_string()).or_default();
            entries.retain(|existing| existing.key != entry.key);
            entries.push_front(entry);
            entries.truncate(TOAST_HISTORY_CAPACITY);
            history_of(Some(entries))
        };
        self.changed(user_id);
        history
    }

    /// Marks the named entries seen; keys no longer listed are ignored.
    pub fn mark_seen(&self, user_id: &str, keys: &[String]) -> ToastHistory {
        let keys: HashSet<&str> = keys.iter().map(String::as_str).collect();
        let (history, changed) = {
            let mut users = self.users();
            let Some(entries) = users.get_mut(user_id) else {
                return ToastHistory::default();
            };
            let mut changed = false;
            for entry in entries.iter_mut() {
                if !entry.seen && keys.contains(entry.key.as_str()) {
                    entry.seen = true;
                    changed = true;
                }
            }
            (history_of(Some(entries)), changed)
        };
        if changed {
            self.changed(user_id);
        }
        history
    }

    pub fn remove(&self, user_id: &str, key: &str) -> ToastHistory {
        let (history, changed) = {
            let mut users = self.users();
            let Some(entries) = users.get_mut(user_id) else {
                return ToastHistory::default();
            };
            let before = entries.len();
            entries.retain(|entry| entry.key != key);
            let changed = entries.len() != before;
            let history = history_of(Some(entries));
            if entries.is_empty() {
                users.remove(user_id);
            }
            (history, changed)
        };
        if changed {
            self.changed(user_id);
        }
        history
    }

    pub fn clear(&self, user_id: &str) -> ToastHistory {
        let removed = self.users().remove(user_id).is_some();
        if removed {
            self.changed(user_id);
        }
        ToastHistory::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toast(key: &str, title: &str) -> RecordToastInput {
        RecordToastInput {
            key: key.to_string(),
            tone: ToastTone::Info,
            title: title.to_string(),
            description: None,
            card: None,
        }
    }

    fn titles(history: &ToastHistory) -> Vec<&str> {
        history
            .entries
            .iter()
            .map(|entry| entry.title.as_str())
            .collect()
    }

    #[test]
    fn keeps_the_newest_hundred_per_user_newest_first() {
        let store = ToastHistoryStore::new();
        for index in 0..TOAST_HISTORY_CAPACITY + 5 {
            store.record(
                "u1",
                toast(&index.to_string(), &format!("T{index}")),
                SystemTime::now(),
            );
        }
        store.record("u2", toast("a", "Other user"), SystemTime::now());

        let history = store.history("u1");
        assert_eq!(history.entries.len(), TOAST_HISTORY_CAPACITY);
        assert_eq!(
            history.entries[0].title,
            format!("T{}", TOAST_HISTORY_CAPACITY + 4)
        );
        assert_eq!(history.entries.last().unwrap().title, "T5");
        assert_eq!(history.unseen_count, TOAST_HISTORY_CAPACITY);
        assert_eq!(titles(&store.history("u2")), vec!["Other user"]);
    }

    #[test]
    fn the_same_key_replaces_its_entry_and_moves_it_to_the_front() {
        let store = ToastHistoryStore::new();
        store.record("u1", toast("status", "Old"), SystemTime::now());
        store.record("u1", toast("other", "Other"), SystemTime::now());
        let history = store.record("u1", toast("status", "New"), SystemTime::now());
        assert_eq!(titles(&history), vec!["New", "Other"]);
    }

    #[test]
    fn marking_seen_touches_only_the_named_entries() {
        let store = ToastHistoryStore::new();
        store.record("u1", toast("a", "A"), SystemTime::now());
        store.record("u1", toast("b", "B"), SystemTime::now());
        let history = store.mark_seen("u1", &["a".to_string(), "gone".to_string()]);
        assert_eq!(history.unseen_count, 1);
        assert!(history.entries.iter().find(|e| e.key == "a").unwrap().seen);
        assert!(!history.entries.iter().find(|e| e.key == "b").unwrap().seen);
    }

    #[test]
    fn blank_titles_are_skipped_and_long_text_is_cut() {
        let store = ToastHistoryStore::new();
        assert!(
            store
                .record("u1", toast("a", "   "), SystemTime::now())
                .entries
                .is_empty()
        );
        let long = "é".repeat(TOAST_TEXT_MAX_CHARS + 10);
        let history = store.record(
            "u1",
            RecordToastInput {
                description: Some("  ".to_string()),
                ..toast(&"k".repeat(TOAST_KEY_MAX_CHARS + 1), &long)
            },
            SystemTime::now(),
        );
        let entry = &history.entries[0];
        assert_eq!(entry.title.chars().count(), TOAST_TEXT_MAX_CHARS);
        assert_eq!(entry.key.chars().count(), TOAST_KEY_MAX_CHARS);
        assert_eq!(entry.description, None);
    }

    #[test]
    fn changes_are_announced_only_when_something_changed() {
        let store = ToastHistoryStore::new();
        let mut receiver = store.subscribe();
        store.mark_seen("u1", &["a".to_string()]);
        store.remove("u1", "a");
        store.clear("u1");
        assert!(receiver.try_recv().is_err());

        store.record("u1", toast("a", "A"), SystemTime::now());
        assert_eq!(receiver.try_recv().unwrap(), "u1");
        store.mark_seen("u1", &["a".to_string()]);
        assert_eq!(receiver.try_recv().unwrap(), "u1");
        store.mark_seen("u1", &["a".to_string()]);
        assert!(receiver.try_recv().is_err());
        store.remove("u1", "a");
        assert_eq!(receiver.try_recv().unwrap(), "u1");
        assert_eq!(store.history("u1"), ToastHistory::default());
    }

    #[test]
    fn a_title_card_keeps_only_in_app_links_and_web_posters() {
        let store = ToastHistoryStore::new();
        let card = |title_path: &str, poster_url: &str| ToastTitleCard {
            name: "  Example Film ".to_string(),
            year: Some(2020),
            poster_url: Some(poster_url.to_string()),
            release_name: Some("Example.Film.2020.1080p.WEB-DL".to_string()),
            title_path: Some(title_path.to_string()),
            activity_path: Some("/activity/history?title=t1&event=e1".to_string()),
        };
        let history = store.record(
            "u1",
            RecordToastInput {
                card: Some(card("/movies/example-film", "https://img.example/p.jpg")),
                ..toast("a", "Release grabbed")
            },
            SystemTime::now(),
        );
        let kept = history.entries[0].card.clone().unwrap();
        assert_eq!(kept.name, "Example Film");
        assert_eq!(kept.title_path.as_deref(), Some("/movies/example-film"));
        assert_eq!(
            kept.poster_url.as_deref(),
            Some("https://img.example/p.jpg")
        );
        assert_eq!(
            kept.release_name.as_deref(),
            Some("Example.Film.2020.1080p.WEB-DL")
        );

        for (path, poster) in [
            ("//evil.example/x", "javascript:alert(1)"),
            ("https://evil.example/", "data:image/png;base64,AAAA"),
            ("/\\evil.example", "//evil.example/p.jpg"),
            ("/movies/a\nb", "ftp://img.example/p.jpg"),
        ] {
            let history = store.record(
                "u1",
                RecordToastInput {
                    card: Some(card(path, poster)),
                    ..toast("b", "Release grabbed")
                },
                SystemTime::now(),
            );
            let kept = history.entries[0].card.clone().unwrap();
            assert_eq!(kept.title_path, None, "{path}");
            assert_eq!(kept.poster_url, None, "{poster}");
        }

        let nameless = store.record(
            "u1",
            RecordToastInput {
                card: Some(ToastTitleCard::default()),
                ..toast("c", "Plain")
            },
            SystemTime::now(),
        );
        assert_eq!(nameless.entries[0].card, None);
    }
}
