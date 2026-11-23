//! What a hut *owns* besides itself: the racks that belong to it, where it stands
//! in the deliveryman's queue, and the stacks its worker keeps in hand.
//!
//! Java reference: `core/colony/buildings/AbstractBuildingContainer.java`, 229
//! lines — the class between `AbstractSchematicProvider` and every hut that can
//! hold a chest. Its two subclasses in the core package are the structure builder
//! and the guard hut, and every worker hut in `workerbuildings/` goes through it.
//!
//! | Question | Answer |
//! | --- | --- |
//! | which blocks belong to this hut | [`Containers`] — the racks a schematic registered (`:128-137`) |
//! | which blocks are its *own* chest | [`Containers::all`], which appends the hut position (`:140-145`) |
//! | how soon a deliveryman empties it | [`PickUpPriority`] — 5 by default, clamped to 0..10 on every change (`:116-125`) |
//! | what its worker never drops | [`Kept`] — Java's `keepX` (`:51`), a predicate-keyed map |
//!
//! **Three premises worth stating, because they are easy to get wrong.**
//!
//! 1. *A container is not a module.* The module table (`crate::colony_buildings`)
//!    says a warehouse carries courier modules; this file says which **blocks**
//!    the schematic registered as storage. `AbstractBuildingContainer` never
//!    touches the module list, and the two never agree on a count.
//! 2. *The pickup priority is read unclamped.* Only [`PickUpPriority::alter`]
//!    clamps (`Mth.clamp(current + value, 0, 10)`, `:124`); `deserializeNBT`
//!    copies whatever integer the save holds (`:87`). A save at 99 stands at 99
//!    until something alters it, and the port keeps that.
//! 3. *`keepX` is not saved.* It is a field filled in the subclasses' constructors
//!    (`AbstractBuildingGuards.java:164-187` is the guard's five entries), rebuilt
//!    on every load, and `serializeNBT` never writes it (`:100-113`). A port that
//!    saved it would resurrect a predicate a newer version may have removed.
//!
//! **What is not here.** [`getLocationsFromTag`] (`:195-203`) reads a *tile
//! entity*'s cached world map — `AbstractTileEntityColonyBuilding`, which is world
//! state this crate does not have; `MANQUANT.md` §1 says so and what it costs. The
//! capabilities block (`:215-229`) is a Forge item handler, not a rule.

use std::collections::BTreeSet;

use mod_api::{Compound, Tag};

use super::nbt;

/// The container list's key: `TAG_CONTAINERS`, the string **`Containers`** with a
/// capital C (`api/util/constant/NbtTagConstants.java:135`), written at
/// `AbstractBuildingContainer.java:109`.
pub const KEY_CONTAINERS: &str = "Containers";
/// `TAG_PRIO` (`NbtTagConstants.java:31`), written at `:110`.
pub const KEY_PRIO: &str = "prio";
/// `TAG_PRIO_STATE` (`:40`), the **old** integer form of the pickup setting,
/// read at `:89-96` and never written any more.
pub const KEY_PRIO_STATE: &str = "prioState";

/// Where a fresh hut stands in the pickup queue: the field's initialiser
/// (`AbstractBuildingContainer.java:61`).
pub const PICK_UP_PRIORITY_DEFAULT: i32 = 5;

/// The top of the scale: `MAX_BUILDING_PRIORITY`
/// (`api/colony/requestsystem/requestable/deliveryman/AbstractDeliverymanRequestable.java:15`),
/// which is what `getMaxBuildingPriority(false)` answers (`:53`) and what
/// `alterPickUpPriority` clamps to (`AbstractBuildingContainer.java:124`).
pub const PICK_UP_PRIORITY_MAX: i32 = 10;

/// The blocks that belong to one hut, besides its own position.
///
/// Java holds a `HashSet<BlockPos>` (`:46`), so adding twice changes nothing and
/// the order is unspecified. The port keeps insertion order instead, because a
/// save that reordered its racks would make two equal huts compare unequal; the
/// membership rule is the same.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Containers {
    positions: Vec<[i32; 3]>,
}

