//! The hut block's block entity: the initial saved compound, and the reads a
//! command or a click does on the way back.
//!
//! The state lives in the **saved compound** of the block entity, never in a
//! `BlockEntityPartState`: a wasm mod cannot declare a state without a codec
//! (`docs/modding/src/concepts/parts/block-entity-types.md:95-97`), and the
//! compound already survives with the chunk, with no Wire depth limit.
//!
//! **Two of the seven keys are optional, and that is what keeps an old save
//! readable.** A hut is placed with the five keys of [`initial_data`]; the two
//! that link it to a colony ([`KEY_COLONY`], [`KEY_MAIN`]) are written later, by
//! whoever knows the colony — nothing in this slice does (`src/wiring.rs` says
//! where the record lives). A hut without them reads as a hut that belongs to no
//! colony, which is exactly what a hut placed before the link existed is.

use mod_api::{
    BlockEntityEvent, BlockEntityPart, BlockEntityTicksEvent, BlockPart, Compound, Host, LevelSide,
    ModContainer, Tag,
};

use crate::building::behaviour::{module, modules_of};
use crate::jobs::Job;

/// The block, by full registry name. **Never bare**: a bare name in
/// `.blocks(&[...])` is qualified with the **mod id** (`ported_minecolonies`),
/// not with a declared namespace (`crates/horizon-mod-vocab/src/parts/owned_namespaces.rs:14-19`),
/// and would name a block that does not exist. The same name is what
/// `Host::block_key` takes.
pub const BLOCK_ID: &str = "minecolonies:blockhutbuilder";
/// The blocks whose block entity this type carries: every hut with a worker
/// module whose job `JobAi::for_job` already ticks, and the town hall. **Full registry names.** A bare name in
/// [`mod_api::BlockEntityTypeBuilder::blocks`] is qualified with the **mod id**
/// (`ported_minecolonies`), not with the declared namespace
/// (`crates/horizon-mod-vocab/src/block/block_entity_type.rs:135-139`), and would
/// name a block that does not exist; [`crate::blocks::kind_of`] reads either
/// spelling, which is why [`job_of_block`] and [`blueprint_of`] take the bare one
/// in tests.
///
/// The first twelve entries keep their historical order: `src/hire.rs:357`
/// reads `BLOCK_IDS[11]` to reach the town hall, and that file is outside this
/// ticket. The huts whose job ticks since then follow, alphabetically.
pub const BLOCK_IDS: [&str; 48] = [
    "minecolonies:blockhutalchemist",
    "minecolonies:blockhutbaker",
    "minecolonies:blockhutblacksmith",
    "minecolonies:blockhutbuilder",
    "minecolonies:blockhutcomposter",
    "minecolonies:blockhutcook",
    "minecolonies:blockhutdeliveryman",
    "minecolonies:blockhutfarmer",
    "minecolonies:blockhutfisherman",
    "minecolonies:blockhutflorist",
    "minecolonies:blockhutswineherder",
    "minecolonies:blockhuttownhall",
    "minecolonies:blockhutarchery",
    "minecolonies:blockhutbarrackstower",
    "minecolonies:blockhutbeekeeper",
    "minecolonies:blockhutchickenherder",
    "minecolonies:blockhutcombatacademy",
    "minecolonies:blockhutconcretemixer",
    "minecolonies:blockhutcowboy",
    "minecolonies:blockhutcrusher",
    "minecolonies:blockhutdyer",
    "minecolonies:blockhutenchanter",
    "minecolonies:blockhutfletcher",
    "minecolonies:blockhutgatehouse",
    "minecolonies:blockhutglassblower",
    "minecolonies:blockhutgraveyard",
    "minecolonies:blockhutguardtower",
    "minecolonies:blockhuthospital",
    "minecolonies:blockhutkitchen",
    "minecolonies:blockhutlibrary",
    "minecolonies:blockhutlumberjack",
    "minecolonies:blockhutmechanic",
    "minecolonies:blockhutminer",
    "minecolonies:blockhutnetherworker",
    "minecolonies:blockhutplantation",
    "minecolonies:blockhutrabbithutch",
    "minecolonies:blockhutsawmill",
    "minecolonies:blockhutschool",
    "minecolonies:blockhutshepherd",
    "minecolonies:blockhutsifter",
    "minecolonies:blockhutsmeltery",
    "minecolonies:blockhutstable",
    "minecolonies:blockhutstonemason",
    "minecolonies:blockhutstonesmeltery",
    "minecolonies:blockhutuniversity",
    "minecolonies:blockhutwarehouse",
    "minecolonies:mediumquarry",
    "minecolonies:simplequarry",
];
/// The block entity type, by full registry name: the namespace this package
/// declares in `horizon-mod.toml`.
pub const TYPE_ID: &str = "minecolonies:hut";

