//! Reads Maintainerr's wire documents into plain structures.
//!
//! The documents are read leniently where Maintainerr itself is lenient:
//! numbers may arrive as numeric strings, a rule may arrive as the entity
//! (with its JSON in `ruleJson`) or as the rule DTO itself, and the group's
//! collection settings may sit at the top level or inside `collection`.

use super::{MAX_MAINTAINERR_RULE_GROUPS, MaintainerrImportRefusal};
use scryer_codec::json::JsonError;
use scryer_codec::json::lenient::{Array, OptionalObject, Scalar};
use scryer_codec::lenient_record;
use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;

/// A field read leniently: `None` when absent or `null`.
type Field<'a> = Option<Scalar<'a>>;

/// The level a group's media is evaluated at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MediaLevel {
    Movie,
    Show,
    Season,
    Episode,
}

impl MediaLevel {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Movie => "movies",
            Self::Show => "shows",
            Self::Season => "seasons",
            Self::Episode => "episodes",
        }
    }

    /// The names `movie`, `show`, `season`, `episode` and their numbers
    /// 1-4, as text or as a number.
    fn from_scalar(value: &Scalar<'_>) -> Option<Self> {
        match value {
            Scalar::Str(text) => match text.trim().to_ascii_lowercase().as_str() {
                "movie" | "1" => Some(Self::Movie),
                "show" | "2" => Some(Self::Show),
                "season" | "3" => Some(Self::Season),
                "episode" | "4" => Some(Self::Episode),
                _ => None,
            },
            Scalar::Int(_) | Scalar::UInt(_) | Scalar::Float(_) => match as_i64(value)? {
                1 => Some(Self::Movie),
                2 => Some(Self::Show),
                3 => Some(Self::Season),
                4 => Some(Self::Episode),
                _ => None,
            },
            Scalar::Bool(_) | Scalar::Null | Scalar::Composite => None,
        }
    }
}

/// One property of the instance's catalogue.
#[derive(Debug, Clone)]
pub(super) struct CatalogueProperty {
    pub app_name: String,
    pub name: String,
    pub human_name: Option<String>,
    /// Maintainerr's rule type key: `0` number, `1` date, `2` text, `3`
    /// boolean, `4` text list.
    pub type_key: String,
}

/// The instance's property catalogue.
#[derive(Debug, Clone, Default)]
pub(super) struct Catalogue {
    /// Keyed by Maintainerr's (application id, property id).
    pub properties: HashMap<(i64, i64), CatalogueProperty>,
    /// The ids of the applications the catalogue lists.
    pub applications: HashSet<i64>,
}

pub(super) fn decode_catalogue(json: &str) -> Result<Catalogue, MaintainerrImportRefusal> {
    decode_catalogue_body(json).map_err(|_| MaintainerrImportRefusal::ConstantsJsonInvalid)?
}

/// Reads a constants body in one pass. Every shape decodes, so the outer
/// error is only ever invalid JSON; a document of the wrong shape is the
/// inner refusal.
pub(super) fn decode_catalogue_body(
    json: &str,
) -> Result<Result<Catalogue, MaintainerrImportRefusal>, JsonError> {
    let document = scryer_codec::json::from_str::<OptionalObject<CatalogueDocument<'_>>>(json)?;
    Ok(document
        .into_inner()
        .ok_or(MaintainerrImportRefusal::ConstantsJsonInvalid)
        .and_then(catalogue_from))
}

/// Maintainerr's constants document. Every property it lists must be
/// complete, so a mistyped one refuses the whole document.
#[derive(Default)]
struct CatalogueDocument<'a> {
    applications: Option<Array<OptionalObject<ApplicationDocument<'a>>>>,
}

lenient_record!(CatalogueDocument {
    "applications" => applications,
});

#[derive(Default)]
struct ApplicationDocument<'a> {
    id: Field<'a>,
    name: Field<'a>,
    props: Option<Array<OptionalObject<PropertyDocument<'a>>>>,
}

lenient_record!(ApplicationDocument {
    "id" => id,
    "name" => name,
    "props" => props,
});

#[derive(Default)]
struct PropertyDocument<'a> {
    id: Field<'a>,
    name: Field<'a>,
    human_name: Field<'a>,
    kind: Option<OptionalObject<PropertyType<'a>>>,
}

lenient_record!(PropertyDocument {
    "id" => id,
    "name" => name,
    "humanName" => human_name,
    "type" => kind,
});

#[derive(Default)]
struct PropertyType<'a> {
    key: Field<'a>,
}

lenient_record!(PropertyType {
    "key" => key,
});

