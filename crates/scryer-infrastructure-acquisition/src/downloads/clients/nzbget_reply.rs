//! Typed decoding of NZBGet JSON-RPC replies.
//!
//! NZBGet has answered with PascalCase and camelCase spellings of the same
//! fields across versions, and with numbers sent as strings. The mappers
//! accept exactly what they always have: each field the client reads is kept
//! under its own spelling as a lenient [`Scalar`], so a mapper can prefer one
//! spelling, fall back to the other, and check that both agree when both are
//! present. Fields the client never reads are skipped without being decoded.
//!
//! Strings borrow from the reply body wherever the JSON holds them without
//! escapes, so a decoded listing costs little beyond the body itself.
//!
//! The `history` RPC has no paging and answers with the whole history, so a
//! history listing keeps only the entries its caller asked for while it is
//! decoded ([`HistorySelection`]); the job identities of every entry are still
//! checked, because a listing with a malformed or duplicated identity is
//! refused as a whole.

use std::borrow::Cow;
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// One JSON value as the NZBGet mappers read it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Scalar<'a> {
    Null,
    Bool(bool),
    /// Any integer that fits `i64`.
    Int(i64),
    /// A non-negative integer past `i64::MAX`.
    UInt(u64),
    Float(f64),
    Str(Cow<'a, str>),
    /// An array or an object: present, never read as a value.
    Composite,
}

impl Scalar<'_> {
    /// The same value, owning its string.
    pub(super) fn into_owned(self) -> Scalar<'static> {
        match self {
            Self::Null => Scalar::Null,
            Self::Bool(value) => Scalar::Bool(value),
            Self::Int(value) => Scalar::Int(value),
            Self::UInt(value) => Scalar::UInt(value),
            Self::Float(value) => Scalar::Float(value),
            Self::Str(value) => Scalar::Str(Cow::Owned(value.into_owned())),
            Self::Composite => Scalar::Composite,
        }
    }

    pub(super) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(value) => Some(value),
            _ => None,
        }
    }

    /// The integer, when the JSON number is one that fits `i64`.
    pub(super) fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    /// Any JSON number as `f64`.
    pub(super) fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(value) => Some(*value as f64),
            Self::UInt(value) => Some(*value as f64),
            Self::Float(value) => Some(*value),
            _ => None,
        }
    }

    pub(super) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }
}

/// An integer field: a JSON integer, or a string holding one.
pub(super) fn lenient_i64(value: Option<&Scalar<'_>>) -> Option<i64> {
    value.and_then(|value| {
        value.as_i64().or_else(|| {
            value
                .as_str()
                .and_then(|raw| raw.trim().parse::<i64>().ok())
        })
    })
}

/// A numeric field: any JSON number, or a string holding one.
pub(super) fn lenient_f64(value: Option<&Scalar<'_>>) -> Option<f64> {
    value.and_then(|value| {
        value.as_f64().or_else(|| {
            value
                .as_str()
                .and_then(|raw| raw.trim().parse::<f64>().ok())
        })
    })
}

impl<'de> Deserialize<'de> for Scalar<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ScalarVisitor)
    }
}

struct ScalarVisitor;

impl<'de> Visitor<'de> for ScalarVisitor {
    type Value = Scalar<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Scalar::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Scalar::Int(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(i64::try_from(value).map_or(Scalar::UInt(value), Scalar::Int))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
        Ok(Scalar::Float(value))
    }

    fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Borrowed(value)))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Owned(value.to_owned())))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(Scalar::Str(Cow::Owned(value)))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Scalar::Null)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Scalar::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Scalar::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        drain_seq(seq)?;
        Ok(Scalar::Composite)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        drain_map(map)?;
        Ok(Scalar::Composite)
    }
}

fn drain_seq<'de, A: SeqAccess<'de>>(mut seq: A) -> Result<(), A::Error> {
    while seq.next_element::<IgnoredAny>()?.is_some() {}
    Ok(())
}

