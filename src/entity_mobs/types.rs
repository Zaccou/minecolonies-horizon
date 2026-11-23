//! The 36 raider types of MineColonies: what Java registers, what each one is,
//! and the two facts a later tranche reads off it — the role that picks a goal
//! and the damage type its blows carry.
//!
//! **One table, not 36 classes.** Java writes 36 concrete classes; 18 of them
//! contain nothing but a constructor and the longest is 44 lines
//! (`GAP_RAIDS.md:252-269`). The differences those 36 files carry are five
//! columns: which family marker they implement, which role marker, which
//! `initStatsFor` they override, whether they roll a texture index, and whether
//! they install a `MovementHandler`. All five are data here, and
//! [`KINDS`] is the whole lot.
//!
//! **The count and the order are measured, not remembered.** The 36 types are
//! the 36 `build(registry, "<path>", …MobCategory.MONSTER…)` calls of
//! `apiimp/initializer/EntityInitializer.java:99-361`
//! (`grep -c 'MobCategory.MONSTER'` = **36**), and the file split is 18 + 18
//! (`grep -cE 'core/entity/mobs/(raider|camp)/.*/Entity.*\.java'` = 18 and 18).
//! The raid rows are in the order `ModEntities.getRaiders()` lists them
//! (`api/entity/ModEntities.java:125-148`, 18 entries — Java writes the last one
//! without a trailing comma, so a naive `grep -c ',$'` answers 17), which is the
//! order the game itself walks a raid in; the camp rows are in
//! `EntityInitializer`'s registration order, because Java has no camp list.
//!
//! **Two premises of the brief are wrong, and the table follows the correction.**
//!
//! 1. `ModEntities.java` is **not** at `api/entity/mobs/`. It is
//!    `api/entity/ModEntities.java` — measured:
//!    `find . -name ModEntities.java` → one file, that one. Every citation below
//!    says so. (`GAP_RAIDS.md:311` already had the right path; only the brief was
//!    off.)
//! 2. "un identifiant est un `ResourceLocation` (`minecolonies:barbarian`)" holds,
//!    and the table stores the **path** with the namespace fixed by
//!    [`NAMESPACE`] and handed out as a real [`mod_api::Identifier`] by
//!    [`Kind::identifier`] — the shape `src/manager_02/guard_type.rs:72-79`
//!    already uses. Nothing here is an enum of 36 variants.
//!
//! **`minecolonies:amazon` is the archer.** `EntityInitializer.java:171-175`
//! registers `"amazon"` with `EntityArcherAmazonRaider::new` — a class that
//! `implements IArcherAmazon` and overrides `getAttackDelayModifier()` to 2
//! (`raider/amazons/EntityArcherAmazonRaider.java:21-27`). There is **no** plain
//! melee amazon in the tree: the family has an archer, a spearman and a chief,
//! and the row named `amazon` is the archer. A port that reads the id and
//! assumes a sword gives the amazons the wrong equipment and no ranged AI.
//!
//! **The role column and the `archer` column are two different questions, and
//! Java asks both.** `Role` is the *primary* role and a chief wins over its
//! weapon; `archer` is the `IArcherMobEntity` marker, which a chief keeps. Four
//! types are both: `amazonchief`, `campamazonchief`, `pharao` and `camppharao` —
//! `IAmazonChief extends IChiefMobEntity, IArcherAmazon`
//! (`api/entity/mobs/amazons/IAmazonChief.java:8`) and
//! `IPharaoEntity extends IChiefMobEntity, IArcherMummyEntity`
//! (`egyptians/IPharaoEntity.java:5`), and both of those archer interfaces extend
//! `IArcherMobEntity`. That is why an amazon chief carries a **bow** and the
//! pharaoh a **sceptre**: `RaiderMobUtils.setEquipment` tests the interfaces in
//! order, and the archer branch (`:165-168`) sits above the chief branch
//! (`:173-180`). It is also why those two chiefs get `RaiderRangedAI` and **not**
//! `RaiderMeleeAI` (`MobAIRegistry.java:54-55`, `!(mob instanceof IArcherMobEntity)`).
//!
//! **The `damage_type` of a melee blow is the type's own id — as long as the
//! mob has no custom name.** `RaiderMeleeAI.java:42-50` builds it from the
//! entity's *translation key*: `translatableContents.getKey().replace(
//! "entity.minecolonies.", "")`, i.e. `minecolonies:barbarian` for
//! `minecolonies:barbarian`. Two consequences the port keeps instead of
//! smoothing over:
//!
//! - the three **camp drowned pirates have no registered damage type**.
//!   `DefaultDamageTypeProvider.java:67-85` lists 15 camp entries and the drowned
//!   three are not among them (measured: 15 in the camp block, and
//!   `grep -rn 'CAMP_DROWNED'` finds the entity, its spawn egg and its renderer,
//!   never a `DamageSourceKeys` constant). [`Kind::damage_type`] answers `None`
//!   for them — Java's own `damageSources().source(key)` would throw
//!   `getHolderOrThrow` there, so the port has nothing faithful to register;
//! - a drowned captain renamed **« Davy Jones »** (2 % of spawns,
//!   `EntityDrownedCaptainPirateRaider.java:37-40`) stops matching
//!   `TranslatableContents` and falls to vanilla's `mobAttack` (`:47-50`), so its
//!   blows carry `minecraft:mob_attack` instead of its own type.
//!
//! **`template_mob` is a port decision, not a Java field.** Java has one class
//! per raider; Horizon declares an `entity_type` that **copies a vanilla mob**
//! — the shape `data/minecolonies/horizon/entity_type/citizen.json` already uses
//! for the citizen (`{"template": "minecraft:wandering_trader"}`). The brief
//! fixes the mapping and this file keeps it: mêlée → `minecraft:zombie`, ranged
//! → `minecraft:skeleton`, drowned → `minecraft:drowned`, in
//! [`Kind::template`]. It is a **divergence assumée**, and it costs two things
//! that belong to the template and not to MineColonies:
//!
//! - if the template copies the vanilla **class** (which is what makes the
//!   citizen a wandering trader), then a `minecraft:zombie` or
//!   `minecraft:skeleton` raider **burns in daylight**, and Java's does not. A
//!   raid that reaches the colony at dawn would lose its barbarians and archers.
//!   `a verifier` by the orchestrator: the page that would settle it
//!   (`docs/modding/src/how-to/content-mods.md:552-553`, quoted by
//!   `GAP_RAIDS.md:373`) is **not in this container** — `docs/modding/` does not
//!   exist there. If it turns out that a copy carries the behaviour, the honest
//!   substitutes are `minecraft:vindicator` (mêlée, holds an axe, no burn) and
//!   `minecraft:pillager` (ranged, holds a crossbow) — a one-word change per row;
//! - a template brings its **own goals**. `EntityPart::register_goals` adds the
//!   port's goals beside vanilla's, it does not remove vanilla's
//!   (`crates/horizon-mod-vocab/src/parts/entities.rs:140-142`), so a copied
//!   zombie keeps `ZombieAttackGoal` and a copied skeleton its bow goal. The
//!   citizen already lives with this; T7's registry must not assume it is alone.
//!
//! **What is not in this file.** No `initStatsFor` arithmetic: that is
//! [`super::stats`], and every row points at it through [`Variant`] rather than
//! copying a number (T1 owns it, and §2.5 of `GAP_RAIDS.md` is what the rows
//! point at). No equipment: that is [`super::equipment`]. No `data/` file: the 36
//! `entity_type` JSON and the 3 missing `damage_type` JSON are listed in
//! `MANQUANT.md` §8, because writing them is the orchestrator's job.

use super::stats::Variant;
use crate::entity_ai::{Tuned, TunedF};
use mod_api::Identifier;

/// The namespace every id in this module lives under (`Constants.MOD_ID`,
/// `api/util/constant/Constants.java`).
pub const NAMESPACE: &str = "minecolonies";

// ---------------------------------------------------------------------------
// 1. `RaiderType` — the five families (RaiderType.java:7-14)
// ---------------------------------------------------------------------------

/// One value of `api/entity/mobs/RaiderType.java:7-14`, the enum Java uses as an
/// index into its sound and texture tables.
///
/// Five values, in file order. A sixth family does **not** exist: the drowned
/// pirates answer [`Family::Pirate`] too
/// (`drownedpirate/AbstractDrownedEntityPirateRaider.java:108-111`), which is why
/// they are a [`Stock`] and not a family here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// `RaiderType.AMAZON` (`RaiderType.java:9`).
    Amazon,
    /// `RaiderType.BARBARIAN` (`:10`).
    Barbarian,
    /// `RaiderType.EGYPTIAN` (`:11`).
    Egyptian,
    /// `RaiderType.NORSEMAN` (`:12`).
    Norseman,
    /// `RaiderType.PIRATE` (`:13`) — including the drowned pirates.
    Pirate,
}

impl Family {
    /// The five, in the order `RaiderType.java:9-13` declares them.
    pub const ALL: [Family; 5] = [
        Family::Amazon,
        Family::Barbarian,
        Family::Egyptian,
        Family::Norseman,
        Family::Pirate,
    ];

    /// The Java constant's name, `"AMAZON"`, for a test or a log line.
    pub const fn java_name(self) -> &'static str {
        match self {
            Family::Amazon => "AMAZON",
            Family::Barbarian => "BARBARIAN",
            Family::Egyptian => "EGYPTIAN",
            Family::Norseman => "NORSEMAN",
            Family::Pirate => "PIRATE",
        }
    }

    /// The `getRaiderType()` that answers this value, as `fichier.java:ligne`
    /// relative to `minecolonies-src/src/main/java/com/minecolonies/` — the
    /// **raid** abstract of each family, which is the file the raid rows inherit
    /// from. The camp abstracts answer the same five values at
    /// `amazons/AbstractEntityAmazon.java:56`, `barbarians/…:48`,
    /// `egyptians/…:56`, `vikings/…:78` and `pirates/…:72`.
    pub const fn source(self) -> &'static str {
        match self {
            Family::Amazon => "api/entity/mobs/amazons/AbstractEntityAmazonRaider.java:55",
            Family::Barbarian => "api/entity/mobs/barbarians/AbstractEntityBarbarianRaider.java:47",
            Family::Egyptian => "api/entity/mobs/egyptians/AbstractEntityEgyptianRaider.java:55",
            Family::Norseman => "api/entity/mobs/vikings/AbstractEntityNorsemenRaider.java:77",
            Family::Pirate => "api/entity/mobs/pirates/AbstractEntityPirateRaider.java:89",
        }
    }
}