/// The menu a hut's container shows. A **vanilla** menu on purpose: the grid
/// table `MOD_MENUS` gives it a stock screen on every Horizon client
/// (`crates/horizon-client-render/src/chunk/block_entity.rs:119-131`), while a
/// content menu type with no `native_screen` is closed again by the client
/// (`crates/horizon-client/src/game/network/remote/mod.rs:9833-9846`).
pub const MENU_ID: &str = "minecraft:generic_3x3";
/// The slot count `MENU_ID` shows. `native_containers` drops the menu when a
/// container's slot count and the menu's differ
/// (`crates/horizon-client/src/game/native_hooks/shared.rs:2832-2834`).
pub const SLOTS: usize = 9;

pub const KEY_STYLE: &str = "style";
pub const KEY_MIRROR: &str = "mirror";
pub const KEY_BLUEPRINT: &str = "blueprint";
pub const KEY_LEVEL: &str = "level";
pub const KEY_HIRED: &str = "hired";
/// The colony this hut belongs to: the colony's `id`, the same key
/// `Colony::to_compound` writes (`crate::colony::colonie::KEY_ID`). Absent on a
/// hut that belongs to none, and `0` is read as none: the id counter starts at
/// `1`, so a zero is a link that was cleared, not a colony.
pub const KEY_COLONY: &str = "colony";
/// Where the main building (the town hall) stands: the position of the block
/// entity that holds the colony record, laid out as [`position`] lays one out.
/// The link is a **position**, not a handle: a `BlockEntityRef` dies with its
/// chunk, a position survives the unload.
pub const KEY_MAIN: &str = "main";

pub const STYLE_DEFAULT: &str = "minecolonies:medieval_oak";
pub const MIRROR_DEFAULT: &str = "NONE";
pub const BLUEPRINT_DEFAULT: &str = "builder";
/// A hut is level 1 when it is placed and reaches level 5, as in MineColonies.
pub const LEVEL_MIN: i32 = 1;
pub const LEVEL_MAX: i32 = 5;

/// How many blocks in front of the hut the citizen stands, and how far it then
/// walks: two cells, one step at a time, on flat ground.
pub const SPAWN_DISTANCE: i32 = 1;
pub const WALK_DISTANCE: i32 = 4;

/// The block entity part. `block_entity` is a `BlockEntityPart` method, not a
/// global `Hooks` one (`docs/modding/src/concepts/parts/block-entity-types.md:19-21`).
pub struct Hut;

/// `BlockEntityPart` is declared `pub trait BlockEntityPart: BlockPart`
/// (`.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:8879`),
/// so every block entity Part is also a `BlockPart`. This hut answers no block
/// hook; `#[horizon_part]` gives it the empty subscription list.
#[mod_api::horizon_part]
impl BlockPart for Hut {}

#[mod_api::horizon_part]
impl BlockEntityPart for Hut {
    /// The compound a hut starts with. Keyed on the **block**, so turning it
    /// (`facing: north` to `facing: east`) keeps the entity and its data
    /// (`docs/modding/src/how-to/world/machine-menu-data.md:18-20`).
    fn block_entity(&self, _: LevelSide<'_>, event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        blueprint_of(event.block).map(initial_data_for)
    }