fn drain_map<'de, A: MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
    Ok(())
}

macro_rules! nzbget_fields {
    ($($variant:ident => $key:literal),* $(,)?) => {
        /// Every NZBGet field the client reads, one variant per spelling.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Field {
            $($variant),*
        }

        impl Field {
            fn from_key(key: &str) -> Option<Self> {
                match key {
                    $($key => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// The key as NZBGet spells it.
            pub(super) fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)*
                }
            }
        }
    };
}

nzbget_fields! {
    NzbId => "NZBID",
    NzbIdCamel => "nzbId",
    Id => "ID",
    Status => "Status",
    StatusCamel => "status",
    Stage => "Stage",
    StageCamel => "stage",
    MaxPriority => "MaxPriority",
    Priority => "Priority",
    FileSizeMb => "FileSizeMB",
    FileSizeMbCamel => "fileSizeMB",
    RemainingSizeMb => "RemainingSizeMB",
    RemainingSizeMbCamel => "remainingSizeMB",
    TotalSizeMb => "TotalSizeMB",
    TotalSizeMbCamel => "totalSizeMB",
    NzbName => "NZBName",
    NzbNamePascal => "NzbName",
    NzbNameCamel => "nzbName",
    Name => "Name",
    NameCamel => "name",
    Value => "Value",
    Category => "Category",
    CategoryCamel => "category",
    MinPostTime => "MinPostTime",
    MinPostTimeCamel => "minPostTime",
    PostTime => "PostTime",
    PostTimeCamel => "postTime",
    Time => "Time",
    TimeCamel => "time",
    HistoryTime => "HistoryTime",
    PostStageProgress => "PostStageProgress",
    PostStageProgressCamel => "postStageProgress",
    StageProgress => "StageProgress",
    StageProgressCamel => "stageProgress",
    FileProgress => "FileProgress",
    FileProgressCamel => "fileProgress",
    Progress => "Progress",
    ProgressCamel => "progress",
    RemainingSec => "RemainingSec",
    RemainingSecCamel => "remainingSec",
    RemainingSeconds => "RemainingSeconds",
    RemainingSecondsCamel => "remainingSeconds",
    RemainingTimeSec => "RemainingTimeSec",
    RemainingTimeSecCamel => "remainingTimeSec",
    PostRemainingSec => "PostRemainingSec",
    PostRemainingSecCamel => "postRemainingSec",
    PostRemainingTimeSec => "PostRemainingTimeSec",
    PostRemainingTimeSecCamel => "postRemainingTimeSec",
    RemainingTime => "RemainingTime",
    RemainingTimeCamel => "remainingTime",
    PostRemainingTime => "PostRemainingTime",
    PostRemainingTimeCamel => "postRemainingTime",
    PostStageTimeSec => "PostStageTimeSec",
    PostStageTimeSecCamel => "postStageTimeSec",
    StageTimeSec => "StageTimeSec",
    StageTimeSecCamel => "stageTimeSec",
    PostTotalTimeSec => "PostTotalTimeSec",
    PostTotalTimeSecCamel => "postTotalTimeSec",
    TotalTimeSec => "TotalTimeSec",
    TotalTimeSecCamel => "totalTimeSec",
    DeleteStatus => "DeleteStatus",
    DeleteStatusCamel => "deleteStatus",
    MarkStatus => "MarkStatus",
    MarkStatusCamel => "markStatus",
    ParStatus => "ParStatus",
    ParStatusCamel => "parStatus",
    UnpackStatus => "UnpackStatus",
    UnpackStatusCamel => "unpackStatus",
    MoveStatus => "MoveStatus",
    MoveStatusCamel => "moveStatus",
    ScriptStatus => "ScriptStatus",
    ScriptStatusCamel => "scriptStatus",
    UrlStatus => "UrlStatus",
    UrlStatusCamel => "urlStatus",
    FinalDir => "FinalDir",
    FinalDirCamel => "finalDir",
    DestDir => "DestDir",
    DestDirCamel => "destDir",
    DownloadPaused => "DownloadPaused",
    DownloadPausedCamel => "downloadPaused",
    PostPaused => "PostPaused",
    PostPausedCamel => "postPaused",
}