fn catalogue_from(document: CatalogueDocument<'_>) -> Result<Catalogue, MaintainerrImportRefusal> {
    let invalid = MaintainerrImportRefusal::ConstantsJsonInvalid;
    let applications = document
        .applications
        .and_then(Array::into_items)
        .ok_or(invalid)?;
    let mut catalogue = Catalogue::default();
    for application in applications {
        let application = application.into_inner().ok_or(invalid)?;
        let app_id = application.id.as_ref().and_then(as_i64).ok_or(invalid)?;
        catalogue.applications.insert(app_id);
        let app_name = application
            .name
            .as_ref()
            .and_then(Scalar::as_str)
            .ok_or(invalid)?
            .to_string();
        for prop in application
            .props
            .and_then(Array::into_items)
            .ok_or(invalid)?
        {
            let prop = prop.into_inner().ok_or(invalid)?;
            let prop_id = prop.id.as_ref().and_then(as_i64).ok_or(invalid)?;
            let name = prop
                .name
                .as_ref()
                .and_then(Scalar::as_str)
                .ok_or(invalid)?
                .to_string();
            let type_key = prop
                .kind
                .and_then(OptionalObject::into_inner)
                .and_then(|kind| kind.key)
                .as_ref()
                .and_then(as_key)
                .ok_or(invalid)?;
            let human_name = prop
                .human_name
                .as_ref()
                .and_then(Scalar::as_str)
                .map(str::to_string);
            catalogue.properties.insert(
                (app_id, prop_id),
                CatalogueProperty {
                    app_name: app_name.clone(),
                    name,
                    human_name,
                    type_key,
                },
            );
        }
    }
    Ok(catalogue)
}

/// The collection settings of a group that decide what happens to matches.
#[derive(Debug, Clone, Default)]
pub(super) struct CollectionSettings {
    pub arr_action: Option<i64>,
    pub delete_after_days: Option<f64>,
    pub radarr_settings_id: Option<i64>,
    pub sonarr_settings_id: Option<i64>,
    pub radarr_quality_profile_id: Option<i64>,
    pub sonarr_quality_profile_id: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Operator {
    And,
    Or,
}

#[derive(Debug, Clone)]
pub(super) struct CustomValue {
    pub rule_type_id: i64,
    pub value: String,
}

#[derive(Debug, Clone)]
pub(super) struct DecodedRule {
    pub operator: Option<Operator>,
    pub action: i64,
    pub first: (i64, i64),
    pub last: Option<(i64, i64)>,
    pub custom: Option<CustomValue>,
    pub username: Option<String>,
    pub section: i64,
}

#[derive(Debug, Clone)]
pub(super) struct DecodedGroup {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub library_id: Option<String>,
    pub is_active: bool,
    pub use_rules: bool,
    pub level: Option<MediaLevel>,
    pub collection: CollectionSettings,
    /// The rules, or the zero-based index of the first one that is malformed
    /// and why.
    pub rules: Result<Vec<DecodedRule>, (usize, String)>,
}

pub(super) fn decode_groups(json: &str) -> Result<Vec<DecodedGroup>, MaintainerrImportRefusal> {
    let invalid = MaintainerrImportRefusal::GroupsJsonInvalid;
    decode_groups_body(json)
        .map_err(|_| invalid)?
        .ok_or(invalid)?
        .groups
}

/// A `GET /api/rules` body read once: the groups, or why they cannot be
/// translated, and the Sonarr and Radarr settings ids they name.
#[derive(Debug, Clone)]
pub(super) struct GroupsRead {
    /// How many entries the list holds, objects or not.
    pub count: usize,
    /// Integer `radarrSettingsId`s on a group or its collection.
    pub radarr_settings_ids: BTreeSet<i64>,
    /// Integer `sonarrSettingsId`s on a group or its collection.
    pub sonarr_settings_ids: BTreeSet<i64>,
    pub groups: Result<Vec<DecodedGroup>, MaintainerrImportRefusal>,
}

/// Reads a rule-groups body in one pass; `None` when it is not a list.
/// Every shape decodes, so the error is only ever invalid JSON.
pub(super) fn decode_groups_body(json: &str) -> Result<Option<GroupsRead>, JsonError> {
    let list = scryer_codec::json::from_str::<Array<OptionalObject<GroupDocument<'_>>>>(json)?;
    Ok(list.into_items().map(read_groups))
}

fn read_groups(groups: Vec<OptionalObject<GroupDocument<'_>>>) -> GroupsRead {
    let invalid = MaintainerrImportRefusal::GroupsJsonInvalid;
    let mut radarr_settings_ids = BTreeSet::new();
    let mut sonarr_settings_ids = BTreeSet::new();
    // Profile sources are integers as sent; Maintainerr keeps them on the
    // collection, and newer versions repeat them on the group.
    for group in groups.iter().filter_map(|group| group.0.as_ref()) {
        let collection = group.collection.as_ref().and_then(|c| c.0.as_ref());
        let holders = std::iter::once((&group.radarr_settings_id, &group.sonarr_settings_id))
            .chain(collection.map(|c| (&c.radarr_settings_id, &c.sonarr_settings_id)));
        for (radarr, sonarr) in holders {
            if let Some(id) = radarr.as_ref().and_then(Scalar::as_i64) {
                radarr_settings_ids.insert(id);
            }
            if let Some(id) = sonarr.as_ref().and_then(Scalar::as_i64) {
                sonarr_settings_ids.insert(id);
            }
        }
    }
    let count = groups.len();
    let groups = if count > MAX_MAINTAINERR_RULE_GROUPS {
        Err(MaintainerrImportRefusal::GroupsTooMany)
    } else {
        groups
            .into_iter()
            .map(|group| decode_group(group.into_inner().ok_or(invalid)?).ok_or(invalid))
            .collect()
    };
    GroupsRead {
        count,
        radarr_settings_ids,
        sonarr_settings_ids,
        groups,
    }
}

/// One quality profile of a Sonarr or Radarr list Maintainerr relays.
#[derive(Default)]
struct ProfileDocument<'a> {
    id: Field<'a>,
    name: Field<'a>,
}

