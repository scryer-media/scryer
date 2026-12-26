//! Typed decoding of SABnzbd API replies.
//!
//! SABnzbd and the backends that imitate it (altmount, nzbdav, decypharr and
//! older SABnzbd releases) disagree on shapes: slots arrive under the mode's
//! section or at the top level, numbers arrive as strings, and fields come and
//! go. Each field the client reads is kept as a lenient [`Scalar`] under its
//! own key, present or not, so the mappers answer exactly as they did when
//! they read a `serde_json::Value`. Fields the client never reads are skipped
//! without being decoded.

use std::fmt;

use serde::de::{
    Deserialize, DeserializeOwned, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor,
};
use serde_json::Value;

use scryer_codec::json::lenient::{OwnedScalar, Scalar, Str, drain_map, drain_seq};

/// A SABnzbd API mode: the `mode` request parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabMode {
    Version,
    Queue,
    History,
    GetConfig,
    FullStatus,
    GetCats,
    Retry,
    AddFile,
}

impl SabMode {
    /// The `mode` parameter value.
    pub(super) fn wire(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Queue => "queue",
            Self::History => "history",
            Self::GetConfig => "get_config",
            Self::FullStatus => "fullstatus",
            Self::GetCats => "get_cats",
            Self::Retry => "retry",
            Self::AddFile => "addfile",
        }
    }

    /// Whether the mode answers with a listing that grows with what the
    /// backend holds.
    pub(super) fn is_listing(self) -> bool {
        match self {
            Self::Queue | Self::History => true,
            Self::Version
            | Self::GetConfig
            | Self::FullStatus
            | Self::GetCats
            | Self::Retry
            | Self::AddFile => false,
        }
    }
}

impl fmt::Display for SabMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.wire())
    }
}

/// A job status as SABnzbd reports it in a queue or history slot, compared
/// without regard to ASCII case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabJobStatus {
    Deleted,
    Downloading,
    Checking,
    Fetching,
    Queued,
    Propagating,
    Grabbing,
    Paused,
    Verifying,
    QuickCheck,
    Repairing,
    Extracting,
    Moving,
    Running,
    Idle,
    Completed,
    Failed,
    /// No status, or an empty one.
    Missing,
    /// A status this client does not know.
    Unrecognized,
}

impl SabJobStatus {
    pub(super) fn from_wire(raw: &str) -> Self {
        const KNOWN: [(&str, SabJobStatus); 17] = [
            ("DELETED", SabJobStatus::Deleted),
            ("DOWNLOADING", SabJobStatus::Downloading),
            ("CHECKING", SabJobStatus::Checking),
            ("FETCHING", SabJobStatus::Fetching),
            ("QUEUED", SabJobStatus::Queued),
            ("PROPAGATING", SabJobStatus::Propagating),
            ("GRABBING", SabJobStatus::Grabbing),
            ("PAUSED", SabJobStatus::Paused),
            ("VERIFYING", SabJobStatus::Verifying),
            ("QUICKCHECK", SabJobStatus::QuickCheck),
            ("REPAIRING", SabJobStatus::Repairing),
            ("EXTRACTING", SabJobStatus::Extracting),
            ("MOVING", SabJobStatus::Moving),
            ("RUNNING", SabJobStatus::Running),
            ("IDLE", SabJobStatus::Idle),
            ("COMPLETED", SabJobStatus::Completed),
            ("FAILED", SabJobStatus::Failed),
        ];
        if raw.is_empty() {
            return Self::Missing;
        }
        KNOWN
            .iter()
            .find(|(wire, _)| wire.eq_ignore_ascii_case(raw))
            .map_or(Self::Unrecognized, |(_, status)| *status)
    }
}

/// The attention reasons a SABnzbd queue row can carry. The wire strings are
/// the stored and displayed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabAttention {
    Encrypted,
    Verifying,
    Repairing,
    Unpacking,
    Moving,
    ExecutingScript,
}

impl SabAttention {
    /// The post-processing stage a queue row shows for this, if it is one.
    pub(super) fn queue_stage(self) -> Option<scryer_domain::DownloadPostProcessingStage> {
        use scryer_domain::DownloadPostProcessingStage as Stage;
        match self {
            Self::Encrypted => None,
            Self::Verifying => Some(Stage::Verifying),
            Self::Repairing => Some(Stage::Repairing),
            Self::Unpacking => Some(Stage::Unpacking),
            Self::Moving => Some(Stage::Moving),
            Self::ExecutingScript => Some(Stage::ExecutingScript),
        }
    }

