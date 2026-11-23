//! The heart of a work order: which class it is, what it asks for, who may take
//! it, and the compound it survives a save in.
//!
//! Java reference: `core/colony/workorders/` — 6 files, 2 129 lines
//! (`AbstractWorkOrder` 920, `WorkManager` 542, `WorkOrderBuilding` 284,
//! `WorkOrderMiner` 150, `WorkOrderDecoration` 121,
//! `WorkOrderPlantationField` 108), plus `api/colony/workorders` for the two
//! interfaces and the type enum.
//!
//! | File | Question |
//! | --- | --- |
//! | [`class`] | which of the four classes an order is, and the name it saves under |
//! | [`request`] | what a request asks the builder to reach, and which schematic |
//! | [`order`] | one order whole: its payload, its save, its claim, its view |
//! | [`rules`] | which hut may take it, and when the tick drops it |
//! | `tags` | the six tag reads and writes this slice needs, kept local because both `nbt` modules are private |
//! | `MANQUANT.md` | what this cannot do, with the Java lines |
//!
//! # What is already ported, and therefore not here
//!
//! Three of the six files were done before this slice, and the split is by
//! question rather than by file:
//!
//! - **[`crate::colony::ordre`]** owns `AbstractWorkOrder`'s *model and its state
//!   machine* — the id, the place, the type, the priority, the claim as a
//!   position, the four transitions, and the base half of the compound.
//! - **[`crate::manager_08::work`]** owns `WorkManager` — adding, the duplicate
//!   rule, the removal and its six callbacks, the tick's three passes, who is
//!   offered what, and the chunk-by-chunk colony test.
//! - **[`crate::workorders_view`]** owns `workorders/view/` — the client's copy of
//!   an order, the two lists a window shows, and every label.
//!
//! What is left is the part those three do not answer: **the class axis** (Java
//! has four concrete classes and the port's record had none — `colony/MANQUANT.md`
//! §6 says so), the four `create` tables, the payload each class carries, the
//! saved payload keys, the claim read in its old form, and the per-class
//! acceptance rules.
//!
//! # Four things the source says that a reader would not guess
//!
//! 1. **A schematic's level is derived by deleting a character.** Java removes
//!    `".blueprint"`, then removes **one more character**, then appends the level
//!    (`WorkOrderBuilding.java:64-65`) — it works only because the digit it eats is
//!    the level. [`request::schematic_path`] keeps the arithmetic.
//! 2. **A plantation field is never upgraded.** Its `create` asks for level 1
//!    whatever the type, and only a removal drops to 0
//!    (`WorkOrderPlantationField.java:46-50`), where the hut's table would ask
//!    for one more (`WorkOrderBuilding.java:49-61`).
//! 3. **The old claim key wins, and loses claims.** `read` prefers `claimedBy`
//!    (an int citizen id) and only falls back to `claimedByBuilding` (a position)
//!    when the first is absent (`AbstractWorkOrder.java:662-677`) — so a save with
//!    both, and a citizen who is gone, reads as **unclaimed** while a perfect
//!    position sits beside it ([`order::claim_of`]).
//! 4. **A reloaded order is never stage-less.** The writer has no null
//!    (`stage == null ? 0`, `:729`), so an order the builder never touched comes
//!    back as `CLEAR` and the reader cannot tell the two apart (`:765`).
//!
//! Two smaller ones: `type` is the *class* and `workOrderType` is *what is asked*
//! (`:49` against `:57`) — the two sit side by side in one compound; and
//! `tooFarFromAnyBuilder` takes a `level` it never reads, in both signatures
//! (`:185`, `:900`).
//!
//! # How this connects
//!
//! ```ignore
//! let draft = Draft { pack: "minecolonies", path: "minecolonies:builder1.blueprint",
//!                     at: [10, 64, 10], rotation: 0, mirrored: false, current_level: 1 };
//! let request = HutRequest { kind: Kind::Builder, draft, custom_name: "", parent: None };
//! let order = Order::hut(WorkType::Upgrade, request)?;
//! let colony_id = colony.place_order(&order.base.building, order.base.at,
//!                                    order.base.work, order.base.target_level);
//! let saved = order.to_compound();                       // the colony's `work` list
//! let back  = Order::from_compound(&saved, &huts)?;      // after a reload
//! let row   = back.view();                               // what the window draws
//! let label = back.name();                               // "Upgrading My Farm"
//! ```
//!
//! Reused rather than copied: `colony::ordre` (the base record and its
//! transitions), `manager_08::work::MAX_DISTANCE` and
//! `::can_build_ignoring_distance` (the 100-block reach and the level gate, whose
//! copy here is cross-checked by a test), `workorders_view::{View, KindData,
//! Parent, Bounds, stage_ordinal, stage_from_ordinal}` (the wire record and the
//! stage ordinals) and `workorders_view::labels::display_name` (the name, so a
//! server message and a window row cannot disagree), `building::{Kind,
//! MAX_BUILDING_LEVEL}` and `requests::distance`.
//!
//! **Copied because it cannot be imported: six tag helpers.** `colony::nbt` and
//! `building::nbt` both exist and both are **private to their module**
//! (`colony/mod.rs:33`, `building/mod.rs:45`), with not one function re-exported. So
//! [`tags`] holds the six reads and writes this slice needs — positions, ints,
//! strings, booleans — with the siblings' bodies and their `Byte`/`Short`
//! tolerance. `MANQUANT.md` §10 carries the finding and what to do about it; the
//! one thing this module must never do is drift from them, since a compound
//! written here is read there.
//!
//! **No count of the four classes is written twice**: [`OrderClass`] is the only
//! place the enum lives, and [`Payload`] is its one-to-one companion.

pub mod class;
pub mod order;
pub mod request;
pub mod rules;
mod tags;