/// One JSON object from an NZBGet listing: a queue group, a post-processing
/// job, a history entry, a config option or the status record.
///
/// Holds only the fields present in the reply. A key repeated in one object
/// keeps its last value, as a JSON object map does.
#[derive(Debug, Default)]
pub(super) struct Entry<'a> {
    fields: Vec<(Field, Scalar<'a>)>,
    /// `Parameters` and `parameters`, in that order.
    parameters: [Option<ParamList<'a>>; 2],
}

impl<'a> Entry<'a> {
    pub(super) fn get(&self, field: Field) -> Option<&Scalar<'a>> {
        self.fields
            .iter()
            .find(|(present, _)| *present == field)
            .map(|(_, value)| value)
    }

    /// The first spelling present, read as a string.
    pub(super) fn str_field(&self, primary: Field, alternate: Field) -> Option<&str> {
        self.get(primary)
            .or_else(|| self.get(alternate))
            .and_then(Scalar::as_str)
    }

    /// The post-processing parameters: `Parameters` when present, otherwise
    /// `parameters`; `None` when the one present is not an array.
    pub(super) fn parameters(&self) -> Option<&[ParamItem<'a>]> {
        match &self.parameters {
            [Some(list), _] | [None, Some(list)] => list.items(),
            [None, None] => None,
        }
    }

    fn set(&mut self, field: Field, value: Scalar<'a>) {
        match self
            .fields
            .iter_mut()
            .find(|(present, _)| *present == field)
        {
            Some(slot) => slot.1 = value,
            None => self.fields.push((field, value)),
        }
    }

    fn read<A: MapAccess<'a>>(mut map: A) -> Result<Self, A::Error> {
        let mut entry = Entry::default();
        while let Some(key) = map.next_key::<EntryKey>()? {
            match key {
                EntryKey::Field(field) => {
                    let value = map.next_value::<Scalar<'a>>()?;
                    entry.set(field, value);
                }
                EntryKey::Parameters(slot) => {
                    entry.parameters[slot] = Some(map.next_value::<ParamList<'a>>()?);
                }
                EntryKey::Other => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        // Most objects carry a few dozen fields; release the growth slack.
        entry.fields.shrink_to_fit();
        Ok(entry)
    }

    /// Builds an entry from already decoded JSON text, for tests.
    #[cfg(test)]
    pub(super) fn from_json(text: &'a str) -> Self {
        match scryer_codec::json::from_str::<Element<'a>>(text) {
            Ok(Element::Object(entry)) => entry,
            other => panic!("test entry must be a JSON object, got {other:?}"),
        }
    }
}

enum EntryKey {
    Field(Field),
    Parameters(usize),
    Other,
}

impl<'de> Deserialize<'de> for EntryKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeyVisitor;

        impl Visitor<'_> for KeyVisitor {
            type Value = EntryKey;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object key")
            }

            fn visit_str<E>(self, key: &str) -> Result<Self::Value, E> {
                Ok(match key {
                    "Parameters" => EntryKey::Parameters(0),
                    "parameters" => EntryKey::Parameters(1),
                    _ => Field::from_key(key).map_or(EntryKey::Other, EntryKey::Field),
                })
            }
        }

        deserializer.deserialize_str(KeyVisitor)
    }
}

/// One element of a listing array.
#[derive(Debug)]
pub(super) enum Element<'a> {
    Object(Entry<'a>),
    /// Anything that is not an object.
    Other,
}

impl<'de> Deserialize<'de> for Element<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ElementVisitor)
    }
}

struct ElementVisitor;