    pub(super) fn wire(self) -> &'static str {
        match self {
            Self::Encrypted => "ENCRYPTED",
            Self::Verifying => "VERIFYING",
            Self::Repairing => "REPAIRING",
            Self::Unpacking => "UNPACKING",
            Self::Moving => "MOVING",
            Self::ExecutingScript => "EXECUTING_SCRIPT",
        }
    }
}

/// A SABnzbd queue priority. Unknown and missing values read as low, as they
/// always have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabPriority {
    Force,
    High,
    Normal,
    Low,
}

impl SabPriority {
    pub(super) fn from_wire(raw: Option<&str>) -> Self {
        const KNOWN: [(&str, SabPriority); 6] = [
            ("force", SabPriority::Force),
            ("very high", SabPriority::High),
            ("high", SabPriority::High),
            ("normal", SabPriority::Normal),
            ("low", SabPriority::Low),
            ("very low", SabPriority::Low),
        ];
        raw.map(str::trim)
            .and_then(|raw| {
                KNOWN
                    .iter()
                    .find(|(wire, _)| wire.eq_ignore_ascii_case(raw))
            })
            .map_or(Self::Low, |(_, priority)| *priority)
    }

    /// The numeric priority SABnzbd's `addfile` takes.
    pub(super) fn value(self) -> i32 {
        match self {
            Self::Force => 2,
            Self::High => 1,
            Self::Normal => 0,
            Self::Low => -1,
        }
    }
}

/// How a reply's `status` field reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabStatusFlag {
    Absent,
    True,
    False,
    /// Present with any other value.
    Other,
}

impl SabStatusFlag {
    fn of(value: Option<&Scalar<'_>>) -> Self {
        match value {
            None => Self::Absent,
            Some(Scalar::Bool(true)) => Self::True,
            Some(Scalar::Bool(false)) => Self::False,
            Some(Scalar::Str(text)) if text.eq_ignore_ascii_case("true") => Self::True,
            Some(Scalar::Str(text)) if text.eq_ignore_ascii_case("false") => Self::False,
            Some(_) => Self::Other,
        }
    }
}

/// The top-level keys whose presence decides whether a reply has the shape
/// its mode answers with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabReplyKey {
    Version,
    Queue,
    History,
    Slots,
    Config,
    NzoIds,
    Status,
}

impl SabReplyKey {
    fn wire(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Queue => "queue",
            Self::History => "history",
            Self::Slots => "slots",
            Self::Config => "config",
            Self::NzoIds => "nzo_ids",
            Self::Status => "status",
        }
    }
}

/// What the API-call path reads from any reply before handing it over.
pub(super) trait SabReply: DeserializeOwned {
    fn has(&self, key: SabReplyKey) -> bool;
    fn status(&self) -> SabStatusFlag;
    /// `error`, else `message`, when it is a string.
    fn error_message(&self) -> Option<&str>;
    fn nzo_ids_is_array(&self) -> bool;
}

impl SabReply for Value {
    fn has(&self, key: SabReplyKey) -> bool {
        self.get(key.wire()).is_some()
    }

    fn status(&self) -> SabStatusFlag {
        match self.get("status") {
            None => SabStatusFlag::Absent,
            Some(Value::Bool(true)) => SabStatusFlag::True,
            Some(Value::Bool(false)) => SabStatusFlag::False,
            Some(Value::String(text)) if text.eq_ignore_ascii_case("true") => SabStatusFlag::True,
            Some(Value::String(text)) if text.eq_ignore_ascii_case("false") => SabStatusFlag::False,
            Some(_) => SabStatusFlag::Other,
        }
    }

    fn error_message(&self) -> Option<&str> {
        self.get("error")
            .and_then(Value::as_str)
            .or_else(|| self.get("message").and_then(Value::as_str))
    }

    fn nzo_ids_is_array(&self) -> bool {
        self.get("nzo_ids").is_some_and(Value::is_array)
    }
}