lenient_record!(ProfileDocument {
    "id" => id,
    "name" => name,
});

/// Reads a quality-profile list body in one pass: `(id, name)` per profile,
/// or a refusal when the body is not a list of objects each with an integer
/// `id` and a string `name`. Every shape decodes, so the outer error is only
/// ever invalid JSON.
pub(super) fn decode_profiles_body(
    json: &str,
) -> Result<Result<Vec<(i64, String)>, MaintainerrImportRefusal>, JsonError> {
    let invalid = MaintainerrImportRefusal::ProfilesJsonInvalid;
    let list = scryer_codec::json::from_str::<Array<OptionalObject<ProfileDocument<'_>>>>(json)?;
    Ok(list.into_items().ok_or(invalid).and_then(|profiles| {
        profiles
            .into_iter()
            .map(|profile| {
                let profile = profile.into_inner().ok_or(invalid)?;
                let id = profile
                    .id
                    .as_ref()
                    .and_then(Scalar::as_i64)
                    .ok_or(invalid)?;
                let name = profile
                    .name
                    .as_ref()
                    .and_then(Scalar::as_str)
                    .ok_or(invalid)?;
                Ok((id, name.to_string()))
            })
            .collect()
    }))
}

/// A rule group as Maintainerr serves it. Every field is lenient: a field of
/// an unexpected type reads as unusable, never as a refusal of the group.
#[derive(Default)]
struct GroupDocument<'a> {
    id: Field<'a>,
    name: Field<'a>,
    description: Field<'a>,
    library_id: Field<'a>,
    is_active: Field<'a>,
    use_rules: Field<'a>,
    data_type: Field<'a>,
    collection: Option<OptionalObject<CollectionDocument<'a>>>,
    rules: Option<RuleList<'a>>,
    arr_action: Field<'a>,
    delete_after_days: Field<'a>,
    radarr_settings_id: Field<'a>,
    sonarr_settings_id: Field<'a>,
    radarr_quality_profile_id: Field<'a>,
    sonarr_quality_profile_id: Field<'a>,
}

lenient_record!(GroupDocument {
    "id" => id,
    "name" => name,
    "description" => description,
    "libraryId" => library_id,
    "isActive" => is_active,
    "useRules" => use_rules,
    "dataType" => data_type,
    "collection" => collection,
    "rules" => rules,
    "arrAction" => arr_action,
    "deleteAfterDays" => delete_after_days,
    "radarrSettingsId" => radarr_settings_id,
    "sonarrSettingsId" => sonarr_settings_id,
    "radarrQualityProfileId" => radarr_quality_profile_id,
    "sonarrQualityProfileId" => sonarr_quality_profile_id,
});

#[derive(Default)]
struct CollectionDocument<'a> {
    kind: Field<'a>,
    arr_action: Field<'a>,
    delete_after_days: Field<'a>,
    radarr_settings_id: Field<'a>,
    sonarr_settings_id: Field<'a>,
    radarr_quality_profile_id: Field<'a>,
    sonarr_quality_profile_id: Field<'a>,
}

lenient_record!(CollectionDocument {
    "type" => kind,
    "arrAction" => arr_action,
    "deleteAfterDays" => delete_after_days,
    "radarrSettingsId" => radarr_settings_id,
    "sonarrSettingsId" => sonarr_settings_id,
    "radarrQualityProfileId" => radarr_quality_profile_id,
    "sonarrQualityProfileId" => sonarr_quality_profile_id,
});

/// A group's `rules`: a list, or any other value (not a list).
enum RuleList<'a> {
    List(Vec<OptionalObject<RuleEntry<'a>>>),
    NotList,
}

impl<'de: 'a, 'a> Deserialize<'de> for RuleList<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RuleListVisitor<'a>(PhantomData<RuleList<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for RuleListVisitor<'a> {
            type Value = RuleList<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a list of rules")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                // Grows with the rules present, never from a hint.
                let mut rules = Vec::new();
                while let Some(rule) = seq.next_element()? {
                    rules.push(rule);
                }
                Ok(RuleList::List(rules))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(RuleList::NotList)
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(RuleList::NotList)
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(RuleList::NotList)
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(RuleList::NotList)
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(RuleList::NotList)
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(RuleList::NotList)
            }
        }

        deserializer.deserialize_any(RuleListVisitor(PhantomData))
    }
}

/// The fields of a rule, whether the rule entity's `ruleJson` or the rule
/// DTO itself.
#[derive(Default)]
struct RuleDto<'a> {
    first_val: Option<IdPair<'a>>,
    last_val: Option<IdPair<'a>>,
    operator: Field<'a>,
    action: Field<'a>,
    custom_val: Option<OptionalObject<CustomDocument<'a>>>,
    username: Field<'a>,
    section: Field<'a>,
}

