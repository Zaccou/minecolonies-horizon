//! The 43 files of `api/entity/mobs`, one row each: what the file *declares*, and
//! which class of `core/entity/mobs` carries that declaration in game.
//!
//! **Counted, not remembered.** `find api/entity/mobs -name '*.java' | wc -l` = **43**,
//! `… | xargs wc -l | tail -1` = **2 520** lines (measured 2026-11-23). The split is
//!
//! ```text
//!   2  abstract classes at the root   AbstractEntityMinecoloniesMonster, …Raider
//!   6  marker interfaces at the root  IArcherMobEntity … ISpearmanMobEntity
//!   1  registry interface             registry/IMobAIRegistry
//!   1  enum                           RaiderType
//!   1  utility class                  RaiderMobUtils
//!  30  five family folders           6 files each (2 abstract + 4 interfaces)
//!   2  drownedpirate/                 2 files, no interface of its own
//! ```
//!
//! **`drownedpirate/` has no interface, and that is the one structural surprise of
//! the package.** The other five families each declare four markers — a family
//! marker (`IAmazonEntity`), a melee, an archer and a chief — and a concrete class
//! implements the four it needs. The drowned pirates declare none: they implement
//! **the pirates'** markers (`drownedpirate/AbstractDrownedEntityPirate.java:23` is
//! only a superclass, and `EntityDrownedArcherPirateRaider implements
//! IArcherPirateEntity` — `core/entity/mobs/raider/drownedpirates/
//! EntityDrownedArcherPirateRaider.java:12`). So `RaiderMobUtils.setEquipment`
//! (`RaiderMobUtils.java:181`) treats a drowned pirate as a pirate, which is why it
//! gets the scimitar branch. A port that invents `IDrownedPirateEntity` splits a
//! family Java keeps whole.
//!
//! **What this table is not.** It is not the 36-type table
//! ([`crate::entity_mobs::types::KINDS`]): a *class* is not a *type*, and twelve
//! concrete classes per half share one abstract. It is not the arithmetic either —
//! [`crate::entity_mobs::stats`] owns what `initStatsFor` computes, and a row says
//! **which** override exists and where. [`core_impls`](Declaration::core_impls) is
//! the link: the concrete classes of `core/entity/mobs` that descend from a row.

use crate::entity_mobs::types::{Family, Stock};

/// The Java package this table reads, relative to
/// `minecolonies-src/src/main/java/com/minecolonies/`. Every [`Fact::source`] and
/// [`Declaration::file`] is relative to this folder.
pub const PACKAGE: &str = "api/entity/mobs";

/// How many `.java` files the package holds — the flagship count.
pub const FILE_COUNT: usize = 43;

/// Their total length, measured with `wc -l`.
pub const TOTAL_LINES: usize = 2_520;

/// What a file of the package declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An `abstract class` — the fourteen halves of the hierarchy.
    AbstractClass,
    /// An `interface` — a marker, or the one registry.
    Interface,
    /// `RaiderType`, the five-value enum Java indexes sounds and textures with.
    Enum,
    /// `RaiderMobUtils`, a final class with static methods.
    Utility,
}

/// Which folder of the package a file sits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// `api/entity/mobs/` itself.
    Root,
    /// `api/entity/mobs/registry/`.
    Registry,
    Amazons,
    Barbarians,
    DrownedPirate,
    Egyptians,
    Pirates,
    Vikings,
}

impl Group {
    /// The eight folders, in the order `find … | sort` walks them.
    pub const ALL: [Group; 8] = [
        Group::Root,
        Group::Registry,
        Group::Amazons,
        Group::Barbarians,
        Group::DrownedPirate,
        Group::Egyptians,
        Group::Pirates,
        Group::Vikings,
    ];

    /// The **six** families — `Root` and `Registry` are not one. `DrownedPirate`
    /// is a family of classes only, with no marker of its own (module doc).
    pub const FAMILIES: [Group; 6] = [
        Group::Amazons,
        Group::Barbarians,
        Group::DrownedPirate,
        Group::Egyptians,
        Group::Pirates,
        Group::Vikings,
    ];

    /// The folder's prefix in a [`Declaration::file`], `"amazons/"`, or `""` for
    /// the two folders that sit at the root.
    pub const fn prefix(self) -> &'static str {
        match self {
            Group::Root => "",
            Group::Registry => "registry/",
            Group::Amazons => "amazons/",
            Group::Barbarians => "barbarians/",
            Group::DrownedPirate => "drownedpirate/",
            Group::Egyptians => "egyptians/",
            Group::Pirates => "pirates/",
            Group::Vikings => "vikings/",
        }
    }

    /// `getRaiderType()`'s value for this family, or `None` for the two folders
    /// that declare no entity.
    ///
    /// The drowned pirates answer `PIRATE` — `RaiderType` has **five** values, not
    /// six (`RaiderType.java:9-13`), and
    /// `drownedpirate/AbstractDrownedEntityPirateRaider.java:108-111` returns
    /// `RaiderType.PIRATE`. That is why they share the pirates' sounds and the
    /// pirates' equipment branch.
    pub const fn raider_type(self) -> Option<Family> {
        match self {
            Group::Root | Group::Registry => None,
            Group::Amazons => Some(Family::Amazon),
            Group::Barbarians => Some(Family::Barbarian),
            Group::DrownedPirate | Group::Pirates => Some(Family::Pirate),
            Group::Egyptians => Some(Family::Egyptian),
            Group::Vikings => Some(Family::Norseman),
        }
    }

    /// The [`Stock`] pair of abstract classes a family folder holds — the same six
    /// pairs [`crate::entity_mobs::types::Stock`] names, in its own vocabulary.
    pub const fn stock(self) -> Option<Stock> {
        match self {
            Group::Root | Group::Registry => None,
            Group::Amazons => Some(Stock::Amazon),
            Group::Barbarians => Some(Stock::Barbarian),
            Group::DrownedPirate => Some(Stock::Drowned),
            Group::Egyptians => Some(Stock::Egyptian),
            Group::Pirates => Some(Stock::Pirate),
            Group::Vikings => Some(Stock::Norsemen),
        }
    }
}

