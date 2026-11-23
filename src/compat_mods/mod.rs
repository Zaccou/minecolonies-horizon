//! The four third-party layers: what the mod asks of Tinkers' Construct,
//! Dynamic Trees, Chisels & Bits and Resourceful Bees, and what it answers
//! when they are gone.
//!
//! Java reference: `api/compatibility/{tinkers,dynamictrees,candb,resourcefulbees}/`
//! — ten classes, 944 lines, all of them guards.
//!
//! # The shape Java uses, and why it doubles every class
//!
//! Each layer is a **pair**: a *proxy* that carries the "the mod is not here"
//! answer, and a *compat* class that extends it and carries the real one
//! (`SlimeTreeProxy` / `SlimeTreeCheck`, `TinkersToolProxy` /
//! `TinkersToolHelper`, `DynamicTreeProxy` / `DynamicTreeCompat`,
//! `AbstractChiselAndBitsProxy` / `ChiselAndBitsCheck`, `IBeehiveCompat` /
//! `ResourcefulBeesCompat`). The proxy is installed as a **static field** at
//! class-init (`Compatibility.java:166-170`) and a compat class replaces that
//! field **once**, in `CompatibilityManager.discoverModCompat()`
//! (`CompatibilityManager.java:819-834`):
//!
//! ```text
//! if (ModList.get().isLoaded("resourcefulbees")) beeHiveCompat   = new ResourcefulBeesCompat();
//! if (ModList.get().isLoaded("tconstruct"))      tinkersCompat   = new TinkersToolHelper();
//!                                                tinkersSlimeCompat = new SlimeTreeCheck();
//! if (ModList.get().isLoaded("dynamictrees"))    dynamicTreesCompat = new DynamicTreeCompat();
//! ```
//!
//! So the Java question "is the mod there" is asked **three times, at data
//! load**, and every later call site is a virtual call on that field.
//!
//! **One of the four is never installed.** There is no `chiselsandbits` row in
//! `discoverModCompat`, so `ChiselAndBitsCheck`'s own bodies
//! (`ChiselAndBitsCheck.java:49-65`, all `false` / empty) are the only code
//! that ever runs: that layer is inert by construction, and the port says so
//! rather than pretending a detection exists (`chisel`).
//!
//! # The port's shape: one install scan, then a named refusal per question
//!
//! [`Installation`] is the mod list, answered once — the same three ids
//! Java reads, plus `chiselsandbits` for the table's completeness. Every
//! question then goes through its layer's function and comes back
//! `Result<value, Refusal>`:
//!
//! - `Err(Refusal::ModAbsent(layer))` — Java's fallback value, which each
//!   function documents as its neutral constant;
//! - `Err(..)` with another variant — a question the port cannot answer at
//!   all (a Java `instanceof`, the mod's own object, a player actor), named in
//!   `MANQUANT.md` with its cost;
//! - `Ok(value)` — answered from a tag or an id, and only after the mod is
//!   known to be installed.
//!
//! Java folds all of that into one value, so a caller cannot tell "no" from
//! "cannot say". The `Result` keeps them apart, and the neutral constants
//! ([`tinkers::NO_DAMAGE`], [`dynamictrees::NO_DAMAGE_TYPE`], …) are what a
//! caller who wants Java's behaviour uses on `Err`.
//!
//! **A `None` from the host is not an absence.** `Tags::is_in_tag` documents
//! "an unknown tag is false" and answers `None` only when the tags themselves
//! are unavailable (`crates/horizon-mod-vocab/src/world/tags.rs:34-42`, and
//! `block_in_tag` at `host/tags.rs:17-21`). A port that read `None` as "the
//! mod is not here" would report every absent tag as an absent mod; here the
//! mod question is [`Installation`]'s, and `None` is [`Refusal::ReadUnavailable`].
//!
//! # The table is the deliverable
//!
//! [`ROWS`] holds one row per question, with its Java entry point, the value
//! Java answers when the mod is absent, **whether anything calls it**, and what
//! the port bases its own answer on. Seven of the 24 questions are **dead** in
//! 1.20.1 — no caller outside `api/compatibility` — which is why several
//! functions here are three lines: the port's job is the table and the named
//! holes, not an imitation of a mod that is not in Horizon.
//!
//! | File | Question |
//! | --- | --- |
//! | `tinkers` | slime trees and Tinkers' tools |
//! | `dynamictrees` | branches, leaves, seeds, and breaking a tree |
//! | `chisel` | Chisels & Bits, the layer Java never installs |
//! | `bees` | the beekeeper's combs |
//! | `MANQUANT.md` | what the SDK does not offer, and what it costs |
//! | `RAPPORT.md` | the measurement, the three premises that fail, the mapping |