lenient_record!(RuleDto {
    "firstVal" => first_val,
    "lastVal" => last_val,
    "operator" => operator,
    "action" => action,
    "customVal" => custom_val,
    "username" => username,
    "section" => section,
});

/// A rule as listed in a group: the entity, with its JSON in `ruleJson`, or
/// the DTO itself.
#[derive(Default)]
struct RuleEntry<'a> {
    id: Field<'a>,
    rule_json: Option<RuleJson<'a>>,
    first_val: Option<IdPair<'a>>,
    last_val: Option<IdPair<'a>>,
    operator: Field<'a>,
    action: Field<'a>,
    custom_val: Option<OptionalObject<CustomDocument<'a>>>,
    username: Field<'a>,
    section: Field<'a>,
}

lenient_record!(RuleEntry {
    "id" => id,
    "ruleJson" => rule_json,
    "firstVal" => first_val,
    "lastVal" => last_val,
    "operator" => operator,
    "action" => action,
    "customVal" => custom_val,
    "username" => username,
    "section" => section,
});

impl<'a> RuleEntry<'a> {
    /// The entry's own fields read as the DTO.
    fn into_dto(self) -> RuleDto<'a> {
        RuleDto {
            first_val: self.first_val,
            last_val: self.last_val,
            operator: self.operator,
            action: self.action,
            custom_val: self.custom_val,
            username: self.username,
            section: self.section,
        }
    }
}

/// A rule entity's `ruleJson`: the DTO as a JSON string, the DTO as an
/// object, or any other value (the entry is then read as the DTO).
enum RuleJson<'a> {
    Text(Cow<'a, str>),
    Object(Box<RuleDto<'a>>),
    Other,
}

impl<'de: 'a, 'a> Deserialize<'de> for RuleJson<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RuleJsonVisitor<'a>(PhantomData<RuleJson<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for RuleJsonVisitor<'a> {
            type Value = RuleJson<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a rule's JSON")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(RuleJson::Text(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(RuleJson::Text(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(RuleJson::Text(Cow::Owned(value)))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                RuleDto::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|dto| RuleJson::Object(Box::new(dto)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(RuleJson::Other)
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(RuleJson::Other)
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(RuleJson::Other)
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(RuleJson::Other)
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(RuleJson::Other)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(RuleJson::Other)
            }
        }

        deserializer.deserialize_any(RuleJsonVisitor(PhantomData))
    }
}

/// An `[application id, property id]` pair: exactly two elements, or
/// unusable.
enum IdPair<'a> {
    Pair(Field<'a>, Field<'a>),
    Unusable,
}

impl<'de: 'a, 'a> Deserialize<'de> for IdPair<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct IdPairVisitor<'a>(PhantomData<IdPair<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for IdPairVisitor<'a> {
            type Value = IdPair<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an application and property id")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let Some(first) = seq.next_element::<Field<'a>>()? else {
                    return Ok(IdPair::Unusable);
                };
                let Some(second) = seq.next_element::<Field<'a>>()? else {
                    return Ok(IdPair::Unusable);
                };
                if seq.next_element::<IgnoredAny>()?.is_some() {
                    while seq.next_element::<IgnoredAny>()?.is_some() {}
                    return Ok(IdPair::Unusable);
                }
                Ok(IdPair::Pair(first, second))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(IdPair::Unusable)
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(IdPair::Unusable)
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(IdPair::Unusable)
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(IdPair::Unusable)
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(IdPair::Unusable)
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(IdPair::Unusable)
            }
        }

        deserializer.deserialize_any(IdPairVisitor(PhantomData))
    }
}

#[derive(Default)]
struct CustomDocument<'a> {
    rule_type_id: Field<'a>,
    value: Field<'a>,
}

lenient_record!(CustomDocument {
    "ruleTypeId" => rule_type_id,
    "value" => value,
});