impl<'de> Visitor<'de> for ElementVisitor {
    type Value = Element<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        Entry::read(map).map(Element::Object)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
        drain_seq(seq)?;
        Ok(Element::Other)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        Element::deserialize(deserializer)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Element::Other)
    }
}

/// A `Parameters` value.
#[derive(Debug)]
pub(super) enum ParamList<'a> {
    Items(Vec<ParamItem<'a>>),
    NotArray,
}

impl<'a> ParamList<'a> {
    fn items(&self) -> Option<&[ParamItem<'a>]> {
        match self {
            Self::Items(items) => Some(items),
            Self::NotArray => None,
        }
    }
}

impl<'de> Deserialize<'de> for ParamList<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor;

        impl<'de> Visitor<'de> for ListVisitor {
            type Value = ParamList<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<ParamItem<'de>>()? {
                    items.push(item);
                }
                Ok(ParamList::Items(items))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                drain_map(map)?;
                Ok(ParamList::NotArray)
            }

            fn visit_some<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                ParamList::deserialize(deserializer)
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(ParamList::NotArray)
            }
        }

        deserializer.deserialize_any(ListVisitor)
    }
}

/// One post-processing parameter.
#[derive(Debug)]
pub(super) enum ParamItem<'a> {
    Object {
        /// `Name` and `name`, in that order.
        name: [Option<Scalar<'a>>; 2],
        /// `Value` and `value`, in that order.
        value: [Option<Scalar<'a>>; 2],
    },
    Other,
}

impl ParamItem<'_> {
    pub(super) fn is_object(&self) -> bool {
        matches!(self, Self::Object { .. })
    }

    /// The first of `Name` and `name` present, read as a string.
    pub(super) fn name(&self) -> Option<&str> {
        match self {
            Self::Object { name, .. } => first_present_str(name),
            Self::Other => None,
        }
    }

    /// The first of `Value` and `value` present, read as a string.
    pub(super) fn value(&self) -> Option<&str> {
        match self {
            Self::Object { value, .. } => first_present_str(value),
            Self::Other => None,
        }
    }
}

fn first_present_str<'s>(slots: &'s [Option<Scalar<'_>>; 2]) -> Option<&'s str> {
    slots[0]
        .as_ref()
        .or(slots[1].as_ref())
        .and_then(Scalar::as_str)
}

impl<'de> Deserialize<'de> for ParamItem<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ItemVisitor;

        impl<'de> Visitor<'de> for ItemVisitor {
            type Value = ParamItem<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut name = [None, None];
                let mut value = [None, None];
                while let Some(key) = map.next_key::<ParamKey>()? {
                    let slot = match key {
                        ParamKey::Name(index) => &mut name[index],
                        ParamKey::Value(index) => &mut value[index],
                        ParamKey::Other => {
                            map.next_value::<IgnoredAny>()?;
                            continue;
                        }
                    };
                    *slot = Some(map.next_value::<Scalar<'de>>()?);
                }
                Ok(ParamItem::Object { name, value })
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(ParamItem::Other)
            }

            fn visit_some<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                ParamItem::deserialize(deserializer)
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(ParamItem::Other)
            }
        }

        deserializer.deserialize_any(ItemVisitor)
    }
}

enum ParamKey {
    Name(usize),
    Value(usize),
    Other,
}

impl<'de> Deserialize<'de> for ParamKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeyVisitor;

        impl Visitor<'_> for KeyVisitor {
            type Value = ParamKey;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object key")
            }

            fn visit_str<E>(self, key: &str) -> Result<Self::Value, E> {
                Ok(match key {
                    "Name" => ParamKey::Name(0),
                    "name" => ParamKey::Name(1),
                    "Value" => ParamKey::Value(0),
                    "value" => ParamKey::Value(1),
                    _ => ParamKey::Other,
                })
            }
        }

        deserializer.deserialize_str(KeyVisitor)
    }
}

