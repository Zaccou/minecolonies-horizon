//! The druid guard: the three overrides `EntityAIDruid` adds to the guard.
//!
//! Java reference: `core/entity/ai/workers/guard/EntityAIDruid.java` (84 lines).
//! The class registers one extra combat AI in its constructor (`:32`,
//! `DruidCombatAI`) and overrides exactly three methods of
//! `AbstractEntityAIGuard`:
//!
//! | Line | Method | What it changes |
//! | ---: | --- | --- |
//! | `:36-44` | `updateRenderMetaData` | `working` outside `IDLE`, plus `potion` when a vanilla potion is carried |
//! | `:47-64` | `atBuildingActions` | when `DRUID_USE_POTIONS > 0`, 32 magic potions from the hut, and a request below 8 carried |
//! | `:67-83` | `guardMovement` | one time in three to the post, otherwise a random edge within 20 |
//!
//! **This file does not wire the trade.** No `Trade::Druid`, no `for_job`: the
//! keys and branches are the next ticket. The potion attack distance
//! (`DruidCombatAI.java:184-200`) is already carried by
//! `combat::druid_attack_distance` (`src/entity_ai/combat.rs:607`) and is not
//! copied here.
//!
//! ## What executing these rules needs (recorded here, `MANQUANT.md` is out of scope)
//!
//! Like the rest of `entity_ai`, this module decides and does not act: the
//! caller executes the scene's intentions and reports the facts it reads.
//!
//! - **Walking.** `walkToSafePos` (`:71`, `:75`) and `PathJobWalkRandomEdge`
//!   (`:79-81`) have no primitive in the SDK (`MANQUANT.md` §1). The scene
//!   records the call (`walked_to_safe_pos`) and the requested radius
//!   (`random_edge`); the result of `walkToSafePos` where Java calls it is
//!   the fact `walk_to_safe_pos_ok`.
//! - **Transferring and requesting an item.** `InventoryUtils.transferXOfFirstSlot…`
//!   (`:54-57`) and `checkIfRequestForItemExistOrCreateAsync` (`:61`) have no
//!   equivalent called here: the scene records the requested amounts
//!   (`potions_to_transfer`, `potion_request`) and the magic-potion count
//!   carried after the transfer (the fact `:59` measures).
//! - **The draw.** `worker.getRandom().nextInt(3)` (`:69`) is the fact `roll`
//!   (`MANQUANT.md` §7).
//! - **`super.atBuildingActions()`** (`:49`): the gear pickup of
//!   `AbstractEntityAIFight.java:148` is carried neither here nor in
//!   `guard.rs`; the caller runs it before the druid's own rule.

use super::facts::{Research, Tuned};
use crate::ai::facts::Pos;
use crate::ai::state::WorkerState;

/// `RENDER_META_POTION` (`EntityAIDruid.java:27`): the mark appended when the
/// druid carries a potion. The same line is the source of the `potion` row of
/// `crate::render::states::MARKS` (`src/render/states.rs:76`); a test binds
/// the two spellings.
pub const RENDER_META_POTION: &str = "potion";
/// `RENDER_META_WORKING` (`AbstractEntityAIInteract.java:44`), the "at work"
/// half of the marks: the druid writes it outside `IDLE`
/// (`EntityAIDruid.java:38`). The same string as
/// `crate::render::states::WORKING`.
pub const RENDER_META_WORKING: &str = "working";
/// `ModItems.magicpotion` (`EntityAIDruid.java:55`, `:61`), the item the hut
/// transfers and the request asks for. Registry: `minecolonies:magicpotion`
/// (`src/items/mod.rs:545`, stack of 16).
pub const MAGIC_POTION: &str = "minecolonies:magicpotion";