pub mod bees;
pub mod chisel;
pub mod dynamictrees;
pub mod tinkers;

pub use bees::Comb;
pub use tinkers::Tag;

/// `ModList.get().isLoaded("tconstruct")` (`CompatibilityManager.java:825`).
pub const TCONSTRUCT: &str = "tconstruct";
/// `ModList.get().isLoaded("dynamictrees")` (`CompatibilityManager.java:830`).
pub const DYNAMIC_TREES: &str = "dynamictrees";
/// The id Chisels & Bits registers under. **Java never tests it**: see
/// [`DETECTIONS`] and `chisel`.
pub const CHISEL_AND_BITS: &str = "chiselsandbits";
/// `ModList.get().isLoaded("resourcefulbees")` (`CompatibilityManager.java:821`).
pub const RESOURCEFUL_BEES: &str = "resourcefulbees";

/// The four third-party mods, in the order `discoverModCompat` tests them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
// exhaustive: four mods are ported, and a fifth is a row in this enum
pub enum ThirdParty {
    /// Tinkers' Construct: slime trees and modifiable tools.
    Tinkers,
    /// Dynamic Trees: branches, dynamic leaves, seeds.
    DynamicTrees,
    /// Chisels & Bits: chiselled blocks and their bit stacks.
    ChiselAndBits,
    /// Resourceful Bees: tiered hives with their own combs.
    ResourcefulBees,
}

impl ThirdParty {
    /// The mod id the Java `ModList.get().isLoaded(...)` names.
    pub const fn id(self) -> &'static str {
        match self {
            ThirdParty::Tinkers => TCONSTRUCT,
            ThirdParty::DynamicTrees => DYNAMIC_TREES,
            ThirdParty::ChiselAndBits => CHISEL_AND_BITS,
            ThirdParty::ResourcefulBees => RESOURCEFUL_BEES,
        }
    }

    /// The Java classes this layer is, for a report that has to name them: one
    /// *proxy* with the absent answers and one *compat* class with the real one.
    pub fn classes(self) -> &'static [&'static str] {
        match self {
            ThirdParty::Tinkers => &[
                "SlimeTreeProxy",
                "SlimeTreeCheck",
                "TinkersToolProxy",
                "TinkersToolHelper",
            ],
            ThirdParty::DynamicTrees => &["DynamicTreeProxy", "DynamicTreeCompat"],
            ThirdParty::ChiselAndBits => &["AbstractChiselAndBitsProxy", "ChiselAndBitsCheck"],
            ThirdParty::ResourcefulBees => &["IBeehiveCompat", "ResourcefulBeesCompat"],
        }
    }

    /// Every layer, in `discoverModCompat` order.
    pub const ALL: [ThirdParty; 4] = [
        ThirdParty::ResourcefulBees,
        ThirdParty::Tinkers,
        ThirdParty::DynamicTrees,
        ThirdParty::ChiselAndBits,
    ];

    const fn slot(self) -> usize {
        match self {
            ThirdParty::ResourcefulBees => 0,
            ThirdParty::Tinkers => 1,
            ThirdParty::DynamicTrees => 2,
            ThirdParty::ChiselAndBits => 3,
        }
    }
}

impl core::fmt::Display for ThirdParty {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.id())
    }
}

/// Whether one layer's mod is in this install.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the whole question is "is it there"; a third state would need a
// mod list that can be unavailable, which the data load does not offer
pub enum Presence {
    /// `ModList.get().isLoaded(id)` answered true: the compat class is the one
    /// installed in `Compatibility.java`'s field.
    Installed,
    /// The proxy is installed: every question of that layer answers its neutral.
    Absent,
}

/// The mod list, answered once at data load.
///
/// **One scan, not one question per call.** Java asks `ModList` three times, in
/// `CompatibilityManager.discoverModCompat()`, and stores the answer in a field
/// (`Compatibility.java:166-170`); the port stores the same answer in this
/// `Copy` value. The scan reads the ids the data load hands over
/// (`DataLoadContext::mods` → `LoadedMods::ids`,
/// `crates/horizon-mod-vocab/src/world/phase.rs:734-740`, `:535-537`), which is
/// the one mod-list read the SDK offers a mod: the `add_server_reload_listeners`
/// phase can read it (`hooks/add_server_reload_listeners.rs:3-17`) and a
/// runtime hook cannot (`MANQUANT.md` §1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Installation {
    present: [bool; 4],
}