/// Why a whole listing is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListingDefect {
    /// A history element is not an object.
    NonObjectEntry,
    /// An element has no positive integer job id, or an id field that is not one.
    InvalidJobIdentity,
    /// `NZBID` and `nzbId` disagree.
    ConflictingJobIdentities,
    /// Two elements carry the same job id.
    DuplicateJobIdentities,
}

/// The job id of one listing element: `NZBID` and `nzbId` must each be a
/// positive integer when present, at least one must be, and they must agree.
pub(super) fn job_identity(element: &Element<'_>) -> Result<i64, ListingDefect> {
    let Element::Object(entry) = element else {
        return Err(ListingDefect::InvalidJobIdentity);
    };
    let mut identity = None;
    for field in [Field::NzbId, Field::NzbIdCamel] {
        if let Some(value) = entry.get(field) {
            let id = value
                .as_i64()
                .filter(|id| *id > 0)
                .ok_or(ListingDefect::InvalidJobIdentity)?;
            if identity.is_some_and(|previous| previous != id) {
                return Err(ListingDefect::ConflictingJobIdentities);
            }
            identity = Some(id);
        }
    }
    identity.ok_or(ListingDefect::InvalidJobIdentity)
}

/// Checks the job identities of a listing in order, as it is decoded.
#[derive(Default)]
struct IdentityLedger {
    /// Every id seen so far. The one part of a listing read that grows with the
    /// listing: duplicates anywhere in it refuse the whole listing.
    seen: HashSet<i64>,
    first_defect: Option<ListingDefect>,
    non_object: bool,
}

impl IdentityLedger {
    /// The element's id while the listing is still sound.
    fn observe(&mut self, element: &Element<'_>) -> Option<i64> {
        if matches!(element, Element::Other) {
            self.non_object = true;
        }
        if self.first_defect.is_some() {
            return None;
        }
        match job_identity(element) {
            Ok(id) if self.seen.insert(id) => Some(id),
            Ok(_) => {
                self.first_defect = Some(ListingDefect::DuplicateJobIdentities);
                None
            }
            Err(defect) => {
                self.first_defect = Some(defect);
                None
            }
        }
    }

    fn is_refused(&self) -> bool {
        self.non_object || self.first_defect.is_some()
    }
}

/// Collects the elements of one listing array as it is decoded.
pub(super) trait Collect<'a>: Sized {
    fn start() -> Self;
    fn push(&mut self, element: Element<'a>);
}

/// A listing kept whole: the queue groups, the post-processing queue.
pub(super) struct WholeListing<'a> {
    ledger: IdentityLedger,
    entries: Vec<Entry<'a>>,
}

impl<'a> WholeListing<'a> {
    /// The entries in reply order, or why the listing is refused. A non-object
    /// element has no job identity and refuses the listing as such.
    pub(super) fn finish(self) -> Result<Vec<Entry<'a>>, ListingDefect> {
        match self.ledger.first_defect {
            Some(defect) => Err(defect),
            None => Ok(self.entries),
        }
    }
}

impl<'a> Collect<'a> for WholeListing<'a> {
    fn start() -> Self {
        Self {
            ledger: IdentityLedger::default(),
            entries: Vec::new(),
        }
    }

    fn push(&mut self, element: Element<'a>) {
        self.ledger.observe(&element);
        if self.ledger.first_defect.is_some() {
            self.entries = Vec::new();
            return;
        }
        if let Element::Object(entry) = element {
            self.entries.push(entry);
        }
    }
}

/// The plain elements of an array, with no identity check (config options).
impl<'a> Collect<'a> for Vec<Element<'a>> {
    fn start() -> Self {
        Vec::new()
    }

    fn push(&mut self, element: Element<'a>) {
        Vec::push(self, element);
    }
}

/// Which history entries a history read keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HistorySelection {
    /// Every entry, newest first.
    All,
    /// The newest `n` entries, newest first.
    Newest(usize),
    /// Only the entry with this job id.
    Job(i64),
}

