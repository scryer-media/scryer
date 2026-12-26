//! TorBox answers decoded typed in one pass.
//!
//! TorBox wraps every answer in `{success, error, detail, data}` and its
//! fields change type between endpoints and over time (numbers as strings,
//! flags as `0`/`1`). Each field is kept as a lenient [`Scalar`] while the
//! body is read and converted afterwards, so a `data` of an unexpected shape
//! never spoils the envelope: the envelope still says whether TorBox refused,
//! and the data is judged on its own. A list keeps an unreadable item as a
//! marker rather than failing the page.

use std::fmt;

use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use super::{TorboxFile, TorboxItem, TorboxPlan, TorboxUser};
use scryer_codec::json::lenient::{OwnedScalar, Scalar, Str, drain_map, drain_seq};
use scryer_codec::json::refuse;

/// A number, or a string holding one; a fractional value truncates.
pub(super) fn scalar_i64(value: &Scalar<'_>) -> Option<i64> {
    match value {
        Scalar::Int(number) => Some(*number),
        Scalar::UInt(_) | Scalar::Float(_) => value
            .as_f64()
            .filter(|float| float.is_finite())
            .map(|float| float as i64),
        Scalar::Str(text) => {
            let text = text.trim();
            text.parse::<i64>().ok().or_else(|| {
                text.parse::<f64>()
                    .ok()
                    .filter(|float| float.is_finite())
                    .map(|float| float as i64)
            })
        }
        Scalar::Null | Scalar::Bool(_) | Scalar::Composite => None,
    }
}

/// A finite number, or a string holding one.
pub(super) fn scalar_f64(value: &Scalar<'_>) -> Option<f64> {
    match value {
        Scalar::Str(text) => text.trim().parse::<f64>().ok(),
        other => other.as_f64(),
    }
    .filter(|float| float.is_finite())
}

/// A boolean, an integer (non-zero is true), or `true`/`1`/`yes` and
/// `false`/`0`/`no` in any case.
pub(super) fn scalar_bool(value: &Scalar<'_>) -> Option<bool> {
    match value {
        Scalar::Bool(flag) => Some(*flag),
        Scalar::Int(number) => Some(*number != 0),
        Scalar::Str(text) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" => Some(false),
            _ => None,
        },
        Scalar::Null | Scalar::UInt(_) | Scalar::Float(_) | Scalar::Composite => None,
    }
}

/// A string, or a number written the way JSON writes it.
pub(super) fn scalar_string(value: &Scalar<'_>) -> Option<String> {
    match value {
        Scalar::Str(text) => Some(text.to_string()),
        Scalar::Int(number) => Some(number.to_string()),
        Scalar::UInt(number) => Some(number.to_string()),
        Scalar::Float(float) => {
            serde_json::Number::from_f64(*float).map(|number| number.to_string())
        }
        Scalar::Null | Scalar::Bool(_) | Scalar::Composite => None,
    }
}

fn read<F, T>(field: &Option<Scalar<'static>>, convert: F) -> Option<T>
where
    F: FnOnce(&Scalar<'static>) -> Option<T>,
{
    field.as_ref().and_then(convert)
}

/// Why an object could not become the type asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// Not an object at all.
    NotAnObject,
    /// The `id` is missing or not a number.
    NoId,
    /// One of the item's files has no usable `id`, or is not an object.
    BadFile,
}

impl Fault {
    fn reason(self) -> &'static str {
        match self {
            Self::NotAnObject => "the value is not an object",
            Self::NoId => "the id is not a number",
            Self::BadFile => "a file of the item could not be read",
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.reason())
    }
}

/// Answers with the given value for every JSON value that is not a map or an
/// array.
macro_rules! scalars_answer {
    ($answer:expr) => {
        fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok($answer)
        }
        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok($answer)
        }
    };
}

/// Reads an object's members into `fields` through `assign`; anything that is
/// not an object answers `not_object`.
fn visit_fields<'de, A, T, F>(mut map: A, mut fields: T, mut assign: F) -> Result<T, A::Error>
where
    A: MapAccess<'de>,
    F: FnMut(&mut T, &str, &mut A) -> Result<bool, A::Error>,
{
    while let Some(key) = map.next_key::<Str<'de>>()? {
        if !assign(&mut fields, key.0.as_ref(), &mut map)? {
            map.next_value::<IgnoredAny>()?;
        }
    }
    Ok(fields)
}

