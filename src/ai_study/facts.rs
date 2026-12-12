//! What the student's pass reads, written as observations.
//!
//! Java reference: `core/entity/ai/workers/education/EntityAIStudy.java` (`:108-189`
//! for the pass), plus the classes it reads —
//! `colony/buildings/workerbuildings/BuildingLibrary.java` (`getRandomBookShelf`,
//! `:111-124`), `core/datalistener/StudyItemListener.java` (the data-pack record
//! `StudyItem(item, skillIncreaseChance, breakChance)`, `:52`), and
//! `api/util/InventoryUtils.java` for the two item-handler probes.
//!
//! **Why the base half is reused and the job half is not.** The citizen, its
//! inventory, its hut and the block map already exist in `crate::ai::facts`, and this
//! module reads them from there ([`WorldFacts`], [`Pos`]). What does not exist is the
//! trade half: `WorldFacts` carries a `JobFacts` enum with exactly two variants
//! (composter, builder) and that file is outside this module's write boundary, so the
//! student's facts live in [`StudyFacts`] and [`StudyScene`] *wraps* `WorldFacts`
//! instead of extending it. Nothing is copied: `StudyScene::facts` is the same
//! `WorldFacts` value a caller hands to `crate::ai::worker::JobAi`.
//!
//! **Absent is not false, and a draw is not a decision.** Every `*_draw`/`*_roll`
//! field below is a number Java obtained from `worker.getRandom()` or
//! `world.random`. The port never draws: a decision that cannot be replayed cannot be
//! tested, so the caller supplies the number and the field says which call it stands
//! for. `StudyItem::slot` is `Option<usize>` because Java's `-1` is "not found", which
//! is not slot zero.
//!
//! **The item list is a registry, so it is data.** `StudyItemListener` loads
//! `study_items/*.json` into a `HashMap<ResourceLocation, StudyItem>`
//! (`:92-107`) and `getAllStudyItems().values()` is the order the pass sees
//! (`EntityAIStudy.java:124`). A `HashMap` iteration order is not a contract, so
//! [`StudyFacts::items`] is the caller's observed order — the port does not invent
//! one.

use mod_api::{Compound, Tag};

use crate::ai::facts::{Pos, WorldFacts};
use crate::ai::worker::Memory;

use super::state::StudyRefusal;
use super::{Effect, ONE_IN_X_CHANCE, StudyStack};

/// One registered study item, as the pass reads it.
///
/// Java reference: the record `StudyItem(Item item, int skillIncreaseChance, int
/// breakChance)` (`StudyItemListener.java:52`); the two percentages are clamped to
/// `0..=100` when the JSON is read (`:120`). The three inventory fields are the
/// answers of the probes the pass makes:
///
/// | Field | Java |
/// | --- | --- |
/// | `slot` | `InventoryUtils.findFirstSlotInProviderNotEmptyWith(worker, …)` (`EntityAIStudy.java:131`) |
/// | `in_building` | `InventoryUtils.findFirstSlotInProviderWith(building, item) > -1` (`:146`) |
/// | `max_stack` | `item.getDefaultInstance().getMaxStackSize()` (`:154`) |
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyItem {
    /// The item registry id (`BuiltInRegistries.ITEM.get`, `:101`): `book`,
    /// `paper`, a mod's `tome`. Used for the hand and the `ITEM_USED;id` statistic
    /// (`EntityAIStudy.java:179`).
    pub id: String,
    /// `skill_increase_chance`, a percentage clamped to `0..=100`
    /// (`StudyItemListener.java:102`, `:120`). Zero is legal in data, and Java
    /// divides by it (`:171`) — see [`StudyItem::skill_chance`].
    pub skill_increase_chance: u32,
    /// `break_chance`, a percentage clamped to `0..=100`
    /// (`StudyItemListener.java:103`, `:120`).
    pub break_chance: u32,
    /// The worker-inventory slot holding one, `None` for Java's `-1`
    /// (`EntityAIStudy.java:131`).
    pub slot: Option<usize>,
    /// The library holds one (`EntityAIStudy.java:146`).
    pub in_building: bool,
    /// `getMaxStackSize()` of a fresh stack (`EntityAIStudy.java:154`).
    pub max_stack: u32,
}