thread_local! {
    /// The selection the history decode on this thread applies. Serde builds
    /// a listing through `Deserialize`, which takes no arguments, so the read
    /// sets this around one synchronous decode and restores it afterwards.
    static HISTORY_SELECTION: Cell<HistorySelection> =
        const { Cell::new(HistorySelection::All) };
}

/// Runs `decode` with `selection` applied to every history listing it builds.
pub(super) fn with_history_selection<T>(
    selection: HistorySelection,
    decode: impl FnOnce() -> T,
) -> T {
    struct Restore(HistorySelection);

    impl Drop for Restore {
        fn drop(&mut self) {
            HISTORY_SELECTION.with(|current| current.set(self.0));
        }
    }

    let previous = HISTORY_SELECTION.with(|current| current.replace(selection));
    let _restore = Restore(previous);
    decode()
}

/// The ordering key of a history entry: its `HistoryTime` (or `time`), and
/// entries without one last.
pub(super) fn history_order_key(entry: &Entry<'_>) -> i64 {
    lenient_i64(
        entry
            .get(Field::HistoryTime)
            .or_else(|| entry.get(Field::TimeCamel)),
    )
    .unwrap_or(i64::MIN)
}

/// A kept history entry with its rank: newer first, then earlier in the reply.
struct Ranked<'a> {
    key: i64,
    index: usize,
    entry: Entry<'a>,
}

impl Ranked<'_> {
    /// `Less` ranks ahead.
    fn rank(&self, other: &Self) -> Ordering {
        other
            .key
            .cmp(&self.key)
            .then_with(|| self.index.cmp(&other.index))
    }
}

impl PartialEq for Ranked<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.rank(other) == Ordering::Equal
    }
}

impl Eq for Ranked<'_> {}

impl PartialOrd for Ranked<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ranked<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank(other)
    }
}

enum Kept<'a> {
    All(Vec<Ranked<'a>>),
    /// A max-heap on rank: its top is the entry that leaves first when a
    /// newer one arrives. Holds at most `limit` entries; grows as they arrive.
    Newest {
        limit: usize,
        heap: BinaryHeap<Ranked<'a>>,
    },
    Job {
        id: i64,
        entry: Option<Entry<'a>>,
    },
    /// The listing will be refused; nothing more of it is kept.
    Refused,
}

/// A history listing, kept to the selection while it is decoded.
pub(super) struct HistoryListing<'a> {
    ledger: IdentityLedger,
    kept: Kept<'a>,
    next_index: usize,
}

impl<'a> HistoryListing<'a> {
    /// The kept entries newest first (ties in reply order), or why the
    /// listing is refused.
    pub(super) fn finish(self) -> Result<Vec<Entry<'a>>, ListingDefect> {
        if self.ledger.non_object {
            return Err(ListingDefect::NonObjectEntry);
        }
        if let Some(defect) = self.ledger.first_defect {
            return Err(defect);
        }
        Ok(match self.kept {
            Kept::All(mut ranked) => {
                ranked.sort_unstable();
                ranked.into_iter().map(|ranked| ranked.entry).collect()
            }
            Kept::Newest { heap, .. } => heap
                .into_sorted_vec()
                .into_iter()
                .map(|ranked| ranked.entry)
                .collect(),
            Kept::Job { entry, .. } => entry.into_iter().collect(),
            Kept::Refused => Vec::new(),
        })
    }
}