pub use class::{OrderClass, LEGACY_REMOVAL};
pub use order::{
    claim_of, Names, NoHuts, Order, Payload, ReadRefusal, WorkHuts, KEY_BOUNDS,
    KEY_CLAIMED_BY_CITIZEN, KEY_CURRENT_LEVEL, KEY_CUSTOM_NAME, KEY_CUSTOM_PARENT_NAME,
    KEY_MAPPING, KEY_MINER_HUT, KEY_MIRRORED, KEY_PARENT_TRANSLATION, KEY_PACK, KEY_PATH,
    KEY_ROTATION, KEY_STAGE, KEY_TRANSLATION,
};
pub use request::{
    building_key, mirror, schematic_path, target_level, Draft, HutRequest, ParentHut,
    RequestRefusal,
};
pub use rules::{
    can_be_resolved, can_build, ignores_distance, is_valid, too_far_from_any_builder, Builder,
    Standing,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Stage;
    use crate::building::Kind;
    use crate::colony::ordre::WorkType;
    use crate::colony::Building;

    fn draft(at: [i32; 3]) -> Draft<'static> {
        Draft {
            pack: "minecolonies".into(),
            path: "minecolonies:builder1.blueprint".into(),
            at,
            rotation: 0,
            mirrored: false,
            current_level: 1,
        }
    }

    fn hut_at(at: [i32; 3]) -> Building {
        Building {
            kind: Kind::Builder.path(),
            at,
            level: 1,
        }
    }

    /// A whole life: asked for, saved, reloaded, offered, taken, and renamed by
    /// its class's own rules at each step.
    #[test]
    fn an_upgrade_travels_from_a_huts_name_to_a_window_row_and_back() {
        let at = [10, 64, 10];
        let order = Order::hut(
            WorkType::Upgrade,
            HutRequest {
                kind: Kind::Builder,
                draft: draft(at),
                custom_name: "Carpentry",
                parent: None,
            },
        )
        .expect("a named hut asking to grow");

        // Saved by a colony and read back by the next session.
        let saved = order.to_compound().expect("a live order");
        let reloaded = Order::from_compound(&saved, &NoHuts).expect("its own save");

        // The builder's hut that owns it, standing at the order's place, is the one
        // hut that may take it even though it is below the target level.
        let hut = Standing::of(&hut_at(at)).expect("a builder's hut");
        assert!(can_build(&reloaded, hut));
        assert!(can_be_resolved(2, &[Builder { at, level: 2, staffed: true }]));
        assert!(
            !too_far_from_any_builder(&reloaded, 2, &[Builder { at, level: 1, staffed: true }]),
            "the hut that owns it is not far from it"
        );
        assert!(
            too_far_from_any_builder(&reloaded, 2, &[]),
            "and with no builder at all, a hut order is too far from every one of them"
        );
        assert!(is_valid(&reloaded, &[hut_at(at)]));

        // ... and the name the player reads is the view module's, unchanged.
        assert_eq!(reloaded.name().key_of(), Some(crate::workorders_view::UPGRADING_KEY));
        assert_eq!(reloaded.view().target_level, 2);
        assert_eq!(reloaded.class(), OrderClass::Building);
    }

    /// The four classes coexist: one id counter, four payloads, three rules of
    /// acceptance and one list.
    #[test]
    fn the_four_classes_keep_their_own_payloads_and_the_same_base_keys() {
        let at = [10, 64, 10];
        let orders: Vec<Order> = [
            Order::hut(
                WorkType::Build,
                HutRequest {
                    kind: Kind::Builder,
                    draft: draft(at),
                    custom_name: "",
                    parent: None,
                },
            )
            .expect("a hut"),
            Order::decoration(WorkType::Build, draft(at), "com.minecolonies.deco.well"),
            Order::field(WorkType::Build, draft(at), "com.minecolonies.field.wheat"),
            Order::mine(draft(at), "com.minecolonies.mine", at),
        ]
        .into_iter()
        // A stage that is not `CLEAR`, so the comparison also proves it travels:
        // the writer collapses a null to 0 (`AbstractWorkOrder.java:729`).
        .map(|mut order| {
            order.stage = Some(Stage::BuildSolid);
            order
        })
        .collect();
        let classes: Vec<OrderClass> = orders.iter().map(Order::class).collect();
        assert_eq!(
            classes,
            [
                OrderClass::Building,
                OrderClass::Decoration,
                OrderClass::PlantationField,
                OrderClass::Miner
            ]
        );
        for order in &orders {
            let saved = order.to_compound().expect("live");
            assert_eq!(
                Order::from_compound(&saved, &NoHuts).expect("its own save"),
                *order
            );
            assert_eq!(
                order.view().kind().mapping_name(),
                order.class().mapping_name()
            );
        }
    }

    /// A removal is the one order whose two level fields disagree, and both are
    /// read by something different.
    #[test]
    fn a_removal_asks_for_zero_and_names_the_schematic_that_stands() {
        let at = [10, 64, 10];
        let mut draft = draft(at);
        draft.current_level = 3;
        draft.path = "minecolonies:builder3.blueprint";
        let order = Order::hut(
            WorkType::Remove,
            HutRequest {
                kind: Kind::Builder,
                draft,
                custom_name: "",
                parent: None,
            },
        )
        .expect("a removal");
        assert_eq!(order.base.target_level, 0, "what the builder walks towards");
        assert_eq!(order.path, "minecolonies:builder3.blueprint", "what it tears down");
        assert_eq!(
            order.view().current_level, 3,
            "and the window shows the level that stands"
        );
        // A removal is still an order for a place: the hut must be there to be
        // removed.
        assert!(is_valid(&order, &[hut_at(at)]));
        assert!(!is_valid(&order, &[]));
    }
}