impl StudyItem {
    /// A registered item that nobody holds, in no rack, with the vanilla stack size.
    pub fn new(id: &str, skill_increase_chance: u32, break_chance: u32) -> StudyItem {
        StudyItem {
            id: id.to_string(),
            skill_increase_chance,
            break_chance,
            slot: None,
            in_building: false,
            max_stack: 64,
        }
    }

    /// The same item, held in `slot` (`EntityAIStudy.java:131`).
    pub fn held(mut self, slot: usize) -> StudyItem {
        self.slot = Some(slot);
        self
    }

    /// The same item, present in the library's racks (`EntityAIStudy.java:146`).
    pub fn stored(mut self) -> StudyItem {
        self.in_building = true;
        self
    }

    /// The chance the pass hands `tryLevelUpIntelligence`
    /// (`EntityAIStudy.java:171`): `ONE_IN_X_CHANCE * (10D / skillIncreaseChance)`.
    ///
    /// **The division is floating, and a zero passes through.** Java's `10D` makes
    /// `10.0 / 0` answer `Infinity`, which
    /// `CitizenSkillHandler.tryLevelUpIntelligence` then compares as
    /// `nextDouble() * Infinity < 1` → false, so the roll always succeeds — a data
    /// pack with `skill_increase_chance: 0` means "always level up", not "never".
    /// The port copies that: `f64::INFINITY`, never a panic.
    pub fn skill_chance(&self) -> f64 {
        ONE_IN_X_CHANCE.value as f64 * (10.0 / self.skill_increase_chance as f64)
    }
}

/// `EntityAIStudy`'s own readings (`:108-189`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyFacts {
    /// `building.getRandomBookShelf()` (`:114`).
    ///
    /// **This is never `null`**, which is why there is no "no bookshelf" refusal:
    /// `BuildingLibrary.getRandomBookShelf` answers the hut's own position when the
    /// bookcase list is empty or the drawn shelf is no longer a bookshelf
    /// (`BuildingLibrary.java:111-124`). A library built without a bookcase
    /// therefore makes its student study at the door.
    pub book_shelf: Pos,
    /// `walkToSafePos(studyPos)`'s answer (`:117`): the navigation result, which the
    /// caller reports because the port has no pathfinder. `walkToSafePos` is
    /// `walkToPos(worker, pos, 4, true)` (`AbstractEntityAIBasic.java:830-832`), so
    /// the reach is 4 and the destination is checked for safety.
    pub at_book_shelf: bool,
    /// `StudyItemListener.getAllStudyItems().values()` (`:124`): every registered
    /// study item, in the caller's observed order, each carrying its two inventory
    /// probes.
    pub items: Vec<StudyItem>,
    /// **Not a Java call.** `world.random.nextInt(availableItems.size())` (`:167`):
    /// which held item this pass uses.
    pub item_draw: usize,
    /// **Not a Java call.** `world.random.nextInt(100)` (`:176`): the break roll,
    /// `0..=99`. The comparison is `<=` in Java, so zero breaks a zero-chance item.
    pub break_roll: u32,
}

impl Default for StudyFacts {
    /// A library with no shelf list (so the shelf *is* the hut), no registered study
    /// item, no arrival reported, and both rolls at zero.
    fn default() -> StudyFacts {
        StudyFacts {
            book_shelf: Pos::new(0, 64, 0),
            at_book_shelf: false,
            items: Vec::new(),
            item_draw: 0,
            break_roll: 0,
        }
    }
}