impl Installation {
    /// No third-party mod: the state a bare Horizon install is in, and the one
    /// every refusal in this module answers from.
    pub const NONE: Installation = Installation {
        present: [false; 4],
    };

    /// The install `ids` describes, as the data load's package list gives it.
    ///
    /// Matching is **exact**: `tconstruct`, never `tconstruct_plus`, never
    /// `TConstruct` — the mod list is case- and separator-sensitive, and a
    /// prefix match would install a layer for an id Java would not accept.
    pub fn scan<'a>(ids: impl IntoIterator<Item = &'a str>) -> Installation {
        let mut installation = Installation::NONE;
        for id in ids {
            for layer in ThirdParty::ALL {
                if id == layer.id() {
                    installation.present[layer.slot()] = true;
                }
            }
        }
        installation
    }

    /// Whether `layer`'s mod is loaded: the whole of `discoverModCompat`.
    pub fn is(self, layer: ThirdParty) -> Presence {
        if self.present[layer.slot()] {
            Presence::Installed
        } else {
            Presence::Absent
        }
    }

    /// The same question by id, so a caller that has a string and no
    /// [`ThirdParty`] — a building setting's `Gate::Mod("dynamictrees")`
    /// (`core/colony/buildings/modules/settings/DynamicTreesSetting.java:31`,
    /// already modelled at `src/building_settings_api/value.rs:139`) — reads the
    /// same answer instead of its own copy of the mod list.
    pub fn has_id(self, id: &str) -> bool {
        ThirdParty::ALL
            .into_iter()
            .any(|layer| layer.id() == id && self.present[layer.slot()])
    }

    /// How many of the four are there.
    pub fn count(self) -> usize {
        self.present.iter().filter(|present| **present).count()
    }

    /// The layers that are installed, in `discoverModCompat` order.
    pub fn installed(self) -> impl Iterator<Item = ThirdParty> {
        ThirdParty::ALL
            .into_iter()
            .filter(move |layer| self.present[layer.slot()])
    }
}

/// Why a compat question has no answer.
///
/// Every variant names a line of `MANQUANT.md`; none of them is a placeholder
/// for "false".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a closed set of five ways to have no answer, one per SDK hole
pub enum Refusal {
    /// The mod is not in this install, so Java's proxy is the one that answers:
    /// the caller gets the neutral constant the function documents.
    ModAbsent(ThirdParty),
    /// The mod is installed but the host could not read the tag or id, so the
    /// question is unanswered rather than false — Java would have answered its
    /// proxy's neutral, which is what a caller may fall back to.
    ReadUnavailable {
        /// The layer whose read failed.
        layer: ThirdParty,
        /// The read, as the host area names it.
        read: &'static str,
    },
    /// The detection is a Java `instanceof`, and the ported source never names
    /// the registry id that class registers under: the entry point is kept, the
    /// answer is not invented (`MANQUANT.md` §2).
    NoIdentifier {
        /// The layer the class belongs to.
        layer: ThirdParty,
        /// The Java class, as written.
        java_class: &'static str,
    },
    /// The Java code acts through an object only the mod can build — a `Family`,
    /// a `Seed`, a `ToolStack` — so the port cannot reproduce the answer
    /// (`MANQUANT.md` §3).
    NeedsModCode {
        /// The layer whose API the answer needs.
        layer: ThirdParty,
        /// The Java call, as written.
        java: &'static str,
    },
    /// The Java code breaks a block **as a player**, through a `FakePlayer`: the
    /// SDK's `level_destroy_block` can drop and can take a tool, but has no
    /// actor (`MANQUANT.md` §4).
    NeedsActor {
        /// The layer whose break needs the actor.
        layer: ThirdParty,
        /// The Java call, as written.
        java: &'static str,
    },
}

impl core::fmt::Display for Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Refusal::ModAbsent(layer) => write!(f, "{layer} is not installed"),
            Refusal::ReadUnavailable { layer, read } => {
                write!(f, "the host could not answer {read} for {layer}")
            }
            Refusal::NoIdentifier { layer, java_class } => write!(
                f,
                "{layer} names {java_class}, and the ported source gives no registry id for it"
            ),
            Refusal::NeedsModCode { layer, java } => {
                write!(f, "{java} needs {layer}'s own code")
            }
            Refusal::NeedsActor { layer, java } => {
                write!(f, "{java} breaks a block as a player, which {layer}'s compat does")
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// One `ModList.get().isLoaded` call of the Java tree: the guard that decides
/// whether a whole layer exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Detection {
    /// The mod id tested.
    pub layer: ThirdParty,
    /// `file.java:line` of the test.
    pub java: &'static str,
    /// The field the answer installs, verbatim.
    pub installs: &'static str,
}