/// Whether a reply has the shape `mode` answers with. A reply of another
/// shape came from something that is not a SABnzbd API path.
pub(super) fn reply_matches_mode<R: SabReply>(mode: SabMode, reply: &R) -> bool {
    let status = reply.status();
    let reports_status = matches!(status, SabStatusFlag::True | SabStatusFlag::False);
    match mode {
        SabMode::Version => reply.has(SabReplyKey::Version) || status == SabStatusFlag::False,
        SabMode::Queue => {
            reply.has(SabReplyKey::Queue) || reply.has(SabReplyKey::Slots) || reports_status
        }
        SabMode::History => {
            reply.has(SabReplyKey::History) || reply.has(SabReplyKey::Slots) || reports_status
        }
        SabMode::GetConfig => reply.has(SabReplyKey::Config) || status == SabStatusFlag::False,
        SabMode::FullStatus => reply.has(SabReplyKey::Status),
        SabMode::AddFile => reply.has(SabReplyKey::NzoIds) || reply.has(SabReplyKey::Status),
        SabMode::GetCats | SabMode::Retry => true,
    }
}

/// SAB's queue delete answers `{"status": bool(removed), "nzo_ids": removed}`
/// (`sabnzbd/api.py::_api_queue_delete`), so a delete that matched nothing is
/// `status: false` with an empty `nzo_ids` and no error text. That is an
/// answer, not a failure: the caller reads `nzo_ids` to learn nothing was
/// removed and tries the other list.
pub(super) fn reply_reports_empty_removal<R: SabReply>(reply: &R) -> bool {
    reply.error_message().is_none() && reply.nzo_ids_is_array()
}

/// Which name a reconciliation compares: `filename` in a queue slot, `name`
/// in a history slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SabSlotName {
    Filename,
    Name,
}

/// One queue or history slot: the fields the client reads, each kept as it
/// arrived when present.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SabSlot {
    pub(super) nzo_id: Option<Scalar<'static>>,
    pub(super) filename: Option<Scalar<'static>>,
    pub(super) name: Option<Scalar<'static>>,
    pub(super) status: Option<Scalar<'static>>,
    pub(super) priority: Option<Scalar<'static>>,
    pub(super) percentage: Option<Scalar<'static>>,
    pub(super) mb: Option<Scalar<'static>>,
    pub(super) timeleft: Option<Scalar<'static>>,
    pub(super) cat: Option<Scalar<'static>>,
    pub(super) category: Option<Scalar<'static>>,
    pub(super) fail_message: Option<Scalar<'static>>,
    pub(super) completed: Option<Scalar<'static>>,
    pub(super) bytes: Option<Scalar<'static>>,
    pub(super) time_added: Option<Scalar<'static>>,
    pub(super) storage: Option<Scalar<'static>>,
    pub(super) path: Option<Scalar<'static>>,
    pub(super) nzb_name: Option<Scalar<'static>>,
    pub(super) nzb_name_camel: Option<Scalar<'static>>,
    pub(super) nzbname: Option<Scalar<'static>>,
}

impl SabSlot {
    fn field(&mut self, key: &str) -> Option<&mut Option<Scalar<'static>>> {
        Some(match key {
            "nzo_id" => &mut self.nzo_id,
            "filename" => &mut self.filename,
            "name" => &mut self.name,
            "status" => &mut self.status,
            "priority" => &mut self.priority,
            "percentage" => &mut self.percentage,
            "mb" => &mut self.mb,
            "timeleft" => &mut self.timeleft,
            "cat" => &mut self.cat,
            "category" => &mut self.category,
            "fail_message" => &mut self.fail_message,
            "completed" => &mut self.completed,
            "bytes" => &mut self.bytes,
            "time_added" => &mut self.time_added,
            "storage" => &mut self.storage,
            "path" => &mut self.path,
            "nzb_name" => &mut self.nzb_name,
            "nzbName" => &mut self.nzb_name_camel,
            "nzbname" => &mut self.nzbname,
            _ => return None,
        })
    }

    /// A string field, `None` when absent or not a string.
    pub(super) fn text<'a>(field: &'a Option<Scalar<'static>>) -> Option<&'a str> {
        field.as_ref().and_then(Scalar::as_str)
    }

    pub(super) fn name_for(&self, which: SabSlotName) -> Option<&str> {
        match which {
            SabSlotName::Filename => Self::text(&self.filename),
            SabSlotName::Name => Self::text(&self.name),
        }
    }
}