/// The 32 magic potions asked from the hut (`EntityAIDruid.java:56`):
/// `transferXOfFirstSlotInProviderWithIntoNextFreeSlotInItemHandler(…, 32, …)`.
pub const POTION_TRANSFER: Tuned = Tuned::new(32, "EntityAIDruid.java:56");
/// The request threshold (`EntityAIDruid.java:59`): below 8 magic potions
/// carried after the transfer, the druid asks for more.
pub const POTION_REQUEST_BELOW: Tuned = Tuned::new(8, "EntityAIDruid.java:59");
/// The requested amount (`EntityAIDruid.java:61`):
/// `checkIfRequestForItemExistOrCreateAsync(new ItemStack(ModItems.magicpotion), 16, 8)`.
pub const POTION_REQUEST: Tuned = Tuned::new(16, "EntityAIDruid.java:61");
/// The accepted minimum of the same request (`EntityAIDruid.java:61`).
pub const POTION_REQUEST_MINIMUM: Tuned = Tuned::new(8, "EntityAIDruid.java:61");
/// The denominator of the walk-to-post draw (`EntityAIDruid.java:69`):
/// `worker.getRandom().nextInt(3) < 1`, one time in three.
pub const SAFE_POS_ROLL: Tuned = Tuned::new(3, "EntityAIDruid.java:69");
/// The distance to the post that needs no walk (`EntityAIDruid.java:75`):
/// `BlockPosUtil.dist(guardPos, worker.blockPosition()) <= 10`.
pub const NEAR_POST_DISTANCE: Tuned = Tuned::new(10, "EntityAIDruid.java:75");
/// The height gap that forces the random edge (`EntityAIDruid.java:76`):
/// `Math.abs(guardPos.getY() - worker.blockPosition().getY()) > 3`.
pub const HEIGHT_GAP: Tuned = Tuned::new(3, "EntityAIDruid.java:76");
/// The radius of the random edge (`EntityAIDruid.java:79`):
/// `new PathJobWalkRandomEdge(world, guardPos, 20, worker)`.
pub const RANDOM_EDGE_RADIUS: Tuned = Tuned::new(20, "EntityAIDruid.java:79");

/// The magic-potion request `:61` creates when the count runs low: aim for
/// [`POTION_REQUEST`], with [`POTION_REQUEST_MINIMUM`] as the minimum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotionRequest {
    /// The amount aimed for (`EntityAIDruid.java:61`): 16.
    pub amount: i32,
    /// The accepted minimum (`EntityAIDruid.java:61`): 8.
    pub minimum: i32,
}

/// The druid's facts, and the intentions of its three overrides.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Where the druid stands (`worker.blockPosition()`, `EntityAIDruid.java:75`).
    pub at: Pos,
    /// The hut's post (`buildingGuards.getGuardPos(worker)`, `:71`).
    pub guard_pos: Pos,
    /// The machine state (`getState()`, `:38`): `IDLE` writes no `working`
    /// mark, every other state does.
    pub state: WorkerState,
    /// A vanilla potion (`Items.POTION`) in the citizen's inventory
    /// (`worker.getCitizenInventoryHandler().hasItemInInventory(Items.POTION)`,
    /// `:39`). This is **not** the magic potion of `:55`: Java tests the
    /// vanilla potion for the mark, the magic one for the stock.
    pub has_potion: bool,
    /// The colony's research strengths: `DRUID_USE_POTIONS` is the field
    /// [`Research::druid_use_potions`] (`src/entity_ai/facts.rs:210`), read
    /// at `:51`.
    pub research: Research,
    /// The magic potions (`ModItems.magicpotion`) in the citizen's inventory,
    /// **after** the transfer of `:54-57`: that is the count `:59` compares
    /// against 8, in that order.
    pub magic_potions: i32,
    /// `worker.getRandom().nextInt(3)` (`:69`), as Java's `nextInt(3)`: `0`
    /// walks to the post, `1` and `2` fall through to the second branch.
    pub roll: i32,
    /// The result of `walkToSafePos(guardPos)` where Java calls it (`:75`):
    /// reported by the caller, like `arrived_at_patrol` in `guard.rs`. At
    /// `:71` the result is discarded and the hand returns unconditionally.
    pub walk_to_safe_pos_ok: bool,
    /// `worker.setRenderMetadata(renderMeta)` (`:43`) — written by
    /// [`update_render_meta_data`], to be written out by the caller.
    pub render_meta: String,
    /// The magic potions to transfer from the hut (`:54-57`), written by
    /// [`at_building_actions`]; `0` when the research strength is zero.
    pub potions_to_transfer: i32,
    /// The request created at `:61`, written by [`at_building_actions`] when
    /// the after-transfer count is below [`POTION_REQUEST_BELOW`].
    pub potion_request: Option<PotionRequest>,
    /// `walkToSafePos(buildingGuards.getGuardPos(worker))` was called (`:71`,
    /// or `:75` beyond [`NEAR_POST_DISTANCE`]): the caller walks, the scene
    /// only records it.
    pub walked_to_safe_pos: bool,
    /// The `PathJobWalkRandomEdge(guardPos, 20)` set at `:79-81`:
    /// `(post, radius)`, written by [`guard_movement`].
    pub random_edge: Option<(Pos, i32)>,
}