/// The kind of thing one row states about its file — the answer to "what does an
/// entity class *declare*": its hostility, its family, its numbers, its sounds, its
/// loot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// The `Enemy` marker — vanilla's own "this is a hostile mob" interface.
    Hostile,
    /// `getRaiderType()`, the index into the sound and texture tables.
    RaiderType,
    /// `getSwimSpeedFactor()` — the one number a family tunes per family.
    Swim,
    /// The `nextInt(textureCount)` roll, or 0 when the constructor does not roll.
    Textures,
    /// What the constructor or `initStatsFor` writes for health, armour, damage.
    Stats,
    /// `playAmbientSound`'s rule.
    Ambient,
    /// `getVoicePitch()`.
    Pitch,
    /// `getNavigation()` settings that differ from the base's.
    Navigation,
    /// `setPersistenceRequired`, `setInvulnerable`.
    Persistence,
    /// `RaiderMobUtils.setEquipment(this)`.
    Equipment,
    /// The raider AI state machine's tick rate.
    AiTick,
    /// The threat table.
    Threat,
    /// `getTeamId()`.
    Team,
    /// `shouldDespawnInPeaceful` and the 30-minute clock.
    Peaceful,
    /// Where the mod places a raider it spawns.
    Spawn,
    /// `xpReward`, and the loot table a type's id resolves to.
    Reward,
    /// A method declared without a body: the abstract a subclass must answer.
    Abstract,
    /// A `default` method an implementor inherits unchanged.
    Default,
    /// An attribute the class puts on the entity's row.
    Attribute,
    /// A constant that bounds another value.
    Bound,
}

impl What {
    /// Every variant, so a test can prove the table uses each one it declares — an
    /// unused `What` is a question the table pretends to answer.
    pub const ALL: [What; 20] = [
        What::Hostile,
        What::RaiderType,
        What::Swim,
        What::Textures,
        What::Stats,
        What::Ambient,
        What::Pitch,
        What::Navigation,
        What::Persistence,
        What::Equipment,
        What::AiTick,
        What::Threat,
        What::Team,
        What::Peaceful,
        What::Spawn,
        What::Reward,
        What::Abstract,
        What::Default,
        What::Attribute,
        What::Bound,
    ];
}

/// One thing a file declares, with the line it is written on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Which question the fact answers.
    pub what: What,
    /// The value, short enough to check against the cited line.
    pub value: &'static str,
    /// `fichier.java:ligne`, relative to [`PACKAGE`].
    pub source: &'static str,
}

/// Shorthand for a [`Fact`], so a row reads as a list of facts.
pub(super) const fn f(what: What, value: &'static str, source: &'static str) -> Fact {
    Fact { what, value, source }
}

/// One file of the package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// Path inside [`PACKAGE`], `"amazons/AbstractEntityAmazon.java"`.
    pub file: &'static str,
    /// The declared name, `"AbstractEntityAmazon"` — the file's stem, for all 43.
    pub name: &'static str,
    /// The line the `class` / `interface` / `enum` keyword is on.
    pub line: u32,
    /// What the file declares.
    pub kind: Kind,
    /// Which folder it sits in.
    pub group: Group,
    /// The `extends` class and the `implements` names, **in file order**: the first
    /// entry is the superclass for an [`Kind::AbstractClass`] row.
    pub supers: &'static [&'static str],
    /// The concrete classes of `core/entity/mobs` that descend from this row,
    /// **directly**. Empty for the two root abstracts: every family abstract extends
    /// one of them, so their descendants are the 36 (or the 18) through those, and a
    /// test sums the two halves instead of this table repeating 36 names twice.
    pub core_impls: &'static [&'static str],
    /// What the file states, one [`Fact`] per statement.
    pub facts: &'static [Fact],
    /// Why the row matters to the port: the trap, the rule, the "do not do this".
    pub note: &'static str,
}

impl Declaration {
    /// The full Java path, `"api/entity/mobs/amazons/AbstractEntityAmazon.java"`.
    pub fn path(&self) -> String {
        format!("{PACKAGE}/{}", self.file)
    }