// ---------------------------------------------------------------------------
// 2. The six abstract classes — raid and camp, per family
// ---------------------------------------------------------------------------

/// Which pair of `AbstractEntity…` classes a type descends from.
///
/// **Six, not five, and the sixth is the one Java hides.** Every family has two
/// abstract classes — one extending `AbstractEntityMinecoloniesRaider` (the
/// walking raid) and one extending `AbstractEntityMinecoloniesMonster` (the camp)
/// — so twelve files in all (`GAP_RAIDS.md` §2.4). Five of the six pairs differ
/// only by `initStatsFor`; the **drowned pirates are their own pair**, and they
/// differ by a lot: a 3.0 swim speed where the pirates have 2.3, a rewritten
/// `getNavigation()` (`drownedpirate/AbstractDrownedEntityPirateRaider.java:74-99`)
/// and no `FloatGoal` (`MobAIRegistry.java:49`). They still answer
/// [`Family::Pirate`], so a table keyed on `Family` alone would merge them and
/// lose the swim speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    /// `AbstractEntityAmazon` / `AbstractEntityAmazonRaider`.
    Amazon,
    /// `AbstractEntityBarbarian` / `AbstractEntityBarbarianRaider`.
    Barbarian,
    /// `AbstractEntityEgyptian` / `AbstractEntityEgyptianRaider`.
    Egyptian,
    /// `AbstractEntityNorsemen` / `AbstractEntityNorsemenRaider`.
    Norsemen,
    /// `AbstractEntityPirate` / `AbstractEntityPirateRaider`.
    Pirate,
    /// `AbstractDrownedEntityPirate` / `AbstractDrownedEntityPirateRaider`.
    Drowned,
}

impl Stock {
    /// The six, in `GAP_RAIDS.md` §2.4's order (the family order, drowned last).
    pub const ALL: [Stock; 6] = [
        Stock::Amazon,
        Stock::Barbarian,
        Stock::Egyptian,
        Stock::Norsemen,
        Stock::Pirate,
        Stock::Drowned,
    ];

    /// The `RaiderType` this stock answers — `PIRATE` for both pirate stocks
    /// (`drownedpirate/AbstractDrownedEntityPirateRaider.java:108-111`).
    pub const fn raider_type(self) -> Family {
        match self {
            Stock::Amazon => Family::Amazon,
            Stock::Barbarian => Family::Barbarian,
            Stock::Egyptian => Family::Egyptian,
            Stock::Norsemen => Family::Norseman,
            Stock::Pirate => Family::Pirate,
            Stock::Drowned => Family::Pirate,
        }
    }

    /// Whether this is the drowned pair — the one that swims, skips `FloatGoal`
    /// (`MobAIRegistry.java:49`) and rewrites its navigator.
    pub const fn drowned(self) -> bool {
        matches!(self, Stock::Drowned)
    }

    /// `getSwimSpeedFactor()` (`RaiderConstants`-adjacent, one constant per
    /// family, declared in the abstract class and `return`ed by the override).
    ///
    /// Raid and camp declare the **same** number on their own line; the raid
    /// line is the one cited, and [`Stock::swim_source`] gives the camp line for
    /// a caller that wants it. The drowned answer is the one that differs from a
    /// pirate (3.0 against 2.3), which is the whole reason this is a `Stock`
    /// column.
    pub fn swim_speed(self) -> TunedF {
        match self {
            Stock::Amazon => TunedF::new(
                1.9,
                "api/entity/mobs/amazons/AbstractEntityAmazonRaider.java:22",
            ),
            Stock::Barbarian => TunedF::new(
                2.0,
                "api/entity/mobs/barbarians/AbstractEntityBarbarianRaider.java:20",
            ),
            Stock::Egyptian => TunedF::new(
                1.7,
                "api/entity/mobs/egyptians/AbstractEntityEgyptianRaider.java:22",
            ),
            // Java names this constant `PIRATE_SWIM_BONUS` in the norsemen file
            // too (`:24`) — a copy-paste that is in the source, not in the port.
            Stock::Norsemen => TunedF::new(
                2.3,
                "api/entity/mobs/vikings/AbstractEntityNorsemenRaider.java:24",
            ),
            Stock::Pirate => TunedF::new(
                2.3,
                "api/entity/mobs/pirates/AbstractEntityPirateRaider.java:26",
            ),
            Stock::Drowned => TunedF::new(
                3.0,
                "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirateRaider.java:28",
            ),
        }
    }

    /// The line the **camp** abstract declares the same swim constant on.
    pub const fn swim_source(self) -> &'static str {
        match self {
            Stock::Amazon => "api/entity/mobs/amazons/AbstractEntityAmazon.java:22",
            Stock::Barbarian => "api/entity/mobs/barbarians/AbstractEntityBarbarian.java:20",
            Stock::Egyptian => "api/entity/mobs/egyptians/AbstractEntityEgyptian.java:22",
            Stock::Norsemen => "api/entity/mobs/vikings/AbstractEntityNorsemen.java:24",
            Stock::Pirate => "api/entity/mobs/pirates/AbstractEntityPirate.java:24",
            Stock::Drowned => "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirate.java:28",
        }
    }

    /// How many texture indices the constructor rolls, when it rolls at all.
    ///
    /// **Two mechanisms, one effect, and neither is a list of files.** The mob
    /// stores only an `int textureId` (`AbstractEntityMinecoloniesMonster.java:61`)
    /// and the renderer owns the array it indexes, so counting the files would be
    /// presentation — refused by doctrine. What *is* a rule is the roll:
    ///
    /// - norsemen, pirates and drowned pass the count to the three-argument
    ///   constructor, which does `textureId = RANDOM.nextInt(textureCount)`
    ///   (`AbstractEntityMinecoloniesMonster.java:114-116`);
    /// - the **pirate raid** class does not use that constructor: it rolls its own
    ///   `new Random().nextInt(PIRATE_TEXTURES)` in its constructor
    ///   (`pirates/AbstractEntityPirateRaider.java:47`) — same four values, its
    ///   own line;
    /// - amazon, barbarian and egyptian never roll: `textureId` stays at Java's
    ///   field default `0` and the renderer decides what that means.
    pub fn texture_roll(self, camp: bool) -> Option<Tuned> {
        match (self, camp) {
            (Stock::Amazon, _) | (Stock::Barbarian, _) | (Stock::Egyptian, _) => None,
            (Stock::Norsemen, false) => Some(Tuned::new(
                3,
                "api/entity/mobs/vikings/AbstractEntityNorsemenRaider.java:29",
            )),
            (Stock::Norsemen, true) => Some(Tuned::new(
                3,
                "api/entity/mobs/vikings/AbstractEntityNorsemen.java:29",
            )),
            (Stock::Pirate, false) => Some(Tuned::new(
                4,
                "api/entity/mobs/pirates/AbstractEntityPirateRaider.java:31",
            )),
            (Stock::Pirate, true) => Some(Tuned::new(
                4,
                "api/entity/mobs/pirates/AbstractEntityPirate.java:29",
            )),
            (Stock::Drowned, false) => Some(Tuned::new(
                4,
                "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirateRaider.java:33",
            )),
            (Stock::Drowned, true) => Some(Tuned::new(
                4,
                "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirate.java:33",
            )),
        }
    }

    /// The raid abstract's class name, for a reader who wants to open the file.
    pub const fn raid_class(self) -> &'static str {
        match self {
            Stock::Amazon => "AbstractEntityAmazonRaider",
            Stock::Barbarian => "AbstractEntityBarbarianRaider",
            Stock::Egyptian => "AbstractEntityEgyptianRaider",
            Stock::Norsemen => "AbstractEntityNorsemenRaider",
            Stock::Pirate => "AbstractEntityPirateRaider",
            Stock::Drowned => "AbstractDrownedEntityPirateRaider",
        }
    }

    /// The camp abstract's class name.
    pub const fn camp_class(self) -> &'static str {
        match self {
            Stock::Amazon => "AbstractEntityAmazon",
            Stock::Barbarian => "AbstractEntityBarbarian",
            Stock::Egyptian => "AbstractEntityEgyptian",
            Stock::Norsemen => "AbstractEntityNorsemen",
            Stock::Pirate => "AbstractEntityPirate",
            Stock::Drowned => "AbstractDrownedEntityPirate",
        }
    }
}

// ---------------------------------------------------------------------------
// 3. The four roles
// ---------------------------------------------------------------------------