    /// **The declaration that makes this block entity tick** (`EntityBlock.getTicker`):
    /// without it the game never puts a hut's block entity in the list
    /// `block_entities.tick` walks, so the port's own slot
    /// (`src/loops/hut_tick.rs`) is never asked about it — `TickedKind::Mod` only
    /// happens for a mod block entity that ticks
    /// (`crates/horizon-client/src/game/blocks/block_entity_ticks.rs:560-607`,
    /// `native_ticks` at `:602`).
    ///
    /// Asked **per block** and per state when a world opens
    /// (`.horizon/sdk/api/crates/horizon-mod-vocab/src/hooks/block_entity_ticks.rs:4-17`),
    /// so the answer is the block's, not the state's. `true` is set and never
    /// cleared: an earlier mod's or a mixin's answer is not ours to undo.
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if BLOCK_IDS.contains(&event.block) {
            event.ticks = true;
        }
    }
}

/// What a hut is when it is placed, before anything wrote to it: the builder's
/// defaults, kept for the callers that only know [`BLOCK_ID`].
pub fn initial_data() -> Compound {
    initial_data_for(BLUEPRINT_DEFAULT)
}

/// The compound a hut of `blueprint` starts with: the same five keys, with the
/// blueprint naming the hut's own building kind (`farmer`, `cook`, …).
pub fn initial_data_for(blueprint: &str) -> Compound {
    Compound::from([
        (KEY_STYLE.into(), Tag::String(STYLE_DEFAULT.into())),
        (KEY_MIRROR.into(), Tag::String(MIRROR_DEFAULT.into())),
        (KEY_BLUEPRINT.into(), Tag::String(blueprint.into())),
        (KEY_LEVEL.into(), Tag::Int(LEVEL_MIN)),
        (KEY_HIRED.into(), Tag::Int(0)),
    ])
}

/// Every job a hut block can hire, in module order, read from the building
/// kind the block stands for ([`crate::blocks::kind_of`]) and every worker
/// module of that kind ([`crate::building::behaviour::modules_of`]). A hut
/// can carry several: the stable carries `cavalry_stable_work`
/// (`src/building/behaviour/modules.rs:380`, Java
/// `BuildingModules.java:566`) before `stablemaster_work`
/// (`BuildingModules.java:194`), because `BuildingStable` "supports cavalry
/// military units and the Stablemaster job"
/// (`BuildingStable.java:33-36` in the Java sources). Empty for a block that
/// is no hut, and for the town hall, whose modules are not workers'.
pub fn jobs_of_block(block: &str) -> Vec<Job> {
    let Ok(kind) = crate::blocks::kind_of(block) else {
        return Vec::new();
    };
    modules_of(kind)
        .iter()
        .filter_map(|key| module(key).and_then(|module| module.job()))
        .collect()
}

/// The job this port hires from a hut block: the stablemaster for the stable, otherwise
/// the first of its [`jobs_of_block`] whose AI `JobAi::for_job` already ticks, else its
/// first worker job. `None` when the block hires nobody.
pub fn job_of_block(block: &str) -> Option<Job> {
    let jobs = jobs_of_block(block);
    // `BuildingStable.java:33-37, :98` : le module `cavalry_stable_work` attache des unités
    // de cavalerie, mais le métier embauché par l'écurie est `Stablemaster` (HerdingModule).
    // Les deux IA savent désormais tiquer ; « la première qui tique » choisirait donc le
    // cavalry et perdrait le stablemaster. La règle nomme le métier du bâtiment, pas l'ordre
    // de ses modules.
    if jobs.contains(&Job::Cavalry) && jobs.contains(&Job::Stablemaster) {
        return Some(Job::Stablemaster);
    }
    jobs.iter()
        .copied()
        .find(|job| crate::ai::worker::JobAi::for_job(*job).is_ok())
        .or_else(|| jobs.first().copied())
}

/// The blueprint a hut block uses by default: the building kind's registry name
/// ([`crate::building::Kind::name`]), which is what `BLUEPRINT_DEFAULT` is for the
/// builder. `None` for a block that is no hut.
pub fn blueprint_of(block: &str) -> Option<&'static str> {
    crate::blocks::kind_of(block)
        .ok()
        .map(crate::building::Kind::name)
}