    /// Every fact of this row that answers `what`.
    pub fn facts_of(&self, what: What) -> impl Iterator<Item = &'static Fact> {
        self.facts.iter().filter(move |fact| fact.what == what)
    }

    /// The first fact answering `what` — the accessor a caller wants when a file
    /// states a thing once.
    pub fn fact(&self, what: What) -> Option<&'static Fact> {
        self.facts_of(what).next()
    }

    /// The value of the first fact answering `what`, if the file states one.
    pub fn value(&self, what: What) -> Option<&'static str> {
        self.fact(what).map(|fact| fact.value)
    }

    /// Whether this row is one of the six **raid** abstracts — its superclass is
    /// `AbstractEntityMinecoloniesRaider`, the side that registers with a colony
    /// and walks to it.
    ///
    /// **The two roots are neither half.** `AbstractEntityMinecoloniesRaider` itself
    /// extends `AbstractEntityMinecoloniesMonster` (`AbstractEntityMinecoloniesRaider.java:44`),
    /// so a predicate that only reads `supers` files the raid base under the camp
    /// half. The folder is what separates a *family half* from the *base*.
    pub fn is_raid_abstract(&self) -> bool {
        self.kind == Kind::AbstractClass
            && self.group != Group::Root
            && self.supers.first() == Some(&"AbstractEntityMinecoloniesRaider")
    }

    /// Whether this row is one of the six **camp** abstracts — its superclass is
    /// `AbstractEntityMinecoloniesMonster`, the side that stays where it spawned.
    ///
    /// **The class decides, not the folder name**: `amazons/AbstractEntityAmazon.java:17`,
    /// `barbarians/…Barbarian.java:15`, `drownedpirate/…DrownedEntityPirate.java:23`,
    /// `egyptians/…Egyptian.java:17`, `pirates/…Pirate.java:19`,
    /// `vikings/…Norsemen.java:19`. The **root is excluded for the same reason as
    /// above**: `AbstractEntityMinecoloniesRaider.java:44` names the same superclass
    /// and is not a camp abstract — it is the base of the raid half.
    pub fn is_camp_abstract(&self) -> bool {
        self.kind == Kind::AbstractClass
            && self.group != Group::Root
            && self.supers.first() == Some(&"AbstractEntityMinecoloniesMonster")
    }

    /// The family this row belongs to, `None` for the root abstracts and the
    /// registry.
    pub fn family(&self) -> Option<Family> {
        self.group.raider_type()
    }
}