/// One element of a slot array. A non-object element is kept so identity
/// checks see it, and skipped by every mapper.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub(super) enum SabSlotElement {
    Object(SabSlot),
    Other,
}

impl SabSlotElement {
    pub(super) fn as_slot(&self) -> Option<&SabSlot> {
        match self {
            Self::Object(slot) => Some(slot),
            Self::Other => None,
        }
    }

    /// The slot's `nzo_id` when it is a string.
    pub(super) fn nzo_id(&self) -> Option<&str> {
        self.as_slot().and_then(|slot| SabSlot::text(&slot.nzo_id))
    }
}

/// Answers with the given value for every JSON value that is not a map or an
/// array.
macro_rules! other_for_scalars {
    ($other:expr) => {
        fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok($other)
        }
        fn visit_none<E>(self) -> Result<Self::Value, E> {
            Ok($other)
        }
    };
}

impl<'de> Deserialize<'de> for SabSlotElement {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SlotVisitor;

        impl<'de> Visitor<'de> for SlotVisitor {
            type Value = SabSlotElement;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a SABnzbd slot")
            }

            other_for_scalars!(SabSlotElement::Other);

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(SabSlotElement::Other)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut slot = SabSlot::default();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match slot.field(&key.0) {
                        Some(field) => *field = Some(map.next_value::<OwnedScalar>()?.0),
                        None => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(SabSlotElement::Object(slot))
            }
        }

        deserializer.deserialize_any(SlotVisitor)
    }
}

/// A `slots` value: an array of slots, or anything else.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum SabSlotList {
    Array(Vec<SabSlotElement>),
    Other,
}

impl SabSlotList {
    fn take(&mut self) -> Option<Vec<SabSlotElement>> {
        match self {
            Self::Array(slots) => Some(std::mem::take(slots)),
            Self::Other => None,
        }
    }
}

impl<'de> Deserialize<'de> for SabSlotList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor;

        impl<'de> Visitor<'de> for ListVisitor {
            type Value = SabSlotList;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a SABnzbd slot list")
            }

            other_for_scalars!(SabSlotList::Other);

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut slots = Vec::new();
                while let Some(slot) = seq.next_element::<SabSlotElement>()? {
                    slots.push(slot);
                }
                Ok(SabSlotList::Array(slots))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                drain_map(map)?;
                Ok(SabSlotList::Other)
            }
        }

        deserializer.deserialize_any(ListVisitor)
    }
}

/// A `queue` or `history` section: a bare slot array, an object carrying
/// `slots` and the queue's totals, or anything else.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum SabSection {
    Slots(Vec<SabSlotElement>),
    Object {
        slots: Option<SabSlotList>,
        paused: Option<Scalar<'static>>,
        noofslots_total: Option<Scalar<'static>>,
    },
    Other,
}

impl<'de> Deserialize<'de> for SabSection {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SectionVisitor;

        impl<'de> Visitor<'de> for SectionVisitor {
            type Value = SabSection;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a SABnzbd queue or history section")
            }

            other_for_scalars!(SabSection::Other);

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut slots = Vec::new();
                while let Some(slot) = seq.next_element::<SabSlotElement>()? {
                    slots.push(slot);
                }
                Ok(SabSection::Slots(slots))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut slots = None;
                let mut paused = None;
                let mut noofslots_total = None;
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match key.0.as_ref() {
                        "slots" => slots = Some(map.next_value::<SabSlotList>()?),
                        "paused" => paused = Some(map.next_value::<OwnedScalar>()?.0),
                        "noofslots_total" => {
                            noofslots_total = Some(map.next_value::<OwnedScalar>()?.0);
                        }
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(SabSection::Object {
                    slots,
                    paused,
                    noofslots_total,
                })
            }
        }

        deserializer.deserialize_any(SectionVisitor)
    }
}

/// A `queue` or `history` reply, decoded in one pass with its slots typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SabListing {
    queue: Option<SabSection>,
    history: Option<SabSection>,
    slots: Option<SabSlotList>,
    status: Option<Scalar<'static>>,
    error: Option<Scalar<'static>>,
    message: Option<Scalar<'static>>,
    /// `Some(is_array)` when `nzo_ids` is present.
    nzo_ids: Option<bool>,
    version: bool,
    config: bool,
}