/// What a raider fights with, as far as the goal table asks.
///
/// Four values, and they are the four marker interfaces
/// `api/entity/mobs/**/I*.java` compose — nothing invented:
///
/// | Value | Marker | Selected by |
/// |---|---|---|
/// | `Melee` | `IMeleeMobEntity` (`IMeleeMobEntity.java:5`) | `RaiderMeleeAI`, and it never has a ranged goal |
/// | `Archer` | `IArcherMobEntity extends IRangedMobEntity` (`IArcherMobEntity.java:6`) | `RaiderRangedAI` only — `MobAIRegistry.java:54` excludes it from melee |
/// | `Spearman` | `ISpearmanMobEntity extends IRangedMobEntity` (`ISpearmanMobEntity.java:6`) | **both** goals: it is ranged and not an archer |
/// | `Chief` | `IChiefMobEntity` (`IChiefMobEntity.java:5`) | nothing by itself — a chief keeps its weapon marker, which is why `archer` is a column |
///
/// A chief is therefore **not** a fifth combat style: `chiefbarbarian` is a
/// melee chief, `amazonchief` an archer chief, `pharao` an archer chief,
/// `norsemenchief` and `chiefpirate` melee chiefs, `drownedchiefpirate` a drowned
/// melee chief. What is read off the type is the pair ([`Kind::role`],
/// [`Kind::archer`]) — never the role alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// `IMeleeMobEntity`.
    Melee,
    /// `IArcherMobEntity`.
    Archer,
    /// `ISpearmanMobEntity`.
    Spearman,
    /// `IChiefMobEntity`.
    Chief,
}

impl Role {
    /// The four, in the order the marker files sort.
    pub const ALL: [Role; 4] = [Role::Melee, Role::Archer, Role::Spearman, Role::Chief];

    /// The marker interface that fixes this role, as `fichier.java:ligne`.
    pub const fn source(self) -> &'static str {
        match self {
            Role::Melee => "api/entity/mobs/IMeleeMobEntity.java:5",
            Role::Archer => "api/entity/mobs/IArcherMobEntity.java:6",
            Role::Spearman => "api/entity/mobs/ISpearmanMobEntity.java:6",
            Role::Chief => "api/entity/mobs/IChiefMobEntity.java:5",
        }
    }
}

/// `IRangedMobEntity.getAttackDelayModifier()` — the multiplier a ranged raider's
/// goal applies to its firing delay (`api/entity/mobs/IRangedMobEntity.java:15-18`).
///
/// Two values in the whole tree: the interface's own `1`, and the `2` the two
/// archer amazons override (`raider/amazons/EntityArcherAmazonRaider.java:25-27`,
/// `camp/amazons/EntityArcherAmazon.java:25-27`). No other raider overrides it —
/// measured: `grep -rn getAttackDelayModifier core/entity/mobs/` finds exactly
/// those two, plus the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delay {
    /// The interface default, `1`.
    Interface,
    /// `2`, the archer amazons' own.
    Doubled,
}

impl Delay {
    /// The number, with the line it is read from.
    pub fn value(self) -> TunedF {
        match self {
            Delay::Interface => TunedF::new(1.0, "api/entity/mobs/IRangedMobEntity.java:17"),
            Delay::Doubled => TunedF::new(
                2.0,
                "core/entity/mobs/raider/amazons/EntityArcherAmazonRaider.java:25-27",
            ),
        }
    }
}

// ---------------------------------------------------------------------------
// 4. The template decision — the port's own, said out loud
// ---------------------------------------------------------------------------

/// The vanilla mob a **melee** raider's `entity_type` copies. Port decision: the
/// closest vanilla humanoid that holds a melee weapon.
pub const TEMPLATE_MELEE: &str = "minecraft:zombie";

/// The vanilla mob a **ranged** raider's `entity_type` copies. Port decision: the
/// only vanilla bow-user.
pub const TEMPLATE_RANGED: &str = "minecraft:skeleton";

/// The vanilla mob a **drowned** raider's `entity_type` copies — it is the only
/// vanilla type that swims and fights underwater. Port decision.
pub const TEMPLATE_DROWNED: &str = "minecraft:drowned";

/// The template a `(stock, ranged)` pair gets, in one place.
///
/// Drowned wins over ranged: a drowned archer is a `minecraft:drowned` holding a
/// bow, not a skeleton that swims. [`KINDS`] carries the answer in its
/// `template` column so the table can be read without running this, and
/// `tests::every_row_agrees_with_the_template_decision` refuses a drift between
/// the two.
pub const fn template_for(stock: Stock, ranged: bool) -> &'static str {
    if stock.drowned() {
        TEMPLATE_DROWNED
    } else if ranged {
        TEMPLATE_RANGED
    } else {
        TEMPLATE_MELEE
    }
}

// ---------------------------------------------------------------------------
// 5. One row of the table
// ---------------------------------------------------------------------------

/// One of the 36 raider types: a registry id, the class behind it, and the five
/// columns its 24-to-44-line Java file carries.
///
/// The struct is deliberately flat. A reviewed row reads like the Java file it
/// replaces, and a column a later tranche needs is one field, not one trait.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// The registry path, `"barbarian"` — the argument of the `build(...)` call at
    /// [`Kind::registered`], and the second half of the id.
    pub path: &'static str,
    /// The `ModEntities` field that holds the `EntityType`, `"BARBARIAN"`,
    /// declared at [`Kind::declared`].
    pub java_field: &'static str,
    /// The concrete class `EntityInitializer` hands the builder, `"EntityBarbarianRaider"`.
    pub java_class: &'static str,
    /// The `build(...)` call that registers it, `fichier.java:lignes`.
    pub registered: &'static str,
    /// The `ModEntities` field declaration, `fichier.java:ligne`.
    pub declared: &'static str,
    /// Which pair of abstract classes it descends from.
    pub stock: Stock,
    /// The primary role — a chief wins over the weapon it holds.
    pub role: Role,
    /// Whether this is one of the 18 **camp** types.
    ///
    /// **The class decides, not the name.** A camp type is registered with a
    /// concrete class whose family abstract extends
    /// `AbstractEntityMinecoloniesMonster` — `api/entity/mobs/barbarians/
    /// AbstractEntityBarbarian.java:15` against
    /// `AbstractEntityBarbarianRaider.java:15` (`AbstractEntityMinecoloniesRaider`),
    /// and `drownedpirate/AbstractDrownedEntityPirate.java:23` against
    /// `…Raider.java:23`. The two halves are separated by the `// Camp Raiders`
    /// comment in `api/entity/ModEntities.java:87` (declarations) and in
    /// `apiimp/initializer/EntityInitializer.java:253` (registrations). The `camp`
    /// prefix on the path is a naming convention that follows that split; it is
    /// not the rule, and this column is filled from the class each `build(...)`
    /// call names.
    pub camp: bool,
    /// Its `initStatsFor`, in [`super::stats`]'s vocabulary.
    ///
    /// **18 of the 36 rows are `Variant::None`** — measured 2026-11-18:
    /// `grep -rl initStatsFor` finds 10 concrete classes under `raider/` and 8
    /// under `camp/`, so 18 override and 18 do not. The 18 `None` rows are not all
    /// alike: 8 are simply classes that override nothing, and 10 are camp rows —
    /// of which **two**, `campshieldmaiden` and `campnorsemenarcher`, run the base
    /// rule even though their raid twin overrides it (see the two rows' notes).
    /// Counted once each: 8 raid + 10 camp = 18, and the two bare norsemen camps
    /// are inside that 10, not on top of it.
    pub variant: Variant,
    /// `mob instanceof IArcherMobEntity` — the marker `MobAIRegistry.java:54` and
    /// `RaiderMobUtils.java:165` both test. **Not** `role == Archer`: four chiefs
    /// carry it too.
    pub archer: bool,
    /// `getAttackDelayModifier()`.
    pub delay: Delay,
    /// Whether the constructor installs `new MovementHandler(this)` in place of the
    /// engine's move control — six types do (`raider/egyptians/EntityMummyRaider.java:24`,
    /// `raider/pirates/EntityPirateRaider.java:24`,
    /// `raider/drownedpirates/EntityDrownedPirateRaider.java:25`, and their three
    /// camp twins).
    pub movement_handler: bool,
    /// The vanilla mob the port's `entity_type` JSON copies — see
    /// [`template_for`], which is the decision this column records.
    pub template: &'static str,
    /// `Some(fichier.java:ligne)` when `DefaultDamageTypeProvider` registers a
    /// damage type whose path **is this type's path**; `None` when Java registers
    /// none.
    ///
    /// The value is a source and not an id because the id is [`Kind::path`]:
    /// `RaiderMeleeAI.java:45` derives the damage type from the entity's
    /// translation key, so a melee blow's type and the entity's own id are the
    /// same string. `None` for the three camp drowned pirates, which
    /// `DefaultDamageTypeProvider.java:67-85` never registers.
    pub damage_registered: Option<&'static str>,
}

impl Kind {
    /// The full registry id, `minecolonies:barbarian` — a real
    /// [`Identifier`], which is what a registry key or a `data/` file holds.
    ///
    /// `expect` and not `unwrap`: the 36 paths are lower-case ASCII literals
    /// validated by `tests::every_id_is_a_namespaced_identifier`, so a failure
    /// here is a port bug and not a file the game handed in. Same shape as
    /// `src/manager_02/guard_type.rs:72-79`.
    pub fn identifier(&self) -> Identifier {
        Identifier::from_parts(NAMESPACE, self.path)
            .expect("the 36 paths are lower-case ASCII, which the engine accepts")
    }

    /// The translation key Java derives the melee damage type from,
    /// `entity.minecolonies.barbarian` (`RaiderMeleeAI.java:43-45`).
    ///
    /// A `String` and not a `&'static str` because the format is the shape; the
    /// value is the type's own id.
    pub fn name_key(&self) -> String {
        format!("entity.{}.{}", NAMESPACE, self.path)
    }

