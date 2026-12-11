//! What a guard hut's entity filter **contains**: which registry names the
//! guards are told to ignore — or, read the other way, to hunt.
//!
//! Java reference: `core/colony/buildings/modules/EntityListModule.java`
//! (129 lines) behind `api/colony/buildings/modules/IEntityListModule.java`,
//! and the one producer that builds one, `GUARD_ENTITY_LIST`
//! (`core/colony/buildings/modules/BuildingModules.java:58-60`), whose module
//! four kinds carry (`BarracksTower`, `GateHouse`, `GuardTower`, `Stable` —
//! `modules.rs:339`, `:357`, `:360`, `:380` in this port). The catalogue
//! already carried the key (`modules.rs:168`); this file is the content that
//! key pointed at and nothing held — `AssignFilterableEntity`
//! (`src/network/buildings.rs:180`) was a message with no recipient, because
//! the list it adds to or removes from existed nowhere.
//!
//! | Java | Here |
//! | --- | --- |
//! | `addEntity` (`:83-87`) | [`EntityList::add`] |
//! | `isEntityInList` (`:90-93`) | [`EntityList::is_entity_in_list`] |
//! | `removeEntity` (`:96-100`) | [`EntityList::remove`] |
//! | `getList` (`:103-106`) | [`EntityList::entities`] |
//! | `getListIdentifier` (`:109-112`) / `getId` (`:125-128`) | [`EntityList::id`] |
//! | `serializeNBT` (`:72-80`) / `deserializeNBT` (`:53-70`) | [`EntityList::to_compound`] / [`EntityList::restore`] |
//! | `serializeToView` (`:115-122`) | MANQUANT §3 below |
//!
//! **The list is a set, and Java says so.** `mobsAllowed` is a `HashSet`
//! (`:35`): adding what is already there changes nothing, and a save that
//! lists an entry twice reads back with it once, because the reader adds
//! each entry to the set (`:66`). A [`std::collections::BTreeSet`] is the
//! same set with a deterministic order — Java's hash order is not a rule
//! anyone may rely on, and a sorted save is the only order a test here can
//! assert twice.
//!
//! **The two refusals here that are this port's own** are the same choice
//! [`super::item_list`] makes: Java's `Set.add` skips a duplicate in
//! silence and `Set.remove` answers `false` for an absent entry, the port
//! refuses both by name ([`Refusal::Duplicate`], [`Refusal::NotInList`]) and
//! leaves the list untouched — a refusal a caller can log, never a silent
//! no-op. The wrong-kind refusal is the port's too, where Java's getters
//! answer an empty list or throw.
//!
//! **The one producer Java builds.** `GUARD_ENTITY_LIST` is built with
//! `HOSTILE_LIST` (`BuildingModules.java:59`), which is `"hostiles"`
//! (`AbstractBuildingGuards.java:152`): the list identifier and the producer
//! key (`"guard_entity_list"`, `modules.rs:168`) are two different strings
//! Java keeps apart — the key is what a building saves the module under
//! (`AbstractBuilding.java:385-393`), the identifier is what the module's
//! own reader descends under when a save nests it (`:55-58`).
//!
//! # MANQUANT
//!
//! 1. **The registry is the caller's.** Java drops an entry the entity
//!    registry does not know (`ForgeRegistries.ENTITY_TYPES.containsKey`,
//!    `:64`). This port has no living entity registry to ask — the same gap
//!    `colony_buildings/MANQUANT.md` §10.3 records for `MobKind` — so
//!    [`EntityList::restore`] takes `known`, the caller's `containsKey`
//!    (`known: impl Fn(&str) -> bool`, the form
//!    `colony_buildings::rules::research_gate` already uses). An entry
//!    `known` refuses is **dropped**, as Java drops it; it is not a refusal.
//! 2. **No `markDirty`.** Java marks the building dirty on `addEntity` and
//!    `removeEntity` (`:86`, `:99`). An `EntityList` here is a pure value
//!    with no building behind it (the same §4 as `item_list`), so there is
//!    nothing to dirty: a caller saves through [`EntityList::to_compound`]
//!    when it wants the write.
//! 3. **`serializeToView` is not ported.** Java writes the size, then each
//!    registry id, to a `FriendlyByteBuf` (`:115-122`) for
//!    `EntityListModuleView` (`BuildingModules.java:60`); this crate's
//!    convention is a `Compound` (item_list §3), and [`EntityList::to_compound`]
//!    carries the same entries. The view and its GUI are another layer's
//!    ticket (`behaviour/MANQUANT.md` §12).
//! 4. **The message is not wired.** `AssignFilterableEntity`
//!    (`src/network/buildings.rs:183`) already carries `assign`, `entity`
//!    and the module `id` Java reads (`AssignFilterableEntityMessage.java:74-83`),
//!    and Java's handler dispatches to `getModule(id)` when it is an
//!    `EntityListModule` (`:86-95`). The recipient now exists — this type,
//!    found as `Family::EntityList` in a `colony_modules::Container` under
//!    the key `"guard_entity_list"` — but the dispatch lives in
//!    `network/buildings.rs`, outside this ticket's perimeter.