fn decode_group(group: GroupDocument<'_>) -> Option<DecodedGroup> {
    let id = group.id.as_ref().and_then(as_i64)?;
    let collection = group.collection.and_then(OptionalObject::into_inner);
    let level = group
        .data_type
        .as_ref()
        .or_else(|| collection.as_ref().and_then(|c| c.kind.as_ref()))
        .and_then(MediaLevel::from_scalar);
    let rules = match group.rules {
        None => Ok(Vec::new()),
        Some(RuleList::List(rules)) => {
            // Maintainerr evaluates a group's rules in row id order.
            let mut ordered: Vec<Option<RuleEntry<'_>>> =
                rules.into_iter().map(OptionalObject::into_inner).collect();
            let rule_id = |rule: &Option<RuleEntry<'_>>| {
                rule.as_ref()
                    .and_then(|rule| rule.id.as_ref())
                    .and_then(as_i64)
            };
            if ordered.iter().all(|rule| rule_id(rule).is_some()) {
                ordered.sort_by_key(rule_id);
            }
            ordered
                .into_iter()
                .enumerate()
                .map(|(index, rule)| decode_rule(rule).map_err(|why| (index, why)))
                .collect()
        }
        Some(RuleList::NotList) => Err((0, "the group's rules are not a list".to_string())),
    };
    let c = collection.as_ref();
    Some(DecodedGroup {
        id,
        name: group
            .name
            .as_ref()
            .and_then(Scalar::as_str)
            .unwrap_or_default()
            .to_string(),
        description: group
            .description
            .as_ref()
            .and_then(Scalar::as_str)
            .map(str::to_string),
        library_id: group.library_id.as_ref().and_then(as_text),
        is_active: group
            .is_active
            .as_ref()
            .and_then(Scalar::as_bool)
            .unwrap_or(true),
        use_rules: group
            .use_rules
            .as_ref()
            .and_then(Scalar::as_bool)
            .unwrap_or(true),
        level,
        collection: CollectionSettings {
            arr_action: setting(c.map(|c| &c.arr_action), &group.arr_action).and_then(as_i64),
            delete_after_days: setting(c.map(|c| &c.delete_after_days), &group.delete_after_days)
                .and_then(as_f64),
            radarr_settings_id: setting(
                c.map(|c| &c.radarr_settings_id),
                &group.radarr_settings_id,
            )
            .and_then(as_i64),
            sonarr_settings_id: setting(
                c.map(|c| &c.sonarr_settings_id),
                &group.sonarr_settings_id,
            )
            .and_then(as_i64),
            radarr_quality_profile_id: setting(
                c.map(|c| &c.radarr_quality_profile_id),
                &group.radarr_quality_profile_id,
            )
            .and_then(as_i64),
            sonarr_quality_profile_id: setting(
                c.map(|c| &c.sonarr_quality_profile_id),
                &group.sonarr_quality_profile_id,
            )
            .and_then(as_i64),
        },
        rules,
    })
}

fn decode_rule(entry: Option<RuleEntry<'_>>) -> Result<DecodedRule, String> {
    let mut entry = entry.ok_or_else(|| "the rule is not an object".to_string())?;
    match entry.rule_json.take() {
        Some(RuleJson::Text(text)) => {
            let dto = scryer_codec::json::from_str::<OptionalObject<RuleDto<'_>>>(&text)
                .map_err(|_| "the rule's ruleJson is not valid JSON".to_string())?
                .into_inner()
                .ok_or_else(|| "the rule's ruleJson is not an object".to_string())?;
            decode_dto(dto, entry.section)
        }
        Some(RuleJson::Object(dto)) => decode_dto(*dto, entry.section),
        // The entry is the DTO, so its section is the DTO's.
        Some(RuleJson::Other) | None => decode_dto(entry.into_dto(), None),
    }
}

/// A setting Maintainerr serves on the collection; a group-level copy is
/// read only when the collection has none.
fn setting<'s, 'a>(
    on_collection: Option<&'s Field<'a>>,
    on_group: &'s Field<'a>,
) -> Option<&'s Scalar<'a>> {
    on_collection.and_then(Option::as_ref).or(on_group.as_ref())
}

fn decode_dto(dto: RuleDto<'_>, entry_section: Field<'_>) -> Result<DecodedRule, String> {
    let pair = |key: &str, value: &Option<IdPair<'_>>| -> Result<Option<(i64, i64)>, String> {
        match value {
            None => Ok(None),
            Some(IdPair::Pair(app, prop)) => {
                match (
                    app.as_ref().and_then(as_i64),
                    prop.as_ref().and_then(as_i64),
                ) {
                    (Some(app), Some(prop)) => Ok(Some((app, prop))),
                    _ => Err(format!(
                        "the rule's {key} is not an application and property id"
                    )),
                }
            }
            Some(IdPair::Unusable) => Err(format!(
                "the rule's {key} is not an application and property id"
            )),
        }
    };
    let first =
        pair("firstVal", &dto.first_val)?.ok_or_else(|| "the rule has no firstVal".to_string())?;
    let last = pair("lastVal", &dto.last_val)?;
    let operator = match dto.operator.as_ref() {
        None => None,
        Some(value) => match as_i64(value) {
            Some(0) => Some(Operator::And),
            Some(1) => Some(Operator::Or),
            _ => return Err("the rule's operator is neither AND nor OR".to_string()),
        },
    };
    let action = dto
        .action
        .as_ref()
        .and_then(as_i64)
        .ok_or_else(|| "the rule has no comparison".to_string())?;
    let custom = match dto.custom_val {
        None => None,
        Some(OptionalObject(Some(custom))) => {
            let rule_type_id = custom
                .rule_type_id
                .as_ref()
                .and_then(as_i64)
                .ok_or_else(|| "the rule's custom value has no type".to_string())?;
            let value = custom
                .value
                .as_ref()
                .and_then(as_text)
                .ok_or_else(|| "the rule's custom value has no value".to_string())?;
            Some(CustomValue {
                rule_type_id,
                value,
            })
        }
        Some(OptionalObject(None)) => {
            return Err("the rule's custom value is not an object".to_string());
        }
    };
    // Maintainerr reads the section of the stored rule, not of its JSON.
    let section = entry_section
        .as_ref()
        .or(dto.section.as_ref())
        .and_then(as_i64)
        .unwrap_or(0);
    let username = dto
        .username
        .as_ref()
        .and_then(Scalar::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string);
    Ok(DecodedRule {
        operator,
        action,
        first,
        last,
        custom,
        username,
        section,
    })
}