fn scalar_value<'de, A: MapAccess<'de>>(map: &mut A) -> Result<Option<Scalar<'static>>, A::Error> {
    Ok(Some(map.next_value::<OwnedScalar>()?.0))
}

/// One file's members as they arrived.
#[derive(Debug, Default)]
struct FileFields {
    id: Option<Scalar<'static>>,
    name: Option<Scalar<'static>>,
    short_name: Option<Scalar<'static>>,
    size: Option<Scalar<'static>>,
    mimetype: Option<Scalar<'static>>,
    zipped: Option<Scalar<'static>>,
    infected: Option<Scalar<'static>>,
    absolute_path: Option<Scalar<'static>>,
    md5: Option<Scalar<'static>>,
}

impl FileFields {
    fn assign<'de, A: MapAccess<'de>>(&mut self, key: &str, map: &mut A) -> Result<bool, A::Error> {
        let field = match key {
            "id" => &mut self.id,
            "name" => &mut self.name,
            "short_name" => &mut self.short_name,
            "size" => &mut self.size,
            "mimetype" => &mut self.mimetype,
            "zipped" => &mut self.zipped,
            "infected" => &mut self.infected,
            "absolute_path" => &mut self.absolute_path,
            "md5" => &mut self.md5,
            _ => return Ok(false),
        };
        *field = scalar_value(map)?;
        Ok(true)
    }

    fn into_file(self) -> Result<TorboxFile, Fault> {
        Ok(TorboxFile {
            id: read(&self.id, scalar_i64).ok_or(Fault::NoId)?,
            name: read(&self.name, scalar_string),
            short_name: read(&self.short_name, scalar_string),
            size: read(&self.size, scalar_i64),
            mimetype: read(&self.mimetype, scalar_string),
            zipped: read(&self.zipped, scalar_bool).unwrap_or(false),
            infected: read(&self.infected, scalar_bool).unwrap_or(false),
            absolute_path: read(&self.absolute_path, scalar_string),
            md5: read(&self.md5, scalar_string),
        })
    }
}

/// One element of an item's `files`.
struct FileEntry(Result<TorboxFile, Fault>);

impl<'de> Deserialize<'de> for FileEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FileVisitor;

        impl<'de> Visitor<'de> for FileVisitor {
            type Value = FileEntry;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a TorBox file")
            }

            scalars_answer!(FileEntry(Err(Fault::NotAnObject)));

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(FileEntry(Err(Fault::NotAnObject)))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let fields = visit_fields(map, FileFields::default(), |fields, key, map| {
                    fields.assign(key, map)
                })?;
                Ok(FileEntry(fields.into_file()))
            }
        }

        deserializer.deserialize_any(FileVisitor)
    }
}

/// An item's `files`: an array of files; anything else reads as none.
struct FileList(Result<Vec<TorboxFile>, Fault>);

impl<'de> Deserialize<'de> for FileList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor;

        impl<'de> Visitor<'de> for ListVisitor {
            type Value = FileList;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a list of TorBox files")
            }

            scalars_answer!(FileList(Ok(Vec::new())));

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                drain_map(map)?;
                Ok(FileList(Ok(Vec::new())))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut files = Ok(Vec::new());
                // Every element is read so the body stays in step; the first
                // fault decides.
                while let Some(FileEntry(file)) = seq.next_element::<FileEntry>()? {
                    match file {
                        Ok(file) => {
                            if let Ok(list) = &mut files {
                                list.push(file);
                            }
                        }
                        Err(fault) => {
                            if files.is_ok() {
                                files = Err(fault);
                            }
                        }
                    }
                }
                Ok(FileList(files.map_err(|_: Fault| Fault::BadFile)))
            }
        }

        deserializer.deserialize_any(ListVisitor)
    }
}

/// One item's members as they arrived.
#[derive(Default)]
struct ItemFields {
    id: Option<Scalar<'static>>,
    hash: Option<Scalar<'static>>,
    name: Option<Scalar<'static>>,
    size: Option<Scalar<'static>>,
    active: Option<Scalar<'static>>,
    download_state: Option<Scalar<'static>>,
    seeds: Option<Scalar<'static>>,
    peers: Option<Scalar<'static>>,
    ratio: Option<Scalar<'static>>,
    progress: Option<Scalar<'static>>,
    download_speed: Option<Scalar<'static>>,
    upload_speed: Option<Scalar<'static>>,
    eta: Option<Scalar<'static>>,
    download_present: Option<Scalar<'static>>,
    download_finished: Option<Scalar<'static>>,
    cached: Option<Scalar<'static>>,
    seed_torrent: Option<Scalar<'static>>,
    long_term_seeding: Option<Scalar<'static>>,
    private: Option<Scalar<'static>>,
    tracker_message: Option<Scalar<'static>>,
    expires_at: Option<Scalar<'static>>,
    files: Option<Result<Vec<TorboxFile>, Fault>>,
}