/// The container `Registrar::block_container` declares: nine slots, every face
/// reaches them, nothing is automation-only, and the menu names the stock 3x3.
pub fn container() -> ModContainer {
    ModContainer {
        slots: SLOTS,
        menu: Some(MENU_ID.to_owned()),
        ..Default::default()
    }
}

/// A hut's data, read back with the defaults a missing key takes.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct State {
    pub style: String,
    pub mirror: String,
    pub blueprint: String,
    pub level: i32,
    pub hired: i32,
    /// The colony this hut belongs to, when it knows one.
    pub colony: Option<i32>,
    /// Where that colony's record lives, when the hut knows one.
    pub main: Option<[i32; 3]>,
}

/// The data of a hut, as the compound holds it.
pub fn state_of(data: &Compound) -> State {
    State {
        style: text(data, KEY_STYLE, STYLE_DEFAULT),
        mirror: text(data, KEY_MIRROR, MIRROR_DEFAULT),
        blueprint: text(data, KEY_BLUEPRINT, BLUEPRINT_DEFAULT),
        level: level_of(data),
        hired: int(data, KEY_HIRED).unwrap_or(0).max(0),
        colony: colony_of(data),
        main: position_in(data, KEY_MAIN),
    }
}

/// The colony id a hut reads back, `None` for a hut that belongs to none: a
/// missing key, a value of another kind, and a `0` all mean the same thing, so a
/// link cleared by hand cannot name colony zero.
pub fn colony_of(data: &Compound) -> Option<i32> {
    int(data, KEY_COLONY).filter(|id| *id > 0)
}

/// The hut's level, clamped to 1..=5: a hand-written `/data merge` cannot put
/// a hut out of the range the rest of the port assumes.
pub fn level_of(data: &Compound) -> i32 {
    clamp_level(int(data, KEY_LEVEL).unwrap_or(LEVEL_MIN))
}

pub fn clamp_level(level: i32) -> i32 {
    level.clamp(LEVEL_MIN, LEVEL_MAX)
}

/// How many citizens a hut of `level` houses: one per level, so a level-3 hut
/// houses three. This port's rule, stated here and nowhere else.
pub fn capacity(level: i32) -> i32 {
    clamp_level(level)
}

/// How many citizens the hut may still hire: zero or less means full.
pub fn room(state: &State) -> i32 {
    capacity(state.level) - state.hired
}

/// The merge payload that records `hired` citizens, without rewriting the other
/// keys: `merge_data` merges, it does not replace
/// (`crates/horizon-mod-vocab/src/host/block_entities.rs:107-120`).
pub fn with_hired(hired: i32) -> Compound {
    Compound::from([(KEY_HIRED.into(), Tag::Int(hired.max(0)))])
}

/// The merge payload that links a hut to a colony: its id and where the
/// record stands. Merging keeps the five keys a placed hut carries.
pub fn with_colony(colony: i32, main: [i32; 3]) -> Compound {
    Compound::from([
        (KEY_COLONY.into(), Tag::Int(colony)),
        (KEY_MAIN.into(), position(main)),
    ])
}

/// A position, laid out as `BlockPosUtil` lays one out: three ints under `x`,
/// `y`, `z` (`api/util/BlockPosUtil.java:190-197`, written at `:219-226`).
///
/// **This is a copy of `crate::colony::nbt::position`,** which is `mod nbt;`
/// inside `colony` and therefore not reachable from here
/// (`src/colony/mod.rs:28`); `src/building/nbt.rs:8-11` keeps the same copy for
/// the same reason, and `src/requests/nbt.rs` a third. Making the colony's
/// `nbt` public is a one-line change to a module this agent may not touch.
pub fn position(at: [i32; 3]) -> Tag {
    Tag::compound([
        ("x", Tag::Int(at[0])),
        ("y", Tag::Int(at[1])),
        ("z", Tag::Int(at[2])),
    ])
}