impl StudyFacts {
    /// The student's facts read off `world`: the shelf is the library hut's
    /// position, and arrival is measured against it.
    ///
    /// `BuildingLibrary.getRandomBookShelf` (`BuildingLibrary.java:111-124`)
    /// answers the hut's own position when the bookcase list is empty or the
    /// drawn shelf is no longer a bookshelf, so the shelf falls back to
    /// `world.building.position` — never the origin by default. Arrival is
    /// `walkToSafePos`'s reach (`AbstractEntityAIBasic.java:830-832`):
    /// `walkToPos(worker, pos, 4, true)`, the inclusive euclidean test
    /// [`Pos::is_within_reach`] makes, same form as
    /// `crate::ai_work_10::facts::arrived`.
    ///
    /// A hut that was never reported sits at the defaults of both
    /// `BuildingFacts` and `WorkerFacts` (`(0, 64, 0)` in `crate::ai::facts`):
    /// absent is not arrived, so that coincidence does not claim the student
    /// is already at the shelf.
    pub fn from_world(world: &WorldFacts) -> StudyFacts {
        let book_shelf = world.building.position;
        let unreported = book_shelf == Pos::new(0, 64, 0) && world.worker.at == Pos::new(0, 64, 0);
        StudyFacts {
            book_shelf,
            at_book_shelf: !unreported && world.worker.at.is_within_reach(book_shelf, 4),
            ..StudyFacts::default()
        }
    }

    /// The items the student holds, in the order the caller reported them — Java's
    /// `availableItemKeys` (`EntityAIStudy.java:126-136`).
    pub fn available(&self) -> Vec<&StudyItem> {
        self.items
            .iter()
            .filter(|item| item.slot.is_some())
            .collect()
    }

    /// The item the draw uses (`EntityAIStudy.java:167`), `None` when the student
    /// holds none.
    ///
    /// Java draws `nextInt(availableItems.size())`, so it can only answer an index
    /// inside the held list; the port wraps a stale draw with `%` rather than
    /// panicking on it.
    pub fn chosen(&self) -> Option<&StudyItem> {
        let available = self.available();
        if available.is_empty() {
            return None;
        }
        available.get(self.item_draw % available.len()).copied()
    }

    /// The first registered item the library holds (`EntityAIStudy.java:146-150`),
    /// `None` when no rack has one.
    pub fn in_building_item(&self) -> Option<&StudyItem> {
        self.items.iter().find(|item| item.in_building)
    }

    /// One stack per registered item, of its own maximum size — Java's
    /// `itemsToRequest` (`EntityAIStudy.java:152-157`).
    pub fn request_stacks(&self) -> Vec<StudyStack> {
        self.items
            .iter()
            .map(|item| StudyStack {
                item: item.id.clone(),
                count: item.max_stack,
            })
            .collect()
    }

    /// The `count` of the `StackList` request (`EntityAIStudy.java:153-158`), the
    /// highest of
    /// `max(1, breakChance / 10 > 0 ? breakChance : 1)` over every registered item.
    ///
    /// Java's expression is not `breakChance / 10`: the division only decides *whether*
    /// to use the raw percentage, so a `break_chance` of 20 asks for **20**, not 2.
    /// A `break_chance` of 9 asks for 1, because `9 / 10` is zero.
    pub fn request_amount(&self) -> u32 {
        self.items.iter().fold(1, |amount, item| {
            let wanted = if item.break_chance / 10 > 0 {
                item.break_chance
            } else {
                1
            };
            amount.max(wanted)
        })
    }
}

/// What the student remembers between two ticks — **not** a fact about the world.
///
/// Java keeps `studyPos` (`EntityAIStudy.java:59`) and `walkDelay` (`:64`) on the AI
/// object. `delay` and `hasDelayed` are the base class's and are reused from
/// [`Memory`] in [`StudyMemory::base`], because `setDelay` and `hasNotDelayed` are
/// the same two fields for every trade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StudyMemory {
    /// `AbstractEntityAIBasic.delay` and `.hasDelayed` (`:121`, `:126`).
    pub base: Memory,
    /// `studyPos` (`EntityAIStudy.java:59`): the shelf this pass walks to, `None`
    /// after a pass (`:184`) and before the first one.
    pub study_pos: Option<Pos>,
    /// `walkDelay` (`EntityAIStudy.java:64`): game ticks spent walking to the shelf,
    /// raised by `TICKS_SECOND` per attempt (`:119`) and reset on arrival or when the
    /// budget runs out (`:122`).
    pub walk_delay: i32,
}