impl ItemFields {
    fn assign<'de, A: MapAccess<'de>>(&mut self, key: &str, map: &mut A) -> Result<bool, A::Error> {
        let field = match key {
            "files" => {
                self.files = Some(map.next_value::<FileList>()?.0);
                return Ok(true);
            }
            "id" => &mut self.id,
            "hash" => &mut self.hash,
            "name" => &mut self.name,
            "size" => &mut self.size,
            "active" => &mut self.active,
            "download_state" => &mut self.download_state,
            "seeds" => &mut self.seeds,
            "peers" => &mut self.peers,
            "ratio" => &mut self.ratio,
            "progress" => &mut self.progress,
            "download_speed" => &mut self.download_speed,
            "upload_speed" => &mut self.upload_speed,
            "eta" => &mut self.eta,
            "download_present" => &mut self.download_present,
            "download_finished" => &mut self.download_finished,
            "cached" => &mut self.cached,
            "seed_torrent" => &mut self.seed_torrent,
            "long_term_seeding" => &mut self.long_term_seeding,
            "private" => &mut self.private,
            "tracker_message" => &mut self.tracker_message,
            "expires_at" => &mut self.expires_at,
            _ => return Ok(false),
        };
        *field = scalar_value(map)?;
        Ok(true)
    }

    fn id(&self) -> Option<i64> {
        read(&self.id, scalar_i64)
    }

    fn into_item(self) -> Result<TorboxItem, Fault> {
        let flag = |field: &Option<Scalar<'static>>| read(field, scalar_bool).unwrap_or(false);
        Ok(TorboxItem {
            id: self.id().ok_or(Fault::NoId)?,
            hash: read(&self.hash, scalar_string),
            name: read(&self.name, scalar_string),
            size: read(&self.size, scalar_i64),
            active: flag(&self.active),
            download_state: read(&self.download_state, scalar_string),
            seeds: read(&self.seeds, scalar_i64),
            peers: read(&self.peers, scalar_i64),
            ratio: read(&self.ratio, scalar_f64),
            progress: read(&self.progress, scalar_f64),
            download_speed: read(&self.download_speed, scalar_i64),
            upload_speed: read(&self.upload_speed, scalar_i64),
            eta: read(&self.eta, scalar_i64),
            download_present: flag(&self.download_present),
            download_finished: flag(&self.download_finished),
            cached: flag(&self.cached),
            seed_torrent: flag(&self.seed_torrent),
            long_term_seeding: flag(&self.long_term_seeding),
            private: read(&self.private, scalar_bool),
            tracker_message: read(&self.tracker_message, scalar_string),
            expires_at: read(&self.expires_at, scalar_string),
            files: self.files.unwrap_or(Ok(Vec::new()))?,
        })
    }
}

/// One item as read from an answer: the item, or why it could not be read
/// and the id it named, if any.
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub(super) enum ItemEntry {
    Item(TorboxItem),
    Unreadable { id: Option<i64>, fault: Fault },
}

impl ItemEntry {
    fn from_fields(fields: ItemFields) -> Self {
        let id = fields.id();
        match fields.into_item() {
            Ok(item) => Self::Item(item),
            Err(fault) => Self::Unreadable { id, fault },
        }
    }

    pub(super) fn into_result(self) -> Result<TorboxItem, Fault> {
        match self {
            Self::Item(item) => Ok(item),
            Self::Unreadable { fault, .. } => Err(fault),
        }
    }
}

impl<'de> Deserialize<'de> for ItemEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ItemVisitor;

        impl<'de> Visitor<'de> for ItemVisitor {
            type Value = ItemEntry;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a TorBox item")
            }

            scalars_answer!(ItemEntry::Unreadable {
                id: None,
                fault: Fault::NotAnObject
            });

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(ItemEntry::Unreadable {
                    id: None,
                    fault: Fault::NotAnObject,
                })
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let fields = visit_fields(map, ItemFields::default(), |fields, key, map| {
                    fields.assign(key, map)
                })?;
                Ok(ItemEntry::from_fields(fields))
            }
        }

        deserializer.deserialize_any(ItemVisitor)
    }
}