/// The position stored under `key`, or `None` when the compound holds no
/// readable one: a link without its position is a link that cannot be followed.
pub fn position_in(data: &Compound, key: &str) -> Option<[i32; 3]> {
    let tag = data.get(&key.into())?;
    Some([
        number(tag.get("x")?)?,
        number(tag.get("y")?)?,
        number(tag.get("z")?)?,
    ])
}

/// The unit offset `facing` points at, on the XZ plane:
/// `north` is -Z, `south` +Z, `east` +X, `west` -X. An unknown facing reads as
/// `north`, which is what `default_state` places.
pub fn facing_offset(facing: &str) -> [i32; 2] {
    match facing {
        "south" => [0, 1],
        "east" => [1, 0],
        "west" => [-1, 0],
        _ => [0, -1],
    }
}

/// Where the citizen appears: the centre of the block `SPAWN_DISTANCE` in front
/// of the hut, at the hut's own Y, feet on the floor.
pub fn spawn_at(hut: [i32; 3], facing: &str) -> [f64; 3] {
    let [dx, dz] = facing_offset(facing);
    let x = hut[0] + dx * SPAWN_DISTANCE;
    let z = hut[2] + dz * SPAWN_DISTANCE;
    [f64::from(x) + 0.5, f64::from(hut[1]), f64::from(z) + 0.5]
}

/// Where the citizen walks to: `WALK_DISTANCE` blocks in front of the hut, so
/// a hire is a visible walk and not a pop-in.
pub fn walk_to(hut: [i32; 3], facing: &str) -> [f64; 3] {
    let [dx, dz] = facing_offset(facing);
    let x = hut[0] + dx * WALK_DISTANCE;
    let z = hut[2] + dz * WALK_DISTANCE;
    [f64::from(x) + 0.5, f64::from(hut[1]), f64::from(z) + 0.5]
}

fn int(data: &Compound, key: &str) -> Option<i32> {
    number(data.get(&key.into())?)
}

/// An integer tag, in whichever width NBT saved it: a `/data merge block` writes
/// a `byte` where the port writes an `int`.
fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(value) => Some(*value),
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        _ => None,
    }
}