/// The version of the compound [`StudyMemory::to_compound`] writes.
const STUDY_MEMORY_VERSION: i32 = 1;

/// The version key of the study-memory compound.
const KEY_STUDY_MEMORY_VERSION: &str = "version";

impl StudyMemory {
    /// The student's memory in a compound: a `version` key, then one field
    /// per Java name (`studyPos`, `walkDelay`: `EntityAIStudy.java:59` and
    /// `:64`). `studyPos` is written only when it is `Some`, as a position
    /// ([`crate::hut::position`]); absent reads back `None`.
    ///
    /// **`base` is not written.** The shared scene already carries the same
    /// [`Memory`] and `crate::wire_tick::citizen` persists it under
    /// `KEY_MEMORY`: writing it here too would create two truths that
    /// diverge. A decoded memory therefore restarts with
    /// `base: Memory::default()`, for the caller to fill from the shared
    /// memory — exactly as `ServiceMemory` does.
    pub fn to_compound(&self) -> Compound {
        let mut data = Compound::from([
            (
                KEY_STUDY_MEMORY_VERSION.into(),
                Tag::Int(STUDY_MEMORY_VERSION),
            ),
            ("walkDelay".into(), Tag::Int(self.walk_delay)),
        ]);
        if let Some(pos) = self.study_pos {
            data.insert(
                "studyPos".into(),
                crate::hut::position([pos.x, pos.y, pos.z]),
            );
        }
        data
    }

    /// The student's memory read back from a [`StudyMemory::to_compound`]
    /// compound, field by field and tolerant: a missing key or a tag of the
    /// wrong type leaves its field at the default and keeps the others — an
    /// empty compound (a citizen from before this codec) reads as the
    /// defaults, never as a refusal. `base` restarts at
    /// [`Memory::default()`]: it is not in the compound (see
    /// [`StudyMemory::to_compound`]).
    ///
    /// `None` only when the compound carries a readable `version` this
    /// codec cannot read (≠ 1). A version of the wrong tag counts as an
    /// absent version, like every other field.
    pub fn from_compound(data: &Compound) -> Option<StudyMemory> {
        if let Some(version) = study_int(data, KEY_STUDY_MEMORY_VERSION) {
            if version != STUDY_MEMORY_VERSION {
                return None;
            }
        }
        let defaults = StudyMemory::default();
        Some(StudyMemory {
            base: Memory::default(),
            study_pos: study_position(data, "studyPos"),
            walk_delay: study_int(data, "walkDelay").unwrap_or(defaults.walk_delay),
        })
    }
}

/// An integer read back from the compound, in whichever width it was
/// written, as `CompoundTag.getInt` accepts all of them; any other tag is
/// unreadable (`None`), never a panic.
fn study_int(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// A position read back from the compound ([`crate::hut::position_in`]):
/// absent or unreadable, `None` — no guessed position.
fn study_position(data: &Compound, key: &str) -> Option<Pos> {
    crate::hut::position_in(data, key).map(|[x, y, z]| Pos::new(x, y, z))
}

/// The whole scene one student decision reads: the base facts, the job facts, the
/// AI's memory, and the two channels out.
///
/// [`WorldFacts`] is *the same value* the `crate::ai` tables take — nothing is copied
/// out of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StudyScene {
    /// The citizen, its inventory, its hut and its blocks (`crate::ai::facts`).
    pub facts: WorldFacts,
    /// The student's own observations.
    pub job: StudyFacts,
    /// What the AI remembers between ticks.
    pub memory: StudyMemory,
    /// The last refusal, cleared at the top of every tick.
    pub refusal: Option<StudyRefusal>,
    /// What the pass asks the caller to do, cleared at the top of every tick. Not a
    /// fact and not a memory: an order, which the caller either carries out or drops.
    pub effects: Vec<Effect>,
}

impl StudyScene {
    /// A scene on `facts` with an empty memory and `job`, the student's facts.
    pub fn new(facts: WorldFacts, job: StudyFacts) -> StudyScene {
        StudyScene {
            facts,
            job,
            memory: StudyMemory::default(),
            refusal: None,
            effects: Vec::new(),
        }
    }