/// The four guards of the Java tree, and the fifth test that is not a guard.
///
/// **`chiselsandbits` is missing on purpose**: `discoverModCompat` has no row
/// for it, so no `ChiselAndBitsCheck` is ever installed and its own bodies —
/// `false`, `false`, empty — are all the layer ever does. The port keeps the
/// row in [`ThirdParty`] (a caller may still ask), and `chisel` refuses instead
/// of inventing a detection.
pub const DETECTIONS: &[Detection] = &[
    // `CompatibilityManager.java:821-824`.
    Detection {
        layer: ThirdParty::ResourcefulBees,
        java: "CompatibilityManager.java:821",
        installs: "Compatibility.beeHiveCompat = new ResourcefulBeesCompat()",
    },
    // `CompatibilityManager.java:825-829`.
    Detection {
        layer: ThirdParty::Tinkers,
        java: "CompatibilityManager.java:825",
        installs: "Compatibility.tinkersCompat = new TinkersToolHelper(); \
                   Compatibility.tinkersSlimeCompat = new SlimeTreeCheck()",
    },
    // `CompatibilityManager.java:830-833`.
    Detection {
        layer: ThirdParty::DynamicTrees,
        java: "CompatibilityManager.java:830",
        installs: "Compatibility.dynamicTreesCompat = new DynamicTreeCompat()",
    },
    // A fifth `isLoaded("dynamictrees")`, outside the compat package: a building
    // setting's visibility, not a proxy.
    Detection {
        layer: ThirdParty::DynamicTrees,
        java: "DynamicTreesSetting.java:31",
        installs: "isActive(...) — the setting is shown only with the mod",
    },
];