fn text(data: &Compound, key: &str, default: &str) -> String {
    match data.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => default.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: [i32; 3] = [10, 64, -10];

    #[test]
    fn a_placed_hut_belongs_to_no_colony() {
        let data = initial_data();
        assert_eq!(data.len(), 5, "the link is not written at placement");
        let state = state_of(&data);
        assert_eq!(state.colony, None);
        assert_eq!(state.main, None);
        assert_eq!(
            state_of(&Compound::new()).colony,
            None,
            "a compound written by an older build reads the same way"
        );
    }

    #[test]
    fn a_link_reads_back_and_leaves_the_five_keys_alone() {
        let mut data = initial_data();
        data.extend(with_colony(7, MAIN));
        let state = state_of(&data);
        assert_eq!(state.colony, Some(7));
        assert_eq!(state.main, Some(MAIN));
        assert_eq!(state.style, STYLE_DEFAULT, "the merge named two keys only");
        assert_eq!(state.level, LEVEL_MIN);
        assert_eq!(data.len(), 7);
    }

    #[test]
    fn a_colony_of_zero_and_a_half_position_are_no_link() {
        let mut data = initial_data();
        data.insert(KEY_COLONY.into(), Tag::Int(0));
        assert_eq!(colony_of(&data), None, "0 is a cleared link, not colony zero");
        data.insert(KEY_COLONY.into(), Tag::Byte(7));
        assert_eq!(colony_of(&data), Some(7), "a width written by hand still reads");

        // A position without its `y` cannot be followed: a link half-written by
        // hand is no link.
        data.insert(
            KEY_MAIN.into(),
            Tag::compound([("x", Tag::Int(4)), ("z", Tag::Int(4))]),
        );
        assert_eq!(position_in(&data, KEY_MAIN), None);
        data.insert(KEY_MAIN.into(), Tag::String("here".into()));
        assert_eq!(position_in(&data, KEY_MAIN), None);
    }

    #[test]
    fn a_position_is_three_ints_and_reads_back_as_written() {
        let data = Compound::from([(KEY_MAIN.into(), position([-3, 71, 1208]))]);
        assert_eq!(position_in(&data, KEY_MAIN), Some([-3, 71, 1208]));
        assert_eq!(position_in(&Compound::new(), KEY_MAIN), None);
    }

    /// `EntityBlock.getTicker`: without this answer the game never ticks a hut's block
    /// entity, and the port's slot in `block_entities.tick` is never asked about it. The
    /// answer is per block — a declared hut ticks, another block does not — and it only
    /// ever sets: an earlier answer is not cleared.
    #[test]
    fn the_hut_declares_its_block_entity_as_ticking() {
        let host = crate::harness::FakeHost::new();
        let mut declared = BlockEntityTicksEvent {
            block: BLOCK_ID,
            ticks: false,
        };
        Hut.block_entity_ticks(&host, &mut declared);
        assert!(declared.ticks, "a hut's block entity ticks");

        // Un identifiant qui n'est pas le nôtre — celui du tonneau, qui est un **type** et non
        // un bloc : la question posée porte sur la valeur, pas sur sa nature. Aucune block
        // entity de tonneau n'existe encore (`src/lib.rs:151-161` ne déclare que la hutte).
        let mut other = BlockEntityTicksEvent {
            block: crate::tile_entities::barrel::TYPE_ID,
            ticks: false,
        };
        Hut.block_entity_ticks(&host, &mut other);
        assert!(!other.ticks, "another block's block entity is not ours to tick");

        for block in [
            "minecolonies:blockhutfarmer",
            "minecolonies:blockhuttownhall",
            "minecolonies:blockhutarchery",
            "minecolonies:blockhutcombatacademy",
        ] {
            let mut declared = BlockEntityTicksEvent {
                block,
                ticks: false,
            };
            Hut.block_entity_ticks(&host, &mut declared);
            assert!(declared.ticks, "{block} carries the hut block entity");
        }

        // Une hutte du contenu sans métier dont l'IA tique : son bloc
        // existe, mais ce n'est pas ce type de block entity.
        let mut tavern = BlockEntityTicksEvent {
            block: "minecolonies:blockhuttavern",
            ticks: false,
        };
        Hut.block_entity_ticks(&host, &mut tavern);
        assert!(
            !tavern.ticks,
            "a hut whose job's AI does not tick is not declared"
        );

        let mut already = BlockEntityTicksEvent {
            block: BLOCK_ID,
            ticks: true,
        };
        Hut.block_entity_ticks(&host, &mut already);
        assert!(already.ticks, "an earlier answer is never cleared");
    }

    /// The original working huts, each with the job this port hires from it,
    /// plus the stable, whose first worker module is cavalry (refused) and
    /// whose second is the stablemaster (ticking).
    #[test]
    fn the_working_huts_name_their_job() {
        let pairs = [
            ("blockhutalchemist", Job::Alchemist),
            ("blockhutbaker", Job::Baker),
            ("blockhutblacksmith", Job::Blacksmith),
            ("blockhutbuilder", Job::Builder),
            ("blockhutcomposter", Job::Composter),
            ("blockhutcook", Job::Cook),
            ("blockhutdeliveryman", Job::Deliveryman),
            ("blockhutfarmer", Job::Farmer),
            ("blockhutfisherman", Job::Fisherman),
            ("blockhutflorist", Job::Florist),
            ("blockhutswineherder", Job::SwineHerder),
            ("blockhutstable", Job::Stablemaster),
        ];
        for (block, job) in pairs {
            assert_eq!(job_of_block(block), Some(job), "{block} hires {job:?}");
            assert_eq!(
                job_of_block(&format!("minecolonies:{block}")),
                Some(job),
                "the full registry name reads the same"
            );
        }
        // Both of the stable's worker modules, in Java's attachment order:
        // reading only the first one stops at cavalry and loses the
        // stablemaster, whose AI ticks (`BuildingStable.java:33-36`).
        assert_eq!(
            jobs_of_block("blockhutstable"),
            vec![Job::Cavalry, Job::Stablemaster],
            "the stable hires cavalry first, then its stablemaster"
        );
    }

    #[test]
    fn the_town_hall_carries_the_type_but_hires_nobody() {
        let town_hall = crate::wire_founding::TOWN_HALL_BLOCK;
        assert!(
            BLOCK_IDS.contains(&town_hall),
            "the town hall carries the type"
        );
        assert_eq!(job_of_block(town_hall), None, "the town hall is no job");
        assert_eq!(
            blueprint_of("blockhutnotathing"),
            None,
            "a name that is no block names no blueprint"
        );
    }

    /// The invariant that keeps the list honest: a hut with any worker job
    /// `for_job` accepts must be declared, and every declared hut but the
    /// town hall must still hire such a job. Every module counts, not only
    /// the first: the stable's first job is cavalry, refused, and its
    /// second is the stablemaster, accepted. A block no table resolves is
    /// not required — the list grows only when a job starts to tick.
    #[test]
    fn every_hut_whose_job_ticks_declares_its_block_entity() {
        use crate::ai::worker::JobAi;
        use crate::blocks::NAMESPACE;

        fn ticking_jobs(block: &str) -> Vec<Job> {
            jobs_of_block(block)
                .into_iter()
                .filter(|job| JobAi::for_job(*job).is_ok())
                .collect()
        }

        for block in crate::blocks::huts::BLOCKS {
            let name = format!("{NAMESPACE}:{}", block.name);
            let ticking = ticking_jobs(block.name);
            if !ticking.is_empty() {
                assert!(
                    BLOCK_IDS.contains(&name.as_str()),
                    "{name} hires {ticking:?}, whose AI ticks, so its block entity must tick"
                );
            }
        }

        let town_hall = crate::wire_founding::TOWN_HALL_BLOCK;
        assert_eq!(
            BLOCK_IDS[11], town_hall,
            "src/hire.rs:357 reads BLOCK_IDS[11] for the town hall: the \
             first twelve entries keep their historical order"
        );
        for &name in BLOCK_IDS.iter().filter(|name| **name != town_hall) {
            let block = crate::blocks::huts::BLOCKS
                .iter()
                .find(|block| format!("{NAMESPACE}:{}", block.name) == name)
                .unwrap_or_else(|| panic!("{name} is not a colony block"));
            let ticking = ticking_jobs(block.name);
            assert!(
                !ticking.is_empty(),
                "{name} hires no job whose AI ticks, so it must not tick"
            );
        }
    }

    #[test]
    fn a_hut_starts_with_its_own_blueprint() {
        assert_eq!(blueprint_of("blockhutfarmer"), Some("farmer"));
        let data = initial_data_for("farmer");
        assert_eq!(data.len(), 5, "the same five keys as `initial_data`");
        assert_eq!(
            state_of(&data).blueprint,
            "farmer",
            "the blueprint key names the hut's kind"
        );
        assert_eq!(
            state_of(&initial_data()),
            state_of(&initial_data_for(BLUEPRINT_DEFAULT)),
            "the builder's defaults did not move"
        );
    }
}

/// Le nombre de ticks que la boucle native du jeu a remis a un block entity **de ce port** : le slot
/// `src/loops/hut_tick.rs` l'appelle a chaque tick qu'il route vers
/// `crate::tile_entities::tick`, avec le compte depuis le chargement du monde.
pub static MOD_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// Appelee par le slot de la boucle `block_entities.tick` (route native). C'est le point de jonction
/// entre le jeu et ce crate : si ce compteur monte, la chaine jeu -> slot -> port fonctionne, et le
/// reglage de chaque block entity se fait dans `crate::tile_entities::tick`.
pub fn note_mod_tick(seen: u64) {
    MOD_TICKS.store(seen, core::sync::atomic::Ordering::Relaxed);
}

/// Combien de ticks le port a recus par la route native.
pub fn mod_ticks() -> u64 {
    MOD_TICKS.load(core::sync::atomic::Ordering::Relaxed)
}
