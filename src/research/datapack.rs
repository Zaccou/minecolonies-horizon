//! The two readers Java attaches to every research cost and requirement entry:
//! one from a JSON object, one from a compound NBT tag.
//!
//! Java reference: the seven classes of `api/research/costs/` and
//! `api/research/requirements/`, each with a `JsonObject` and a `CompoundTag`
//! constructor, wired into two registries by
//! `apiimp/initializer/ModResearchCostInitializer.java:23-25` and
//! `ModResearchRequirementInitializer.java:23-27`. The listener picks the entry
//! from the object's `type` (`ResearchListener.java:320-355`), then calls that
//! entry's reader; the save path does the same from an envelope's
//! `cost-type`/`requirement-type` (`GlobalResearchFactory.java:91-99`,
//! `:144-147`).
//!
//! **What was missing, and what this module is.** `research_api/registry.rs`
//! already declares the seven ids and, for each, the JSON field names and the NBT
//! keys (`CostKind::item_field`/`nbt_keys`, `:114-134`;
//! `RequirementKind::json_fields`/`nbt_keys`, `:196-232`) and the two count rules
//! (`quantity_from_json`, `:275-284`; `quantity_from_nbt`, `:286-297`). It
//! declared the readers without building them. This module is that construction,
//! and nothing else: the compiled table (`tree::TABLE`, `tree.rs:410`, read by
//! `Tree::load`, `:281-285`) is untouched.
//!
//! **Two readers, two shapes.** The JSON reader takes the object
//! `mod_api::serde_json::Map` a data pack is parsed into; the NBT reader takes the
//! compound the game hands a `readFromNBT`. Horizon's own data-pack surface
//! (`declare_datapack_registry` / `level_datapack_read`, T-0009 D24) decodes a
//! *flat* record, while a research's `costs` and `requirements` are nested
//! polymorphic arrays, so a caller resolves one entry's `type` first and hands
//! that entry here — the order `ResearchListener.java:320-355` uses.
//!
//! **Owned values, because the input is not `'static`.** [`Cost`] and
//! [`Requirement`] hold `&'static str` because their rows are compiled; an entry
//! read from a pack owns its strings. [`OwnedCost`] and [`OwnedRequirement`] are
//! that reading, and the module does not pretend the two are one type.
//!
//! **A Java defect is reproduced, not repaired.** `BuildingResearchRequirement`
//! decides "single" by reading `requirement-type` **from the payload**
//! (`BuildingResearchRequirement.java:71`), but its writer never writes that key
//! (`:147-151`) — only the envelope above it carries the type
//! (`GlobalResearchFactory.java:95`). So a `single-building` requirement read
//! back from NBT degrades to `building`. [`requirement_from_nbt`] follows the
//! payload and returns [`OwnedRequirement::Building`] in that case, as Java does;
//! [`tests::the_nbt_reader_loses_single_building_as_java_does`] pins it.

use mod_api::Identifier;
use mod_api::serde_json::{Map, Value};
use mod_api::Compound;

use crate::research_api::registry::{
    CostKind, RequirementKind, quantity_from_json, quantity_from_nbt,
};
use crate::research_api::{ApiError, Family};

use super::nbt;
use super::progress::MOD_ID;

/// The JSON key a cost's count is read from: `JSON_PROP_QUANTITY`
/// (`SimpleItemCost.java:30`, `ListItemCost.java:34`, `TagItemCost.java:31`).
/// It has no NBT counterpart in `CostKind::nbt_keys`, hence the literal.
const QUANTITY: &str = "quantity";

/// One cost read from a data pack: [`Cost`] with the strings it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the three registry entries, `ModResearchCosts.java:15-17`
pub enum OwnedCost {
    /// `item_simple` (`SimpleItemCost.java:58-62`).
    Item { item: String, count: u32 },
    /// `item_tag` (`TagItemCost.java:59-63`).
    Tag { tag: String, count: u32 },
    /// `item_list`, the items in the order the data lists them
    /// (`ListItemCost.java:64-72`).
    Any { items: Vec<String>, count: u32 },
}