    /// The `damage_type` a **melee** blow by this raider carries, or `None` when
    /// Java registers none.
    ///
    /// Derived, not stored: `RaiderMeleeAI.java:45` replaces
    /// `"entity.minecolonies."` in the name key, which leaves exactly
    /// [`Kind::path`]. The three camp drowned pirates answer `None` — a caller
    /// that must damage something with one of them has to pick a registered type
    /// and say so, which is what `MANQUANT.md` §8 asks the orchestrator to decide.
    ///
    /// One caveat, measured and kept: a drowned captain renamed « Davy Jones »
    /// (2 %, `EntityDrownedCaptainPirateRaider.java:37-40`) stops going through
    /// this path entirely and hits with vanilla's `minecraft:mob_attack`
    /// (`RaiderMeleeAI.java:47-50`).
    ///
    /// **A ranged raider never uses this id.** It fires an `AbstractArrow`
    /// (`RaiderRangedAI.java:106-123`), whose damage type is vanilla's
    /// `minecraft:arrow` with the shooter as its owner — so the 12 archer rows and
    /// 2 spearmen carry a `damage_type` they do not deal damage with. That is
    /// Java's behaviour and not a gap here: `minecraft:arrow` exists everywhere, so
    /// an archer raid hurts without any `minecolonies:` damage type.
    pub fn damage_type(&self) -> Option<Identifier> {
        self.damage_registered.map(|_| self.identifier())
    }

    /// The `RaiderType` this type answers, via its [`Stock`].
    pub const fn family(&self) -> Family {
        self.stock.raider_type()
    }

    /// `mob instanceof IRangedMobEntity` — true for an archer **and** a spearman,
    /// because `IArcherMobEntity` and `ISpearmanMobEntity` both extend it
    /// (`api/entity/mobs/IArcherMobEntity.java:6`,
    /// `ISpearmanMobEntity.java:6`).
    ///
    /// This is the question `RaiderRangedAI` is registered on
    /// (`MobAIRegistry.java:55`) and the one that decides whether
    /// [`crate::entity_mobs::equipment`]'s bow or spear can ever be used.
    pub const fn ranged(&self) -> bool {
        self.archer || matches!(self.role, Role::Spearman)
    }

    /// Whether this type receives `RaiderMeleeAI` — `!(mob instanceof
    /// IArcherMobEntity)` (`MobAIRegistry.java:54`).
    ///
    /// Note what it does **not** exclude: a spearman gets melee *and* ranged. And
    /// a chief gets melee only if it is not also an archer.
    pub const fn selects_melee_ai(&self) -> bool {
        !self.archer
    }

    /// Whether this type receives `RaiderRangedAI` (`MobAIRegistry.java:55`).
    pub const fn selects_ranged_ai(&self) -> bool {
        self.ranged()
    }

    /// Whether this type receives `FloatGoal` (`MobAIRegistry.java:49`:
    /// `!(mob instanceof AbstractDrownedEntityPirateRaider)`).
    ///
    /// **The raid drowned only.** The predicate names the *raid* abstract; a camp
    /// drowned pirate extends the camp one, so it floats like everything else.
    /// That asymmetry is in Java and is not smoothed here.
    pub const fn uses_float_goal(&self) -> bool {
        !(self.stock.drowned() && !self.camp)
    }

    /// Whether this type receives `RaiderWalkAI` — `mob instanceof
    /// AbstractEntityMinecoloniesRaider` (`MobAIRegistry.java:56`), i.e. a raid
    /// type. A camp type gets `CampWalkAI` instead (`:57`).
    ///
    /// **The same predicate decides the map's colour**, and it is the raid abstract
    /// it names: `entity instanceof AbstractEntityMinecoloniesRaider` colours the
    /// radar dot (`core/compatibility/journeymap/v6/JourneymapPlugin.java:147-159`,
    /// `v5/EventListener.java:157-165`), so a **camp** type is not a raider dot.
    /// The colour table itself lives in `crate::compatibility::markers::RaiderColor`
    /// and is not copied here; this method is the id → "is a raider" half it needs.
    pub const fn walks_toward_colony(&self) -> bool {
        !self.camp
    }

    /// Whether this type receives `CampWalkAI` (`MobAIRegistry.java:57`).
    pub const fn walks_in_camp(&self) -> bool {
        self.camp
    }

    /// Whether the item this type is handed is ever **read** by a goal.
    ///
    /// Exactly one line in the two AIs reads a hand: `RaiderRangedAI.canAttack`
    /// starts drawing only `if (!user.getMainHandItem().isEmpty())`
    /// (`core/entity/mobs/aitasks/RaiderRangedAI.java:169`). So a ranged raider with
    /// an empty main hand never raises its arm, and a **melee** raider's sword or axe
    /// is never read at all: it hits with the `mc_mob_damage` attribute
    /// (`RaiderMeleeAI.java:42`), and the item is decoration and an armour-slot
    /// attribute in vanilla's own layer.
    ///
    /// Kept as a named question so nobody "fixes" the melee weapons away: they are
    /// in the source whether or not a goal reads them, and the mummy's empty hand
    /// is the one case Java gives nothing to draw with.
    pub const fn weapon_is_read_by_a_goal(&self) -> bool {
        self.ranged()
    }
}

// ---------------------------------------------------------------------------
// 6. The 36 rows
// ---------------------------------------------------------------------------