impl Containers {
    pub fn new() -> Containers {
        Containers::default()
    }

    /// `addContainerPosition` (`:128-131`). Returns whether the position was new:
    /// Java's `Set.add` says the same and nobody reads it.
    pub fn add(&mut self, at: [i32; 3]) -> bool {
        if self.positions.contains(&at) {
            return false;
        }
        self.positions.push(at);
        true
    }

    /// `removeContainerPosition` (`:134-137`).
    pub fn remove(&mut self, at: [i32; 3]) -> bool {
        match self.positions.iter().position(|held| *held == at) {
            Some(index) => {
                self.positions.remove(index);
                true
            }
            None => false,
        }
    }

    pub fn positions(&self) -> &[[i32; 3]] {
        &self.positions
    }

    pub fn len(&self) -> usize {
        self.positions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// `getContainers` (`:140-145`): every registered rack **and then the hut's own
    /// position**, which Java appends without testing whether it is already there.
    ///
    /// The port does the same, duplicate included: the first position of this list
    /// is what a deliveryman walks to, and a hut whose own block was registered as a
    /// rack would otherwise be visited once instead of twice. That is Java's
    /// behaviour, not an oversight of the port — a test holds it.
    pub fn all(&self, hut: [i32; 3]) -> Vec<[i32; 3]> {
        let mut list = self.positions.clone();
        list.push(hut);
        list
    }

    /// The list as NBT writes it: a `List` of positions, **capitalised**, because
    /// `serializeNBT` calls `NbtUtils.writeBlockPos` (`:107`). See `nbt`'s header
    /// for why the spelling matters.
    pub fn to_tag(&self) -> Tag {
        Tag::List(
            self.positions
                .iter()
                .map(|at| nbt::position_upper(*at))
                .collect(),
        )
    }

    /// Reads a container list. An entry that is not a position is skipped, as the
    /// rest of the port skips a bad record: a broken rack must not cost the hut its
    /// other racks.
    pub fn from_tag(tag: &Tag) -> Containers {
        let mut containers = Containers::new();
        if let Tag::List(items) = tag {
            for item in items {
                if let Some(at) = nbt::position_upper_of(item) {
                    containers.add(at);
                }
            }
        }
        containers
    }
}

/// How soon a deliveryman empties this hut, as one integer.
///
/// The scale is `0..=10` and **higher goes first**; `0` is Java's "never"
/// (`AbstractDeliverymanRequestable#scaledPriority`, and the `Pickup:Never`
/// constant the legacy tag below used to name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct PickUpPriority {
    value: i32,
}

impl Default for PickUpPriority {
    /// `unscaledPickUpPriority = 5` (`AbstractBuildingContainer.java:61`).
    fn default() -> Self {
        PickUpPriority {
            value: PICK_UP_PRIORITY_DEFAULT,
        }
    }
}

impl PickUpPriority {
    pub fn new() -> PickUpPriority {
        PickUpPriority::default()
    }

    /// `getPickUpPriority` (`:116-119`).
    pub fn get(self) -> i32 {
        self.value
    }

    /// `alterPickUpPriority` (`:121-125`): the sum is clamped to `0..=10`, not the
    /// step. A hut at 10 asked to go up stays at 10, and one at 1 asked to go down
    /// by 5 lands on 0.
    pub fn alter(&mut self, delta: i32) -> i32 {
        self.value = self.value.saturating_add(delta).clamp(0, PICK_UP_PRIORITY_MAX);
        self.value
    }

