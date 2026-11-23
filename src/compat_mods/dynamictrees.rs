//! Dynamic Trees: branches, dynamic leaves, seeds, and breaking a tree.
//!
//! Java reference: `api/compatibility/dynamictrees/` — two classes, 374 lines:
//! `DynamicTreeProxy` (131, ten absent answers) and `DynamicTreeCompat` (243,
//! ten overrides that are **real code**: this is the one layer whose bodies are
//! not commented out).
//!
//! # Ten questions, and one of them is the guard
//!
//! `DynamicTreeCompat.isDynamicTreePresent()` answers **`true`**
//! (`DynamicTreeCompat.java:46-50`) while the proxy answers `false`
//! (`DynamicTreeProxy.java:24-27`). Neither reads the mod list: the value *is*
//! which class is installed in `Compatibility.dynamicTreesCompat`
//! (`Compatibility.java:170`, installed at `CompatibilityManager.java:830-833`).
//! So "is Dynamic Trees here" and "which proxy answers" are the same question,
//! and the port answers it from [`Installation`] — [`present`].
//!
//! The other nine all rest on a Java class or on the mod's own objects, and the
//! ported source never names a registry id for either:
//!
//! | Java | what it needs |
//! | --- | --- |
//! | `instanceof BranchBlock` (`:58-61`) | the branch class |
//! | `instanceof DynamicLeavesBlock` (`:69-72`) | the leaves class |
//! | `instanceof TrunkShellBlock` (`:81-84`) | the shell class |
//! | `instanceof Seed` (`:120-123`, `:183`) | the seed item class |
//! | `leaves.getFamily(...).getCommonSpecies()` (`:105`) | the family object |
//! | `seed.getSpecies().plantSapling(...)` (`:185`) | the species object |
//! | `AnimationConstants.TREE_DAMAGE_TYPE` (`:199`) | a damage-type id, which **is** readable |
//! | `new FakePlayer(...)` (`:153-156`) | an actor |
//! | `fam1 == fam2` (`:217`) | family identity |
//!
//! **A block's id is readable** (`KeysHost::block_key_id`,
//! `host/keys.rs:104-107`) and is deliberately not used as a detection: Dynamic
//! Trees registers a branch per *family*, and a family added by a data pack or
//! an add-on lives in that pack's namespace, so `dynamictrees:` in the id is
//! neither necessary nor sufficient. Java's `instanceof` catches every
//! subclass; an id prefix would miss add-ons and would answer `false` that Java
//! never answers. `MANQUANT.md` §5 keeps the option and its cost.
//!
//! # `fortune` is passed and never read
//!
//! `getDropsForLeaf(world, pos, blockstate, fortune, leaf)`
//! (`DynamicTreeCompat.java:96-101`) takes a fortune and its body never mentions
//! it (`:103-111`): one seed stack, count 1, from the family's common species.
//! `Tree.java:256` passes `A_LOT_OF_LUCK`, so every dynamic leaf drops the same
//! single seed whatever the tool. The port refuses the drop rather than porting
//! a `fortune` it would have nothing to do with ([`SeedDrop`] keeps the count).

use super::{Installation, Presence, Refusal, ThirdParty};

/// This layer's mod.
pub const MOD: ThirdParty = ThirdParty::DynamicTrees;

/// The damage type falling trees deal (`DynamicTreeCompat.java:196-200`).
///
/// `AnimationConstants.TREE_DAMAGE_TYPE` is built as
/// `ResourceKey.create(Registries.DAMAGE_TYPE, new ResourceLocation(DynamicTrees.MOD_ID, "tree"))`.
/// The spelling below is that construction's, derived rather than measured (the
/// mod's source is not on this machine): it is only ever compared with another
/// id, never resolved, so a misspelling cannot break a read — it can only fail
/// to match, which the caller sees as "not tree damage", exactly like the
/// proxy's `null` (`DynamicTreeProxy.java:34-37`) means.
pub const TREE_DAMAGE_TYPE: &str = "dynamictrees:tree";

/// What the proxy answers for the damage type: `null`
/// (`DynamicTreeProxy.java:34-37`).
pub const NO_DAMAGE_TYPE: Option<&'static str> = None;

/// The one seed a dynamic leaf drops, before the item is named.
///
/// `leaves.getFamily(blockstate, world, pos).getCommonSpecies().getSeedStack(1)`
/// (`DynamicTreeCompat.java:105`) — one stack, count 1, of a species the port
/// cannot reach. The count is kept because Java hard-codes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedDrop {
    /// `getSeedStack(1)`: always one, whatever `fortune` says.
    pub count: u32,
}