/// One requirement read from a data pack: [`Requirement`] with owned strings.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four registry entries, `ModResearchRequirements.java:15-18`
pub enum OwnedRequirement {
    /// `building` (`BuildingResearchRequirement.java:92-99`).
    Building { building: String, level: i32 },
    /// `single-building`, same class, `singleBuilding` true
    /// (`BuildingResearchRequirement.java:98`).
    SingleBuilding { building: String, level: i32 },
    /// `alternate-building`, a set in Java and deduplicated here in first-seen
    /// order (`BuildingAlternatesResearchRequirement.java:86-94`).
    AlternateBuilding { buildings: Vec<String>, level: i32 },
    /// `research` (`ResearchResearchRequirement.java:43-49`).
    Research { research: String },
}

/// Why a data-pack entry does not read.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: one variant per refusal the two readers have
pub enum ReadError {
    /// The `type` string names no entry of its registry
    /// (`ResearchListener.java:355`: Java logs and drops it).
    UnknownKind(ApiError),
    /// A field or key the reader requires is absent.
    Missing { field: &'static str },
    /// A field or key is present but does not hold what the reader reads.
    WrongKind { field: &'static str },
    /// A resource id Java's `ResourceLocation` would refuse.
    BadId { field: &'static str, text: String },
    /// A count Java's NBT path can return and this port cannot hold
    /// (`quantity_from_nbt`).
    Count(ApiError),
}

impl ReadError {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(&self) -> &'static str {
        match self {
            ReadError::UnknownKind(error) | ReadError::Count(error) => error.name(),
            ReadError::Missing { .. } => "minecolonies:research/missing-field",
            ReadError::WrongKind { .. } => "minecolonies:research/wrong-field-kind",
            ReadError::BadId { .. } => "minecolonies:research/bad-id",
        }
    }
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let detail = match self {
            ReadError::UnknownKind(error) | ReadError::Count(error) => error.to_string(),
            ReadError::Missing { field } => format!("no {field}"),
            ReadError::WrongKind { field } => format!("{field} is not what this entry reads"),
            ReadError::BadId { field, text } => format!("{field} holds {text:?}"),
        };
        write!(formatter, "{}: {detail}", self.name())
    }
}

// ---------------------------------------------------------------------------
// Costs: three JSON readers, three NBT readers, one dispatch each.
// ---------------------------------------------------------------------------

/// `ResearchCostEntry.readFromJson`: the three constructors behind
/// `SimpleItemCost.java:58-62`, `ListItemCost.java:64-72` and
/// `TagItemCost.java:59-63`, selected by the entry's id.
pub fn cost_from_json(type_id: &str, json: &Map<String, Value>) -> Result<OwnedCost, ReadError> {
    let kind = cost_kind(type_id)?;
    let field = kind.item_field();
    // The item first, then the count: the constructors read them in that order
    // (`SimpleItemCost.java:60-61`), so a bad item is the error named.
    match kind {
        CostKind::SimpleItem => Ok(OwnedCost::Item {
            item: json_id(json, field)?,
            count: quantity_from_json(optional_integer(json, QUANTITY)?),
        }),
        CostKind::TagItem => Ok(OwnedCost::Tag {
            tag: json_id(json, field)?,
            count: quantity_from_json(optional_integer(json, QUANTITY)?),
        }),
        CostKind::ListItem => Ok(OwnedCost::Any {
            items: json_ids(json, field)?,
            count: quantity_from_json(optional_integer(json, QUANTITY)?),
        }),
    }
}

/// `ResearchCostEntry.readFromNBT`: the same three constructors, reading the
/// keys [`CostKind::nbt_keys`] names. The count has no default and no clamp here
/// (`SimpleItemCost.java:50`), so an absent or zero one refuses.
pub fn cost_from_nbt(type_id: &str, data: &Compound) -> Result<OwnedCost, ReadError> {
    let kind = cost_kind(type_id)?;
    let keys = kind.nbt_keys();
    match kind {
        CostKind::SimpleItem => {
            let item = nbt_id(data, keys[0])?;
            Ok(OwnedCost::Item {
                item,
                count: nbt_count(data, keys[1])?,
            })
        }
        CostKind::TagItem => {
            let tag = nbt_id(data, keys[0])?;
            Ok(OwnedCost::Tag {
                tag,
                count: nbt_count(data, keys[1])?,
            })
        }
        CostKind::ListItem => {
            // The per-item key ListItemCost writes in each record
            // (`ListItemCost.java:98`); it is also SimpleItemCost's one key.
            let item_key = CostKind::SimpleItem.nbt_keys()[0];
            let items = nbt::compounds(data, keys[0])
                .into_iter()
                .map(|item| nbt_id(item, item_key))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(OwnedCost::Any {
                items,
                count: nbt_count(data, keys[1])?,
            })
        }
    }
}

fn cost_kind(type_id: &str) -> Result<CostKind, ReadError> {
    CostKind::of(type_id).ok_or_else(|| {
        ReadError::UnknownKind(ApiError::UnknownKind {
            family: Family::Cost,
            tag: type_id.to_owned(),
        })
    })
}

// ---------------------------------------------------------------------------
// Requirements: four JSON readers, four NBT readers, one dispatch each.
// ---------------------------------------------------------------------------

/// `ResearchRequirementEntry.readFromJson`: the constructors behind
/// `BuildingResearchRequirement.java:92-99`,
/// `BuildingAlternatesResearchRequirement.java:86-94` and
/// `ResearchResearchRequirement.java:43-49`, selected by the entry's id.
///
/// For the two building forms Java reads the object's own `type` to set
/// `singleBuilding` (`BuildingResearchRequirement.java:98`) — the same string the
/// listener used to pick this entry (`ResearchListener.java:320`), so the two
/// ids cannot disagree here.
pub fn requirement_from_json(
    type_id: &str,
    json: &Map<String, Value>,
) -> Result<OwnedRequirement, ReadError> {
    let kind = requirement_kind(type_id)?;
    let fields = kind.json_fields();
    match kind {
        RequirementKind::Building => Ok(OwnedRequirement::Building {
            building: json_building(json, fields[0])?,
            level: integer(json, fields[1])?,
        }),
        RequirementKind::SingleBuilding => Ok(OwnedRequirement::SingleBuilding {
            building: json_building(json, fields[0])?,
            level: integer(json, fields[1])?,
        }),
        RequirementKind::AlternateBuilding => Ok(OwnedRequirement::AlternateBuilding {
            buildings: unique(json_buildings(json, fields[0])?),
            level: integer(json, fields[1])?,
        }),
        RequirementKind::Research => Ok(OwnedRequirement::Research {
            research: json_id(json, fields[0])?,
        }),
    }
}

/// `ResearchRequirementEntry.readFromNBT`: the same four, reading the keys
/// [`RequirementKind::nbt_keys`] names.
///
/// The building forms share one class; the payload's `requirement-type` decides
/// which one the object is (`BuildingResearchRequirement.java:71`), exactly as
/// Java reads it — including the writer's omission, which sends
/// `single-building` back as `building` (module doc).
pub fn requirement_from_nbt(type_id: &str, data: &Compound) -> Result<OwnedRequirement, ReadError> {
    let kind = requirement_kind(type_id)?;
    let keys = kind.nbt_keys();
    match kind {
        RequirementKind::Building | RequirementKind::SingleBuilding => {
            let building = nbt_building(data, keys[1])?;
            let level = nbt_integer(data, keys[2]);
            let single =
                nbt::text(data, keys[0]).as_deref() == Some(RequirementKind::SingleBuilding.id());
            Ok(if single {
                OwnedRequirement::SingleBuilding { building, level }
            } else {
                OwnedRequirement::Building { building, level }
            })
        }
        RequirementKind::AlternateBuilding => {
            let level = nbt_integer(data, keys[0]);
            let buildings = nbt::compounds(data, keys[1])
                .into_iter()
                .map(|entry| nbt_building(entry, keys[2]))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(OwnedRequirement::AlternateBuilding {
                buildings: unique(buildings),
                level,
            })
        }
        RequirementKind::Research => Ok(OwnedRequirement::Research {
            research: nbt_id(data, keys[0])?,
        }),
    }
}

fn requirement_kind(type_id: &str) -> Result<RequirementKind, ReadError> {
    RequirementKind::of(type_id).ok_or_else(|| {
        ReadError::UnknownKind(ApiError::UnknownKind {
            family: Family::Requirement,
            tag: type_id.to_owned(),
        })
    })
}

// ---------------------------------------------------------------------------
// JSON reads. `GsonHelper.getAsInt` requires a primitive that `isNumber()`
// (`convertToInt`), so a numeric string is refused, not parsed; a string where
// an id is expected is not stringified either.
// ---------------------------------------------------------------------------

fn text(json: &Map<String, Value>, field: &'static str) -> Result<String, ReadError> {
    match json.get(field) {
        None => Err(ReadError::Missing { field }),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(_) => Err(ReadError::WrongKind { field }),
    }
}

fn texts(json: &Map<String, Value>, field: &'static str) -> Result<Vec<String>, ReadError> {
    match json.get(field) {
        None => Err(ReadError::Missing { field }),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::String(text) => Ok(text.clone()),
                _ => Err(ReadError::WrongKind { field }),
            })
            .collect(),
        Some(_) => Err(ReadError::WrongKind { field }),
    }
}