/// Every file of `api/entity/mobs`, in `find … | sort` order: the ten root files,
/// then `amazons/`, `barbarians/`, `drownedpirate/`, `egyptians/`, `pirates/`,
/// `registry/`, `vikings/`.
///
/// The order is the folder's, not an invented one, so a maintainer diffing this
/// table against `ls` sees the same sequence. Each `source` is a line of the row's
/// own file; a fact about another file is prose in `note`, never a source.
pub const DECLARATIONS: &[Declaration] = &[
    // --- api/entity/mobs/ : the two abstract halves and the six root markers ---
    Declaration {
        file: "AbstractEntityMinecoloniesMonster.java",
        name: "AbstractEntityMinecoloniesMonster",
        line: 46,
        kind: Kind::AbstractClass,
        group: Group::Root,
        supers: &["AbstractFastMinecoloniesEntity", "IThreatTableEntity", "Enemy"],
        core_impls: &[],
        facts: &[
            f(What::Hostile, "Enemy", "AbstractEntityMinecoloniesMonster.java:46"),
            f(What::AiTick, "5 ticks", "AbstractEntityMinecoloniesMonster.java:279"),
            f(What::Threat, "one table, taught to raiders 20x5x20", "AbstractEntityMinecoloniesMonster.java:76"),
            f(What::Attribute, "6 rows: damage 2.0, health, armour, speed 0.25, range 70, attack 2.0", "AbstractEntityMinecoloniesMonster.java:319"),
            f(What::Stats, "damage, armour = d*1.0, health, from 3 args", "AbstractEntityMinecoloniesMonster.java:243"),
            f(What::Ambient, "SAY, 1 in 100", "AbstractEntityMinecoloniesMonster.java:221"),
            f(What::Equipment, "setEquipment(this)", "AbstractEntityMinecoloniesMonster.java:102"),
            f(What::Persistence, "persistent; 2*20 ticks invulnerable", "AbstractEntityMinecoloniesMonster.java:97"),
            f(What::Peaceful, "despawns", "AbstractEntityMinecoloniesMonster.java:418"),
            f(What::Team, "-1", "AbstractEntityMinecoloniesMonster.java:378"),
        ],
        note: "The camp half and the base of everything: attribute row, threat table, equipment \
               call and the private mc_mob_damage write. All 36 types inherit the four.",
    },
    Declaration {
        file: "AbstractEntityMinecoloniesRaider.java",
        name: "AbstractEntityMinecoloniesRaider",
        line: 44,
        kind: Kind::AbstractClass,
        group: Group::Root,
        supers: &["AbstractEntityMinecoloniesMonster", "IThreatTableEntity", "Enemy"],
        core_impls: &[],
        facts: &[
            f(What::Reward, "xpReward = 5", "AbstractEntityMinecoloniesRaider.java:165"),
            f(What::Persistence, "invulnerable at birth, cleared after 2*20", "AbstractEntityMinecoloniesRaider.java:166"),
            f(What::Stats, "3 % of max health per point of a blow", "AbstractEntityMinecoloniesRaider.java:49"),
            f(What::Bound, "7 damage per blow scaled", "AbstractEntityMinecoloniesRaider.java:54"),
            f(What::Bound, "thorns at 30 damage, 1 in 5", "AbstractEntityMinecoloniesRaider.java:59"),
            f(What::Peaceful, "30 min, or its colony is gone", "AbstractEntityMinecoloniesRaider.java:219"),
            f(What::Navigation, "leaf bridges, ladders, 0.4 on stuck", "AbstractEntityMinecoloniesRaider.java:184"),
            f(What::Team, "-1; the colony brackets its life", "AbstractEntityMinecoloniesRaider.java:546"),
        ],
        note: "The raid half: a colony id, an event id, a 30-minute clock and the damage funnel \
               that makes a blow health-relative. It also adds the chief's speed aura (:328).",
    },
    Declaration {
        file: "IArcherMobEntity.java",
        name: "IArcherMobEntity",
        line: 6,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &["IRangedMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "IArcherMobEntity.java:6")],
        note: "The marker the equipment branch (:165) and the AI registry (MobAIRegistry.java:54) \
               both test. Sixteen of the 36 types carry it: 12 archers + 4 chiefs.",
    },
    Declaration {
        file: "IChiefMobEntity.java",
        name: "IChiefMobEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &["Enemy"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "IChiefMobEntity.java:5")],
        note: "A chief's strength is not here: it is in each concrete chief's initStatsFor \
               override, which stats.rs tabulates as the 18 non-None Variants.",
    },
    Declaration {
        file: "ICustomAttackSound.java",
        name: "ICustomAttackSound",
        line: 8,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &[],
        core_impls: &[],
        facts: &[f(What::Abstract, "getAttackSound()", "ICustomAttackSound.java:14")],
        note: "**No mob implements it.** The one implementor is the thrown spear \
               (core/entity/other/SpearEntity.java:33) and RaiderRangedAI.java:132 tests the \
               projectile. An attack sound on the raider reads the file backwards.",
    },
    Declaration {
        file: "IMeleeMobEntity.java",
        name: "IMeleeMobEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &["Enemy"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "IMeleeMobEntity.java:5")],
        note: "No equipment branch tests it alone (:157 names two families), which is why a \
               melee mummy holds nothing (entity_mobs/equipment.rs).",
    },
    Declaration {
        file: "IRangedMobEntity.java",
        name: "IRangedMobEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &["Enemy"],
        core_impls: &[],
        facts: &[
            f(What::Default, "getAttackDelayModifier() = 1", "IRangedMobEntity.java:15"),
            f(What::Default, "penetrateFluids() = true", "IRangedMobEntity.java:24"),
        ],
        note: "The two defaults every archer and spearman inherits: only the two amazon archers \
               double the delay, only the two drowned archers give up penetration.",
    },
    Declaration {
        file: "ISpearmanMobEntity.java",
        name: "ISpearmanMobEntity",
        line: 6,
        kind: Kind::Interface,
        group: Group::Root,
        supers: &["IRangedMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "ISpearmanMobEntity.java:6")],
        note: "Only the two amazons use it, so the spear branch (:169) reaches 2 of the 36.",
    },
    Declaration {
        file: "RaiderMobUtils.java",
        name: "RaiderMobUtils",
        line: 38,
        kind: Kind::Utility,
        group: Group::Root,
        supers: &[],
        core_impls: &[],
        facts: &[
            f(What::Attribute, "mc_mob_damage 2.0, min 1.0, max 20", "RaiderMobUtils.java:45"),
            f(What::Bound, "400 raid levels per damage step", "RaiderMobUtils.java:50"),
            f(What::Bound, "3 steps, the cap", "RaiderMobUtils.java:55"),
            f(What::Stats, "range 70, speed 0.25 (x1.2 over 2.4)", "RaiderMobUtils.java:68"),
            f(What::Equipment, "6 branches, first match wins", "RaiderMobUtils.java:155"),
            f(What::Spawn, "n raiders in a 5x5, then register", "RaiderMobUtils.java:108"),
        ],
        note: "Five static methods, two mutable statics. The attribute and the arithmetic are \
               entity_mobs::{constants, stats}; the six-branch order is entity_mobs::equipment.",
    },
    Declaration {
        file: "RaiderType.java",
        name: "RaiderType",
        line: 7,
        kind: Kind::Enum,
        group: Group::Root,
        supers: &[],
        core_impls: &[],
        facts: &[f(What::RaiderType, "AMAZON, BARBARIAN, EGYPTIAN, NORSEMAN, PIRATE", "RaiderType.java:9")],
        note: "Five values, no drowned and no camp: six families fold into five here. It is an \
               index — the ordinal keys the sound map built in ModSoundEvents.java:104-117.",
    },
    // --- amazons/ ---
    Declaration {
        file: "amazons/AbstractEntityAmazon.java",
        name: "AbstractEntityAmazon",
        line: 17,
        kind: Kind::AbstractClass,
        group: Group::Amazons,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityArcherAmazon", "EntityAmazonSpearman", "EntityAmazonChief"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "amazons/AbstractEntityAmazon.java:33"),
            f(What::Swim, "1.9", "amazons/AbstractEntityAmazon.java:22"),
            f(What::RaiderType, "AMAZON", "amazons/AbstractEntityAmazon.java:54"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "amazons/AbstractEntityAmazon.java:37"),
            f(What::Textures, "0: no roll", "amazons/AbstractEntityAmazon.java:32"),
        ],
        note: "The camp amazon: its numbers are written at construction from the level's \
               difficulty, so it pays no colony raid level.",
    },
    Declaration {
        file: "amazons/AbstractEntityAmazonRaider.java",
        name: "AbstractEntityAmazonRaider",
        line: 17,
        kind: Kind::AbstractClass,
        group: Group::Amazons,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityArcherAmazonRaider", "EntityAmazonSpearmanRaider", "EntityAmazonChiefRaider"],
        facts: &[
            f(What::Swim, "1.9", "amazons/AbstractEntityAmazonRaider.java:22"),
            f(What::RaiderType, "AMAZON", "amazons/AbstractEntityAmazonRaider.java:53"),
            f(What::Stats, "none: super only", "amazons/AbstractEntityAmazonRaider.java:30"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "amazons/AbstractEntityAmazonRaider.java:36"),
            f(What::Textures, "0: no roll", "amazons/AbstractEntityAmazonRaider.java:32"),
        ],
        note: "The raid amazon — and the row where `amazon` being the **archer** is visible: \
               EntityArcherAmazonRaider extends it and implements IArcherAmazon.",
    },
    Declaration {
        file: "amazons/IAmazonChief.java",
        name: "IAmazonChief",
        line: 8,
        kind: Kind::Interface,
        group: Group::Amazons,
        supers: &["IChiefMobEntity", "IArcherAmazon"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "amazons/IAmazonChief.java:8")],
        note: "One of the two chief-and-archer markers. The bow branch (:165) sits above the \
               chief branch, so an amazon chief holds a bow.",
    },
    Declaration {
        file: "amazons/IAmazonEntity.java",
        name: "IAmazonEntity",
        line: 10,
        kind: Kind::Interface,
        group: Group::Amazons,
        supers: &["Enemy", "ICapabilitySerializable<CompoundTag>"],
        core_impls: &[],
        facts: &[f(What::Hostile, "Enemy", "amazons/IAmazonEntity.java:10")],
        note: "The family marker: no amazon class names it directly, the three other amazon \
               markers extend it, so every amazon is an IAmazonEntity.",
    },
    Declaration {
        file: "amazons/IAmazonSpearman.java",
        name: "IAmazonSpearman",
        line: 8,
        kind: Kind::Interface,
        group: Group::Amazons,
        supers: &["IAmazonEntity", "ISpearmanMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "amazons/IAmazonSpearman.java:8")],
        note: "The only road to ISpearmanMobEntity in the tree, so the spear branch has exactly \
               two implementations.",
    },
    Declaration {
        file: "amazons/IArcherAmazon.java",
        name: "IArcherAmazon",
        line: 8,
        kind: Kind::Interface,
        group: Group::Amazons,
        supers: &["IAmazonEntity", "IArcherMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "amazons/IArcherAmazon.java:8")],
        note: "Implemented by the archer and the chief. `amazon` — the id named after the family \
               — is registered with the archer class: a bow, not a sword.",
    },
    // --- barbarians/ ---
    Declaration {
        file: "barbarians/AbstractEntityBarbarian.java",
        name: "AbstractEntityBarbarian",
        line: 15,
        kind: Kind::AbstractClass,
        group: Group::Barbarians,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityBarbarian", "EntityArcherBarbarian", "EntityChiefBarbarian"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "barbarians/AbstractEntityBarbarian.java:31"),
            f(What::Swim, "2.0", "barbarians/AbstractEntityBarbarian.java:20"),
            f(What::RaiderType, "BARBARIAN", "barbarians/AbstractEntityBarbarian.java:46"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "barbarians/AbstractEntityBarbarian.java:35"),
            f(What::Textures, "0: no roll", "barbarians/AbstractEntityBarbarian.java:30"),
        ],
        note: "The camp barbarian, and the family whose name its base-health constant carries \
               (BARBARIAN_BASE_HEALTH) that the other four families reuse.",
    },
    Declaration {
        file: "barbarians/AbstractEntityBarbarianRaider.java",
        name: "AbstractEntityBarbarianRaider",
        line: 15,
        kind: Kind::AbstractClass,
        group: Group::Barbarians,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityBarbarianRaider", "EntityArcherBarbarianRaider", "EntityChiefBarbarianRaider"],
        facts: &[
            f(What::Swim, "2.0", "barbarians/AbstractEntityBarbarianRaider.java:20"),
            f(What::RaiderType, "BARBARIAN", "barbarians/AbstractEntityBarbarianRaider.java:45"),
            f(What::Stats, "none: super only", "barbarians/AbstractEntityBarbarianRaider.java:28"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "barbarians/AbstractEntityBarbarianRaider.java:34"),
            f(What::Textures, "0: no roll", "barbarians/AbstractEntityBarbarianRaider.java:30"),
        ],
        note: "The raid barbarian, and the family the three written equipment branches are for: \
               melee axe, archer bow, chief sword and chainmail.",
    },
    Declaration {
        file: "barbarians/IArcherBarbarianEntity.java",
        name: "IArcherBarbarianEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Barbarians,
        supers: &["IBarbarianEntity", "IArcherMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "barbarians/IArcherBarbarianEntity.java:5")],
        note: "Its loot is archerbarbarian's 20-weight bow; its equipment comes from the archer \
               branch of setEquipment.",
    },
    Declaration {
        file: "barbarians/IBarbarianEntity.java",
        name: "IBarbarianEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Barbarians,
        supers: &["Enemy", "CommandSource", "ICapabilitySerializable<CompoundTag>"],
        core_impls: &[],
        facts: &[f(What::Hostile, "Enemy, CommandSource", "barbarians/IBarbarianEntity.java:8")],
        note: "Same shape as the four other family markers, one parent longer: it is also a \
               CommandSource.",
    },
    Declaration {
        file: "barbarians/IChiefBarbarianEntity.java",
        name: "IChiefBarbarianEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Barbarians,
        supers: &["IChiefMobEntity", "IBarbarianEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "barbarians/IChiefBarbarianEntity.java:5")],
        note: "The only chief marker that is not also an archer, so it reaches the five-piece \
               chief branch (:173) — with the two pirate captains.",
    },
    Declaration {
        file: "barbarians/IMeleeBarbarianEntity.java",
        name: "IMeleeBarbarianEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Barbarians,
        supers: &["IMeleeMobEntity", "IBarbarianEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "barbarians/IMeleeBarbarianEntity.java:5")],
        note: "Named by the first equipment branch (:157), which is why a melee barbarian gets a \
               stone axe rather than nothing.",
    },
    // --- drownedpirate/ : two files, no interface (module doc) ---
    Declaration {
        file: "drownedpirate/AbstractDrownedEntityPirate.java",
        name: "AbstractDrownedEntityPirate",
        line: 23,
        kind: Kind::AbstractClass,
        group: Group::DrownedPirate,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityDrownedPirate", "EntityDrownedArcherPirate", "EntityDrownedCaptainPirate"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "drownedpirate/AbstractDrownedEntityPirate.java:44"),
            f(What::Swim, "3.0", "drownedpirate/AbstractDrownedEntityPirate.java:28"),
            f(What::Textures, "4", "drownedpirate/AbstractDrownedEntityPirate.java:33"),
            f(What::RaiderType, "PIRATE", "drownedpirate/AbstractDrownedEntityPirate.java:104"),
            f(What::Ambient, "DROWNED_AMBIENT(_WATER), 1 in 100", "drownedpirate/AbstractDrownedEntityPirate.java:48"),
            f(What::Navigation, "speed 0.5, every swim cost 0, under water", "drownedpirate/AbstractDrownedEntityPirate.java:70"),
            f(What::Bound, "never drowns: air supply untouched", "drownedpirate/AbstractDrownedEntityPirate.java:98"),
        ],
        note: "The camp drowned pirate — the family Java's enum does not have. Its \
               playAmbientSound is the only one that does not go through RaiderSounds.",
    },
    Declaration {
        file: "drownedpirate/AbstractDrownedEntityPirateRaider.java",
        name: "AbstractDrownedEntityPirateRaider",
        line: 23,
        kind: Kind::AbstractClass,
        group: Group::DrownedPirate,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityDrownedPirateRaider", "EntityDrownedArcherPirateRaider", "EntityDrownedCaptainPirateRaider"],
        facts: &[
            f(What::Swim, "3.0", "drownedpirate/AbstractDrownedEntityPirateRaider.java:28"),
            f(What::Textures, "4", "drownedpirate/AbstractDrownedEntityPirateRaider.java:33"),
            f(What::RaiderType, "PIRATE", "drownedpirate/AbstractDrownedEntityPirateRaider.java:108"),
            f(What::Stats, "none: super only", "drownedpirate/AbstractDrownedEntityPirateRaider.java:46"),
            f(What::Ambient, "DROWNED_AMBIENT(_WATER), 1 in 100", "drownedpirate/AbstractDrownedEntityPirateRaider.java:52"),
            f(What::Navigation, "the same rewritten navigator as the camp half", "drownedpirate/AbstractDrownedEntityPirateRaider.java:74"),
            f(What::Bound, "never drowns: air supply untouched", "drownedpirate/AbstractDrownedEntityPirateRaider.java:102"),
        ],
        note: "The raid drowned pirate. Its own `textureId` field (:38) is dead — the inherited \
               getTextureId() answers the base's field, which :48 rolls over four textures.",
    },
    // --- egyptians/ ---
    Declaration {
        file: "egyptians/AbstractEntityEgyptian.java",
        name: "AbstractEntityEgyptian",
        line: 17,
        kind: Kind::AbstractClass,
        group: Group::Egyptians,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityMummy", "EntityArcherMummy", "EntityPharao"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "egyptians/AbstractEntityEgyptian.java:33"),
            f(What::Swim, "1.7", "egyptians/AbstractEntityEgyptian.java:22"),
            f(What::RaiderType, "EGYPTIAN", "egyptians/AbstractEntityEgyptian.java:54"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "egyptians/AbstractEntityEgyptian.java:37"),
            f(What::Textures, "0: no roll", "egyptians/AbstractEntityEgyptian.java:32"),
        ],
        note: "The camp mummy. The constant is called MUMMY_SWIM_SPEED while the family is \
               egyptian: three of the six swim constants are named after another family.",
    },
    Declaration {
        file: "egyptians/AbstractEntityEgyptianRaider.java",
        name: "AbstractEntityEgyptianRaider",
        line: 17,
        kind: Kind::AbstractClass,
        group: Group::Egyptians,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityMummyRaider", "EntityArcherMummyRaider", "EntityPharaoRaider"],
        facts: &[
            f(What::Swim, "1.7", "egyptians/AbstractEntityEgyptianRaider.java:22"),
            f(What::RaiderType, "EGYPTIAN", "egyptians/AbstractEntityEgyptianRaider.java:53"),
            f(What::Stats, "none: super only", "egyptians/AbstractEntityEgyptianRaider.java:30"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "egyptians/AbstractEntityEgyptianRaider.java:36"),
            f(What::Textures, "0: no roll", "egyptians/AbstractEntityEgyptianRaider.java:32"),
        ],
        note: "The raid mummy. The pharaoh is its chief and also an archer (IPharaoEntity), so it \
               carries a bow marker and a sceptre branch — the sceptre is tested first.",
    },
    Declaration {
        file: "egyptians/IArcherMummyEntity.java",
        name: "IArcherMummyEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Egyptians,
        supers: &["IEgyptianEntity", "IArcherMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "egyptians/IArcherMummyEntity.java:5")],
        note: "Implemented by the archer mummy and, through IPharaoEntity, by the pharaoh.",
    },
    Declaration {
        file: "egyptians/IEgyptianEntity.java",
        name: "IEgyptianEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Egyptians,
        supers: &["Enemy", "CommandSource", "ICapabilitySerializable<CompoundTag>"],
        core_impls: &[],
        facts: &[f(What::Hostile, "Enemy, CommandSource", "egyptians/IEgyptianEntity.java:8")],
        note: "The family marker, same shape as the barbarian and pirate ones.",
    },
    Declaration {
        file: "egyptians/IMeleeMummyEntity.java",
        name: "IMeleeMummyEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Egyptians,
        supers: &["IEgyptianEntity", "IMeleeMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "egyptians/IMeleeMummyEntity.java:8")],
        note: "The marker no equipment branch names, so `mummy` and `campmummy` hold nothing — \
               entity_mobs/equipment.rs, third measured surprise.",
    },
    Declaration {
        file: "egyptians/IPharaoEntity.java",
        name: "IPharaoEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Egyptians,
        supers: &["IChiefMobEntity", "IArcherMummyEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "egyptians/IPharaoEntity.java:5")],
        note: "The second chief-and-archer marker. :161 tests it before the archer branch, so the \
               sceptre wins over the bow marker.",
    },
    // --- pirates/ ---
    Declaration {
        file: "pirates/AbstractEntityPirate.java",
        name: "AbstractEntityPirate",
        line: 19,
        kind: Kind::AbstractClass,
        group: Group::Pirates,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityPirate", "EntityArcherPirate", "EntityCaptainPirate"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "pirates/AbstractEntityPirate.java:40"),
            f(What::Swim, "2.3", "pirates/AbstractEntityPirate.java:24"),
            f(What::Textures, "4", "pirates/AbstractEntityPirate.java:29"),
            f(What::RaiderType, "PIRATE", "pirates/AbstractEntityPirate.java:70"),
            f(What::Navigation, "start swim 2.5, swim 1.1", "pirates/AbstractEntityPirate.java:62"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "pirates/AbstractEntityPirate.java:44"),
        ],
        note: "The camp pirate: 2.3 like the norsemen and slower than the drowned pirates' 3.0 — \
               the fact a family-keyed table would lose.",
    },
    Declaration {
        file: "pirates/AbstractEntityPirateRaider.java",
        name: "AbstractEntityPirateRaider",
        line: 21,
        kind: Kind::AbstractClass,
        group: Group::Pirates,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityPirateRaider", "EntityArcherPirateRaider", "EntityCaptainPirateRaider"],
        facts: &[
            f(What::Swim, "2.3", "pirates/AbstractEntityPirateRaider.java:26"),
            f(What::Textures, "4, its own Random and field", "pirates/AbstractEntityPirateRaider.java:47"),
            f(What::RaiderType, "PIRATE", "pirates/AbstractEntityPirateRaider.java:87"),
            f(What::Stats, "none: super only", "pirates/AbstractEntityPirateRaider.java:44"),
            f(What::Navigation, "start swim 2.5, swim 1.1", "pirates/AbstractEntityPirateRaider.java:79"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "pirates/AbstractEntityPirateRaider.java:51"),
        ],
        note: "Its captain rolls one of two armour sets by coin flip (:186), which a read-only \
               spawn host cannot do — entity_mobs/MANQUANT.md M-12.",
    },
    Declaration {
        file: "pirates/IArcherPirateEntity.java",
        name: "IArcherPirateEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Pirates,
        supers: &["IPirateEntity", "IArcherMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "pirates/IArcherPirateEntity.java:5")],
        note: "Also implemented by the two drowned archers: the only marker a drowned class \
               implements outside its own folder.",
    },
    Declaration {
        file: "pirates/ICaptainPirateEntity.java",
        name: "ICaptainPirateEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Pirates,
        supers: &["IPirateEntity", "IChiefMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "pirates/ICaptainPirateEntity.java:5")],
        note: "The only pirate that reaches the four-piece armour half of the pirate branch \
               (:184-200).",
    },
    Declaration {
        file: "pirates/IMeleePirateEntity.java",
        name: "IMeleePirateEntity",
        line: 5,
        kind: Kind::Interface,
        group: Group::Pirates,
        supers: &["IPirateEntity", "IMeleeMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "pirates/IMeleePirateEntity.java:5")],
        note: "The scimitar branch tests IPirateEntity, not this marker, so a pirate archer \
               reaches it too — but as an archer it already holds a bow.",
    },
    Declaration {
        file: "pirates/IPirateEntity.java",
        name: "IPirateEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Pirates,
        supers: &["Enemy", "CommandSource", "ICapabilitySerializable<CompoundTag>"],
        core_impls: &[],
        facts: &[f(What::Hostile, "Enemy, CommandSource", "pirates/IPirateEntity.java:8")],
        note: "The family marker the drowned pirates borrow: six of the 36 types are \
               IPirateEntity and only three are named pirate.",
    },
    // --- registry/ ---
    Declaration {
        file: "registry/IMobAIRegistry.java",
        name: "IMobAIRegistry",
        line: 13,
        kind: Kind::Interface,
        group: Group::Registry,
        supers: &[],
        core_impls: &["MobAIRegistry"],
        facts: &[
            f(What::Abstract, "getEntityAiTasksForMobs -> Multimap", "registry/IMobAIRegistry.java:24"),
            f(What::Abstract, "getEntityAiTargetTasksForMobs -> Multimap", "registry/IMobAIRegistry.java:78"),
            f(What::Abstract, "registerNewStateAI(producer, predicate)", "registry/IMobAIRegistry.java:61"),
            f(What::Abstract, "applyToMob(mob): the constructor's call", "registry/IMobAIRegistry.java:69"),
            f(What::Default, "registerNewAiTaskForMobs passes `mob -> true`", "registry/IMobAIRegistry.java:34"),
            f(What::Default, "registerNewAiTargetTaskForMobs ditto", "registry/IMobAIRegistry.java:88"),
        ],
        note: "The seam between a raider class and its goals: the constructor asks the registry \
               (:101), so goals are registry data, not code a class writes.",
    },
    // --- vikings/ ---
    Declaration {
        file: "vikings/AbstractEntityNorsemen.java",
        name: "AbstractEntityNorsemen",
        line: 19,
        kind: Kind::AbstractClass,
        group: Group::Vikings,
        supers: &["AbstractEntityMinecoloniesMonster"],
        core_impls: &["EntityShieldmaiden", "EntityNorsemenArcher", "EntityNorsemenChief"],
        facts: &[
            f(What::Stats, "10*(d+0.1), d+0.1, 2.0*d, in the constructor", "vikings/AbstractEntityNorsemen.java:40"),
            f(What::Swim, "2.3", "vikings/AbstractEntityNorsemen.java:24"),
            f(What::Textures, "3", "vikings/AbstractEntityNorsemen.java:29"),
            f(What::RaiderType, "NORSEMAN", "vikings/AbstractEntityNorsemen.java:76"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "vikings/AbstractEntityNorsemen.java:44"),
            f(What::Pitch, "(r - r) * 0.1 + 1.0", "vikings/AbstractEntityNorsemen.java:55"),
            f(What::Navigation, "start swim 2.5, swim 1.1", "vikings/AbstractEntityNorsemen.java:68"),
        ],
        note: "The camp norsemen: three textures, not four, and the only family that overrides \
               the voice pitch. Its swim constant is named PIRATE_SWIM_BONUS (:24). The melee \
               norseman is the shieldmaiden.",
    },
    Declaration {
        file: "vikings/AbstractEntityNorsemenRaider.java",
        name: "AbstractEntityNorsemenRaider",
        line: 19,
        kind: Kind::AbstractClass,
        group: Group::Vikings,
        supers: &["AbstractEntityMinecoloniesRaider"],
        core_impls: &["EntityShieldmaidenRaider", "EntityNorsemenArcherRaider", "EntityNorsemenChiefRaider"],
        facts: &[
            f(What::Swim, "2.3", "vikings/AbstractEntityNorsemenRaider.java:24"),
            f(What::Textures, "3", "vikings/AbstractEntityNorsemenRaider.java:29"),
            f(What::RaiderType, "NORSEMAN", "vikings/AbstractEntityNorsemenRaider.java:75"),
            f(What::Ambient, "SAY, 1 in 100, no super call", "vikings/AbstractEntityNorsemenRaider.java:43"),
            f(What::Pitch, "(r - r) * 0.1 + 1.0", "vikings/AbstractEntityNorsemenRaider.java:54"),
            f(What::Stats, "none here; chief and shieldmaiden override", "vikings/AbstractEntityNorsemenRaider.java:37"),
        ],
        note: "The raid norsemen, the family whose concrete classes rewrite stats most: the chief \
               adds BASE_NORSE_ARMOR, the shieldmaiden divides health. Its swim constant is also \
               named PIRATE_SWIM_BONUS (:24).",
    },
    Declaration {
        file: "vikings/IArcherNorsemenEntity.java",
        name: "IArcherNorsemenEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Vikings,
        supers: &["INorsemenEntity", "IArcherMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "vikings/IArcherNorsemenEntity.java:8")],
        note: "The camp archer does **not** override initStatsFor while its raid twin does — two \
               of the 18 Variant::None rows of types.rs.",
    },
    Declaration {
        file: "vikings/IMeleeNorsemenEntity.java",
        name: "IMeleeNorsemenEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Vikings,
        supers: &["INorsemenEntity", "IMeleeMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "vikings/IMeleeNorsemenEntity.java:8")],
        note: "Named by the first equipment branch (:157), so a shieldmaiden carries a stone axe \
               and drops a shield (shieldmaiden.json).",
    },
    Declaration {
        file: "vikings/INorsemenChiefEntity.java",
        name: "INorsemenChiefEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Vikings,
        supers: &["INorsemenEntity", "IChiefMobEntity"],
        core_impls: &[],
        facts: &[f(What::Abstract, "no member", "vikings/INorsemenChiefEntity.java:8")],
        note: "The chief marker the first branch names explicitly (:157): a norsemen chief gets \
               the axe, not the five-piece chief set.",
    },
    Declaration {
        file: "vikings/INorsemenEntity.java",
        name: "INorsemenEntity",
        line: 8,
        kind: Kind::Interface,
        group: Group::Vikings,
        supers: &["Enemy", "CommandSource", "ICapabilitySerializable<CompoundTag>"],
        core_impls: &[],
        facts: &[f(What::Hostile, "Enemy, CommandSource", "vikings/INorsemenEntity.java:8")],
        note: "The family marker. Norsemen are the only family whose loot includes leather \
               (norsemenchief.json, quality 5).",
    },
];

/// The row for `file`, or `None` when the package has no such file.
pub fn by_file(file: &str) -> Option<&'static Declaration> {
    DECLARATIONS.iter().find(|row| row.file == file)
}

/// The row for the class or interface `name`.
pub fn by_name(name: &str) -> Option<&'static Declaration> {
    DECLARATIONS.iter().find(|row| row.name == name)
}

/// The rows of one folder.
pub fn of_group(group: Group) -> impl Iterator<Item = &'static Declaration> {
    DECLARATIONS.iter().filter(move |row| row.group == group)
}

/// The abstract classes, both roots included.
pub fn abstract_classes() -> impl Iterator<Item = &'static Declaration> {
    DECLARATIONS
        .iter()
        .filter(|row| row.kind == Kind::AbstractClass)
}

/// The interfaces, the registry included.
pub fn interfaces() -> impl Iterator<Item = &'static Declaration> {
    DECLARATIONS.iter().filter(|row| row.kind == Kind::Interface)
}

/// The six raid abstracts, `AbstractEntity…Raider`.
pub fn raid_abstracts() -> impl Iterator<Item = &'static Declaration> {
    DECLARATIONS.iter().filter(|row| row.is_raid_abstract())
}

/// The six camp abstracts, the ones whose superclass is
/// `AbstractEntityMinecoloniesMonster`.
pub fn camp_abstracts() -> impl Iterator<Item = &'static Declaration> {
    DECLARATIONS.iter().filter(|row| row.is_camp_abstract())
}

/// Every concrete class of `core/entity/mobs` named by a row, once each: the 36 and,
/// since 2026-11-23, the registry's one implementation.
///
/// Derived from [`Declaration::core_impls`], which lists the **direct** subclasses
/// only, so the two root abstracts contribute nothing and the twelve family
/// abstracts contribute three each.
pub fn core_classes() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = DECLARATIONS
        .iter()
        .flat_map(|row| row.core_impls.iter().copied())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}