impl SeedDrop {
    /// The one stack a dynamic leaf drops, whatever the tool
    /// (`DynamicTreeCompat.java:105-108`).
    pub const ONE: SeedDrop = SeedDrop { count: 1 };
}

/// What Java's break runnable passes to `onDestroyedByPlayer`
/// (`DynamicTreeCompat.java:168`), as data.
///
/// The runnable does four things the caller can describe without an actor: it
/// reads the block at `at`, moves a fake player to `worker`, puts `tool` in its
/// main hand, and destroys the block **with drops** (`true` is the
/// `willHarvest`/drop argument). The fifth thing — being a player — is what
/// [`Refusal::NeedsActor`] names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakRequest {
    /// The block to break (`blockToBreak`, `:135`).
    pub at: [i32; 3],
    /// Where the fake player stands (`workerPos`, `:158-161`), `None` for "where
    /// it already was".
    pub worker: Option<[i32; 3]>,
    /// The stack put in its main hand (`toolToUse`, `:163-166`), as an item id.
    pub tool: Option<&'static str>,
    /// `onDestroyedByPlayer`'s drop argument, which Java passes as `true`
    /// (`:168`).
    pub drop: bool,
}

/// The break request the runnable would perform, as data.
///
/// Java's `Runnable` is built by `getTreeBreakActionCompat`
/// (`DynamicTreeCompat.java:135-170`) and handed to `mineBlock`
/// (`EntityAIWorkLumberjack.java:571`), which calls `run()` once. The port keeps
/// the four facts and hands them to [`crate::dynamictrees::break_action`]'s
/// caller, which uses `LevelsServerHost::level_destroy_block(level, pos, drop,
/// tool, collect)` (`host/levels.rs:995-1002`) — that call has the position, the
/// drop flag and the tool, and no actor.
pub fn break_request(at: [i32; 3], worker: Option<[i32; 3]>, tool: Option<&'static str>) -> BreakRequest {
    BreakRequest {
        at,
        worker,
        tool,
        // `:168` — the drop argument is the literal `true`.
        drop: true,
    }
}

/// `DynamicTreeCompat.isDynamicTreePresent()` (`DynamicTreeCompat.java:46-50`).
///
/// `true` exactly when the compat class is installed, which
/// `discoverModCompat` decides (`CompatibilityManager.java:830-833`); the proxy
/// answers `false` (`DynamicTreeProxy.java:24-27`). This is the one question of
/// the layer the port answers without a hole, because it is the mod list and
/// nothing else.
pub fn present(installation: Installation) -> bool {
    installation.has_id(MOD.id())
}

/// `DynamicTreeCompat.getDynamicTreeDamage()` (`DynamicTreeCompat.java:196-200`):
/// `AnimationConstants.TREE_DAMAGE_TYPE`.
///
/// `EntityCitizen.java:1294` reads it as
/// `damageSource.typeHolder().is(Compatibility.getDynamicTreeDamage())`, guarded
/// by `isDynTreePresent()`. The port answers [`TREE_DAMAGE_TYPE`] and leaves the
/// comparison to its caller: the SDK's `entity_invulnerable_to_damage`
/// (`host/entities.rs:214-221`) folds the entity's own immunities, so it is not
/// a substitute for a pure type test (`MANQUANT.md` §6).
pub fn damage_type(installation: Installation) -> Result<&'static str, Refusal> {
    match installation.is(MOD) {
        Presence::Installed => Ok(TREE_DAMAGE_TYPE),
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
    }
}

/// `DynamicTreeCompat.checkForDynamicTreeBlock` (`DynamicTreeCompat.java:57-61`):
/// `block instanceof BranchBlock`.
pub fn is_dynamic_block(installation: Installation) -> Result<bool, Refusal> {
    refuse_class(installation, "BranchBlock")
}

/// `DynamicTreeCompat.checkForDynamicLeavesBlock`
/// (`DynamicTreeCompat.java:68-72`): `block instanceof DynamicLeavesBlock`.
pub fn is_dynamic_leaf(installation: Installation) -> Result<bool, Refusal> {
    refuse_class(installation, "DynamicLeavesBlock")
}

/// `DynamicTreeCompat.checkForDynamicTrunkShellBlock`
/// (`DynamicTreeCompat.java:80-84`): `block instanceof TrunkShellBlock`.
pub fn is_trunk_shell(installation: Installation) -> Result<bool, Refusal> {
    refuse_class(installation, "TrunkShellBlock")
}

/// `DynamicTreeCompat.checkForDynamicSapling` (`DynamicTreeCompat.java:119-123`):
/// `item instanceof Seed`.
pub fn is_sapling(installation: Installation) -> Result<bool, Refusal> {
    refuse_class(installation, "Seed")
}