fn integer(json: &Map<String, Value>, field: &'static str) -> Result<i32, ReadError> {
    match json.get(field) {
        None => Err(ReadError::Missing { field }),
        Some(value) => as_i32(value).ok_or(ReadError::WrongKind { field }),
    }
}

fn optional_integer(
    json: &Map<String, Value>,
    field: &'static str,
) -> Result<Option<i32>, ReadError> {
    match json.get(field) {
        None => Ok(None),
        Some(value) => as_i32(value)
            .map(Some)
            .ok_or(ReadError::WrongKind { field }),
    }
}

fn as_i32(value: &Value) -> Option<i32> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .and_then(|value| i32::try_from(value).ok())
            .or_else(|| number.as_f64().map(|value| value as i32)),
        _ => None,
    }
}

fn json_id(json: &Map<String, Value>, field: &'static str) -> Result<String, ReadError> {
    let text = text(json, field)?;
    resource_location(&text).ok_or(ReadError::BadId { field, text })
}

fn json_ids(json: &Map<String, Value>, field: &'static str) -> Result<Vec<String>, ReadError> {
    texts(json, field)?
        .into_iter()
        .map(|text| resource_location(&text).ok_or(ReadError::BadId { field, text }))
        .collect()
}

fn json_building(json: &Map<String, Value>, field: &'static str) -> Result<String, ReadError> {
    let text = text(json, field)?;
    building_id(field, &text)
}