impl<'a> Collect<'a> for HistoryListing<'a> {
    fn start() -> Self {
        let kept = match HISTORY_SELECTION.with(Cell::get) {
            HistorySelection::All => Kept::All(Vec::new()),
            HistorySelection::Newest(limit) => Kept::Newest {
                limit,
                heap: BinaryHeap::new(),
            },
            HistorySelection::Job(id) => Kept::Job { id, entry: None },
        };
        Self {
            ledger: IdentityLedger::default(),
            kept,
            next_index: 0,
        }
    }

    fn push(&mut self, element: Element<'a>) {
        let index = self.next_index;
        self.next_index += 1;
        let identity = self.ledger.observe(&element);
        if self.ledger.is_refused() {
            // The listing will be refused; keep nothing more of it.
            self.kept = Kept::Refused;
            return;
        }
        let Element::Object(entry) = element else {
            return;
        };
        match &mut self.kept {
            Kept::All(ranked) => ranked.push(Ranked {
                key: history_order_key(&entry),
                index,
                entry,
            }),
            Kept::Newest { limit, heap } => {
                let candidate = Ranked {
                    key: history_order_key(&entry),
                    index,
                    entry,
                };
                if heap.len() < *limit {
                    heap.push(candidate);
                } else if heap.peek().is_some_and(|last| candidate < *last) {
                    heap.pop();
                    heap.push(candidate);
                }
            }
            Kept::Job { id, entry: slot } => {
                if identity == Some(*id) && slot.is_none() {
                    *slot = Some(entry);
                }
            }
            Kept::Refused => {}
        }
    }
}

/// An object key, borrowed from the body when it holds no escapes.
struct RawKey<'de>(Cow<'de, str>);

impl<'de> Deserialize<'de> for RawKey<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeyVisitor;

        impl<'de> Visitor<'de> for KeyVisitor {
            type Value = RawKey<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an object key")
            }

            fn visit_borrowed_str<E>(self, key: &'de str) -> Result<Self::Value, E> {
                Ok(RawKey(Cow::Borrowed(key)))
            }

            fn visit_str<E>(self, key: &str) -> Result<Self::Value, E> {
                Ok(RawKey(Cow::Owned(key.to_owned())))
            }
        }

        deserializer.deserialize_str(KeyVisitor)
    }
}

/// An array value collected by `C`, or `None` for any other JSON value.
struct ArraySlot<C>(Option<C>);

impl<'de, C: Collect<'de>> Deserialize<'de> for ArraySlot<C> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer
            .deserialize_any(ListVisitor::<C, NoKeys>(PhantomData))
            .map(|list| ArraySlot(list.list))
    }
}

/// The object keys a listing result may carry its array under.
pub(super) trait ListKeys {
    const PREFERRED: &'static str;
    const LOWER: &'static str;
}

pub(super) struct GroupsKeys;

impl ListKeys for GroupsKeys {
    const PREFERRED: &'static str = "Groups";
    const LOWER: &'static str = "groups";
}

pub(super) struct PostQueueKeys;

impl ListKeys for PostQueueKeys {
    const PREFERRED: &'static str = "PostQueue";
    const LOWER: &'static str = "postqueue";
}

pub(super) struct HistoryKeys;

impl ListKeys for HistoryKeys {
    const PREFERRED: &'static str = "History";
    const LOWER: &'static str = "history";
}

/// A bare array only: any object is not a listing.
struct NoKeys;

impl ListKeys for NoKeys {
    const PREFERRED: &'static str = "";
    const LOWER: &'static str = "";
}

/// A listing RPC result: the array itself, or an object holding it under
/// the preferred key, its lowercase form, or `items`, first one present as
/// an array winning.
pub(super) struct ListResult<C, K> {
    list: Option<C>,
    _keys: PhantomData<K>,
}

impl<C, K> ListResult<C, K> {
    pub(super) fn into_list(self) -> Option<C> {
        self.list
    }
}

impl<'de, C: Collect<'de>, K: ListKeys> Deserialize<'de> for ListResult<C, K> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ListVisitor::<C, K>(PhantomData))
    }
}

struct ListVisitor<C, K>(PhantomData<(C, K)>);

impl<C, K> ListVisitor<C, K> {
    fn none<V>(_: V) -> ListResult<C, K> {
        ListResult {
            list: None,
            _keys: PhantomData,
        }
    }
}