fn refuse_class(installation: Installation, java_class: &'static str) -> Result<bool, Refusal> {
    match installation.is(MOD) {
        // Java's proxy answers `false`; a caller that wants that uses the
        // documented neutral, not a guess.
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NoIdentifier {
            layer: MOD,
            java_class,
        }),
    }
}

/// `DynamicTreeCompat.getDropsForLeaf` (`DynamicTreeCompat.java:95-112`): the
/// family's common species' seed, count 1 — or an empty list for a block that is
/// not a dynamic leaf.
///
/// Absent, the answer is the empty list (`DynamicTreeProxy.java:82-88`), which
/// the caller reads as "no drop to add": `Tree.java:254-257` only calls it for a
/// block it already decided is a dynamic leaf.
pub fn leaf_drops(installation: Installation) -> Result<SeedDrop, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NeedsModCode {
            layer: MOD,
            java: "leaves.getFamily(...).getCommonSpecies().getSeedStack(1)",
        }),
    }
}

/// `DynamicTreeCompat.plantDynamicSaplingCompat`
/// (`DynamicTreeCompat.java:180-189`): `seed.getSpecies().plantSapling(world,
/// location, false)` for a stack whose item is a `Seed`, `false` otherwise.
///
/// The first gate is the class test, so the refusal is the same one
/// [`is_sapling`] gives: a caller that cannot tell a seed from a sapling cannot
/// call the planting either.
pub fn plant_sapling(installation: Installation) -> Result<bool, Refusal> {
    refuse_class(installation, "Seed")
}

/// `DynamicTreeCompat.getTreeBreakActionCompat`
/// (`DynamicTreeCompat.java:135-170`): the runnable that breaks the tree as
/// `minecolonies_LumberjackFake`.
///
/// The port hands back the facts instead ([`break_request`]) and names what it
/// cannot do: `LevelsServerHost::level_destroy_block` takes a position, a drop
/// flag and a tool, and takes **no actor**
/// (`crates/horizon-mod-vocab/src/host/levels.rs:995-1002`), while Java's
/// `Block.onDestroyedByPlayer(state, world, pos, fake, true, fluidState)`
/// (`:168`) needs the player for block teardown, statistics and any
/// player-only rule. Absent, the runnable is `null`
/// (`DynamicTreeProxy.java:110`), i.e. `mineBlock` gets no action of its own.
///
/// **One detail of the fake player worth keeping**: Java builds it **per
/// dimension** and reuses it (`fakePlayers`, `:32`, `:148-156`), with a random
/// UUID and the fixed name `minecolonies_LumberjackFake`, and it logs an error
/// and gives up when `world.getServer()` is null (`:142-146`).
pub fn break_action(installation: Installation) -> Result<BreakRequest, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NeedsActor {
            layer: MOD,
            java: "Block.onDestroyedByPlayer(state, world, pos, fake, true, ...)",
        }),
    }
}