/// An integer, an integral number below 9e15, or a string holding an integer.
fn as_i64(value: &Scalar<'_>) -> Option<i64> {
    match value {
        Scalar::Int(value) => Some(*value),
        // Past `i64::MAX` the float reading is past 9e15 too.
        Scalar::UInt(value) => i64::try_from(*value).ok(),
        Scalar::Float(float) => Some(*float)
            .filter(|float| float.fract() == 0.0 && float.abs() < 9.0e15)
            .map(|float| float as i64),
        Scalar::Str(text) => text.trim().parse().ok(),
        Scalar::Bool(_) | Scalar::Null | Scalar::Composite => None,
    }
}

fn as_f64(value: &Scalar<'_>) -> Option<f64> {
    match value {
        Scalar::Int(value) => Some(*value as f64),
        Scalar::UInt(value) => Some(*value as f64),
        Scalar::Float(value) => Some(*value),
        Scalar::Str(text) => text.trim().parse().ok(),
        Scalar::Bool(_) | Scalar::Null | Scalar::Composite => None,
    }
    .filter(|float: &f64| float.is_finite())
}

fn as_text(value: &Scalar<'_>) -> Option<String> {
    match value {
        Scalar::Str(text) => Some(text.to_string()),
        Scalar::Int(_) | Scalar::UInt(_) | Scalar::Float(_) => value.number_text(),
        Scalar::Bool(flag) => Some(flag.to_string()),
        Scalar::Null | Scalar::Composite => None,
    }
}

fn as_key(value: &Scalar<'_>) -> Option<String> {
    as_text(value).map(|key| key.trim().to_string())
}

#[cfg(all(test, unit_test_group = "7"))]
mod shape_tests {
    use super::*;
    use serde_json::{Value, json};

    fn both_groups(document: &Value) -> Vec<DecodedGroup> {
        let text = document.to_string();
        let pasted = decode_groups(&text).expect("groups decode");
        let fetched = decode_groups_body(&text)
            .expect("valid JSON")
            .expect("a list")
            .groups
            .expect("groups decode");
        assert_eq!(format!("{pasted:?}"), format!("{fetched:?}"));
        pasted
    }

    fn both_catalogues(document: &Value) -> Result<Catalogue, MaintainerrImportRefusal> {
        decode_catalogue(&document.to_string())
    }

    #[test]
    fn catalogue_reads_numeric_strings_and_keys_of_any_scalar() {
        let catalogue = both_catalogues(&json!({"applications": [{
            "id": "2", "name": "Example", "extra": [1],
            "props": [
                {"id": 7.0, "name": "addDate", "type": {"key": 1}, "humanName": "Date added"},
                {"id": " 8 ", "name": "tags", "type": {"key": " 4 "}, "humanName": 5}
            ]
        }]}))
        .expect("catalogue");
        assert_eq!(catalogue.applications, HashSet::from([2]));
        let added = &catalogue.properties[&(2, 7)];
        assert_eq!(added.app_name, "Example");
        assert_eq!(added.type_key, "1");
        assert_eq!(added.human_name.as_deref(), Some("Date added"));
        let tags = &catalogue.properties[&(2, 8)];
        assert_eq!(tags.type_key, "4");
        assert_eq!(tags.human_name, None);
    }

    #[test]
    fn catalogue_keeps_the_last_of_a_repeated_key() {
        let raw = r#"{"applications":[{"id":1,"name":"First","name":"Second","props":[]}],"applications":[{"id":3,"name":"Third","props":[]}]}"#;
        let catalogue = decode_catalogue(raw).expect("catalogue");
        assert_eq!(catalogue.applications, HashSet::from([3]));
    }

    #[test]
    fn catalogue_refuses_an_incomplete_property() {
        for document in [
            json!({}),
            json!([]),
            json!({"applications": {}}),
            json!({"applications": [1]}),
            json!({"applications": [{"id": 1, "name": 5, "props": []}]}),
            json!({"applications": [{"id": 1, "name": "A"}]}),
            json!({"applications": [{"id": 1.5, "name": "A", "props": []}]}),
            json!({"applications": [{"id": 1, "name": "A", "props": [{"id": 1, "name": "x"}]}]}),
            json!({"applications": [{"id": 1, "name": "A", "props": [{"id": 1, "name": "x", "type": 1}]}]}),
            json!({"applications": [{"id": 1, "name": "A", "props": [{"id": 1, "name": "x", "type": {"key": null}}]}]}),
            json!({"applications": [{"id": 1, "name": "A", "props": ["x"]}]}),
        ] {
            assert_eq!(
                both_catalogues(&document).err(),
                Some(MaintainerrImportRefusal::ConstantsJsonInvalid),
                "{document}"
            );
        }
    }