impl Scene {
    /// A druid at its post: `at` and `guard_pos` together, the way the
    /// default post is the hut's own position.
    pub fn with_guard_pos(pos: Pos) -> Scene {
        Scene {
            at: pos,
            guard_pos: pos,
            ..Scene::default()
        }
    }
}

impl Default for Scene {
    fn default() -> Scene {
        Scene {
            at: Pos::new(0, 64, 0),
            guard_pos: Pos::new(0, 64, 0),
            state: WorkerState::Idle,
            has_potion: false,
            research: Research::default(),
            magic_potions: 0,
            // A roll that does not walk to the post: a test that does not set
            // it must not trip the first branch by accident.
            roll: 1,
            walk_to_safe_pos_ok: false,
            render_meta: String::new(),
            potions_to_transfer: 0,
            potion_request: None,
            walked_to_safe_pos: false,
            random_edge: None,
        }
    }
}

/// `updateRenderMetaData` (`EntityAIDruid.java:36-44`).
///
/// `getState() == IDLE ? "" : RENDER_META_WORKING` (`:38`), then the potion
/// mark appended with no separator when the inventory holds a vanilla potion
/// (`:39-42`): `"working"` + `"potion"`, or `"potion"` alone at rest.
pub fn update_render_meta_data(scene: &mut Scene) {
    let mut meta = String::new();
    if scene.state != WorkerState::Idle {
        meta.push_str(RENDER_META_WORKING);
    }
    if scene.has_potion {
        meta.push_str(RENDER_META_POTION);
    }
    scene.render_meta = meta;
}

/// `atBuildingActions` (`EntityAIDruid.java:47-64`) — the druid's own part,
/// after `super.atBuildingActions()` (`:49`, see the module doc).
///
/// When the `DRUID_USE_POTIONS` strength is strictly positive (`:51`):
/// transfer 32 magic potions from the hut (`:54-57`), then, when the carried
/// count after the transfer is below 8 (`:59`), request 16 with a minimum of
/// 8 (`:61`). At zero strength, nothing moves.
pub fn at_building_actions(scene: &mut Scene) {
    scene.potions_to_transfer = 0;
    scene.potion_request = None;
    if scene.research.druid_use_potions > 0.0 {
        scene.potions_to_transfer = POTION_TRANSFER.v() as i32;
        if scene.magic_potions < POTION_REQUEST_BELOW.v() as i32 {
            scene.potion_request = Some(PotionRequest {
                amount: POTION_REQUEST.v() as i32,
                minimum: POTION_REQUEST_MINIMUM.v() as i32,
            });
        }
    }
}