fn json_buildings(
    json: &Map<String, Value>,
    field: &'static str,
) -> Result<Vec<String>, ReadError> {
    texts(json, field)?
        .into_iter()
        .map(|text| building_id(field, &text))
        .collect()
}

// ---------------------------------------------------------------------------
// NBT reads. `super::nbt` owns the three widths of a number and the list of
// compounds; this module adds only the string keys and the id rules.
//
// `CompoundTag.getInt`/`getString` are total: an absent key, or one holding
// another tag, reads as 0 or `""` (`BuildingResearchRequirement.java:71`,
// `:68`; `SimpleItemCost.java:50`). The reads below do the same; the id rule,
// not the read, refuses an empty id — as Java's `new ResourceLocation("")`
// throws.
// ---------------------------------------------------------------------------

fn nbt_integer(data: &Compound, field: &'static str) -> i32 {
    nbt::int(data, field).unwrap_or(0)
}

fn nbt_count(data: &Compound, field: &'static str) -> Result<u32, ReadError> {
    quantity_from_nbt(nbt::int(data, field)).map_err(ReadError::Count)
}

fn nbt_id(data: &Compound, field: &'static str) -> Result<String, ReadError> {
    let text = nbt::text(data, field).unwrap_or_default();
    resource_location(&text).ok_or(ReadError::BadId { field, text })
}

fn nbt_building(data: &Compound, field: &'static str) -> Result<String, ReadError> {
    building_id(field, &nbt::text(data, field).unwrap_or_default())
}

// ---------------------------------------------------------------------------
// Two id rules, both Java's.
// ---------------------------------------------------------------------------

/// `ResourceLocation.tryParse` on an id read from a file: a bare path takes the
/// vanilla namespace, an empty namespace or path and a second colon do not
/// parse.
fn resource_location(text: &str) -> Option<String> {
    let id = if text.contains(':') {
        Identifier::parse_namespaced(text)?
    } else {
        Identifier::parse(text).ok()?
    };
    if id.path().is_empty() {
        return None;
    }
    Some(id.to_string())
}