impl<'de> Deserialize<'de> for TorboxItem {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ItemEntry::deserialize(deserializer)?
            .into_result()
            .map_err(|fault| refuse(fault.reason()))
    }
}

impl<'de> Deserialize<'de> for TorboxFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        FileEntry::deserialize(deserializer)?
            .0
            .map_err(|fault| refuse(fault.reason()))
    }
}

/// The `data` of a list or single-item read.
#[derive(Debug, Default)]
pub(super) enum ItemsData {
    /// `null`, or no `data` at all.
    #[default]
    Null,
    List(Vec<ItemEntry>),
    One(Box<ItemEntry>),
    /// A string, number or boolean.
    Other,
}

impl<'de> Deserialize<'de> for ItemsData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ItemsVisitor;

        impl<'de> Visitor<'de> for ItemsVisitor {
            type Value = ItemsData;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("TorBox items")
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ItemsData::Other)
            }
            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ItemsData::Other)
            }
            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ItemsData::Other)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ItemsData::Other)
            }
            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ItemsData::Other)
            }
            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(ItemsData::Null)
            }
            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(ItemsData::Null)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<ItemEntry>()? {
                    items.push(item);
                }
                Ok(ItemsData::List(items))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let fields = visit_fields(map, ItemFields::default(), |fields, key, map| {
                    fields.assign(key, map)
                })?;
                Ok(ItemsData::One(Box::new(ItemEntry::from_fields(fields))))
            }
        }

        deserializer.deserialize_any(ItemsVisitor)
    }
}

/// The `data` of `/user/me`.
#[derive(Default)]
pub(super) enum UserData {
    /// Not an object, or no `data` at all.
    #[default]
    NotAnObject,
    User(TorboxUser),
}

impl<'de> Deserialize<'de> for UserData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UserVisitor;

        impl<'de> Visitor<'de> for UserVisitor {
            type Value = UserData;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a TorBox user")
            }

            scalars_answer!(UserData::NotAnObject);

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(UserData::NotAnObject)
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let start: (Option<Scalar<'static>>, Option<Scalar<'static>>) = (None, None);
                let (plan, email) = visit_fields(map, start, |(plan, email), key, map| {
                    let field = match key {
                        "plan" => plan,
                        "email" => email,
                        _ => return Ok(false),
                    };
                    *field = scalar_value(map)?;
                    Ok(true)
                })?;
                Ok(UserData::User(TorboxUser {
                    plan: read(&plan, scalar_i64).map(TorboxPlan::from_number),
                    email: read(&email, scalar_string),
                }))
            }
        }

        deserializer.deserialize_any(UserVisitor)
    }
}

/// The `data` of a create: the members a create's answer is read for.
#[derive(Debug, Default)]
pub(super) struct CreatedData {
    torrent_id: Option<Scalar<'static>>,
    usenetdownload_id: Option<Scalar<'static>>,
    usenet_id: Option<Scalar<'static>>,
    id: Option<Scalar<'static>>,
    hash: Option<Scalar<'static>>,
    auth_id: Option<Scalar<'static>>,
    cached: Option<Scalar<'static>>,
}

/// A member of a create's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CreatedField {
    TorrentId,
    UsenetDownloadId,
    UsenetId,
    Id,
}

impl CreatedData {
    pub(super) fn id(&self, field: CreatedField) -> Option<i64> {
        let value = match field {
            CreatedField::TorrentId => &self.torrent_id,
            CreatedField::UsenetDownloadId => &self.usenetdownload_id,
            CreatedField::UsenetId => &self.usenet_id,
            CreatedField::Id => &self.id,
        };
        read(value, scalar_i64)
    }

    pub(super) fn hash(&self) -> Option<String> {
        read(&self.hash, scalar_string)
    }

    pub(super) fn auth_id(&self) -> Option<String> {
        read(&self.auth_id, scalar_string)
    }

    pub(super) fn cached(&self) -> Option<bool> {
        read(&self.cached, scalar_bool)
    }
}

impl<'de> Deserialize<'de> for CreatedData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CreatedVisitor;

        impl<'de> Visitor<'de> for CreatedVisitor {
            type Value = CreatedData;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a TorBox create answer")
            }

            scalars_answer!(CreatedData::default());

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(CreatedData::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                visit_fields(map, CreatedData::default(), |created, key, map| {
                    let field = match key {
                        "torrent_id" => &mut created.torrent_id,
                        "usenetdownload_id" => &mut created.usenetdownload_id,
                        "usenet_id" => &mut created.usenet_id,
                        "id" => &mut created.id,
                        "hash" => &mut created.hash,
                        "auth_id" => &mut created.auth_id,
                        "cached" => &mut created.cached,
                        _ => return Ok(false),
                    };
                    *field = scalar_value(map)?;
                    Ok(true)
                })
            }
        }

        deserializer.deserialize_any(CreatedVisitor)
    }
}