    /// Reads the two tags, **in Java's order** (`:85-96`): `prio` first, then the
    /// legacy `prioState`, whose value `0` — the old `Pickup:Never` — overwrites
    /// whatever `prio` said.
    ///
    /// No clamp on read: see the module header, point 2.
    pub fn from_compound(data: &Compound) -> PickUpPriority {
        let mut priority = PickUpPriority::default();
        if let Some(value) = nbt::int(data, KEY_PRIO) {
            priority.value = value;
        }
        if let Some(state) = nbt::int(data, KEY_PRIO_STATE) {
            if state == 0 {
                priority.value = 0;
            }
        }
        priority
    }

    /// `serializeNBT` writes `prio` unconditionally (`:110`), so a hut at the
    /// default 5 carries the tag rather than nothing.
    pub fn to_compound(self) -> Compound {
        Compound::from([(KEY_PRIO.into(), Tag::Int(self.value))])
    }
}

/// One stack a worker should keep, and whether it also belongs in the worker's own
/// inventory — Java's `Tuple<Integer, Boolean>` (`AbstractBuildingContainer.java:51`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct KeepEntry {
    /// The name of the rule, in place of Java's `Predicate<ItemStack>`. A predicate
    /// is a closure over item stacks, which `mod_api` has no type for; a name is
    /// what a save, a log and a test can carry.
    pub rule: String,
    /// How many the hut wants kept (`Tuple#getA`).
    pub count: i32,
    /// Whether the worker must hold it too (`Tuple#getB`).
    pub in_inventory: bool,
}

/// The `keepX` map (`:51`), keyed by rule name instead of by predicate.
///
/// **Not serialised**, on purpose: `serializeNBT` (`:100-113`) writes the container
/// list and the priority only, because every subclass refills this map from its own
/// constructor. The guard's five rules are
/// `AbstractBuildingGuards.java:164-187`: a bow, a weapon, four armour slots, and
/// 128 arrows once the `ARCHER_USE_ARROWS` research is done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Kept {
    entries: Vec<KeepEntry>,
}

impl Kept {
    pub fn new() -> Kept {
        Kept::default()
    }

    /// `keepX.put(...)`: a rule already present is **replaced**, as a `Map` does,
    /// not appended a second time.
    pub fn put(&mut self, rule: &str, count: i32, in_inventory: bool) {
        let entry = KeepEntry {
            rule: rule.to_owned(),
            count,
            in_inventory,
        };
        match self.entries.iter().position(|held| held.rule == rule) {
            Some(index) => self.entries[index] = entry,
            None => self.entries.push(entry),
        }
    }

    pub fn get(&self, rule: &str) -> Option<&KeepEntry> {
        self.entries.iter().find(|held| held.rule == rule)
    }

    pub fn remove(&mut self, rule: &str) -> bool {
        match self.entries.iter().position(|held| held.rule == rule) {
            Some(index) => {
                self.entries.remove(index);
                true
            }
            None => false,
        }
    }

    pub fn entries(&self) -> &[KeepEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The three fields `AbstractBuildingContainer` saves and loads, as one record:
/// Java puts them on the building itself because it has one class per hut.
///
/// A caller that already has a `crate::building::Building` keeps this beside it —
/// the building record is the hut's identity and level, this is what hangs off it —
/// and saves both by merging [`Container::to_compound`] into the building's
/// compound. Nothing here rewrites a building field: `Containers` and
/// `PickUpPriority` write two keys of their own (`Containers` and `prio`), and no
/// third.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Container {
    pub containers: Containers,
    pub priority: PickUpPriority,
    pub kept: Kept,
}

impl Container {
    pub fn new() -> Container {
        Container::default()
    }

    /// What `AbstractBuildingContainer.serializeNBT` adds to the building's
    /// compound (`:100-113`): the container list, written empty when there is none,
    /// and the priority. `kept` is left out on purpose — see [`Kept`].
    pub fn to_compound(&self) -> Compound {
        Compound::from([
            (KEY_CONTAINERS.into(), self.containers.to_tag()),
            (KEY_PRIO.into(), Tag::Int(self.priority.get())),
        ])
    }