    /// Record why this tick cannot go further. Last one wins, as in
    /// `crate::ai::worker::Scene::refuse`.
    pub fn refuse(&mut self, refusal: StudyRefusal) {
        self.refusal = Some(refusal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chosen_item_comes_from_the_held_list_and_stale_draws_wrap() {
        // `EntityAIStudy.java:167` draws inside `availableItems.size()`.
        let facts = StudyFacts {
            items: vec![
                StudyItem::new("paper", 10, 5),
                StudyItem::new("book", 10, 5).held(3),
                StudyItem::new("tome", 10, 5).held(7),
            ],
            item_draw: 2,
            ..StudyFacts::default()
        };
        assert_eq!(facts.available().len(), 2);
        assert_eq!(facts.chosen().map(|item| item.id.as_str()), Some("book"));
        let stale = StudyFacts {
            item_draw: 5,
            ..facts
        };
        // `nextInt(2)` can only answer 0 or 1; 5 wraps to 1 instead of panicking.
        assert_eq!(stale.chosen().map(|item| item.id.as_str()), Some("tome"));
        assert!(StudyFacts::default().chosen().is_none());
    }

    #[test]
    fn the_first_stored_item_is_the_one_the_student_fetches() {
        // `EntityAIStudy.java:144-150`: the first `bSlot > -1` wins and the pass
        // returns `GATHERING_REQUIRED_MATERIALS`.
        let facts = StudyFacts {
            items: vec![
                StudyItem::new("paper", 10, 5),
                StudyItem::new("book", 10, 5).stored(),
                StudyItem::new("tome", 10, 5).stored(),
            ],
            ..StudyFacts::default()
        };
        assert_eq!(
            facts.in_building_item().map(|item| item.id.as_str()),
            Some("book")
        );
        assert!(StudyFacts::default().in_building_item().is_none());
    }

    #[test]
    fn the_request_amount_uses_the_raw_break_chance_only_from_ten_up() {
        // `:153-158`: `breakChance() / 10 > 0 ? breakChance : 1`.
        let one = StudyFacts {
            items: vec![
                StudyItem::new("paper", 10, 5),
                StudyItem::new("book", 10, 9),
            ],
            ..StudyFacts::default()
        };
        assert_eq!(one.request_amount(), 1, "5/10 and 9/10 are zero");
        let ten = StudyFacts {
            items: vec![StudyItem::new("book", 10, 10)],
            ..StudyFacts::default()
        };
        assert_eq!(ten.request_amount(), 10, "the raw percentage, not 1");
        let hundreds = StudyFacts {
            items: vec![
                StudyItem::new("book", 10, 10),
                StudyItem::new("tome", 10, 100),
            ],
            ..StudyFacts::default()
        };
        assert_eq!(hundreds.request_amount(), 100, "the maximum wins");
        assert_eq!(StudyFacts::default().request_amount(), 1, "no item at all");
    }

    #[test]
    fn the_request_asks_one_max_stack_of_every_registered_item() {
        // `:152-157`: `new ItemStack(item, getMaxStackSize())` for every item.
        let facts = StudyFacts {
            items: vec![
                StudyItem::new("book", 10, 5),
                StudyItem::new("tome", 10, 5).held(2),
            ],
            ..StudyFacts::default()
        };
        assert_eq!(
            facts.request_stacks(),
            vec![
                StudyStack {
                    item: "book".to_string(),
                    count: 64
                },
                StudyStack {
                    item: "tome".to_string(),
                    count: 64
                },
            ],
            "held or not, every registered item is requested"
        );
    }

    #[test]
    fn the_skill_chance_is_eight_times_ten_over_the_percentage() {
        // `:171`: `ONE_IN_X_CHANCE * (10D / skillIncreaseChance())`.
        assert_eq!(StudyItem::new("book", 10, 0).skill_chance(), 8.0);
        assert_eq!(StudyItem::new("book", 20, 0).skill_chance(), 4.0);
        assert_eq!(StudyItem::new("book", 40, 0).skill_chance(), 2.0);
        // `10D / 0` is `Infinity` in Java, and `nextDouble() * Infinity < 1` is false:
        // a zero chance always levels up. Rust's f64 division agrees.
        assert!(StudyItem::new("book", 0, 0).skill_chance().is_infinite());
    }

    #[test]
    fn the_default_shelf_is_the_hut_and_the_default_scene_has_no_order() {
        // `BuildingLibrary.java:113-116`: an empty bookcase list answers the hut's
        // position, so the default shelf is `WorldFacts::new()`'s building position.
        let default = StudyFacts::default();
        assert_eq!(default.book_shelf, WorldFacts::new().building.position);
        // No world reported an arrival: absent is not arrived.
        assert!(!default.at_book_shelf);
        assert_eq!(default.break_roll, 0);
        let scene = StudyScene::default();
        assert!(scene.effects.is_empty());
        assert!(scene.refusal.is_none());
    }

    #[test]
    fn study_memory_round_trips_through_its_compound() {
        let memory = StudyMemory {
            base: Memory::default(),
            study_pos: Some(Pos::new(3, 64, -5)),
            walk_delay: 40,
        };
        assert_eq!(
            StudyMemory::from_compound(&memory.to_compound()),
            Some(memory),
        );
    }

    #[test]
    fn study_memory_does_not_encode_the_shared_base() {
        // `base` is already persisted by the shared scene under `KEY_MEMORY`
        // (`crate::wire_tick::citizen`): writing it here would make two
        // truths. A non-default `base` therefore does not survive the
        // round trip — it reads back as `Memory::default()` — while the
        // student's own fields do.
        let mut memory = StudyMemory::default();
        memory.base.delay = 123;
        memory.study_pos = Some(Pos::new(3, 64, -5));
        memory.walk_delay = 20;
        let data = memory.to_compound();
        assert!(data.get(&"base".into()).is_none());
        let decoded = StudyMemory::from_compound(&data).expect("the written compound reads back");
        assert_eq!(decoded.base, Memory::default());
        assert_eq!(decoded.study_pos, Some(Pos::new(3, 64, -5)));
        assert_eq!(decoded.walk_delay, 20);
    }

    #[test]
    fn the_default_study_memory_reads_back_as_the_default() {
        let memory = StudyMemory::default();
        let data = memory.to_compound();
        assert!(
            data.get(&"studyPos".into()).is_none(),
            "a `None` study position is not written"
        );
        assert_eq!(StudyMemory::from_compound(&data), Some(memory));
    }

    #[test]
    fn study_memory_reads_an_empty_compound_as_the_defaults() {
        assert_eq!(
            StudyMemory::from_compound(&Compound::new()),
            Some(StudyMemory::default()),
        );
    }

    #[test]
    fn a_study_memory_from_an_unknown_version_is_not_readable() {
        // The only `None`: a readable version this codec cannot read.
        let data = Compound::from([("version".into(), Tag::Int(2))]);
        assert_eq!(StudyMemory::from_compound(&data), None);
    }

    #[test]
    fn a_version_of_the_wrong_tag_reads_as_an_absent_version() {
        let data = Compound::from([
            ("version".into(), Tag::String("one".into())),
            ("walkDelay".into(), Tag::Int(20)),
        ]);
        let decoded =
            StudyMemory::from_compound(&data).expect("an unreadable version is tolerated");
        assert_eq!(decoded.walk_delay, 20);
        assert_eq!(decoded.study_pos, None);
    }

    #[test]
    fn a_field_of_the_wrong_tag_keeps_its_default_and_the_others_survive() {
        let data = Compound::from([
            ("version".into(), Tag::Int(1)),
            ("studyPos".into(), crate::hut::position([3, 64, -5])),
            ("walkDelay".into(), Tag::String("soon".into())),
        ]);
        let decoded = StudyMemory::from_compound(&data).expect("one bad field refuses nothing");
        assert_eq!(decoded.study_pos, Some(Pos::new(3, 64, -5)));
        assert_eq!(decoded.walk_delay, 0, "the unreadable field is the default");
    }
}