impl<'de, C: Collect<'de>, K: ListKeys> Visitor<'de> for ListVisitor<C, K> {
    type Value = ListResult<C, K>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut collector = C::start();
        while let Some(element) = seq.next_element::<Element<'de>>()? {
            collector.push(element);
        }
        Ok(ListResult {
            list: Some(collector),
            _keys: PhantomData,
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        if K::PREFERRED.is_empty() {
            drain_map(map)?;
            return Ok(Self::none(()));
        }
        let mut preferred = None;
        let mut lower = None;
        let mut items = None;
        while let Some(key) = map.next_key::<RawKey<'de>>()? {
            let key = key.0;
            let slot = if key == K::PREFERRED {
                &mut preferred
            } else if key == K::LOWER {
                &mut lower
            } else if key == "items" {
                &mut items
            } else {
                map.next_value::<IgnoredAny>()?;
                continue;
            };
            *slot = map.next_value::<ArraySlot<C>>()?.0;
        }
        Ok(ListResult {
            list: preferred.or(lower).or(items),
            _keys: PhantomData,
        })
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(Self::none(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(Self::none(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(Self::none(value))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E> {
        Ok(Self::none(value))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E> {
        Ok(Self::none(value))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Self::none(()))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Self::none(()))
    }
}

/// The `config` RPC result: a bare array of options, or `None`.
pub(super) struct ConfigResult<'a>(pub(super) Option<Vec<Element<'a>>>);

impl<'de> Deserialize<'de> for ConfigResult<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ArraySlot::<Vec<Element<'de>>>::deserialize(deserializer).map(|slot| ConfigResult(slot.0))
    }
}

/// The `error` member of a JSON-RPC reply. Any value counts as an error,
/// `null` included; `code` and `message` are read when it is an object.
#[derive(Debug, Default)]
pub(super) struct RpcFault<'a> {
    code: Option<Scalar<'a>>,
    message: Option<Scalar<'a>>,
}

impl RpcFault<'_> {
    pub(super) fn code(&self) -> i64 {
        self.code
            .as_ref()
            .and_then(Scalar::as_i64)
            .unwrap_or_default()
    }

    pub(super) fn message(&self) -> &str {
        self.message
            .as_ref()
            .and_then(Scalar::as_str)
            .unwrap_or("unknown")
    }
}

impl<'de> Deserialize<'de> for RpcFault<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FaultVisitor;

        impl<'de> Visitor<'de> for FaultVisitor {
            type Value = RpcFault<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fault = RpcFault::default();
                while let Some(key) = map.next_key::<RawKey<'de>>()? {
                    match key.0.as_ref() {
                        "code" => fault.code = Some(map.next_value()?),
                        "message" => fault.message = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(fault)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(RpcFault::default())
            }

            fn visit_some<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                RpcFault::deserialize(deserializer)
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(RpcFault::default())
            }
        }

        deserializer.deserialize_any(FaultVisitor)
    }
}

/// A JSON-RPC reply: the `error` member when present, and the `result`
/// decoded as `R`. A reply that is not an object has neither.
pub(super) struct Reply<'a, R> {
    pub(super) error: Option<RpcFault<'a>>,
    pub(super) result: Option<R>,
}

impl<'de, R: Deserialize<'de>> Deserialize<'de> for Reply<'de, R> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ReplyVisitor<R>(PhantomData<R>);

        impl<R> ReplyVisitor<R> {
            fn empty<'a>() -> Reply<'a, R> {
                Reply {
                    error: None,
                    result: None,
                }
            }
        }

        impl<'de, R: Deserialize<'de>> Visitor<'de> for ReplyVisitor<R> {
            type Value = Reply<'de, R>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON-RPC reply")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut reply = Self::empty();
                while let Some(key) = map.next_key::<RawKey<'de>>()? {
                    match key.0.as_ref() {
                        "error" => reply.error = Some(map.next_value()?),
                        "result" => reply.result = Some(map.next_value()?),
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(reply)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(Self::empty())
            }

            fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> {
                Ok(Self::empty())
            }
        }

        deserializer.deserialize_any(ReplyVisitor(PhantomData))
    }
}