use std::collections::BTreeSet;

use mod_api::{Compound, Tag};

use crate::colony_buildings::expedition_log::MobKind;

/// `TAG_MOBLIST` (`EntityListModule.java:30`): the key `serializeNBT` puts
/// the list under (`:79`) and `deserializeNBT` reads it back from (`:60`).
/// The exact string, not a port spelling of it.
pub const TAG_MOBLIST: &str = "newmoblist";

/// `HOSTILE_LIST` (`AbstractBuildingGuards.java:152`): the list identifier
/// the one producer hands the constructor (`BuildingModules.java:59`).
pub const HOSTILE_LIST: &str = "hostiles";

/// One guard hut's entity filter: its identifier, and the registry names
/// it currently holds.
///
/// Java's two fields (`EntityListModule.java:35-40`): the `mobsAllowed`
/// set and the `id` the constructor takes (`:46-50`). The port keeps the
/// same two and no third: there is no dirty flag, because there is no
/// building behind the value (MANQUANT §2).
#[derive(Clone, Debug)]
pub struct EntityList {
    id: String,
    entities: BTreeSet<MobKind>,
}

impl EntityList {
    /// `new EntityListModule(id)` (`:46-50`): an identifier, and an empty
    /// set — the shape the guard producer's constructor call takes.
    pub fn new(id: &str) -> EntityList {
        EntityList {
            id: id.to_owned(),
            entities: BTreeSet::new(),
        }
    }

    /// The `guard_entity_list` module as Java builds it
    /// (`BuildingModules.java:58-60`): `new EntityListModule(HOSTILE_LIST)`,
    /// starting empty — no default mob is written into the filter.
    pub fn guard() -> EntityList {
        EntityList::new(HOSTILE_LIST)
    }

    /// The list's identifier (`getListIdentifier` `:109-112`, `getId`
    /// `:125-128` — Java answers the same string from both). Not the
    /// producer key: see the module doc.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What the list holds now, sorted (`getList`, `:103-106`). Java hands
    /// back a copy of its hash set; the port hands back references in the
    /// set's own order, which is sorted here (module doc).
    pub fn entities(&self) -> Vec<&MobKind> {
        self.entities.iter().collect()
    }

    /// How many entries the list holds.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Whether the list holds nothing.
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// `isEntityInList` (`:90-93`): Java's `Set.contains`.
    pub fn is_entity_in_list(&self, entity: &MobKind) -> bool {
        self.entities.contains(entity)
    }

    /// `addEntity` (`:83-87`): Java adds to the set (`:85`), so a name
    /// already held changes nothing.
    ///
    /// Java then marks dirty and returns silently; here a duplicate is
    /// [`Refusal::Duplicate`], named, and the list is left untouched — the
    /// refusal, not the add, is this port's own (module doc).
    pub fn add(&mut self, entity: MobKind) -> Result<(), Refusal> {
        if self.entities.contains(&entity) {
            return Err(Refusal::Duplicate { entity });
        }
        self.entities.insert(entity);
        Ok(())
    }

    /// `removeEntity` (`:96-100`): Java removes from the set (`:98`).
    ///
    /// Removing a name the list does not hold is
    /// [`Refusal::NotInList`] here, where Java's `remove` merely answers
    /// `false` and the set is kept anyway.
    pub fn remove(&mut self, entity: &MobKind) -> Result<(), Refusal> {
        if !self.entities.remove(entity) {
            return Err(Refusal::NotInList {
                entity: entity.clone(),
            });
        }
        Ok(())
    }