impl SabListing {
    /// The slots of `mode`'s section: the section itself when it is an array,
    /// its `slots` array when it is an object, else a top-level `slots`
    /// array. `None` when none of those is an array.
    pub(super) fn take_slots(&mut self, mode: SabMode) -> Option<Vec<SabSlotElement>> {
        let section = match mode {
            SabMode::Queue => self.queue.as_mut(),
            SabMode::History => self.history.as_mut(),
            SabMode::Version
            | SabMode::GetConfig
            | SabMode::FullStatus
            | SabMode::GetCats
            | SabMode::Retry
            | SabMode::AddFile => None,
        };
        let from_section = match section {
            Some(SabSection::Slots(slots)) => Some(std::mem::take(slots)),
            Some(SabSection::Object {
                slots: Some(slots), ..
            }) => slots.take(),
            Some(SabSection::Object { slots: None, .. } | SabSection::Other) | None => None,
        };
        from_section.or_else(|| self.slots.as_mut().and_then(SabSlotList::take))
    }

    /// `queue.paused` when it is a boolean.
    pub(super) fn queue_paused(&self) -> Option<bool> {
        match &self.queue {
            Some(SabSection::Object { paused, .. }) => paused.as_ref().and_then(Scalar::as_bool),
            _ => None,
        }
    }

    /// `queue.noofslots_total` as it arrived.
    pub(super) fn queue_total(&self) -> Option<&Scalar<'static>> {
        match &self.queue {
            Some(SabSection::Object {
                noofslots_total, ..
            }) => noofslots_total.as_ref(),
            _ => None,
        }
    }
}

impl SabReply for SabListing {
    fn has(&self, key: SabReplyKey) -> bool {
        match key {
            SabReplyKey::Version => self.version,
            SabReplyKey::Queue => self.queue.is_some(),
            SabReplyKey::History => self.history.is_some(),
            SabReplyKey::Slots => self.slots.is_some(),
            SabReplyKey::Config => self.config,
            SabReplyKey::NzoIds => self.nzo_ids.is_some(),
            SabReplyKey::Status => self.status.is_some(),
        }
    }

    fn status(&self) -> SabStatusFlag {
        SabStatusFlag::of(self.status.as_ref())
    }

    fn error_message(&self) -> Option<&str> {
        SabSlot::text(&self.error).or_else(|| SabSlot::text(&self.message))
    }

    fn nzo_ids_is_array(&self) -> bool {
        self.nzo_ids == Some(true)
    }
}

/// Whether a JSON value is an array, decoded without keeping it.
struct IsArray(bool);

impl<'de> Deserialize<'de> for IsArray {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ShapeVisitor;

        impl<'de> Visitor<'de> for ShapeVisitor {
            type Value = IsArray;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value")
            }

            other_for_scalars!(IsArray(false));

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(IsArray(true))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                drain_map(map)?;
                Ok(IsArray(false))
            }
        }

        deserializer.deserialize_any(ShapeVisitor)
    }
}

impl<'de> Deserialize<'de> for SabListing {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListingVisitor;

        impl<'de> Visitor<'de> for ListingVisitor {
            type Value = SabListing;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a SABnzbd reply")
            }

            other_for_scalars!(SabListing::default());

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                drain_seq(seq)?;
                Ok(SabListing::default())
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut listing = SabListing::default();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    match key.0.as_ref() {
                        "queue" => listing.queue = Some(map.next_value()?),
                        "history" => listing.history = Some(map.next_value()?),
                        "slots" => listing.slots = Some(map.next_value()?),
                        "status" => listing.status = Some(map.next_value::<OwnedScalar>()?.0),
                        "error" => listing.error = Some(map.next_value::<OwnedScalar>()?.0),
                        "message" => listing.message = Some(map.next_value::<OwnedScalar>()?.0),
                        "nzo_ids" => listing.nzo_ids = Some(map.next_value::<IsArray>()?.0),
                        "version" => {
                            map.next_value::<IgnoredAny>()?;
                            listing.version = true;
                        }
                        "config" => {
                            map.next_value::<IgnoredAny>()?;
                            listing.config = true;
                        }
                        _ => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(listing)
            }
        }

        deserializer.deserialize_any(ListingVisitor)
    }
}