    #[test]
    fn a_rule_reads_from_its_json_text_its_json_object_or_itself() {
        let dto = json!({"firstVal": [1, "2"], "lastVal": null, "operator": null,
                         "action": 3, "customVal": {"ruleTypeId": 0, "value": 5},
                         "username": "  ", "section": 9});
        let groups = both_groups(&json!([{
            "id": 1,
            "rules": [
                {"id": 30, "section": 2, "ruleJson": dto.to_string()},
                {"id": 10, "ruleJson": dto},
                {"id": 20, "section": null, "ruleJson": 4, "firstVal": [5, 6],
                 "lastVal": [7, 8], "operator": "1", "action": "2", "username": " someone ",
                 "section": 1}
            ]
        }]));
        let rules = groups[0].rules.as_ref().expect("rules");
        // In id order: 10, 20, 30.
        assert_eq!(rules[0].first, (1, 2));
        assert_eq!(rules[0].section, 9);
        assert_eq!(
            rules[0].custom.as_ref().map(|c| c.value.as_str()),
            Some("5")
        );
        assert_eq!(rules[0].username, None);
        assert_eq!(rules[1].first, (5, 6));
        assert_eq!(rules[1].last, Some((7, 8)));
        assert_eq!(rules[1].operator, Some(Operator::Or));
        assert_eq!(rules[1].action, 2);
        assert_eq!(rules[1].section, 1);
        assert_eq!(rules[1].username.as_deref(), Some("someone"));
        assert_eq!(rules[2].section, 2, "the stored rule's section wins");
        assert_eq!(rules[2].operator, None);
    }

    #[test]
    fn a_malformed_rule_is_named_by_its_position() {
        let cases = [
            (json!("text"), "the rule is not an object"),
            (
                json!({"ruleJson": "{"}),
                "the rule's ruleJson is not valid JSON",
            ),
            (
                json!({"ruleJson": "[1]"}),
                "the rule's ruleJson is not an object",
            ),
            (json!({"action": 1}), "the rule has no firstVal"),
            (
                json!({"firstVal": [1], "action": 1}),
                "the rule's firstVal is not an application and property id",
            ),
            (
                json!({"firstVal": [1, 2, 3], "action": 1}),
                "the rule's firstVal is not an application and property id",
            ),
            (
                json!({"firstVal": [1, null], "action": 1}),
                "the rule's firstVal is not an application and property id",
            ),
            (
                json!({"firstVal": [1, 2], "lastVal": "x", "action": 1}),
                "the rule's lastVal is not an application and property id",
            ),
            (
                json!({"firstVal": [1, 2], "operator": 2, "action": 1}),
                "the rule's operator is neither AND nor OR",
            ),
            (json!({"firstVal": [1, 2]}), "the rule has no comparison"),
            (
                json!({"firstVal": [1, 2], "action": 1, "customVal": 1}),
                "the rule's custom value is not an object",
            ),
            (
                json!({"firstVal": [1, 2], "action": 1, "customVal": {"value": 1}}),
                "the rule's custom value has no type",
            ),
            (
                json!({"firstVal": [1, 2], "action": 1, "customVal": {"ruleTypeId": 1, "value": [1]}}),
                "the rule's custom value has no value",
            ),
        ];
        for (rule, why) in cases {
            let good = json!({"firstVal": [1, 2], "action": 1});
            let groups = both_groups(&json!([{"id": 1, "rules": [good, rule]}]));
            assert_eq!(
                groups[0].rules.as_ref().err(),
                Some(&(1, why.to_string())),
                "{rule}"
            );
        }
        let groups = both_groups(&json!([{"id": 1, "rules": {"a": 1}}]));
        assert_eq!(
            groups[0].rules.as_ref().err(),
            Some(&(0, "the group's rules are not a list".to_string()))
        );
        let groups = both_groups(&json!([{"id": 1, "rules": null}, {"id": 2}]));
        assert!(
            groups
                .iter()
                .all(|group| group.rules.as_ref().is_ok_and(Vec::is_empty))
        );
    }

    #[test]
    fn group_fields_are_lenient_and_the_collection_wins() {
        let groups = both_groups(&json!([
            {"id": "4", "name": 5, "description": "Old titles", "libraryId": 12,
             "isActive": "yes", "useRules": false, "dataType": " Show ",
             "arrAction": 1, "deleteAfterDays": "30", "radarrSettingsId": 6,
             "collection": {"arrAction": 2, "deleteAfterDays": null, "radarrSettingsId": "x",
                            "type": 4}},
            {"id": 5, "dataType": null, "collection": {"type": "3"}},
            {"id": 6, "dataType": 2.0, "collection": "not an object", "sonarrSettingsId": 7},
            {"id": 7, "dataType": "01"}
        ]));
        let first = &groups[0];
        assert_eq!(first.id, 4);
        assert_eq!(first.name, "");
        assert_eq!(first.description.as_deref(), Some("Old titles"));
        assert_eq!(first.library_id.as_deref(), Some("12"));
        assert!(first.is_active);
        assert!(!first.use_rules);
        assert_eq!(first.level, Some(MediaLevel::Show));
        assert_eq!(first.collection.arr_action, Some(2));
        assert_eq!(first.collection.delete_after_days, Some(30.0));
        assert_eq!(
            first.collection.radarr_settings_id, None,
            "a mistyped collection value is not replaced"
        );
        assert_eq!(groups[1].level, Some(MediaLevel::Season));
        assert_eq!(groups[2].level, Some(MediaLevel::Show));
        assert_eq!(groups[2].collection.sonarr_settings_id, Some(7));
        assert_eq!(groups[3].level, None);
    }