/// Every raider type Java registers: the 18 raid types in `getRaiders()` order,
/// then the 18 camp types in `EntityInitializer` registration order.
///
/// **Read a row as its Java file.** `registered` and `declared` are the two lines
/// that prove the id, `stock` and `role`/`archer` are the markers the class
/// implements, `variant` is its `initStatsFor`, `movement_handler` is its
/// constructor, and `damage_registered` is whether `DefaultDamageTypeProvider`
/// gives it a type.
pub const KINDS: &[Kind] = &[
    // -- The 18 raid types, in `ModEntities.getRaiders()` order ---------------
    // `ModEntities.java:128`, `EntityInitializer.java:99-103`.
    Kind {
        path: "barbarian",
        java_field: "BARBARIAN",
        java_class: "EntityBarbarianRaider",
        registered: "apiimp/initializer/EntityInitializer.java:99-103",
        declared: "api/entity/ModEntities.java:37",
        stock: Stock::Barbarian,
        role: Role::Melee,
        camp: false,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:51"),
    },
    // `ModEntities.java:129`, `EntityInitializer.java:105-109`.
    Kind {
        path: "archerbarbarian",
        java_field: "ARCHERBARBARIAN",
        java_class: "EntityArcherBarbarianRaider",
        registered: "apiimp/initializer/EntityInitializer.java:105-109",
        declared: "api/entity/ModEntities.java:39",
        stock: Stock::Barbarian,
        role: Role::Archer,
        camp: false,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:48"),
    },
    // `ModEntities.java:130`, `EntityInitializer.java:111-115`.
    Kind {
        path: "chiefbarbarian",
        java_field: "CHIEFBARBARIAN",
        java_class: "EntityChiefBarbarianRaider",
        registered: "apiimp/initializer/EntityInitializer.java:111-115",
        declared: "api/entity/ModEntities.java:41",
        stock: Stock::Barbarian,
        role: Role::Chief,
        camp: false,
        variant: Variant::Chief,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:52"),
    },
    // `ModEntities.java:131` — **the archer amazon**, `EntityInitializer.java:171-175`.
    Kind {
        path: "amazon",
        java_field: "AMAZON",
        java_class: "EntityArcherAmazonRaider",
        registered: "apiimp/initializer/EntityInitializer.java:171-175",
        declared: "api/entity/ModEntities.java:63",
        stock: Stock::Amazon,
        role: Role::Archer,
        camp: false,
        variant: Variant::None,
        archer: true,
        delay: Delay::Doubled,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:45"),
    },
    // `ModEntities.java:132`, `EntityInitializer.java:177-181`.
    Kind {
        path: "amazonspearman",
        java_field: "AMAZONSPEARMAN",
        java_class: "EntityAmazonSpearmanRaider",
        registered: "apiimp/initializer/EntityInitializer.java:177-181",
        declared: "api/entity/ModEntities.java:65",
        stock: Stock::Amazon,
        role: Role::Spearman,
        camp: false,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:47"),
    },
    // `ModEntities.java:133`, `EntityInitializer.java:183-187`.
    Kind {
        path: "amazonchief",
        java_field: "AMAZONCHIEF",
        java_class: "EntityAmazonChiefRaider",
        registered: "apiimp/initializer/EntityInitializer.java:183-187",
        declared: "api/entity/ModEntities.java:67",
        stock: Stock::Amazon,
        role: Role::Chief,
        camp: false,
        variant: Variant::AmazonChief,
        // `IAmazonChief extends IChiefMobEntity, IArcherAmazon` (`IAmazonChief.java:8`)
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:46"),
    },
    // `ModEntities.java:134`, `EntityInitializer.java:153-157`.
    Kind {
        path: "mummy",
        java_field: "MUMMY",
        java_class: "EntityMummyRaider",
        registered: "apiimp/initializer/EntityInitializer.java:153-157",
        declared: "api/entity/ModEntities.java:51",
        stock: Stock::Egyptian,
        role: Role::Melee,
        camp: false,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        // `raider/egyptians/EntityMummyRaider.java:24`
        movement_handler: true,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:55"),
    },
    // `ModEntities.java:135`, `EntityInitializer.java:159-163`.
    Kind {
        path: "archermummy",
        java_field: "ARCHERMUMMY",
        java_class: "EntityArcherMummyRaider",
        registered: "apiimp/initializer/EntityInitializer.java:159-163",
        declared: "api/entity/ModEntities.java:55",
        stock: Stock::Egyptian,
        role: Role::Archer,
        camp: false,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:49"),
    },
    // `ModEntities.java:136`, `EntityInitializer.java:165-169`.
    Kind {
        path: "pharao",
        java_field: "PHARAO",
        java_class: "EntityPharaoRaider",
        registered: "apiimp/initializer/EntityInitializer.java:165-169",
        declared: "api/entity/ModEntities.java:53",
        stock: Stock::Egyptian,
        role: Role::Chief,
        camp: false,
        variant: Variant::Pharao,
        // `IPharaoEntity extends IChiefMobEntity, IArcherMummyEntity` (`IPharaoEntity.java:5`)
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:58"),
    },
    // `ModEntities.java:137`, `EntityInitializer.java:117-121`.
    Kind {
        path: "pirate",
        java_field: "PIRATE",
        java_class: "EntityPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:117-121",
        declared: "api/entity/ModEntities.java:43",
        stock: Stock::Pirate,
        role: Role::Melee,
        camp: false,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        // `raider/pirates/EntityPirateRaider.java:24`
        movement_handler: true,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:59"),
    },
    // `ModEntities.java:138`, `EntityInitializer.java:123-127`.
    Kind {
        path: "archerpirate",
        java_field: "ARCHERPIRATE",
        java_class: "EntityArcherPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:123-127",
        declared: "api/entity/ModEntities.java:47",
        stock: Stock::Pirate,
        role: Role::Archer,
        camp: false,
        variant: Variant::None,
        // `IArcherPirateEntity extends IPirateEntity, IArcherMobEntity`
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:50"),
    },
    // `ModEntities.java:139`, `EntityInitializer.java:129-133`.
    Kind {
        path: "chiefpirate",
        java_field: "CHIEFPIRATE",
        java_class: "EntityCaptainPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:129-133",
        declared: "api/entity/ModEntities.java:45",
        stock: Stock::Pirate,
        role: Role::Chief,
        camp: false,
        variant: Variant::PirateCaptain,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:53"),
    },
    // `ModEntities.java:140`, `EntityInitializer.java:210-214`.
    Kind {
        path: "shieldmaiden",
        java_field: "SHIELDMAIDEN",
        java_class: "EntityShieldmaidenRaider",
        registered: "apiimp/initializer/EntityInitializer.java:210-214",
        declared: "api/entity/ModEntities.java:59",
        stock: Stock::Norsemen,
        role: Role::Melee,
        camp: false,
        variant: Variant::Shieldmaiden,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:60"),
    },
    // `ModEntities.java:141`, `EntityInitializer.java:216-220`.
    Kind {
        path: "norsemenarcher",
        java_field: "NORSEMEN_ARCHER",
        java_class: "EntityNorsemenArcherRaider",
        registered: "apiimp/initializer/EntityInitializer.java:216-220",
        declared: "api/entity/ModEntities.java:57",
        stock: Stock::Norsemen,
        role: Role::Archer,
        camp: false,
        variant: Variant::NorsemenArcher,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:56"),
    },
    // `ModEntities.java:142`, `EntityInitializer.java:222-226`.
    Kind {
        path: "norsemenchief",
        java_field: "NORSEMEN_CHIEF",
        java_class: "EntityNorsemenChiefRaider",
        registered: "apiimp/initializer/EntityInitializer.java:222-226",
        declared: "api/entity/ModEntities.java:61",
        stock: Stock::Norsemen,
        role: Role::Chief,
        camp: false,
        variant: Variant::NorsemenChief,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:57"),
    },
    // `ModEntities.java:143`, `EntityInitializer.java:235-239`.
    Kind {
        path: "drownedpirate",
        java_field: "DROWNED_PIRATE",
        java_class: "EntityDrownedPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:235-239",
        declared: "api/entity/ModEntities.java:81",
        stock: Stock::Drowned,
        role: Role::Melee,
        camp: false,
        variant: Variant::Drowned,
        archer: false,
        delay: Delay::Interface,
        // `raider/drownedpirates/EntityDrownedPirateRaider.java:25`
        movement_handler: true,
        template: TEMPLATE_DROWNED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:63"),
    },
    // `ModEntities.java:144`, `EntityInitializer.java:241-245`.
    Kind {
        path: "drownedarcherpirate",
        java_field: "DROWNED_ARCHERPIRATE",
        java_class: "EntityDrownedArcherPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:241-245",
        declared: "api/entity/ModEntities.java:85",
        stock: Stock::Drowned,
        role: Role::Archer,
        camp: false,
        variant: Variant::Drowned,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_DROWNED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:64"),
    },
    // `ModEntities.java:145`, `EntityInitializer.java:247-251`.
    Kind {
        path: "drownedchiefpirate",
        java_field: "DROWNED_CHIEFPIRATE",
        java_class: "EntityDrownedCaptainPirateRaider",
        registered: "apiimp/initializer/EntityInitializer.java:247-251",
        declared: "api/entity/ModEntities.java:83",
        stock: Stock::Drowned,
        role: Role::Chief,
        camp: false,
        variant: Variant::DrownedCaptain,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_DROWNED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:65"),
    },
    // -- The 18 camp types, in `EntityInitializer` registration order ----------
    // `ModEntities.java:89`, `EntityInitializer.java:255-259`.
    Kind {
        path: "campbarbarian",
        java_field: "CAMP_BARBARIAN",
        java_class: "EntityBarbarian",
        registered: "apiimp/initializer/EntityInitializer.java:255-259",
        declared: "api/entity/ModEntities.java:89",
        stock: Stock::Barbarian,
        role: Role::Melee,
        camp: true,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:71"),
    },
    // `ModEntities.java:91`, `EntityInitializer.java:261-265`.
    Kind {
        path: "camparcherbarbarian",
        java_field: "CAMP_ARCHERBARBARIAN",
        java_class: "EntityArcherBarbarian",
        registered: "apiimp/initializer/EntityInitializer.java:261-265",
        declared: "api/entity/ModEntities.java:91",
        stock: Stock::Barbarian,
        role: Role::Archer,
        camp: true,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:73"),
    },
    // `ModEntities.java:93`, `EntityInitializer.java:267-271`.
    Kind {
        path: "campchiefbarbarian",
        java_field: "CAMP_CHIEFBARBARIAN",
        java_class: "EntityChiefBarbarian",
        registered: "apiimp/initializer/EntityInitializer.java:267-271",
        declared: "api/entity/ModEntities.java:93",
        stock: Stock::Barbarian,
        role: Role::Chief,
        camp: true,
        variant: Variant::Chief,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:72"),
    },
    // `ModEntities.java:95`, `EntityInitializer.java:273-277`.
    Kind {
        path: "camppirate",
        java_field: "CAMP_PIRATE",
        java_class: "EntityPirate",
        registered: "apiimp/initializer/EntityInitializer.java:273-277",
        declared: "api/entity/ModEntities.java:95",
        stock: Stock::Pirate,
        role: Role::Melee,
        camp: true,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        // `camp/pirates/EntityPirate.java:24`
        movement_handler: true,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:79"),
    },
    // `ModEntities.java:99`, `EntityInitializer.java:279-283`.
    Kind {
        path: "camparcherpirate",
        java_field: "CAMP_ARCHERPIRATE",
        java_class: "EntityArcherPirate",
        registered: "apiimp/initializer/EntityInitializer.java:279-283",
        declared: "api/entity/ModEntities.java:99",
        stock: Stock::Pirate,
        role: Role::Archer,
        camp: true,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:80"),
    },
    // `ModEntities.java:97`, `EntityInitializer.java:285-289`.
    Kind {
        path: "campchiefpirate",
        java_field: "CAMP_CHIEFPIRATE",
        java_class: "EntityCaptainPirate",
        registered: "apiimp/initializer/EntityInitializer.java:285-289",
        declared: "api/entity/ModEntities.java:97",
        stock: Stock::Pirate,
        role: Role::Chief,
        camp: true,
        variant: Variant::PirateCaptain,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:81"),
    },
    // `ModEntities.java:101` — **the archer amazon again**, `EntityInitializer.java:291-295`.
    Kind {
        path: "campamazon",
        java_field: "CAMP_AMAZON",
        java_class: "EntityArcherAmazon",
        registered: "apiimp/initializer/EntityInitializer.java:291-295",
        declared: "api/entity/ModEntities.java:101",
        stock: Stock::Amazon,
        role: Role::Archer,
        camp: true,
        variant: Variant::None,
        archer: true,
        delay: Delay::Doubled,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:67"),
    },
    // `ModEntities.java:103`, `EntityInitializer.java:297-301`.
    Kind {
        path: "campamazonspearman",
        java_field: "CAMP_AMAZONSPEARMAN",
        java_class: "EntityAmazonSpearman",
        registered: "apiimp/initializer/EntityInitializer.java:297-301",
        declared: "api/entity/ModEntities.java:103",
        stock: Stock::Amazon,
        role: Role::Spearman,
        camp: true,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:69"),
    },
    // `ModEntities.java:105`, `EntityInitializer.java:303-307`.
    Kind {
        path: "campamazonchief",
        java_field: "CAMP_AMAZONCHIEF",
        java_class: "EntityAmazonChief",
        registered: "apiimp/initializer/EntityInitializer.java:303-307",
        declared: "api/entity/ModEntities.java:105",
        stock: Stock::Amazon,
        role: Role::Chief,
        camp: true,
        variant: Variant::AmazonChief,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:68"),
    },
    // `ModEntities.java:107`, `EntityInitializer.java:309-313`.
    Kind {
        path: "campmummy",
        java_field: "CAMP_MUMMY",
        java_class: "EntityMummy",
        registered: "apiimp/initializer/EntityInitializer.java:309-313",
        declared: "api/entity/ModEntities.java:107",
        stock: Stock::Egyptian,
        role: Role::Melee,
        camp: true,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        // `camp/egyptians/EntityMummy.java:24`
        movement_handler: true,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:75"),
    },
    // `ModEntities.java:111`, `EntityInitializer.java:315-319`.
    Kind {
        path: "camparchermummy",
        java_field: "CAMP_ARCHERMUMMY",
        java_class: "EntityArcherMummy",
        registered: "apiimp/initializer/EntityInitializer.java:315-319",
        declared: "api/entity/ModEntities.java:111",
        stock: Stock::Egyptian,
        role: Role::Archer,
        camp: true,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:76"),
    },
    // `ModEntities.java:109`, `EntityInitializer.java:321-325`.
    Kind {
        path: "camppharao",
        java_field: "CAMP_PHARAO",
        java_class: "EntityPharao",
        registered: "apiimp/initializer/EntityInitializer.java:321-325",
        declared: "api/entity/ModEntities.java:109",
        stock: Stock::Egyptian,
        role: Role::Chief,
        camp: true,
        variant: Variant::Pharao,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:77"),
    },
    // `ModEntities.java:115`, `EntityInitializer.java:327-331`.
    //
    // **Asymmetry 1 of the two §2.5 measures.** The raid shieldmaiden reduces its
    // health and sets armour 15 (`raider/norsemen/EntityShieldmaidenRaider.java:31-32`);
    // this one overrides **nothing** and runs the base rule. It is not a copy.
    Kind {
        path: "campshieldmaiden",
        java_field: "CAMP_SHIELDMAIDEN",
        java_class: "EntityShieldmaiden",
        registered: "apiimp/initializer/EntityInitializer.java:327-331",
        declared: "api/entity/ModEntities.java:115",
        stock: Stock::Norsemen,
        role: Role::Melee,
        camp: true,
        variant: Variant::None,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:85"),
    },
    // `ModEntities.java:113`, `EntityInitializer.java:333-337`.
    //
    // **Asymmetry 2.** The raid norsemen archer divides its health by 1.25
    // (`raider/norsemen/EntityNorsemenArcherRaider.java:30`); the camp one does
    // not override `initStatsFor` at all.
    Kind {
        path: "campnorsemenarcher",
        java_field: "CAMP_NORSEMEN_ARCHER",
        java_class: "EntityNorsemenArcher",
        registered: "apiimp/initializer/EntityInitializer.java:333-337",
        declared: "api/entity/ModEntities.java:113",
        stock: Stock::Norsemen,
        role: Role::Archer,
        camp: true,
        variant: Variant::None,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_RANGED,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:83"),
    },
    // `ModEntities.java:117`, `EntityInitializer.java:339-343`.
    //
    // The camp norsemen chief is a **plain** chief: `difficulty * CHIEF_BONUS_ARMOR`
    // with no `BASE_NORSE_ARMOR`, and the plain rule's health `* 1.5` — which is
    // **not** what the raid chief does (`camp/norsemen/EntityNorsemenChief.java:32-36`
    // against `raider/norsemen/EntityNorsemenChiefRaider.java:38,41`). Only the raid
    // chief adds 15 and keeps the health it was handed — hence `Variant::Chief`
    // here and `Variant::NorsemenChief` above. The two rows differ on two of the
    // three numbers, not one.
    Kind {
        path: "campnorsemenchief",
        java_field: "CAMP_NORSEMEN_CHIEF",
        java_class: "EntityNorsemenChief",
        registered: "apiimp/initializer/EntityInitializer.java:339-343",
        declared: "api/entity/ModEntities.java:117",
        stock: Stock::Norsemen,
        role: Role::Chief,
        camp: true,
        variant: Variant::Chief,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_MELEE,
        damage_registered: Some("core/generation/defaults/DefaultDamageTypeProvider.java:84"),
    },
    // `ModEntities.java:119`, `EntityInitializer.java:345-349`.
    //
    // **A registered type with no `damage_type`.** See the module note: nothing
    // answers `minecolonies:campdrownedpirate`.
    Kind {
        path: "campdrownedpirate",
        java_field: "CAMP_DROWNED_PIRATE",
        java_class: "EntityDrownedPirate",
        registered: "apiimp/initializer/EntityInitializer.java:345-349",
        declared: "api/entity/ModEntities.java:119",
        stock: Stock::Drowned,
        role: Role::Melee,
        camp: true,
        variant: Variant::Drowned,
        archer: false,
        delay: Delay::Interface,
        // `camp/drownedpirates/EntityDrownedPirate.java:25`
        movement_handler: true,
        template: TEMPLATE_DROWNED,
        damage_registered: None,
    },
    // `ModEntities.java:123`, `EntityInitializer.java:351-355`.
    Kind {
        path: "campdrownedarcherpirate",
        java_field: "CAMP_DROWNED_ARCHERPIRATE",
        java_class: "EntityDrownedArcherPirate",
        registered: "apiimp/initializer/EntityInitializer.java:351-355",
        declared: "api/entity/ModEntities.java:123",
        stock: Stock::Drowned,
        role: Role::Archer,
        camp: true,
        variant: Variant::Drowned,
        archer: true,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_DROWNED,
        damage_registered: None,
    },
    // `ModEntities.java:121`, `EntityInitializer.java:357-361`.
    Kind {
        path: "campdrownedchiefpirate",
        java_field: "CAMP_DROWNED_CHIEFPIRATE",
        java_class: "EntityDrownedCaptainPirate",
        registered: "apiimp/initializer/EntityInitializer.java:357-361",
        declared: "api/entity/ModEntities.java:121",
        stock: Stock::Drowned,
        role: Role::Chief,
        camp: true,
        variant: Variant::DrownedCaptain,
        archer: false,
        delay: Delay::Interface,
        movement_handler: false,
        template: TEMPLATE_DROWNED,
        damage_registered: None,
    },
];