    /// `serializeNBT` (`:72-80`): one string per entry
    /// (`StringTag.valueOf(mob.toString())`, `:77`), gathered into one list
    /// under [`TAG_MOBLIST`] (`:79`), in the set's order — sorted here, hash
    /// order in Java (module doc).
    pub fn to_compound(&self) -> Compound {
        Compound::from([(
            TAG_MOBLIST.into(),
            Tag::List(
                self.entities
                    .iter()
                    .map(|entity| Tag::String(entity.as_str().into()))
                    .collect(),
            ),
        )])
    }

    /// `deserializeNBT` (`:53-70`), on a list that already has its
    /// identifier: Java replaces the contents, never the identifier.
    ///
    /// A compound that carries this list under its own id is descended
    /// into first (`:55-58`); an absent [`TAG_MOBLIST`] reads as an empty
    /// list (`getList` on a missing key, `:60`). An entry that is not a
    /// string, or a name [`MobKind`] cannot parse, is
    /// [`Refusal::WrongKind`] under [`TAG_MOBLIST`] — **the port's own**,
    /// where Java's `new ResourceLocation(...)` throws (`:63`) and the
    /// reader never says why.
    ///
    /// An entry `known` refuses is **dropped**, exactly the
    /// `ForgeRegistries.ENTITY_TYPES.containsKey` test of `:64`
    /// (MANQUANT §1): a name the registry does not know is not an error,
    /// it is gone. Duplicates in the file collapse into the set, as the
    /// `HashSet.add` loop (`:66`) collapses them.
    pub fn restore(
        &mut self,
        data: &Compound,
        known: impl Fn(&str) -> bool,
    ) -> Result<(), Refusal> {
        // `getCompound(id)` on a non-compound answers an empty compound
        // in Java, and the read then finds nothing — mirrored, not
        // fallen back to the outer compound (`:55-58`, as in `item_list`).
        let source = match data.get(&self.id.as_str().into()) {
            Some(Tag::Compound(inner)) => inner.clone(),
            Some(_) => Compound::new(),
            None => data.clone(),
        };
        let mut entities: BTreeSet<MobKind> = BTreeSet::new();
        if let Some(list) = source.get(&TAG_MOBLIST.into()) {
            let Tag::List(entries) = list else {
                return Err(Refusal::WrongKind { key: TAG_MOBLIST });
            };
            for entry in entries {
                let Tag::String(raw) = entry else {
                    return Err(Refusal::WrongKind { key: TAG_MOBLIST });
                };
                let name = raw.to_string_lossy();
                let Some(mob) = MobKind::new(&name) else {
                    return Err(Refusal::WrongKind { key: TAG_MOBLIST });
                };
                if known(mob.as_str()) {
                    entities.insert(mob);
                }
            }
        }
        self.entities = entities;
        Ok(())
    }

    /// A list built and read back in one step: [`new`](Self::new) under
    /// `id`, then [`restore`](Self::restore) with the caller's `known`.
    /// Reading a save does not invent contents beyond what the save holds
    /// and `known` accepts.
    pub fn from_compound(
        id: &str,
        data: &Compound,
        known: impl Fn(&str) -> bool,
    ) -> Result<EntityList, Refusal> {
        let mut list = EntityList::new(id);
        list.restore(data, known)?;
        Ok(list)
    }
}