    #[test]
    fn group_lists_refuse_as_before() {
        assert_eq!(
            decode_groups("{}").err(),
            Some(MaintainerrImportRefusal::GroupsJsonInvalid)
        );
        assert_eq!(
            decode_groups(r#"[{"id": 1}, 2]"#).err(),
            Some(MaintainerrImportRefusal::GroupsJsonInvalid)
        );
        assert_eq!(
            decode_groups(r#"[{"name": "no id"}]"#).err(),
            Some(MaintainerrImportRefusal::GroupsJsonInvalid)
        );
        let too_many = Value::Array(
            std::iter::once(json!(1))
                .chain((0..MAX_MAINTAINERR_RULE_GROUPS).map(|id| json!({"id": id})))
                .collect(),
        );
        assert_eq!(
            decode_groups(&too_many.to_string()).err(),
            Some(MaintainerrImportRefusal::GroupsTooMany)
        );
        let read = decode_groups_body(&too_many.to_string())
            .expect("valid JSON")
            .expect("a list");
        assert_eq!(read.count, MAX_MAINTAINERR_RULE_GROUPS + 1);
        assert_eq!(
            read.groups.err(),
            Some(MaintainerrImportRefusal::GroupsTooMany)
        );
        let raw = r#"[{"id": 1, "id": 2, "name": "a", "name": "b"}]"#;
        let groups = decode_groups(raw).expect("groups");
        assert_eq!((groups[0].id, groups[0].name.as_str()), (2, "b"));
    }
    #[test]
    fn a_fetched_body_refuses_only_invalid_json() {
        assert!(decode_groups_body("[1,").is_err());
        assert!(
            decode_groups_body(r#"{"id": 1}"#)
                .expect("valid JSON")
                .is_none()
        );
        let read = decode_groups_body(r#"[{"id": 1}, 2]"#)
            .expect("valid JSON")
            .expect("a list");
        assert_eq!(read.count, 2);
        assert_eq!(
            read.groups.err(),
            Some(MaintainerrImportRefusal::GroupsJsonInvalid)
        );

        assert!(decode_catalogue_body("{").is_err());
        for shape in [
            "[]",
            "null",
            r#"{"applications": {}}"#,
            r#"{"applications": [1]}"#,
            r#"{"applications": [{"id": 1, "name": "A", "props": [null]}]}"#,
            r#"{"applications": [{"id": 1, "name": "A",
                "props": [{"id": 1, "name": "p", "type": 3}]}]}"#,
        ] {
            assert_eq!(
                decode_catalogue_body(shape).expect("valid JSON").err(),
                Some(MaintainerrImportRefusal::ConstantsJsonInvalid),
                "{shape}"
            );
        }
    }

    #[test]
    fn profile_sources_are_integers_on_a_group_or_its_collection() {
        let read = decode_groups_body(
            r#"[
                {"id": 1, "collection": {"radarrSettingsId": 4, "sonarrSettingsId": null}},
                {"id": 2, "sonarrSettingsId": 7, "collection": {"sonarrSettingsId": 7}},
                {"id": 3, "radarrSettingsId": 4},
                {"id": 4, "radarrSettingsId": "5", "sonarrSettingsId": 6.0},
                {"id": 5, "collection": 9, "radarrSettingsId": 1, "radarrSettingsId": 2},
                3
            ]"#,
        )
        .expect("valid JSON")
        .expect("a list");
        assert_eq!(read.radarr_settings_ids, BTreeSet::from([2, 4]));
        assert_eq!(read.sonarr_settings_ids, BTreeSet::from([7]));
        assert_eq!(
            read.groups.err(),
            Some(MaintainerrImportRefusal::GroupsJsonInvalid)
        );
    }

    #[test]
    fn profiles_are_objects_with_an_integer_id_and_a_string_name() {
        assert_eq!(
            decode_profiles_body(r#"[{"id": 1, "name": "HD", "id": 2}, {"name": "SD", "id": 3}]"#)
                .expect("valid JSON"),
            Ok(vec![(2, "HD".to_string()), (3, "SD".to_string())])
        );
        assert!(decode_profiles_body("[").is_err());
        for shape in [
            r#"{"not": "a list"}"#,
            r#"[1]"#,
            r#"[{"id": "1", "name": "HD"}]"#,
            r#"[{"id": 1.0, "name": "HD"}]"#,
            r#"[{"id": 1, "name": 5}]"#,
            r#"[{"id": 1}]"#,
        ] {
            assert_eq!(
                decode_profiles_body(shape).expect("valid JSON"),
                Err(MaintainerrImportRefusal::ProfilesJsonInvalid),
                "{shape}"
            );
        }
    }
}