/// How many types one side of the table holds — `18` each, measured
/// (`grep -cE 'core/entity/mobs/(raider|camp)/.*/Entity.*\.java'`).
pub const RAID_COUNT: usize = 18;

/// The same for the camp side.
pub const CAMP_COUNT: usize = 18;

/// The type a registry path names, or `None` — the answer a registry lookup gives
/// for an id nobody registered.
pub fn from_path(path: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.path == path)
}

/// The type a full id names, or `None`. **The namespace is part of the key**:
/// `mystery:barbarian` is not `minecolonies:barbarian`, and a bare `barbarian`
/// parses as `minecraft:barbarian` and is not either.
pub fn from_identifier(id: &Identifier) -> Option<&'static Kind> {
    if id.namespace() != NAMESPACE {
        return None;
    }
    from_path(id.path())
}

/// The 18 raid types, in `getRaiders()` order.
pub fn raiders() -> impl Iterator<Item = &'static Kind> {
    KINDS.iter().filter(|kind| !kind.camp)
}

/// The 18 camp types, in registration order.
pub fn camps() -> impl Iterator<Item = &'static Kind> {
    KINDS.iter().filter(|kind| kind.camp)
}

// ---------------------------------------------------------------------------
// 7. Tests — no game, no host, no file written
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// The start line of a `fichier.java:début-fin` citation — `:255` for
    /// `EntityInitializer.java:255-259`. Local to this module's tests: the
    /// tranche may not edit `tests.rs`, and T1's file has no such helper.
    fn start_line_of(source: &str) -> u32 {
        let tail = source
            .rsplit_once(':')
            .map(|(_, tail)| tail)
            .unwrap_or_else(|| panic!("{source} has no line"));
        let first = tail.split_once('-').map(|(first, _)| first).unwrap_or(tail);
        first
            .parse()
            .unwrap_or_else(|_| panic!("{source} does not end in a line number"))
    }

    /// The tag file the orchestrator already wrote, read at compile time so the
    /// two halves cannot drift silently: it promises 18 ids and the table must
    /// hold exactly those 18. `GAP_RAIDS.md:66-69` measured that the tag existed
    /// for zero types; this is the check that says the code caught up.
    const RAIDERS_TAG: &str =
        include_str!("../../data/minecolonies/tags/entity_types/raiders.json");

    fn kind(path: &str) -> &'static Kind {
        from_path(path).unwrap_or_else(|| panic!("{path} is in the table"))
    }

    fn paths(camp: bool) -> Vec<&'static str> {
        KINDS
            .iter()
            .filter(|kind| kind.camp == camp)
            .map(|kind| kind.path)
            .collect()
    }

    #[test]
    fn there_are_thirty_six_types_eighteen_and_eighteen() {
        // `grep -c 'MobCategory.MONSTER' EntityInitializer.java` = 36, and the two
        // directories hold 18 concrete classes each (`GAP_RAIDS.md:186-190`).
        assert_eq!(KINDS.len(), 36);
        assert_eq!(RAID_COUNT + CAMP_COUNT, KINDS.len());
        assert_eq!(raiders().count(), RAID_COUNT);
        assert_eq!(camps().count(), CAMP_COUNT);
    }

    #[test]
    fn every_path_is_unique_and_namespaced() {
        for (position, one) in KINDS.iter().enumerate() {
            let id = one.identifier();
            assert_eq!(id.namespace(), NAMESPACE, "{}", one.path);
            assert_eq!(id.path(), one.path);
            assert_eq!(id.to_string(), format!("{}:{}", NAMESPACE, one.path));
            assert_eq!(from_path(one.path).map(|k| k.path), Some(one.path));
            assert_eq!(from_identifier(&id).map(|k| k.path), Some(one.path));
            for other in &KINDS[position + 1..] {
                assert_ne!(one.path, other.path, "two rows share a path");
            }
        }
    }

    #[test]
    fn a_foreign_namespace_is_not_one_of_ours() {
        let alien = Identifier::parse("mystery:barbarian").expect("a literal id parses");
        assert_eq!(from_identifier(&alien), None);
        // A bare path parses as `minecraft:`, so it is not ours either.
        let vanilla = Identifier::parse("barbarian").expect("a literal id parses");
        assert_eq!(from_identifier(&vanilla), None);
        assert_eq!(from_path("unicorn"), None);
    }

    #[test]
    fn the_eighteen_raid_rows_follow_get_raiders() {
        // `ModEntities.getRaiders()` (`api/entity/ModEntities.java:125-148`), read
        // in order. Java writes the last entry without a trailing comma, which is
        // why a naive `grep -c ',$'` answers 17 and not 18.
        assert_eq!(
            paths(false),
            [
                "barbarian",
                "archerbarbarian",
                "chiefbarbarian",
                "amazon",
                "amazonspearman",
                "amazonchief",
                "mummy",
                "archermummy",
                "pharao",
                "pirate",
                "archerpirate",
                "chiefpirate",
                "shieldmaiden",
                "norsemenarcher",
                "norsemenchief",
                "drownedpirate",
                "drownedarcherpirate",
                "drownedchiefpirate",
            ]
        );
    }

    #[test]
    fn the_camp_rows_follow_the_initializer_and_are_registered_after_the_raid() {
        // Java has no camp list, so the order that is verifiable is the
        // registration order: `EntityInitializer.java:255-361`, increasing.
        let mut previous = 0;
        for one in camps() {
            let line = start_line_of(one.registered);
            assert!(
                line > previous,
                "{} cites :{} after :{}",
                one.path, line, previous
            );
            previous = line;
        }
        let first_camp = start_line_of(kind("campbarbarian").registered);
        for one in raiders() {
            assert!(
                start_line_of(one.registered) < first_camp,
                "{} is a raid row registered after the first camp",
                one.path
            );
        }
    }

    /// The 18 camp declarations of `api/entity/ModEntities.java`, measured there on
    /// 2026-11-18: `(path, Java field, line)`, in the table's own order.
    ///
    /// **The declaration lines are not monotonic, and that is the trap this table
    /// is here for.** `EntityInitializer` registers the camp pirates *archer
    /// before captain* (`:279` then `:285`), while `ModEntities` declares them
    /// *captain before archer* (`:97` then `:99`); the same inversion happens for
    /// the egyptians (`:315` mummy archer, `:321` pharaoh) and the norsemen
    /// (`:333` archer, `:339` chief). A reader who assumes the two sequences rise
    /// together gets 17 of the 18 comments wrong — which is exactly what the
    /// comments above the camp rows did until this audit. `declared` itself was
    /// always right; the comments were not, and a comment cannot be asserted.
    const CAMP_DECLARATIONS: [(&str, &str, u32); CAMP_COUNT] = [
        ("campbarbarian", "CAMP_BARBARIAN", 89),
        ("camparcherbarbarian", "CAMP_ARCHERBARBARIAN", 91),
        ("campchiefbarbarian", "CAMP_CHIEFBARBARIAN", 93),
        ("camppirate", "CAMP_PIRATE", 95),
        ("camparcherpirate", "CAMP_ARCHERPIRATE", 99),
        ("campchiefpirate", "CAMP_CHIEFPIRATE", 97),
        ("campamazon", "CAMP_AMAZON", 101),
        ("campamazonspearman", "CAMP_AMAZONSPEARMAN", 103),
        ("campamazonchief", "CAMP_AMAZONCHIEF", 105),
        ("campmummy", "CAMP_MUMMY", 107),
        ("camparchermummy", "CAMP_ARCHERMUMMY", 111),
        ("camppharao", "CAMP_PHARAO", 109),
        ("campshieldmaiden", "CAMP_SHIELDMAIDEN", 115),
        ("campnorsemenarcher", "CAMP_NORSEMEN_ARCHER", 113),
        ("campnorsemenchief", "CAMP_NORSEMEN_CHIEF", 117),
        ("campdrownedpirate", "CAMP_DROWNED_PIRATE", 119),
        ("campdrownedarcherpirate", "CAMP_DROWNED_ARCHERPIRATE", 123),
        ("campdrownedchiefpirate", "CAMP_DROWNED_CHIEFPIRATE", 121),
    ];

    #[test]
    fn every_camp_row_cites_the_declaration_line_it_was_measured_on() {
        let rows: Vec<&Kind> = camps().collect();
        assert_eq!(rows.len(), CAMP_DECLARATIONS.len());
        for (row, (path, field, line)) in rows.iter().zip(CAMP_DECLARATIONS) {
            assert_eq!(row.path, path, "the table order moved");
            assert_eq!(row.java_field, field, "{path}");
            assert_eq!(
                row.declared,
                format!("api/entity/ModEntities.java:{line}"),
                "{path} declares its field on line {line}"
            );
        }
        // The two orders really do differ, which is what the test is about: the
        // registration lines rise with the table, the declaration lines do not.
        let declared: Vec<u32> = camps().map(|one| start_line_of(one.declared)).collect();
        assert!(
            declared.windows(2).any(|pair| pair[1] < pair[0]),
            "the camp declaration lines are not monotonic and this test would then be useless"
        );
    }

    #[test]
    fn every_row_cites_the_two_files_that_prove_its_id() {
        for one in KINDS {
            assert!(
                one.registered
                    .starts_with("apiimp/initializer/EntityInitializer.java:"),
                "{}",
                one.path
            );
            assert!(
                one.declared.starts_with("api/entity/ModEntities.java:"),
                "{}",
                one.path
            );
            assert!(!one.java_field.is_empty(), "{}", one.path);
            assert!(!one.java_class.is_empty(), "{}", one.path);
            // The class name is a class, not a path: no dots, no slash.
            assert!(!one.java_class.contains('.'), "{}", one.path);
        }
    }

    #[test]
    fn the_tag_file_lists_exactly_the_eighteen_raid_ids() {
        assert_eq!(
            RAIDERS_TAG.matches("\"minecolonies:").count(),
            RAID_COUNT,
            "the tag has 18 values; a 19th or a missing one is a drift"
        );
        for one in raiders() {
            let quoted = format!("\"{}:{}\"", NAMESPACE, one.path);
            assert!(RAIDERS_TAG.contains(&quoted), "{} is not in the tag", one.path);
        }
    }

    #[test]
    fn the_tag_names_no_camp_type() {
        // It is the `raiders` tag, and a camp type is not a raider.
        for one in camps() {
            let quoted = format!("\"{}:{}\"", NAMESPACE, one.path);
            assert!(!RAIDERS_TAG.contains(&quoted), "{} is not a raider", one.path);
        }
    }

    #[test]
    fn the_five_families_split_six_six_six_six_and_twelve() {
        // Five `RaiderType` values, and the drowned are pirates:
        // 6 amazon, 6 barbarian, 6 egyptian, 6 norseman, 12 pirate (6 + 6 drowned).
        let mut amazon = 0;
        let mut barbarian = 0;
        let mut egyptian = 0;
        let mut norseman = 0;
        let mut pirate = 0;
        let mut drowned = 0;
        for one in KINDS {
            match one.family() {
                Family::Amazon => amazon += 1,
                Family::Barbarian => barbarian += 1,
                Family::Egyptian => egyptian += 1,
                Family::Norseman => norseman += 1,
                Family::Pirate => pirate += 1,
            }
            if one.stock.drowned() {
                drowned += 1;
            }
        }
        assert_eq!((amazon, barbarian, egyptian, norseman), (6, 6, 6, 6));
        assert_eq!(pirate, 12);
        assert_eq!(drowned, 6);
        // Six stocks, three types per (stock, camp) cell: an archer, a melee or
        // spearman, and a chief.
        for stock in Stock::ALL {
            for camp in [false, true] {
                let count = KINDS
                    .iter()
                    .filter(|kind| kind.stock == stock && kind.camp == camp)
                    .count();
                assert_eq!(count, 3, "{stock:?} camp={camp}");
            }
        }
    }

    #[test]
    fn the_roles_split_ten_twelve_two_and_twelve() {
        let count = |role: Role| KINDS.iter().filter(|kind| kind.role == role).count();
        assert_eq!(count(Role::Melee), 10);
        assert_eq!(count(Role::Archer), 12);
        assert_eq!(count(Role::Spearman), 2);
        assert_eq!(count(Role::Chief), 12);
        assert_eq!(
            Role::ALL.iter().map(|role| count(*role)).sum::<usize>(),
            KINDS.len()
        );
    }

    #[test]
    fn the_archer_marker_is_true_for_sixteen_and_not_only_for_the_archer_role() {
        assert_eq!(KINDS.iter().filter(|kind| kind.archer).count(), 16);
        // The four chiefs that keep an archer marker — the fact the whole file
        // turns on (`IAmazonChief.java:8`, `IPharaoEntity.java:5`).
        let chiefs_that_archer: Vec<&str> = KINDS
            .iter()
            .filter(|kind| kind.archer && kind.role == Role::Chief)
            .map(|kind| kind.path)
            .collect();
        assert_eq!(
            chiefs_that_archer,
            ["amazonchief", "pharao", "campamazonchief", "camppharao"]
        );
    }

    #[test]
    fn an_archer_is_never_told_to_melee_and_a_spearman_gets_both() {
        // `MobAIRegistry.java:54-55`.
        for one in KINDS {
            assert_eq!(one.selects_melee_ai(), !one.archer, "{}", one.path);
            assert_eq!(one.selects_ranged_ai(), one.ranged(), "{}", one.path);
            if one.archer {
                assert!(!one.selects_melee_ai(), "{}", one.path);
                assert!(one.selects_ranged_ai(), "{}", one.path);
            }
        }
        for path in ["amazonspearman", "campamazonspearman"] {
            let one = kind(path);
            assert!(one.selects_melee_ai(), "{path} is ranged and not an archer");
            assert!(one.selects_ranged_ai(), "{path}");
        }
        assert_eq!(KINDS.iter().filter(|kind| kind.ranged()).count(), 18);
        assert_eq!(KINDS.iter().filter(|kind| kind.selects_melee_ai()).count(), 20);
    }

    #[test]
    fn a_camp_walks_in_its_camp_and_a_raid_walks_to_the_colony() {
        // `MobAIRegistry.java:56-57`, the `instanceof AbstractEntityMinecoloniesRaider`
        // split.
        for one in KINDS {
            assert_eq!(one.walks_toward_colony(), !one.camp, "{}", one.path);
            assert_eq!(one.walks_in_camp(), one.camp, "{}", one.path);
            assert_ne!(one.walks_in_camp(), one.walks_toward_colony());
        }
    }

    #[test]
    fn only_the_raid_drowned_skip_the_float_goal() {
        // `MobAIRegistry.java:49` names `AbstractDrownedEntityPirateRaider`, the
        // raid class; the camp one floats.
        for one in KINDS {
            let expected = !(one.stock.drowned() && !one.camp);
            assert_eq!(one.uses_float_goal(), expected, "{}", one.path);
        }
        assert!(!kind("drownedpirate").uses_float_goal());
        assert!(!kind("drownedarcherpirate").uses_float_goal());
        assert!(!kind("drownedchiefpirate").uses_float_goal());
        assert!(kind("campdrownedpirate").uses_float_goal());
    }

    #[test]
    fn a_melee_damage_type_is_the_types_own_id_and_three_have_none() {
        let with = KINDS
            .iter()
            .filter(|kind| kind.damage_type().is_some())
            .count();
        assert_eq!(with, 33);
        let without: Vec<&str> = KINDS
            .iter()
            .filter(|kind| kind.damage_type().is_none())
            .map(|kind| kind.path)
            .collect();
        assert_eq!(
            without,
            [
                "campdrownedpirate",
                "campdrownedarcherpirate",
                "campdrownedchiefpirate"
            ]
        );
        for one in KINDS {
            match one.damage_type() {
                Some(id) => {
                    // `RaiderMeleeAI.java:45`: the name key minus its prefix.
                    assert_eq!(id.namespace(), NAMESPACE);
                    assert_eq!(id.path(), one.path, "{}", one.path);
                    assert_eq!(
                        one.name_key().strip_prefix("entity.minecolonies."),
                        Some(one.path)
                    );
                    assert_eq!(one.name_key(), format!("entity.minecolonies.{}", one.path));
                }
                None => assert!(one.damage_registered.is_none(), "{}", one.path),
            }
        }
    }

    #[test]
    fn every_registered_damage_type_cites_the_provider() {
        for one in KINDS {
            if let Some(source) = one.damage_registered {
                assert!(
                    source.starts_with("core/generation/defaults/DefaultDamageTypeProvider.java:"),
                    "{}",
                    one.path
                );
                let line = start_line_of(source);
                // The raid block is `:45-65`, the camp block `:67-85`.
                assert!((45..=85).contains(&line), "{} cites :{}", one.path, line);
            }
        }
    }

    #[test]
    fn the_attack_delay_doubles_for_exactly_the_two_archer_amazons() {
        for one in KINDS {
            let expected = if one.path == "amazon" || one.path == "campamazon" {
                Delay::Doubled
            } else {
                Delay::Interface
            };
            assert_eq!(one.delay, expected, "{}", one.path);
        }
        assert_eq!(Delay::Interface.value().value, 1.0);
        assert_eq!(Delay::Doubled.value().value, 2.0);
        // The doubled delay is the archer amazons' own, and only theirs:
        // `grep -rn getAttackDelayModifier core/entity/mobs/` finds two classes.
        for one in KINDS {
            if one.delay == Delay::Doubled {
                assert!(one.archer, "{} doubles a delay it never uses", one.path);
            }
        }
        assert_eq!(KINDS.iter().filter(|k| k.delay == Delay::Doubled).count(), 2);
    }

    #[test]
    fn six_types_install_a_movement_handler() {
        let handlers: Vec<&str> = KINDS
            .iter()
            .filter(|kind| kind.movement_handler)
            .map(|kind| kind.path)
            .collect();
        assert_eq!(
            handlers,
            [
                "mummy",
                "pirate",
                "drownedpirate",
                "camppirate",
                "campmummy",
                "campdrownedpirate"
            ]
        );
    }

    #[test]
    fn eighteen_rows_run_the_base_rule_and_eighteen_override_it() {
        // Measured 2026-11-18: `grep -rl initStatsFor` finds **10** concrete
        // classes under `core/entity/mobs/raider/` and **8** under
        // `core/entity/mobs/camp/`, so 18 of the 36 rows override `initStatsFor`
        // and 18 run `AbstractEntityMinecoloniesMonster.java:243-252` as-is. The
        // two bare camp norsemen files are **inside** the 18 `None` rows, not on
        // top of them — the doc of `Kind::variant` said "18, plus the two" until
        // this audit.
        let none = KINDS.iter().filter(|one| one.variant == Variant::None).count();
        assert_eq!(none, 18, "{} rows run the base rule", none);
        assert_eq!(KINDS.len() - none, 18, "and 18 override it");
        // Split by side, so a raid row losing its variant cannot hide behind a camp
        // row gaining one: 8 raid rows and 10 camp rows.
        assert_eq!(raiders().filter(|one| one.variant == Variant::None).count(), 8);
        assert_eq!(camps().filter(|one| one.variant == Variant::None).count(), 10);
        // And the two that are `None` *because Java left them bare*, not because
        // their class has no counterpart: their raid twins do override.
        for path in ["campshieldmaiden", "campnorsemenarcher"] {
            assert_eq!(kind(path).variant, Variant::None, "{path}");
            let raid = &path["camp".len()..];
            assert_ne!(kind(raid).variant, Variant::None, "{raid} overrides it");
        }
    }

    #[test]
    fn the_two_norsemen_asymmetries_are_the_opposite_way_round() {
        // §2.5: the raid files override, the camp files are bare.
        assert_eq!(kind("shieldmaiden").variant, Variant::Shieldmaiden);
        assert_eq!(kind("campshieldmaiden").variant, Variant::None);
        assert_eq!(kind("norsemenarcher").variant, Variant::NorsemenArcher);
        assert_eq!(kind("campnorsemenarcher").variant, Variant::None);
        // And no camp row equals its raid twin on the whole row.
        for raid in raiders() {
            let twin_path = format!("camp{}", raid.path);
            if let Some(camp) = from_path(&twin_path) {
                assert_ne!(*raid, *camp, "{twin_path} is a copy of its raid twin");
            }
        }
    }

    #[test]
    fn every_camp_row_has_its_raid_twin_and_the_reverse() {
        for one in KINDS {
            let twin = if one.camp {
                one.path.strip_prefix("camp").unwrap_or("")
            } else {
                ""
            };
            if one.camp {
                assert!(from_path(twin).is_some(), "{} has no raid twin", one.path);
            } else {
                let camp_path = format!("camp{}", one.path);
                assert!(
                    from_path(&camp_path).is_some(),
                    "{} has no camp twin",
                    one.path
                );
            }
        }
    }

    #[test]
    fn the_norsemen_chief_is_the_only_family_chief_that_differs_between_sides() {
        // §2.5 V3: `NorsemenChief` (raid, +15 armour) against `Chief` (camp).
        assert_eq!(kind("norsemenchief").variant, Variant::NorsemenChief);
        assert_eq!(kind("campnorsemenchief").variant, Variant::Chief);
        // The other five chiefs are the same rule on both sides.
        for (raid, camp) in [
            ("chiefbarbarian", "campchiefbarbarian"),
            ("amazonchief", "campamazonchief"),
            ("pharao", "camppharao"),
            ("chiefpirate", "campchiefpirate"),
            ("drownedchiefpirate", "campdrownedchiefpirate"),
        ] {
            assert_eq!(kind(raid).variant, kind(camp).variant, "{raid} / {camp}");
        }
    }

    #[test]
    fn every_row_agrees_with_the_template_decision() {
        for one in KINDS {
            assert_eq!(
                one.template,
                template_for(one.stock, one.ranged()),
                "{}",
                one.path
            );
        }
        // The three constants, and no invented fourth.
        assert_eq!(TEMPLATE_MELEE, "minecraft:zombie");
        assert_eq!(TEMPLATE_RANGED, "minecraft:skeleton");
        assert_eq!(TEMPLATE_DROWNED, "minecraft:drowned");
        // A drowned archer is drowned before it is ranged.
        assert_eq!(
            template_for(Stock::Drowned, true),
            TEMPLATE_DROWNED,
            "the drowned wins over the ranged"
        );
    }

    #[test]
    fn the_swim_speeds_are_the_six_the_abstracts_declare() {
        assert_eq!(Stock::Amazon.swim_speed().value, 1.9);
        assert_eq!(Stock::Barbarian.swim_speed().value, 2.0);
        assert_eq!(Stock::Egyptian.swim_speed().value, 1.7);
        assert_eq!(Stock::Norsemen.swim_speed().value, 2.3);
        assert_eq!(Stock::Pirate.swim_speed().value, 2.3);
        assert_eq!(Stock::Drowned.swim_speed().value, 3.0);
        // Every constant cites a file and a line, and the camp line is a
        // different line of a different file.
        for stock in Stock::ALL {
            assert!(stock.swim_speed().source.contains(".java:"));
            assert!(stock.swim_source().contains(".java:"));
            assert_ne!(stock.swim_speed().source, stock.swim_source());
        }
    }

    #[test]
    fn only_the_norsemen_and_the_pirates_roll_a_texture_index() {
        for one in KINDS {
            let roll = one.stock.texture_roll(one.camp);
            match one.stock {
                Stock::Amazon | Stock::Barbarian | Stock::Egyptian => {
                    assert_eq!(roll, None, "{}", one.path)
                }
                Stock::Norsemen => assert_eq!(roll.map(|t| t.v()), Some(3), "{}", one.path),
                Stock::Pirate | Stock::Drowned => {
                    assert_eq!(roll.map(|t| t.v()), Some(4), "{}", one.path)
                }
            }
        }
    }

    #[test]
    fn the_raider_type_names_are_the_five_of_the_enum() {
        assert_eq!(
            Family::ALL.map(Family::java_name),
            ["AMAZON", "BARBARIAN", "EGYPTIAN", "NORSEMAN", "PIRATE"]
        );
        for family in Family::ALL {
            assert!(family.source().contains(".java:"));
        }
        // The drowned stock answers PIRATE, like `AbstractDrownedEntityPirateRaider:108-111`.
        assert_eq!(Stock::Drowned.raider_type(), Family::Pirate);
        for stock in Stock::ALL {
            assert!(!stock.raid_class().is_empty());
            assert!(!stock.camp_class().is_empty());
            assert_ne!(stock.raid_class(), stock.camp_class());
        }
    }
}