/// What the port bases an answer on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: five kinds of evidence, and a row has exactly one
pub enum Basis {
    /// A block or item tag the mod declares (`TinkerTags`).
    Tag(&'static str),
    /// A Java class the ported source names and never gives an id for.
    Class(&'static str),
    /// An object only the mod's own code can build.
    ModCode(&'static str),
    /// A vanilla item every install has.
    Vanilla(&'static str),
    /// The mod list itself.
    ModList,
}

/// Whether anything outside `api/compatibility` calls the question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java answers this with a grep, and so does the port
pub enum Caller {
    /// Live, with a `file.java:line` for each caller.
    Live(&'static [&'static str]),
    /// No caller: the method exists, nothing in the 1.20.1 tree reaches it.
    Dead,
}

/// One question of the table: its entry point, its absent answer, its callers,
/// and what the port rests its own answer on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// The port's function, as `module::name`.
    pub port: &'static str,
    /// `file.java:line` of the entry point: the compat class, then the proxy.
    pub java: &'static str,
    /// What the proxy answers when the mod is absent, verbatim.
    pub absent: &'static str,
    /// Whether the 1.20.1 tree calls it.
    pub caller: Caller,
    /// What the port bases its answer on.
    pub basis: Basis,
}

/// The 24 questions the four layers ask, in module order.
///
/// This is the module's reason to exist: a reader can see, per question, where
/// it is in Java, what happens without the mod, whether it matters, and whether
/// the port answers it or refuses it by name.
pub const ROWS: &[Row] = &[
    // ---- tinkers ----
    Row {
        port: "tinkers::slime_block",
        java: "SlimeTreeCheck.java:21 / SlimeTreeProxy.java:18",
        absent: "false",
        // `Tree.java:148`, `:164`, `:357`, `:426`, `:735`.
        caller: Caller::Live(&[
            "Tree.java:148",
            "Tree.java:164",
            "Tree.java:357",
            "Tree.java:426",
            "Tree.java:735",
        ]),
        basis: Basis::Tag("tconstruct:slimy_logs"),
    },
    Row {
        port: "tinkers::slime_leaves",
        java: "SlimeTreeCheck.java:92 / SlimeTreeProxy.java:29",
        absent: "false",
        caller: Caller::Dead,
        basis: Basis::Tag("tconstruct:slimy_leaves"),
    },
    Row {
        port: "tinkers::slime_sapling",
        java: "SlimeTreeCheck.java:103 / SlimeTreeProxy.java:40",
        absent: "false",
        caller: Caller::Dead,
        basis: Basis::Tag("tconstruct:slimy_saplings"),
    },
    Row {
        port: "tinkers::slime_dirt_or_grass",
        java: "SlimeTreeCheck.java:114 / SlimeTreeProxy.java:51",
        absent: "false",
        caller: Caller::Dead,
        // Half a tag, half an `instanceof SlimeDirtBlock`.
        basis: Basis::Class("SlimeDirtBlock"),
    },
    Row {
        port: "tinkers::leaf_variant",
        java: "SlimeTreeCheck.java:125 / SlimeTreeProxy.java:56",
        absent: "0",
        caller: Caller::Dead,
        basis: Basis::Class("SlimeLeavesBlock"),
    },
    Row {
        port: "tinkers::is_weapon",
        java: "TinkersToolProxy.java:19 / TinkersToolHelper.java:38",
        absent: "false",
        // `ModEquipmentTypes.java:93`, `:205`, `ItemStackUtils.java:410`,
        // `BuildingBlacksmith.java:99`.
        caller: Caller::Live(&[
            "ModEquipmentTypes.java:93",
            "ModEquipmentTypes.java:205",
            "ItemStackUtils.java:410",
            "BuildingBlacksmith.java:99",
        ]),
        basis: Basis::Tag("tconstruct:sword"),
    },
    Row {
        port: "tinkers::is_tool",
        java: "TinkersToolProxy.java:30 / TinkersToolHelper.java:112",
        absent: "false",
        // `ModEquipmentTypes.java:62`, `:70`, `:78`, `:85`, `:205`.
        caller: Caller::Live(&[
            "ModEquipmentTypes.java:62",
            "ModEquipmentTypes.java:70",
            "ModEquipmentTypes.java:78",
            "ModEquipmentTypes.java:85",
            "ModEquipmentTypes.java:205",
        ]),
        basis: Basis::ModCode("ModifiableItem + ItemStack.canPerformAction"),
    },
    Row {
        port: "tinkers::attack_damage",
        java: "TinkersToolProxy.java:41 / TinkersToolHelper.java:50",
        // The proxy answers 0 and the helper -1: see `tinkers::NO_DAMAGE`.
        absent: "0 (proxy) / -1 (helper)",
        // The field-based `Compatibility.getAttackDamage` has **no** caller; the
        // two live sites call the static `TinkersToolHelper.getDamage` instead,
        // which bypasses the proxy entirely.
        caller: Caller::Live(&["MeleeCombatAI.java:332", "EntityAIWorkNether.java:430"]),
        basis: Basis::ModCode("ToolStack.from(stack).getStats().get(ToolStats.ATTACK_DAMAGE)"),
    },
    Row {
        port: "tinkers::tool_level",
        java: "TinkersToolProxy.java:52 / TinkersToolHelper.java:62",
        absent: "-1",
        caller: Caller::Live(&["ModEquipmentTypes.java:207"]),
        basis: Basis::ModCode("ToolStats.HARVEST_TIER.getLevel()"),
    },
    Row {
        port: "tinkers::broken",
        java: "TinkersToolProxy.java:63 / TinkersToolHelper.java:100",
        absent: "false",
        caller: Caller::Dead,
        basis: Basis::ModCode("ToolDamageUtil.isBroken(stack)"),
    },
    // ---- dynamictrees ----
    Row {
        port: "dynamictrees::present",
        java: "DynamicTreeProxy.java:24 / DynamicTreeCompat.java:47",
        absent: "false",
        // The guard of the whole layer: `EntityCitizen.java:1294`.
        caller: Caller::Live(&["EntityCitizen.java:1294"]),
        basis: Basis::ModList,
    },
    Row {
        port: "dynamictrees::damage_type",
        java: "DynamicTreeProxy.java:34 / DynamicTreeCompat.java:197",
        absent: "null",
        caller: Caller::Live(&["EntityCitizen.java:1294"]),
        basis: Basis::ModCode("AnimationConstants.TREE_DAMAGE_TYPE"),
    },
    Row {
        port: "dynamictrees::is_dynamic_block",
        java: "DynamicTreeProxy.java:45 / DynamicTreeCompat.java:58",
        absent: "false",
        // `Tree.java:148`, `:161`, `:357`, `:363`, `:426`, `:452`, `:721`, `:1055`.
        caller: Caller::Live(&[
            "Tree.java:148",
            "Tree.java:161",
            "Tree.java:357",
            "Tree.java:363",
            "Tree.java:426",
            "Tree.java:452",
            "Tree.java:721",
            "Tree.java:1055",
        ]),
        basis: Basis::Class("BranchBlock"),
    },
    Row {
        port: "dynamictrees::is_dynamic_leaf",
        java: "DynamicTreeProxy.java:56 / DynamicTreeCompat.java:69",
        absent: "false",
        caller: Caller::Live(&[
            "Tree.java:237",
            "Tree.java:244",
            "Tree.java:254",
            "Tree.java:475",
        ]),
        basis: Basis::Class("DynamicLeavesBlock"),
    },
    Row {
        port: "dynamictrees::is_trunk_shell",
        java: "DynamicTreeProxy.java:67 / DynamicTreeCompat.java:81",
        absent: "false",
        caller: Caller::Live(&["PathJobFindTree.java:229"]),
        basis: Basis::Class("TrunkShellBlock"),
    },
    Row {
        port: "dynamictrees::leaf_drops",
        java: "DynamicTreeProxy.java:82 / DynamicTreeCompat.java:96",
        absent: "empty list",
        caller: Caller::Live(&["Tree.java:256"]),
        basis: Basis::ModCode("leaves.getFamily(...).getCommonSpecies().getSeedStack(1)"),
    },
    Row {
        port: "dynamictrees::is_sapling",
        java: "DynamicTreeProxy.java:96 / DynamicTreeCompat.java:120",
        absent: "false",
        caller: Caller::Live(&["ItemStackUtils.java:710", "EntityAIWorkLumberjack.java:833"]),
        basis: Basis::Class("Seed"),
    },
    Row {
        port: "dynamictrees::plant_sapling",
        java: "DynamicTreeProxy.java:120 / DynamicTreeCompat.java:181",
        absent: "false",
        caller: Caller::Live(&["EntityAIWorkLumberjack.java:835"]),
        basis: Basis::ModCode("seed.getSpecies().plantSapling(world, location, false)"),
    },
    Row {
        port: "dynamictrees::break_action",
        java: "DynamicTreeProxy.java:110 / DynamicTreeCompat.java:135",
        absent: "null",
        caller: Caller::Live(&["EntityAIWorkLumberjack.java:571"]),
        basis: Basis::ModCode("FakePlayer + Block.onDestroyedByPlayer"),
    },
    Row {
        port: "dynamictrees::same_family",
        java: "DynamicTreeProxy.java:130 / DynamicTreeCompat.java:210",
        absent: "false",
        caller: Caller::Live(&["Tree.java:246"]),
        basis: Basis::ModCode("Family identity of two positions"),
    },
    // ---- candb ----
    Row {
        port: "chisel::is_chiselled_block",
        java: "ChiselAndBitsCheck.java:33 / AbstractChiselAndBitsProxy.java:22",
        absent: "false",
        caller: Caller::Live(&["GeneralBlockPlacementHandler.java:105"]),
        basis: Basis::Class("the chiselled block"),
    },
    Row {
        port: "chisel::is_chiselled_entity",
        java: "ChiselAndBitsCheck.java:22 / AbstractChiselAndBitsProxy.java:33",
        absent: "false",
        caller: Caller::Dead,
        basis: Basis::Class("the chiselled block entity"),
    },
    Row {
        port: "chisel::bit_stacks",
        java: "ChiselAndBitsCheck.java:44 / AbstractChiselAndBitsProxy.java:44",
        absent: "empty list",
        caller: Caller::Dead,
        basis: Basis::ModCode("the block entity's bit inventory"),
    },
    // ---- resourcefulbees ----
    Row {
        port: "bees::hive_combs",
        java: "IBeehiveCompat.java:21 / ResourcefulBeesCompat.java:13",
        absent: "one honeycomb stack of `amount`",
        caller: Caller::Live(&["EntityAIWorkBeekeeper.java:375"]),
        basis: Basis::Vanilla("minecraft:honeycomb"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_ids_are_the_ones_java_tests() {
        assert_eq!(TCONSTRUCT, "tconstruct");
        assert_eq!(DYNAMIC_TREES, "dynamictrees");
        assert_eq!(RESOURCEFUL_BEES, "resourcefulbees");
        // Never tested by Java: `discoverModCompat` has no row for it.
        assert_eq!(CHISEL_AND_BITS, "chiselsandbits");
        for layer in ThirdParty::ALL {
            assert!(!layer.id().is_empty());
            assert!(!layer.classes().is_empty());
        }
    }

    #[test]
    fn the_ten_java_classes_are_split_two_by_two() {
        // `tinkers/` holds two pairs — slime trees and tools — and the three
        // other directories hold one each: 4 + 2 + 2 + 2 = 10 files, 944 lines
        // (60 + 129 + 64 + 143, then 131 + 243, 47 + 66, 30 + 34).
        let total: usize = ThirdParty::ALL
            .into_iter()
            .map(|layer| layer.classes().len())
            .sum();
        assert_eq!(total, 10, "the four directories hold ten classes");
        for layer in ThirdParty::ALL {
            let expected = if layer == ThirdParty::Tinkers { 4 } else { 2 };
            assert_eq!(
                layer.classes().len(),
                expected,
                "{} is {expected} classes",
                layer.id()
            );
        }
    }

    #[test]
    fn scanning_finds_each_id_and_ignores_everything_else() {
        for layer in ThirdParty::ALL {
            let only = Installation::scan([layer.id()]);
            assert_eq!(only.is(layer), Presence::Installed);
            assert_eq!(only.count(), 1);
            for other in ThirdParty::ALL {
                if other != layer {
                    assert_eq!(only.is(other), Presence::Absent);
                }
            }
        }
    }

    #[test]
    fn a_lookalike_id_does_not_install_a_layer() {
        // Exact match, as `ModList` does: no prefix, no case folding.
        let install = Installation::scan([
            "tconstruct_plus",
            "TConstruct",
            "dynamictree",
            "resourceful-bees",
            "chiselsandbits2",
            "",
        ]);
        assert_eq!(install, Installation::NONE);
        assert_eq!(install.count(), 0);
    }

    #[test]
    fn the_scan_keeps_discover_mod_compat_order() {
        let install = Installation::scan(["dynamictrees", "tconstruct", "resourcefulbees"]);
        let names: Vec<&str> = install.installed().map(ThirdParty::id).collect();
        assert_eq!(names, ["resourcefulbees", "tconstruct", "dynamictrees"]);
        assert_eq!(install.is(ThirdParty::ChiselAndBits), Presence::Absent);
    }

    #[test]
    fn a_bare_install_is_the_default() {
        assert_eq!(Installation::default(), Installation::NONE);
        assert_eq!(Installation::NONE.count(), 0);
        assert_eq!(Installation::NONE.installed().count(), 0);
        for layer in ThirdParty::ALL {
            assert_eq!(Installation::NONE.is(layer), Presence::Absent);
        }
    }

    #[test]
    fn has_id_answers_a_building_settings_mod_gate() {
        // `value.rs:139` gates the setting on `Gate::Mod("dynamictrees")`; this
        // is the same question, answered by one mod list.
        let gate = "dynamictrees";
        assert!(Installation::scan(["dynamictrees"]).has_id(gate));
        assert!(!Installation::NONE.has_id(gate));
        assert!(!Installation::scan(["tconstruct"]).has_id(gate));
        assert!(!Installation::NONE.has_id("tconstruct_plus"));
    }

    #[test]
    fn every_layer_has_at_least_one_row() {
        assert_eq!(ThirdParty::ALL.len(), 4);
        for layer in ThirdParty::ALL {
            for class in layer.classes() {
                assert!(
                    ROWS.iter().any(|row| row.java.contains(class)),
                    "{class} has no row"
                );
            }
        }
    }

    #[test]
    fn all_ten_java_classes_have_a_row() {
        // The ten files of the four Java directories, with the class inside.
        const CLASSES: [&str; 10] = [
            "SlimeTreeCheck",
            "SlimeTreeProxy",
            "TinkersToolHelper",
            "TinkersToolProxy",
            "DynamicTreeCompat",
            "DynamicTreeProxy",
            "ChiselAndBitsCheck",
            "AbstractChiselAndBitsProxy",
            "IBeehiveCompat",
            "ResourcefulBeesCompat",
        ];
        for class in CLASSES {
            assert!(
                ROWS.iter().any(|row| row.java.contains(class)),
                "{class} has no row in ROWS"
            );
        }
    }

    #[test]
    fn no_question_is_listed_twice() {
        let mut seen = Vec::new();
        for row in ROWS {
            assert!(!seen.contains(&row.port), "{} twice", row.port);
            seen.push(row.port);
        }
        assert_eq!(ROWS.len(), 24, "the four layers ask 24 questions");
    }

    #[test]
    fn every_live_caller_names_a_file_and_a_line() {
        for row in ROWS {
            if let Caller::Live(callers) = row.caller {
                assert!(!callers.is_empty(), "{} claims a live caller", row.port);
                for caller in callers {
                    assert!(caller.contains(".java:"), "{} is not a source", caller);
                }
            }
        }
    }

    #[test]
    fn the_detection_table_never_names_chisels_and_bits() {
        // `discoverModCompat` has no row for it, which is the module's first
        // premise: that layer is dead in 1.20.1.
        assert!(DETECTIONS
            .iter()
            .all(|detection| detection.layer != ThirdParty::ChiselAndBits));
        // Three proxy installs and the one settings gate of
        // `DynamicTreesSetting.java:31`.
        assert_eq!(DETECTIONS.len(), 4);
        for detection in DETECTIONS {
            assert!(detection.java.contains(".java:"), "{}", detection.java);
            assert!(!detection.installs.is_empty());
            assert!(
                ThirdParty::ALL.contains(&detection.layer),
                "{} is not a ported layer",
                detection.layer.id()
            );
        }
        let settings = DETECTIONS
            .iter()
            .filter(|detection| detection.installs.starts_with("isActive("))
            .count();
        assert_eq!(settings, 1, "the one test that guards no proxy");
    }

    #[test]
    fn the_three_guards_are_the_three_java_tests() {
        let guarded: Vec<&str> = DETECTIONS
            .iter()
            .filter(|detection| detection.installs.starts_with("Compatibility."))
            .map(|detection| detection.layer.id())
            .collect();
        assert_eq!(guarded, [RESOURCEFUL_BEES, TCONSTRUCT, DYNAMIC_TREES]);
    }

    #[test]
    fn a_refusal_says_which_mod_and_why() {
        let absent = Refusal::ModAbsent(ThirdParty::Tinkers);
        assert_eq!(absent.to_string(), "tconstruct is not installed");

        let class = Refusal::NoIdentifier {
            layer: ThirdParty::DynamicTrees,
            java_class: "BranchBlock",
        };
        assert!(class.to_string().contains("BranchBlock"));
        assert!(class.to_string().contains("dynamictrees"));

        let read = Refusal::ReadUnavailable {
            layer: ThirdParty::Tinkers,
            read: "block_in_tag",
        };
        assert!(read.to_string().contains("block_in_tag"));

        let actor = Refusal::NeedsActor {
            layer: ThirdParty::DynamicTrees,
            java: "getTreeBreakActionCompat",
        };
        assert!(actor.to_string().contains("as a player"));

        let code = Refusal::NeedsModCode {
            layer: ThirdParty::ResourcefulBees,
            java: "TieredBeehiveTileEntity.hasCombs",
        };
        assert!(code.to_string().contains("TieredBeehiveTileEntity.hasCombs"));
    }

    #[test]
    fn a_refusal_is_an_error_a_caller_can_propagate() {
        let refusal = Refusal::ModAbsent(ThirdParty::ResourcefulBees);
        let boxed: Box<dyn std::error::Error> = Box::new(refusal);
        assert!(boxed.to_string().contains("resourcefulbees"));
    }

    #[test]
    fn seven_questions_are_dead_in_the_java_tree() {
        // Measured by grep: no caller outside `api/compatibility`.
        let dead: Vec<&str> = ROWS
            .iter()
            .filter(|row| row.caller == Caller::Dead)
            .map(|row| row.port)
            .collect();
        assert_eq!(
            dead,
            [
                "tinkers::slime_leaves",
                "tinkers::slime_sapling",
                "tinkers::slime_dirt_or_grass",
                "tinkers::leaf_variant",
                "tinkers::broken",
                "chisel::is_chiselled_entity",
                "chisel::bit_stacks",
            ]
        );
    }

    #[test]
    fn every_row_has_a_basis_and_an_absent_answer() {
        for row in ROWS {
            assert!(!row.absent.is_empty(), "{} has no fallback", row.port);
            match row.basis {
                Basis::Tag(tag) => assert!(tag.contains(':'), "{} is not a tag", tag),
                Basis::Class(class) => assert!(!class.is_empty()),
                Basis::ModCode(call) => assert!(!call.is_empty()),
                Basis::Vanilla(id) => assert!(id.contains(':'), "{} is not an id", id),
                Basis::ModList => {}
            }
        }
    }
}