/// `parseFallbackBuildingKey` (`BuildingResearchRequirement.java:82-86`): the
/// id when it parses, and otherwise the same key in `minecolonies:`. Note that
/// Java's fallback is reached only for a key `ResourceLocation` refuses; a bare
/// `library` parses as `minecraft:library` and does **not** fall back.
fn building_id(field: &'static str, text: &str) -> Result<String, ReadError> {
    if let Some(id) = resource_location(text) {
        return Ok(id);
    }
    Identifier::from_parts(MOD_ID, text)
        .ok()
        .filter(|id| !id.path().is_empty())
        .map(|id| id.to_string())
        .ok_or(ReadError::BadId {
            field,
            text: text.to_owned(),
        })
}

/// A Java `HashSet` read in data order: the first occurrence of each id wins.
fn unique(ids: Vec<String>) -> Vec<String> {
    let mut unique: Vec<String> = Vec::with_capacity(ids.len());
    for id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    unique
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::Tag;

    fn object(text: &str) -> Map<String, Value> {
        mod_api::serde_json::from_str(text).expect("a literal in a test is valid JSON")
    }

    fn item(id: &str) -> Compound {
        Compound::from([("cost-item".into(), Tag::String(id.into()))])
    }

    fn building(name: &str) -> Compound {
        Compound::from([("building-name".into(), Tag::String(name.into()))])
    }

    /// Every one of the three costs reads on both paths — the ticket's "3 types"
    /// counted, not sampled.
    #[test]
    fn every_cost_kind_reads_on_both_paths() {
        for kind in CostKind::ALL {
            let json = match kind {
                CostKind::SimpleItem => object(r#"{"item":"minecraft:book","quantity":2}"#),
                CostKind::ListItem => object(r#"{"items":["minecraft:oak_log"],"quantity":2}"#),
                CostKind::TagItem => object(r#"{"tag":"minecraft:planks","quantity":2}"#),
            };
            let data = match kind {
                CostKind::SimpleItem => Compound::from([
                    ("cost-item".into(), Tag::String("minecraft:book".into())),
                    ("cost-count".into(), Tag::Int(2)),
                ]),
                CostKind::ListItem => Compound::from([
                    (
                        "cost-items".into(),
                        Tag::List(vec![Tag::Compound(item("minecraft:oak_log"))]),
                    ),
                    ("cost-count".into(), Tag::Int(2)),
                ]),
                CostKind::TagItem => Compound::from([
                    ("cost-tag".into(), Tag::String("minecraft:planks".into())),
                    ("cost-count".into(), Tag::Int(2)),
                ]),
            };
            let from_json = cost_from_json(kind.id(), &json).expect("the minimal object reads");
            let from_nbt = cost_from_nbt(kind.id(), &data).expect("the minimal compound reads");
            assert_eq!(
                from_json,
                from_nbt,
                "{} reads the same on both paths",
                kind.id()
            );
        }
    }

    /// `Math.max(getAsInt(json, "quantity", 1), 1)`: absent is 1, zero is 1
    /// (`SimpleItemCost.java:61`, `ListItemCost.java:71`, `TagItemCost.java:62`).
    #[test]
    fn a_json_quantity_defaults_to_one_and_clamps_zero() {
        let absent = object(r#"{"item":"minecraft:book"}"#);
        assert_eq!(
            cost_from_json("minecolonies:item_simple", &absent),
            Ok(OwnedCost::Item {
                item: "minecraft:book".into(),
                count: 1,
            })
        );
        let zero = object(r#"{"item":"minecraft:book","quantity":0}"#);
        assert_eq!(
            cost_from_json("minecolonies:item_simple", &zero),
            Ok(OwnedCost::Item {
                item: "minecraft:book".into(),
                count: 1,
            })
        );
        let text = object(r#"{"item":"minecraft:book","quantity":"7"}"#);
        assert_eq!(
            cost_from_json("minecolonies:item_simple", &text),
            Err(ReadError::WrongKind { field: QUANTITY }),
            "GsonHelper.getAsInt requires a number, not its string form (convertToInt)"
        );
    }

    /// The NBT count has no default and no clamp (`:50`), so absent or zero
    /// refuses instead of becoming one.
    #[test]
    fn an_nbt_quantity_must_be_positive() {
        let absent = Compound::from([("cost-item".into(), Tag::String("minecraft:book".into()))]);
        assert!(matches!(
            cost_from_nbt("minecolonies:item_simple", &absent),
            Err(ReadError::Count(ApiError::QuantityInvalid { found: 0 }))
        ));
        let zero = Compound::from([
            ("cost-item".into(), Tag::String("minecraft:book".into())),
            ("cost-count".into(), Tag::Int(0)),
        ]);
        assert!(matches!(
            cost_from_nbt("minecolonies:item_simple", &zero),
            Err(ReadError::Count(ApiError::QuantityInvalid { found: 0 }))
        ));
    }

    /// A list cost keeps the items, in order, and an alternate building is a set.
    #[test]
    fn list_costs_and_alternate_buildings_keep_their_entries() {
        let json = object(r#"{"items":["minecraft:oak_log","minecraft:spruce_log"],"quantity":4}"#);
        assert_eq!(
            cost_from_json("minecolonies:item_list", &json),
            Ok(OwnedCost::Any {
                items: vec!["minecraft:oak_log".into(), "minecraft:spruce_log".into()],
                count: 4,
            })
        );

        let alternates = object(concat!(
            r#"{"alternate-buildings":["minecolonies:barracks","#,
            r#""minecolonies:barrackstower","minecolonies:barracks"],"level":3}"#,
        ));
        assert_eq!(
            requirement_from_json("minecolonies:alternate-building", &alternates),
            Ok(OwnedRequirement::AlternateBuilding {
                buildings: vec![
                    "minecolonies:barracks".into(),
                    "minecolonies:barrackstower".into(),
                ],
                level: 3,
            }),
            "the duplicate is a HashSet collision in Java"
        );
    }

    /// Every one of the four requirements reads on both paths.
    #[test]
    fn every_requirement_kind_reads_on_both_paths() {
        for kind in RequirementKind::ALL {
            let json = match kind {
                RequirementKind::Building | RequirementKind::SingleBuilding => {
                    object(r#"{"building":"minecolonies:townhall","level":4}"#)
                }
                RequirementKind::AlternateBuilding => {
                    object(r#"{"alternate-buildings":["minecolonies:barracks"],"level":4}"#)
                }
                RequirementKind::Research => object(r#"{"research":"minecolonies:civilian/keen"}"#),
            };
            let data = match kind {
                RequirementKind::Building | RequirementKind::SingleBuilding => Compound::from([
                    (
                        "building-name".into(),
                        Tag::String("minecolonies:townhall".into()),
                    ),
                    ("building-lvl".into(), Tag::Int(4)),
                ]),
                RequirementKind::AlternateBuilding => Compound::from([
                    ("building-lvl".into(), Tag::Int(4)),
                    (
                        "building-list".into(),
                        Tag::List(vec![Tag::Compound(building("minecolonies:barracks"))]),
                    ),
                ]),
                RequirementKind::Research => Compound::from([(
                    "id".into(),
                    Tag::String("minecolonies:civilian/keen".into()),
                )]),
            };
            assert!(
                requirement_from_json(kind.id(), &json).is_ok(),
                "{} reads from JSON",
                kind.id()
            );
            assert!(
                requirement_from_nbt(kind.id(), &data).is_ok(),
                "{} reads from NBT",
                kind.id()
            );
        }
    }

    /// The two building forms are told apart by the object's `type` on the JSON
    /// path (the id that selected the entry) and by the payload's
    /// `requirement-type` on the NBT path.
    #[test]
    fn the_nbt_reader_loses_single_building_as_java_does() {
        let payload = Compound::from([
            (
                "building-name".into(),
                Tag::String("minecolonies:townhall".into()),
            ),
            ("building-lvl".into(), Tag::Int(5)),
        ]);
        assert_eq!(
            requirement_from_nbt("minecolonies:single-building", &payload),
            Ok(OwnedRequirement::Building {
                building: "minecolonies:townhall".into(),
                level: 5,
            }),
            "writeToNBT never writes requirement-type (BuildingResearchRequirement.java:147-151)"
        );

        let mut tagged = payload.clone();
        tagged.insert(
            "requirement-type".into(),
            Tag::String("minecolonies:single-building".into()),
        );
        assert_eq!(
            requirement_from_nbt("minecolonies:single-building", &tagged),
            Ok(OwnedRequirement::SingleBuilding {
                building: "minecolonies:townhall".into(),
                level: 5,
            })
        );

        let json = object(r#"{"building":"minecolonies:townhall","level":5}"#);
        assert_eq!(
            requirement_from_json("minecolonies:single-building", &json),
            Ok(OwnedRequirement::SingleBuilding {
                building: "minecolonies:townhall".into(),
                level: 5,
            })
        );
    }

    /// A bare building key is `minecraft:`'s, not `minecolonies:`'s: the
    /// fallback only catches keys `ResourceLocation` refuses
    /// (`BuildingResearchRequirement.java:82-86`).
    #[test]
    fn a_bare_building_id_takes_the_vanilla_namespace() {
        let json = object(r#"{"building":"library","level":2}"#);
        assert_eq!(
            requirement_from_json("minecolonies:building", &json),
            Ok(OwnedRequirement::Building {
                building: "minecraft:library".into(),
                level: 2,
            })
        );
        let bad = object(r#"{"building":"Not A Key","level":2}"#);
        assert!(matches!(
            requirement_from_json("minecolonies:building", &bad),
            Err(ReadError::BadId { .. })
        ));
    }

    /// `CompoundTag.getInt`/`getString` are total reads: an absent key — or one
    /// holding another tag — is 0/`""`, so a missing level is 0 and the id rule,
    /// not the read, refuses an empty id (`BuildingResearchRequirement.java:68-71`,
    /// `:76-79`; Java's `new ResourceLocation("")` then throws).
    #[test]
    fn an_nbt_key_reads_zero_or_empty_as_java_does() {
        let no_level = building("minecolonies:townhall");
        assert_eq!(
            requirement_from_nbt("minecolonies:building", &no_level),
            Ok(OwnedRequirement::Building {
                building: "minecolonies:townhall".into(),
                level: 0,
            })
        );

        let wrong_width = Compound::from([
            (
                "building-name".into(),
                Tag::String("minecolonies:townhall".into()),
            ),
            ("building-lvl".into(), Tag::String("4".into())),
        ]);
        assert_eq!(
            requirement_from_nbt("minecolonies:building", &wrong_width),
            Ok(OwnedRequirement::Building {
                building: "minecolonies:townhall".into(),
                level: 0,
            })
        );

        let no_name = Compound::from([("building-lvl".into(), Tag::Int(4))]);
        assert_eq!(
            requirement_from_nbt("minecolonies:building", &no_name),
            Err(ReadError::BadId {
                field: "building-name",
                text: String::new(),
            })
        );
    }

    /// A missing or mistyped field is named, and an unknown `type` is the
    /// registry's refusal.
    #[test]
    fn a_bad_entry_is_refused_by_name() {
        let missing = object(r#"{"item":"minecraft:book"}"#);
        assert_eq!(
            requirement_from_json("minecolonies:building", &missing),
            Err(ReadError::Missing { field: "building" })
        );
        let wrong = object(r#"{"building":3,"level":2}"#);
        assert_eq!(
            requirement_from_json("minecolonies:building", &wrong),
            Err(ReadError::WrongKind { field: "building" })
        );
        assert_eq!(
            requirement_from_json("minecolonies:nope", &object("{}")),
            Err(ReadError::UnknownKind(ApiError::UnknownKind {
                family: Family::Requirement,
                tag: "minecolonies:nope".into(),
            }))
        );
        assert!(matches!(
            cost_from_json("minecolonies:building", &object("{}")),
            Err(ReadError::UnknownKind(ApiError::UnknownKind {
                family: Family::Cost,
                ..
            }))
        ));
    }

    /// The labels are namespaced like every other refusal in the module.
    #[test]
    fn the_refusal_names_are_stable() {
        assert_eq!(
            ReadError::Missing { field: "item" }.name(),
            "minecolonies:research/missing-field"
        );
        assert_eq!(
            ReadError::BadId {
                field: "item",
                text: "x".into()
            }
            .name(),
            "minecolonies:research/bad-id"
        );
    }
}