/// The `data` of a download-link request: the link when it is a string.
#[derive(Debug, Default)]
pub(super) struct LinkData(pub(super) Option<String>);

impl<'de> Deserialize<'de> for LinkData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Scalar::deserialize(deserializer)? {
            Scalar::Str(link) => LinkData(Some(link.into_owned())),
            _ => LinkData(None),
        })
    }
}

/// `data` that is never read.
#[derive(Debug, Default)]
pub(super) struct Unread;

impl<'de> Deserialize<'de> for Unread {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        IgnoredAny::deserialize(deserializer).map(|_| Unread)
    }
}

/// TorBox's response envelope with its `data` read as `T`.
pub(super) struct Envelope<T> {
    pub(super) success: Option<bool>,
    pub(super) error: Option<String>,
    pub(super) detail: Option<String>,
    pub(super) data: T,
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for Envelope<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EnvelopeVisitor<T>(std::marker::PhantomData<T>);

        impl<'de, T: Deserialize<'de> + Default> Visitor<'de> for EnvelopeVisitor<T> {
            type Value = Envelope<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("TorBox's response envelope")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut success: Option<Option<Scalar<'de>>> = None;
                let mut error: Option<Option<Scalar<'de>>> = None;
                let mut detail: Option<Option<Scalar<'de>>> = None;
                let mut data: Option<T> = None;
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    // A repeated member refuses the envelope, as a derived
                    // struct does.
                    match key.0.as_ref() {
                        "success" if success.is_some() => {
                            return Err(serde::de::Error::duplicate_field("success"));
                        }
                        "error" if error.is_some() => {
                            return Err(serde::de::Error::duplicate_field("error"));
                        }
                        "detail" if detail.is_some() => {
                            return Err(serde::de::Error::duplicate_field("detail"));
                        }
                        "data" if data.is_some() => {
                            return Err(serde::de::Error::duplicate_field("data"));
                        }
                        "success" => success = Some(Some(map.next_value()?)),
                        "error" => error = Some(Some(map.next_value()?)),
                        "detail" => detail = Some(Some(map.next_value()?)),
                        "data" => data = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let text = |field: Option<Option<Scalar<'de>>>| {
                    field.flatten().as_ref().and_then(scalar_string)
                };
                Ok(Envelope {
                    success: success.flatten().as_ref().and_then(scalar_bool),
                    error: text(error),
                    detail: text(detail),
                    data: data.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_map(EnvelopeVisitor(std::marker::PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode<T: for<'de> Deserialize<'de> + Default>(body: &str) -> Envelope<T> {
        scryer_codec::json::from_str::<Envelope<T>>(body).expect("an envelope")
    }

    #[test]
    fn a_list_keeps_each_unreadable_item_as_a_marker_with_its_id() {
        let envelope = decode::<ItemsData>(
            r#"{"success":true,"data":[
                {"id":"7","name":"Example.One","size":"1024","active":1,"files":[{"id":1,"name":"a.mkv"}]},
                {"id":8,"files":[{"name":"no id"}]},
                {"name":"no id"},
                "text"
            ]}"#,
        );
        assert_eq!(envelope.success, Some(true));
        let ItemsData::List(entries) = envelope.data else {
            panic!("a list");
        };
        assert_eq!(entries.len(), 4);
        let ItemEntry::Item(item) = &entries[0] else {
            panic!("the first item reads");
        };
        assert_eq!(item.id, 7);
        assert_eq!(item.size, Some(1024));
        assert!(item.active);
        assert_eq!(item.files.len(), 1);
        assert!(matches!(
            entries[1],
            ItemEntry::Unreadable {
                id: Some(8),
                fault: Fault::BadFile
            }
        ));
        assert!(matches!(
            entries[2],
            ItemEntry::Unreadable {
                id: None,
                fault: Fault::NoId
            }
        ));
        assert!(matches!(
            entries[3],
            ItemEntry::Unreadable {
                id: None,
                fault: Fault::NotAnObject
            }
        ));
    }

    #[test]
    fn a_refused_item_says_which_part_could_not_be_read() {
        use scryer_codec::json::{JsonCause, from_str};

        for (body, reason) in [
            (r#""text""#, "the value is not an object"),
            (r#"{"name":"Example.One"}"#, "the id is not a number"),
            (
                r#"{"id":8,"files":[{"name":"no id"}]}"#,
                "a file of the item could not be read",
            ),
        ] {
            let error = from_str::<TorboxItem>(body).map(|_| ()).unwrap_err();
            assert_eq!(
                error.cause(),
                Some(&JsonCause::RefusedBecause(reason)),
                "{body}"
            );
        }
        let error = from_str::<TorboxFile>(r#"{"name":"a.mkv"}"#)
            .map(|_| ())
            .unwrap_err();
        assert_eq!(
            error.cause(),
            Some(&JsonCause::RefusedBecause("the id is not a number"))
        );
    }

    #[test]
    fn item_fields_are_lenient_and_the_last_of_a_repeated_member_wins() {
        let envelope = decode::<ItemsData>(
            r#"{"data":{"id":3.9,"name":"First","name":"Second","ratio":"1.5",
                "progress":null,"private":"yes","cached":"0","seeds":[1],"eta":{"a":1},
                "hash":12,"files":null,"unknown":{"deep":[1,2]}}}"#,
        );
        let ItemsData::One(entry) = envelope.data else {
            panic!("one item");
        };
        let item = entry.into_result().expect("a readable item");
        assert_eq!(item.id, 3);
        assert_eq!(item.name.as_deref(), Some("Second"));
        assert_eq!(item.ratio, Some(1.5));
        assert_eq!(item.progress, None);
        assert_eq!(item.private, Some(true));
        assert!(!item.cached);
        assert_eq!(item.seeds, None);
        assert_eq!(item.eta, None);
        assert_eq!(item.hash.as_deref(), Some("12"));
        assert!(item.files.is_empty());
        assert!(envelope.success.is_none());
    }

    #[test]
    fn data_of_any_shape_leaves_the_envelope_readable() {
        let refused = decode::<ItemsData>(
            r#"{"success":false,"error":"ITEM_NOT_FOUND","detail":42,"data":"text"}"#,
        );
        assert_eq!(refused.success, Some(false));
        assert_eq!(refused.error.as_deref(), Some("ITEM_NOT_FOUND"));
        assert_eq!(refused.detail.as_deref(), Some("42"));
        assert!(matches!(refused.data, ItemsData::Other));

        assert!(matches!(
            decode::<ItemsData>(r#"{"success":1}"#).data,
            ItemsData::Null
        ));
        assert!(matches!(
            decode::<UserData>(r#"{"success":true,"data":[1,2]}"#).data,
            UserData::NotAnObject
        ));
        assert!(
            decode::<LinkData>(r#"{"data":{"link":"x"}}"#)
                .data
                .0
                .is_none()
        );
        assert_eq!(
            decode::<LinkData>(r#"{"data":"https://example.invalid/d"}"#)
                .data
                .0
                .as_deref(),
            Some("https://example.invalid/d")
        );
    }

    #[test]
    fn a_repeated_envelope_member_or_a_non_object_is_not_an_envelope() {
        assert!(
            scryer_codec::json::from_str::<Envelope<Unread>>(r#"{"success":true,"success":false}"#)
                .is_err()
        );
        assert!(scryer_codec::json::from_str::<Envelope<Unread>>("[]").is_err());
        assert!(scryer_codec::json::from_str::<Envelope<Unread>>("\"text\"").is_err());
    }

    #[test]
    fn a_user_and_a_create_read_their_members() {
        let UserData::User(user) =
            decode::<UserData>(r#"{"data":{"plan":"2","email":"someone@example.invalid"}}"#).data
        else {
            panic!("a user");
        };
        assert_eq!(user.plan, Some(TorboxPlan::from_number(2)));
        assert_eq!(user.email.as_deref(), Some("someone@example.invalid"));

        let created = decode::<CreatedData>(
            r#"{"data":{"usenetdownload_id":"11","hash":"abc","auth_id":5,"cached":"true"}}"#,
        )
        .data;
        assert_eq!(created.id(CreatedField::TorrentId), None);
        assert_eq!(created.id(CreatedField::UsenetDownloadId), Some(11));
        assert_eq!(created.hash().as_deref(), Some("abc"));
        assert_eq!(created.auth_id().as_deref(), Some("5"));
        assert_eq!(created.cached(), Some(true));
        assert_eq!(
            decode::<CreatedData>(r#"{"data":[1]}"#)
                .data
                .id(CreatedField::Id),
            None
        );
    }
}