/// Why building or reading a list was refused, named — the same form as
/// [`super::item_list::Refusal`]: a namespaced [`Refusal::name`], a
/// `Display` that is the name, and `std::error::Error`. The duplicate and
/// the missing name are this port's own (Java refuses neither — the set
/// absorbs both); the wrong kind is the port's, where Java answers an
/// empty list or throws. An unknown-but-well-formed name is **not** a
/// refusal: it is dropped at the read (`:64`, MANQUANT §1).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this list's own refusal set, closed on purpose
pub enum Refusal {
    /// The list already holds that name: `addEntity`'s set absorbing the
    /// duplicate (`EntityListModule.java:85`), refused by name here
    /// instead of absorbed in silence.
    Duplicate { entity: MobKind },
    /// The list does not hold that name: `Set.remove` answering `false`
    /// (`EntityListModule.java:98`), named here.
    NotInList { entity: MobKind },
    /// A present [`TAG_MOBLIST`] holding the wrong kind, or an entry
    /// inside it that is not a readable registry name. **The port's own**:
    /// Java's getters answer an empty list here, or throw.
    WrongKind { key: &'static str },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry
    /// so it can never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Duplicate { .. } => "building.behaviour.entity_list.refusal.duplicate",
            Self::NotInList { .. } => "building.behaviour.entity_list.refusal.not_in_list",
            Self::WrongKind { .. } => "building.behaviour.entity_list.refusal.wrong_kind",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::Kind;
    use crate::building::behaviour::modules::{has, module};

    fn mob(name: &str) -> MobKind {
        MobKind::new(name).expect("a literal registry name in a test")
    }

    fn names(list: &EntityList) -> Vec<&str> {
        list.entities().iter().map(|held| held.as_str()).collect()
    }

    /// The caller's `containsKey` for these tests: the registry the test
    /// pretends Java has — zombie and blaze are in it, nothing else is.
    fn known(name: &str) -> bool {
        matches!(name, "minecraft:zombie" | "minecraft:blaze")
    }

    fn saved(entries: &[&str]) -> Compound {
        Compound::from([(
            TAG_MOBLIST.into(),
            Tag::List(
                entries
                    .iter()
                    .map(|entry| Tag::String((*entry).into()))
                    .collect(),
            ),
        )])
    }

    #[test]
    fn the_guard_list_is_named_hostiles_and_starts_empty() {
        // `new EntityListModule(HOSTILE_LIST)` (BuildingModules.java:59),
        // HOSTILE_LIST = "hostiles" (AbstractBuildingGuards.java:152).
        let list = EntityList::guard();
        assert_eq!(list.id(), HOSTILE_LIST);
        assert_eq!(list.id(), "hostiles");
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert_eq!(TAG_MOBLIST, "newmoblist", "EntityListModule.java:30");
    }

    #[test]
    fn add_is_and_remove_hold_the_set() {
        let mut list = EntityList::guard();
        list.add(mob("minecraft:zombie")).unwrap();
        list.add(mob("minecraft:blaze")).unwrap();
        assert!(list.is_entity_in_list(&mob("minecraft:zombie")));
        assert!(list.is_entity_in_list(&mob("minecraft:blaze")));
        assert!(!list.is_entity_in_list(&mob("minecraft:cow")));
        assert_eq!(
            names(&list),
            ["minecraft:blaze", "minecraft:zombie"],
            "the set, sorted"
        );
        list.remove(&mob("minecraft:zombie")).unwrap();
        assert!(!list.is_entity_in_list(&mob("minecraft:zombie")));
        assert_eq!(names(&list), ["minecraft:blaze"]);
    }

    #[test]
    fn adding_a_duplicate_is_refused_by_name_and_changes_nothing() {
        let mut list = EntityList::guard();
        list.add(mob("minecraft:zombie")).unwrap();
        let refusal = list.add(mob("minecraft:zombie")).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::Duplicate {
                entity: mob("minecraft:zombie")
            }
        );
        assert_eq!(
            refusal.name(),
            "building.behaviour.entity_list.refusal.duplicate"
        );
        assert_eq!(refusal.to_string(), refusal.name());
        assert_eq!(names(&list), ["minecraft:zombie"], "untouched");
    }