/// `guardMovement` (`EntityAIDruid.java:67-83`).
///
/// One time in three (`nextInt(3) < 1`, `:69`), walk to the post
/// (`walkToSafePos`, `:71`) and return. Otherwise the `||` of `:75-76`
/// decides the random edge within 20 (`:79-81`):
/// `dist(post, druid) <= 10` **or** `walkToSafePos(post)` **or**
/// `|delta Y| > 3`. The `||` short-circuits as in Java: within 10 blocks
/// (`BlockPosUtil.dist`, Euclidean, `BlockPosUtil.java:563-571`)
/// `walkToSafePos` is not called; beyond, it is, and its result counts
/// before the height gap. The comparison is made squared
/// (`dist_sqr <= 10 * 10`), never with a square root.
pub fn guard_movement(scene: &mut Scene) {
    scene.walked_to_safe_pos = false;
    scene.random_edge = None;
    if scene.roll.rem_euclid(SAFE_POS_ROLL.v() as i32) < 1 {
        scene.walked_to_safe_pos = true;
        return;
    }
    let near_post =
        scene.at.dist_sqr(scene.guard_pos) <= NEAR_POST_DISTANCE.v() * NEAR_POST_DISTANCE.v();
    // `:75` — dist <= 10 short-circuits: `walkToSafePos` is not called.
    let walked_ok = if near_post {
        false
    } else {
        scene.walked_to_safe_pos = true;
        scene.walk_to_safe_pos_ok
    };
    if near_post || walked_ok || (scene.guard_pos.y - scene.at.y).abs() > HEIGHT_GAP.v() as i32 {
        scene.random_edge = Some((scene.guard_pos, RANDOM_EDGE_RADIUS.v() as i32));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{ITEMS, StackLimit};
    use crate::render::states::{MARKS, WORKING};

    #[test]
    fn the_render_meta_is_working_outside_idle_plus_potion_with_a_vanilla_potion() {
        // `EntityAIDruid.java:36-44` — the four IDLE/non-IDLE × potion cases.
        let mut scene = Scene::default();
        scene.state = WorkerState::Idle;
        scene.has_potion = false;
        update_render_meta_data(&mut scene);
        assert_eq!(scene.render_meta, "");

        scene.has_potion = true;
        update_render_meta_data(&mut scene);
        assert_eq!(
            scene.render_meta, RENDER_META_POTION,
            "potion alone at rest"
        );

        scene.state = WorkerState::Decide;
        scene.has_potion = false;
        update_render_meta_data(&mut scene);
        assert_eq!(scene.render_meta, RENDER_META_WORKING);

        scene.has_potion = true;
        update_render_meta_data(&mut scene);
        assert_eq!(
            scene.render_meta, "workingpotion",
            "concatenation with no separator (:38-42)"
        );
    }

    #[test]
    fn potions_are_transferred_and_requested_only_under_the_research_and_below_eight() {
        // `EntityAIDruid.java:47-64` — the 32 / 8 / 16 thresholds.
        let mut scene = Scene::default();
        scene.research.druid_use_potions = 0.0;
        scene.magic_potions = 0;
        at_building_actions(&mut scene);
        assert_eq!(scene.potions_to_transfer, 0, "zero strength: nothing moves");
        assert_eq!(scene.potion_request, None);

        scene.research.druid_use_potions = 0.5;
        scene.magic_potions = 7;
        at_building_actions(&mut scene);
        assert_eq!(scene.potions_to_transfer, 32);
        assert_eq!(
            scene.potion_request,
            Some(PotionRequest {
                amount: 16,
                minimum: 8
            }),
            "below 8 after the transfer: request 16, minimum 8 (:59-61)"
        );

        scene.magic_potions = 8;
        at_building_actions(&mut scene);
        assert_eq!(scene.potions_to_transfer, 32);
        assert_eq!(scene.potion_request, None, "8 is not < 8 (:59)");
    }

    #[test]
    fn one_roll_in_three_walks_to_the_post_and_returns() {
        // `EntityAIDruid.java:67-73` — `nextInt(3) < 1` returns at once.
        let mut scene = Scene::with_guard_pos(Pos::new(0, 64, 0));
        scene.at = Pos::new(40, 80, 0);
        scene.roll = 0;
        scene.walk_to_safe_pos_ok = false;
        guard_movement(&mut scene);
        assert!(scene.walked_to_safe_pos);
        assert_eq!(
            scene.random_edge, None,
            "even far and high up, the first branch returns"
        );
    }

    #[test]
    fn near_the_post_the_random_edge_never_calls_walk_to_safe_pos() {
        // `:75` — dist <= 10 short-circuits the `||`, exactly 10 included.
        let mut scene = Scene::with_guard_pos(Pos::new(0, 64, 0));
        scene.at = Pos::new(10, 64, 0);
        scene.roll = 2;
        scene.walk_to_safe_pos_ok = false;
        guard_movement(&mut scene);
        assert!(
            !scene.walked_to_safe_pos,
            "at 10 blocks, no call to the post"
        );
        assert_eq!(scene.random_edge, Some((scene.guard_pos, 20)));
    }

    #[test]
    fn a_successful_walk_to_the_post_opens_the_random_edge() {
        // `:75-81` — far away, a true `walkToSafePos` opens the random edge.
        let mut scene = Scene::with_guard_pos(Pos::new(0, 64, 0));
        scene.at = Pos::new(30, 64, 0);
        scene.roll = 1;
        scene.walk_to_safe_pos_ok = true;
        guard_movement(&mut scene);
        assert!(scene.walked_to_safe_pos);
        assert_eq!(scene.random_edge, Some((scene.guard_pos, 20)));
    }

    #[test]
    fn a_height_gap_over_three_opens_the_random_edge_even_when_the_walk_fails() {
        // `:76` — |delta Y| > 3, read after a false `walkToSafePos`.
        let mut scene = Scene::with_guard_pos(Pos::new(0, 64, 0));
        scene.at = Pos::new(30, 60, 0);
        scene.roll = 1;
        scene.walk_to_safe_pos_ok = false;
        guard_movement(&mut scene);
        assert!(scene.walked_to_safe_pos, "called beyond 10 blocks");
        assert_eq!(scene.random_edge, Some((scene.guard_pos, 20)));
    }

    #[test]
    fn far_from_the_post_without_walk_or_height_gap_he_stays_put() {
        // `:75-76` — neither <= 10, nor a true walk, nor |delta Y| > 3 (3 excluded, strict).
        let mut scene = Scene::with_guard_pos(Pos::new(0, 64, 0));
        scene.at = Pos::new(30, 61, 0);
        scene.roll = 1;
        scene.walk_to_safe_pos_ok = false;
        guard_movement(&mut scene);
        assert!(scene.walked_to_safe_pos);
        assert_eq!(scene.random_edge, None);
    }

    #[test]
    fn every_constant_carries_its_java_line() {
        // The `source` field of every `Tuned` names its line in the class.
        for (constant, line) in [
            (POTION_TRANSFER, 56),
            (POTION_REQUEST_BELOW, 59),
            (POTION_REQUEST, 61),
            (POTION_REQUEST_MINIMUM, 61),
            (SAFE_POS_ROLL, 69),
            (NEAR_POST_DISTANCE, 75),
            (HEIGHT_GAP, 76),
            (RANDOM_EDGE_RADIUS, 79),
        ] {
            assert_eq!(
                constant.source,
                format!("EntityAIDruid.java:{line}"),
                "source of {constant:?}"
            );
        }
        assert_eq!(POTION_TRANSFER.v(), 32);
        assert_eq!(POTION_REQUEST_BELOW.v(), 8);
        assert_eq!(POTION_REQUEST.v(), 16);
        assert_eq!(POTION_REQUEST_MINIMUM.v(), 8);
        assert_eq!(SAFE_POS_ROLL.v(), 3);
        assert_eq!(NEAR_POST_DISTANCE.v(), 10);
        assert_eq!(HEIGHT_GAP.v(), 3);
        assert_eq!(RANDOM_EDGE_RADIUS.v(), 20);
    }

    #[test]
    fn the_marks_and_the_item_are_the_registries_ones() {
        // Mark: the `potion` row sourced `EntityAIDruid.java:27`
        // (`src/render/states.rs:76`) and that module's `working`.
        let potion = MARKS
            .iter()
            .find(|mark| mark.source == "EntityAIDruid.java:27")
            .expect("the potion row of MARKS");
        assert_eq!(potion.key, RENDER_META_POTION);
        assert_eq!(WORKING, RENDER_META_WORKING);

        // Item: `minecolonies:magicpotion`, stack of 16 (`src/items/mod.rs:545`).
        let entry = ITEMS
            .iter()
            .find(|item| item.id == "magicpotion")
            .expect("magicpotion in the item registry");
        assert_eq!(entry.stack, StackLimit::Fixed(16));
        assert_eq!(MAGIC_POTION, "minecolonies:magicpotion");
    }
}