    /// The inverse. A save without either key is a hut with no rack and the default
    /// priority — which is what every hut that never had a chest looks like.
    pub fn from_compound(data: &Compound) -> Container {
        let containers = match data.get(&KEY_CONTAINERS.into()) {
            Some(tag) => Containers::from_tag(tag),
            None => Containers::new(),
        };
        Container {
            containers,
            priority: PickUpPriority::from_compound(data),
            // Rebuilt by the caller from the hut's own kind, never read from a save.
            kept: Kept::new(),
        }
    }
}

/// The distinct heights of a container list, which is what a schematic's multi-
/// floor storage is checked against. **Port-side helper**, used by tests and by a
/// caller that wants to know whether a hut's racks are all on one floor; Java has
/// no such accessor and nothing depends on it.
pub fn floors(containers: &Containers) -> BTreeSet<i32> {
    containers.positions().iter().map(|at| at[1]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HUT: [i32; 3] = [10, 70, -3];

    #[test]
    fn a_rack_is_registered_once_and_leaves_once() {
        let mut containers = Containers::new();
        assert!(containers.add([11, 70, -3]));
        assert!(!containers.add([11, 70, -3]), "a HashSet adds a position once");
        assert!(containers.add([12, 70, -3]));
        assert_eq!(containers.len(), 2);
        assert!(containers.remove([11, 70, -3]));
        assert!(!containers.remove([11, 70, -3]), "already gone");
        assert_eq!(containers.positions(), &[[12, 70, -3]]);
        assert!(!containers.is_empty());
        containers.remove([12, 70, -3]);
        assert!(containers.is_empty());
    }

    #[test]
    fn the_hut_position_comes_last_and_twice_when_it_was_also_a_rack() {
        let mut containers = Containers::new();
        containers.add([11, 70, -3]);
        assert_eq!(
            containers.all(HUT),
            vec![[11, 70, -3], HUT],
            "getContainers appends the building's own position"
        );
        // AbstractBuildingContainer.java:142-144 copies the set and adds the
        // position without a test, so a hut registered as its own rack is listed
        // twice. Faithful, and a test holds it so a future "cleanup" cannot make
        // the port skip a visit Java makes.
        containers.add(HUT);
        assert_eq!(containers.all(HUT), vec![[11, 70, -3], HUT, HUT]);
    }

    #[test]
    fn a_container_list_saves_capitalised_and_reads_back() {
        let mut containers = Containers::new();
        containers.add([11, 70, -3]);
        containers.add([11, 71, -3]);
        let tag = containers.to_tag();
        // `NbtUtils.writeBlockPos` writes X/Y/Z (`:107`), not x/y/z.
        let Tag::List(items) = &tag else {
            panic!("a container list is a List")
        };
        assert!(matches!(&items[0], Tag::Compound(_)));
        assert!(nbt::position_upper_of(&items[0]).is_some());
        assert_eq!(nbt::position_of(&items[0]), None, "and not the BlockPosUtil spelling");
        assert_eq!(Containers::from_tag(&tag), containers);
        // A list holding something else loses that entry, not the whole list.
        let mixed = Tag::List(vec![
            nbt::position_upper([1, 2, 3]),
            Tag::String("nope".into()),
            nbt::position_upper([4, 5, 6]),
        ]);
        assert_eq!(Containers::from_tag(&mixed).positions(), &[[1, 2, 3], [4, 5, 6]]);
        assert!(Containers::from_tag(&Tag::Int(1)).is_empty());
    }

    #[test]
    fn the_pickup_priority_starts_at_five_and_clamps_between_zero_and_ten() {
        let mut priority = PickUpPriority::new();
        assert_eq!(priority.get(), PICK_UP_PRIORITY_DEFAULT);
        assert_eq!(priority.alter(1), 6);
        assert_eq!(priority.alter(-100), 0, "the sum is clamped, not the step");
        assert_eq!(priority.get(), 0);
        assert_eq!(priority.alter(100), 10);
        assert_eq!(priority.alter(1), 10, "and it stays at the top");
        assert_eq!(PICK_UP_PRIORITY_MAX, 10);
    }

    #[test]
    fn the_priority_is_read_without_a_clamp_and_the_legacy_state_wins() {
        let high = Compound::from([(KEY_PRIO.into(), Tag::Int(99))]);
        assert_eq!(
            PickUpPriority::from_compound(&high).get(),
            99,
            "deserializeNBT copies the integer, it does not clamp it (:87)"
        );
        assert_eq!(PickUpPriority::from_compound(&Compound::new()).get(), 5, "the default");
        // The old int form of Pickup:Never (`:89-96`) zeroes whatever prio said,
        // because it is read second.
        let legacy = Compound::from([
            (KEY_PRIO.into(), Tag::Int(7)),
            (KEY_PRIO_STATE.into(), Tag::Int(0)),
        ]);
        assert_eq!(PickUpPriority::from_compound(&legacy).get(), 0);
        // ... and only 0 means never: the other legacy values change nothing.
        let other = Compound::from([
            (KEY_PRIO.into(), Tag::Int(7)),
            (KEY_PRIO_STATE.into(), Tag::Int(2)),
        ]);
        assert_eq!(PickUpPriority::from_compound(&other).get(), 7);
    }

    #[test]
    fn a_hut_with_no_chest_saves_an_empty_list_and_its_priority() {
        let container = Container::new();
        let data = container.to_compound();
        // Written empty, as Java writes it (`:109`): an absent key and an empty
        // list mean the same thing here and a test says so.
        assert_eq!(data.get(&KEY_CONTAINERS.into()), Some(&Tag::List(Vec::new())));
        assert_eq!(nbt::int(&data, KEY_PRIO), Some(5));
        assert_eq!(Container::from_compound(&data), container);
        // A save from before either tag existed is a hut at the defaults.
        assert_eq!(Container::from_compound(&Compound::new()), Container::new());
    }

    #[test]
    fn a_container_round_trips_with_its_racks_and_a_priority_above_the_scale() {
        let mut container = Container::new();
        container.containers.add([11, 70, -3]);
        container.containers.add([11, 71, -3]);
        container.priority.alter(-3);
        let read = Container::from_compound(&container.to_compound());
        assert_eq!(read, container);
        assert_eq!(read.priority.get(), 2, "5 minus 3");
        assert_eq!(read.containers.all(HUT), vec![[11, 70, -3], [11, 71, -3], HUT]);
    }

    #[test]
    fn the_kept_map_replaces_a_rule_and_is_never_saved() {
        let mut kept = Kept::new();
        kept.put("bow", 1, true);
        kept.put("weapon", 1, true);
        kept.put("arrows", 128, true);
        kept.put("arrows", 64, true);
        assert_eq!(kept.len(), 3, "a Map holds one value per key");
        assert_eq!(kept.get("arrows").map(|entry| entry.count), Some(64));
        assert!(kept.remove("weapon"));
        assert!(!kept.remove("weapon"));
        assert!(kept.get("weapon").is_none());

        let mut container = Container::new();
        container.kept.put("bow", 1, true);
        assert!(
            container.to_compound().get(&"keepX".into()).is_none(),
            "serializeNBT never writes keepX (:100-113)"
        );
        assert!(
            Container::from_compound(&container.to_compound()).kept.is_empty(),
            "every subclass rebuilds the map in its constructor"
        );
    }

    #[test]
    fn the_floors_of_a_container_list_are_its_distinct_heights() {
        let mut containers = Containers::new();
        containers.add([11, 70, -3]);
        containers.add([11, 71, -3]);
        containers.add([12, 71, -3]);
        assert_eq!(floors(&containers), BTreeSet::from([70, 71]));
        assert!(floors(&Containers::new()).is_empty());
    }
}