    #[test]
    fn removing_an_absent_name_is_refused_by_name_and_changes_nothing() {
        let mut list = EntityList::guard();
        list.add(mob("minecraft:zombie")).unwrap();
        let refusal = list.remove(&mob("minecraft:cow")).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::NotInList {
                entity: mob("minecraft:cow")
            }
        );
        assert_eq!(
            refusal.name(),
            "building.behaviour.entity_list.refusal.not_in_list"
        );
        assert_eq!(refusal.to_string(), refusal.name());
        assert_eq!(names(&list), ["minecraft:zombie"], "untouched");
    }

    #[test]
    fn the_save_carries_the_exact_java_tag_and_round_trips() {
        let mut list = EntityList::guard();
        list.add(mob("minecraft:zombie")).unwrap();
        list.add(mob("minecraft:blaze")).unwrap();
        let data = list.to_compound();

        let Some(Tag::List(entries)) = data.get(&TAG_MOBLIST.into()) else {
            panic!("the list is saved under the exact tag `newmoblist`");
        };
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], Tag::String("minecraft:blaze".into()));
        assert_eq!(entries[1], Tag::String("minecraft:zombie".into()));

        let read = EntityList::from_compound(HOSTILE_LIST, &data, known).unwrap();
        assert_eq!(read.id(), "hostiles");
        assert_eq!(names(&read), ["minecraft:blaze", "minecraft:zombie"]);
    }

    #[test]
    fn reading_descends_under_the_list_id_when_present() {
        // `deserializeNBT` (:55-58): a compound already carrying the list
        // under its id (`hostiles`) is entered before `newmoblist` is read.
        let data = Compound::from([(
            "hostiles".into(),
            Tag::Compound(saved(&["minecraft:zombie"])),
        )]);
        let read = EntityList::from_compound(HOSTILE_LIST, &data, known).unwrap();
        assert_eq!(names(&read), ["minecraft:zombie"]);
    }

    #[test]
    fn an_unknown_entry_is_dropped_at_the_read_not_refused() {
        // `ForgeRegistries.ENTITY_TYPES.containsKey` (:64): a well-formed
        // name the registry does not know is gone, and the read succeeds.
        // The duplicate zombie collapses into the set, as `:66` collapses it.
        let data = saved(&[
            "minecraft:zombie",
            "minecraft:totally_unknown_mob",
            "minecraft:zombie",
            "minecraft:blaze",
        ]);
        let read = EntityList::from_compound(HOSTILE_LIST, &data, known).unwrap();
        assert_eq!(names(&read), ["minecraft:blaze", "minecraft:zombie"]);
    }

    #[test]
    fn an_absent_tag_reads_as_an_empty_list() {
        let mut list = EntityList::guard();
        list.add(mob("minecraft:zombie")).unwrap();
        list.restore(&Compound::new(), known).unwrap();
        assert!(
            list.is_empty(),
            "an absent `newmoblist` reads as empty (`:60`)"
        );
        assert_eq!(list.id(), HOSTILE_LIST, "the identifier survives a restore");
    }

    #[test]
    fn a_wrong_kind_save_is_refused_under_the_java_tag() {
        let data = Compound::from([(TAG_MOBLIST.into(), Tag::Int(3))]);
        let refusal = EntityList::from_compound(HOSTILE_LIST, &data, known).unwrap_err();
        assert_eq!(refusal, Refusal::WrongKind { key: TAG_MOBLIST });
        assert_eq!(
            refusal.name(),
            "building.behaviour.entity_list.refusal.wrong_kind"
        );
        assert_eq!(refusal.to_string(), refusal.name());

        let data = Compound::from([(TAG_MOBLIST.into(), Tag::List(vec![Tag::Int(1)]))]);
        let refusal = EntityList::from_compound(HOSTILE_LIST, &data, known).unwrap_err();
        assert_eq!(
            refusal,
            Refusal::WrongKind { key: TAG_MOBLIST },
            "a non-string entry"
        );
    }

    #[test]
    fn the_four_huts_that_carry_the_key_find_this_module() {
        // modules.rs:339, :357, :360, :380 — BarracksTower, GateHouse,
        // GuardTower, Stable each carry `guard_entity_list`, the one
        // producer of EntityListModule (BuildingModules.java:58-60).
        for kind in [
            Kind::BarracksTower,
            Kind::GateHouse,
            Kind::GuardTower,
            Kind::Stable,
        ] {
            assert!(has(kind, "guard_entity_list"), "{kind} carries the key");
            let producer = module("guard_entity_list").expect("the producer is declared");
            assert_eq!(
                producer.class, "EntityListModule",
                "{kind}: same module class"
            );
        }
        assert!(
            !has(Kind::Builder, "guard_entity_list"),
            "a hut Java does not give the filter does not find it either"
        );
    }

    #[test]
    fn the_list_registers_in_a_container_under_the_guard_key() {
        use crate::colony_modules::container::{Container, Family, ModuleRef};

        // The recipient `AssignFilterableEntity` was missing: the module
        // Java's handler looks up by family (IEntityListModule,
        // container.rs:47) and by its producer key.
        let list = EntityList::guard();
        assert_eq!(list.key(), "guard_entity_list", "modules.rs:168");
        assert_eq!(list.family(), Family::EntityList);

        let mut modules = Container::new(Family::Any);
        modules.register(list).unwrap();
        assert_eq!(
            modules.first(Family::EntityList).map(|held| held.id()),
            Some(HOSTILE_LIST),
            "the first EntityList module is the guard filter"
        );
        assert_eq!(
            modules.by_key("guard_entity_list").map(|held| held.id()),
            Ok(HOSTILE_LIST)
        );
    }

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::Duplicate {
                entity: mob("minecraft:zombie"),
            },
            Refusal::NotInList {
                entity: mob("minecraft:zombie"),
            },
            Refusal::WrongKind { key: TAG_MOBLIST },
        ];
        for (index, refusal) in all.iter().enumerate() {
            assert!(refusal.name().contains(".refusal."), "{refusal:?}");
            assert_eq!(refusal.to_string(), refusal.name());
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
        }
    }
}