/// `DynamicTreeCompat.hasFittingTreeFamilyCompat`
/// (`DynamicTreeCompat.java:209-220`): `fam1 == fam2`, both looked up by
/// `getFamilyForBlock` (`:229-242`) — a `BranchBlock`'s own family, or a
/// `DynamicLeavesBlock`'s `getFamily(state, world, pos)`.
///
/// `Tree.java:246` asks it to decide whether a leaf belongs to the trunk being
/// felled. Two `null` families are `false` (`:215-219`), which the proxy also
/// answers when absent.
pub fn same_family(installation: Installation) -> Result<bool, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NeedsModCode {
            layer: MOD,
            java: "Family identity of two positions",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Installation {
        Installation::scan([MOD.id()])
    }

    #[test]
    fn presence_is_the_mod_list_and_nothing_else() {
        assert!(present(installed()));
        assert!(!present(Installation::NONE));
        // Java's proxy answers false and its compat true: the same two values.
        assert!(present(Installation::scan(["dynamictrees", "tconstruct"])));
        assert!(!present(Installation::scan(["dynamictree"])));
        assert_eq!(MOD.id(), "dynamictrees");
    }

    #[test]
    fn the_damage_type_is_answered_and_the_neutral_is_null() {
        assert_eq!(damage_type(installed()), Ok(TREE_DAMAGE_TYPE));
        assert_eq!(TREE_DAMAGE_TYPE, "dynamictrees:tree");
        assert_eq!(damage_type(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        assert_eq!(damage_type(Installation::NONE).unwrap_or(""), "");
        assert_eq!(NO_DAMAGE_TYPE, None);
        assert_eq!(damage_type(Installation::NONE).ok(), NO_DAMAGE_TYPE);
    }

    #[test]
    fn the_three_block_classes_are_refused_by_name() {
        for (answer, class) in [
            (is_dynamic_block(installed()), "BranchBlock"),
            (is_dynamic_leaf(installed()), "DynamicLeavesBlock"),
            (is_trunk_shell(installed()), "TrunkShellBlock"),
        ] {
            assert_eq!(
                answer,
                Err(Refusal::NoIdentifier {
                    layer: MOD,
                    java_class: class
                })
            );
        }
    }

    #[test]
    fn a_block_class_without_the_mod_is_absent_not_unknown() {
        // The proxy answers `false`, and the port says why instead of guessing.
        for answer in [
            is_dynamic_block(Installation::NONE),
            is_dynamic_leaf(Installation::NONE),
            is_trunk_shell(Installation::NONE),
        ] {
            assert_eq!(answer, Err(Refusal::ModAbsent(MOD)));
            assert!(!answer.unwrap_or(false));
        }
    }

    #[test]
    fn a_seed_is_a_class_and_its_planting_needs_the_species() {
        assert_eq!(
            is_sapling(installed()),
            Err(Refusal::NoIdentifier {
                layer: MOD,
                java_class: "Seed"
            })
        );
        assert_eq!(
            plant_sapling(installed()),
            Err(Refusal::NoIdentifier {
                layer: MOD,
                java_class: "Seed"
            })
        );
        assert_eq!(is_sapling(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        assert_eq!(
            plant_sapling(Installation::NONE),
            Err(Refusal::ModAbsent(MOD))
        );
    }

    #[test]
    fn a_leaf_drop_is_one_seed_and_the_absent_answer_is_an_empty_list() {
        assert_eq!(SeedDrop::ONE.count, 1);
        assert_eq!(
            leaf_drops(installed()),
            Err(Refusal::NeedsModCode {
                layer: MOD,
                java: "leaves.getFamily(...).getCommonSpecies().getSeedStack(1)"
            })
        );
        assert_eq!(leaf_drops(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        // `None` here is `NonNullList.create()`: nothing to add.
        assert_eq!(leaf_drops(Installation::NONE).ok(), None);
    }

    #[test]
    fn the_break_needs_a_player_and_keeps_the_drop_flag() {
        let absent = break_action(Installation::NONE);
        assert_eq!(absent, Err(Refusal::ModAbsent(MOD)));

        let with_mod = break_action(installed());
        match with_mod {
            Err(Refusal::NeedsActor { layer, java }) => {
                assert_eq!(layer, MOD);
                assert!(java.contains("onDestroyedByPlayer"));
            }
            other => panic!("the break must need an actor, got {other:?}"),
        }
        // Java's runnable is `null` when the mod is absent.
        assert_eq!(absent.ok(), None);
    }

    #[test]
    fn the_break_request_is_the_four_facts_java_passes() {
        let request = break_request([10, 64, -3], Some([11, 64, -3]), Some("minecraft:iron_axe"));
        assert_eq!(request.at, [10, 64, -3]);
        assert_eq!(request.worker, Some([11, 64, -3]));
        assert_eq!(request.tool, Some("minecraft:iron_axe"));
        // `:168` — the drop argument is the literal `true`.
        assert!(request.drop);

        // Both optionals are optional in Java too (`:158`, `:163`).
        let bare = break_request([0, 0, 0], None, None);
        assert_eq!(bare.worker, None);
        assert_eq!(bare.tool, None);
        assert!(bare.drop);
    }

    #[test]
    fn two_positions_have_no_comparable_family() {
        assert_eq!(
            same_family(installed()),
            Err(Refusal::NeedsModCode {
                layer: MOD,
                java: "Family identity of two positions"
            })
        );
        assert_eq!(same_family(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        assert!(!same_family(Installation::NONE).unwrap_or(false));
    }

    #[test]
    fn only_two_of_the_ten_questions_are_answered_up() {
        // `present` and `damage_type`; everything else refuses, with the right
        // reason. This is the layer's measured shape, kept as a test so a later
        // "fix" cannot quietly start inventing ids.
        let installation = installed();
        let answered = [
            present(installation),
            damage_type(installation).is_ok(),
        ];
        assert_eq!(answered, [true, true]);

        let refused = [
            is_dynamic_block(installation).is_err(),
            is_dynamic_leaf(installation).is_err(),
            is_trunk_shell(installation).is_err(),
            is_sapling(installation).is_err(),
            leaf_drops(installation).is_err(),
            plant_sapling(installation).is_err(),
            break_action(installation).is_err(),
            same_family(installation).is_err(),
        ];
        assert!(refused.iter().all(|refused| *refused));
        assert_eq!(refused.len(), 8);
    }
}
