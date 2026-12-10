//! The tavern's guests: who arrives, what he asks, how long he stays, and the day
//! he stops being a guest.
//!
//! **The brief's folder is the wrong folder, and the numbers are why.** The two
//! files it names, `core/entity/visitor/VisitorCitizen.java` (636) and
//! `VisitorColonyHandler.java` (65), contain **no visitor type, no stay duration,
//! no request and no offer**: they are the entity's shell — a `PathfinderMob` with
//! nine goals and five handlers (`:123-148`), the five moments it answers
//! (`hurt`, `checkAndHandleImportantInteractions`, `die`, the two save methods),
//! and one `if (registered) return;` for the admission. Everything this mission
//! asks for lives one layer out, in the four classes those two delegate to:
//!
//! | Question | Java | Here |
//! | --- | --- | --- |
//! | when is a guest due, and what postpones the next one | `TavernBuildingModule.java:147-168`, `:243-273`, `VisitorCitizen.java:571-576` | [`tavern`] |
//! | what one arrival decides, step by step | `TavernBuildingModule.java:179-241` | [`arrival`] |
//! | what he asks, what he shows, which answer does what | `RecruitmentInteraction.java:62-212` | [`offer`] |
//! | how he stops being a guest | `RecruitmentInteraction.java:164-204` | [`enlist`] |
//! | how long he stays, and what lengthens it | `EntityAIVisitor.java:93-107`, `CitizenData.java:1158-1170`, `FoodUtils.java:92-116` | [`stay`] |
//!
//! The entity shell is already `crate::entity::visitor` (1 859 lines, 42 tests,
//! `RAPPORT_VISITOR.md`); the manager's line is `crate::manager_07::visitors`
//! (872); the five-state AI is `crate::entity_ai::visitor`. **Nothing of those is
//! repeated here** — this is the fourth owner, and it owns what the *tavern*
//! decides. Where a number already exists it is imported, not restated:
//! `citizens::needs::MAX_SATURATION`, `entity_ai::visitor::SATURATION_PER_CHECK`,
//! `colony_buildings::capacity::Capacity`, `data_listeners::recruitment` (the
//! price table's formulas and its band) and `data_listeners::visitors` (the
//! datapack rows and the chance walk).
//!
//! **There is no visitor *type* in Java, and that is the first finding.** One
//! entity (`ModEntities.VISITOR`), one record (`VisitorData`), and one integer
//! axis that actually varies: the **rarity tier 1..9** of the recruitment row,
//! which fixes the price, the count, the starting skill level and the boots
//! (`RecruitmentItemsListener.java:144-145`, `:66-76`). A "custom visitor" is not
//! a second type either — it is the same record, renamed and re-skinned by a
//! datapack file (`CustomVisitorListener.java:222-271`). [`Kind`] keeps the two
//! flavours apart for the one place Java treats them differently: a custom guest
//! gets **no** generic story line (`TavernBuildingModule.java:182`).
//!
//! **Pure rules, no host call.** No clock, no thread, no file, no entity: the
//! same choice `crate::citizens`, `crate::colony` and `crate::jobs` made. The
//! random draws are **handed in**, never made — a wasm mod that read a random
//! source could not be replayed, and the repo's own rule is to take the draw
//! (`data_listeners/recruitment.rs:9`, `entity_ai/visitor.rs:...`).
//!
//! **Six premises of this mission are false or narrower than they read**, all said
//! in the file that meets them rather than worked around:
//!
//! 1. **the source folder holds no visit rule** (above);
//! 2. **there is no stay duration field** — a visit is a starvation clock, and
//!    `stay` says so instead of inventing a timer;
//! 3. **`BAD_VISITOR_CHANCE = 2` is a 3 % chance**, because the test is
//!    `nextInt(100) <= 2` and that is three draws out of a hundred (`enlist`);
//! 4. **the player pays before the visitor can run off**, so the 3 % costs the
//!    player the items and yields no citizen (`enlist`);
//! 5. **the tavern's `removeCitizen` returns `false` unconditionally**, so its
//!    boolean is unusable — `tavern::Tavern::forget` returns nothing rather than
//!    reproduce a lie (`TavernBuildingModule.java:403-407`);
//! 6. **the death penalty is unreachable as written in `die`** — already named by
//!    `entity::visitor::lifecycle::died`, and `tavern` owns only the arithmetic
//!    that rule uses, valid wherever the caller reaches it.
//!
//! **What is not here, and it costs a dialogue**: the chat window that shows the
//! offer (`WindowInteraction`, a blockui window, no equivalent), the item icon
//! beside the button, and the two client messages. `MANQUANT.md` §1-2.
//!
//! **The external call sites that do not exist yet (measured 10/12/2026,
//! T-0159).** One correction to the ticket's measure: `tavern` alone *is* named
//! outside this folder — `tile_entities::slow::tick_tavern`
//! (`src/tile_entities/slow.rs:49`, `:222`), citing
//! `TavernBuildingModule.java:157-160` — but that dispatcher has no production
//! caller (only its own tests): the loop slot still writes
//! `tick_town_hall(&data, time).0` and throws the colony `Plan` away
//! (`src/loops/hut_tick.rs:130`), exactly as `slow.rs:39-44` already says.
//! The recruitment body is likewise unapplied: `Served::respond`
//! (`src/interaction_registry/dispatch.rs:347`) resolves the click and its doc
//! (`:407-412`) leaves the visitor enlistment to another module. Neither file
//! is in this ticket's reach, and neither handover can be pure-composed here
//! without breaking Java's staging: the price is taken and the visitor
//! unregistered *between* `offer::server_answer` and `enlist::enlist`
//! (`RecruitmentInteraction.java:161-172`), and an arrival needs world draws
//! (gaussian, count, gate, pack rolls: `TavernBuildingModule.java:196-230`)
//! that `Tavern::tick`'s signature deliberately does not carry. The one
//! handover that *is* pure — flavour → story key
//! (`TavernBuildingModule.java:182-187`) — is `arrival::Flavour::story_key`.

pub mod arrival;
pub mod enlist;
pub mod offer;
pub mod stay;
pub mod tavern;

pub use arrival::{Flavour, Gate, Price};
pub use enlist::{Citizen, Fate, Message, Record, Step as EnlistStep};
pub use offer::{Answer, ClientStep, Refusal as OfferRefusal, ServerStep, Space};
pub use stay::{checks_left, food_value, seconds_left, ticks_left};
pub use tavern::{Refusal as TavernRefusal, Step as TavernStep, Tavern};

/// The two flavours one visitor record can wear.
///
/// Not a type in Java: the record is the same class, and a datapack file either
/// decorates it or does not (`CustomVisitorListener.java:280-291`). The
/// distinction is kept because its **one** consequence is a code path —
/// `if (visitorData != null && !chanceCustomVisitors(visitorData))` triggers the
/// generic story line only when no custom visitor took the roll
/// (`TavernBuildingModule.java:182`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two flavours, and Java has one branch between them
pub enum Kind {
    /// Priced from `colony/recruitment_items/`, and given a story line
    /// (`TavernBuildingModule.java:184-187`).
    Recruit,
    /// Decorated by a `visitors/*.json` row, in which case the story line is
    /// skipped (`:182`).
    Custom,
}

impl Kind {
    /// Both, in the order Java tests them: the custom roll comes first.
    pub const ALL: &'static [Kind] = &[Kind::Custom, Kind::Recruit];

    /// The name this flavour is written under in a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            Self::Recruit => "recruit",
            Self::Custom => "custom",
        }
    }

    /// Whether the generic story line is due (`:182-187`).
    pub fn wants_a_story(self) -> bool {
        self == Self::Recruit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_flavours_are_decorations_of_one_record_not_two_types() {
        assert_eq!(Kind::ALL.len(), 2, "CustomVisitorListener.java:280-291");
        assert_eq!(Kind::ALL[0], Kind::Custom, "the custom roll is tested first");
        assert_ne!(Kind::Recruit.name(), Kind::Custom.name());
        assert!(Kind::Recruit.wants_a_story(), ":184-187");
        assert!(
            !Kind::Custom.wants_a_story(),
            "TavernBuildingModule.java:182 — `!chanceCustomVisitors` guards the story"
        );
    }

    #[test]
    fn every_refusal_in_this_folder_is_namespaced_and_nobody_shares_a_name() {
        let names = [
            tavern::Refusal::NoTavern { level: 0 }.name(),
            tavern::Refusal::NoCitizenCap { cap: 0 }.name(),
            tavern::Refusal::DrawOutOfRange { draw: 5000 }.name(),
            offer::Refusal::NoSpace { max: 4 }.name(),
            offer::Refusal::ItemsUntaken { needed: 5, held: 2 }.name(),
            enlist::Refusal::DrawOutOfRange { draw: 100 }.name(),
            enlist::Refusal::CitizenIdNotPositive { id: -1 }.name(),
            arrival::Refusal::NoTavern { level: 0 }.name(),
            arrival::Refusal::TierAbsent { rarity: 10 }.name(),
            arrival::Refusal::CountRollOutOfRange { roll: 3 }.name(),
            arrival::Refusal::NoStackSize.name(),
        ];
        for (index, name) in names.iter().enumerate() {
            assert!(name.starts_with("visitors."), "{name}");
            for other in &names[index + 1..] {
                assert_ne!(name, other, "two refusals share a name");
            }
        }
    }

    #[test]
    fn no_refusal_here_reuses_a_name_from_the_visitor_manager() {
        // `crate::manager_07::visitors::Refusal` already spends `visitors.refusal.*`
        // on five names; a copy of one would make a log line unattributable.
        let theirs = [
            crate::manager_07::visitors::Refusal::IdsExhausted.name(),
            crate::manager_07::visitors::Refusal::CounterNotVisitor { next: 0 }.name(),
            crate::manager_07::visitors::Refusal::NoTownHall.name(),
            crate::manager_07::visitors::Refusal::MoveInDisabled.name(),
            crate::manager_07::visitors::Refusal::NoArrivalSpace { announced: true }.name(),
        ];
        let mine = [
            tavern::Refusal::NoTavern { level: 0 }.name(),
            tavern::Refusal::NoCitizenCap { cap: 0 }.name(),
            tavern::Refusal::DrawOutOfRange { draw: 5000 }.name(),
            offer::Refusal::NoSpace { max: 4 }.name(),
            offer::Refusal::ItemsUntaken { needed: 5, held: 2 }.name(),
            enlist::Refusal::DrawOutOfRange { draw: 100 }.name(),
            enlist::Refusal::CitizenIdNotPositive { id: -1 }.name(),
            arrival::Refusal::NoTavern { level: 0 }.name(),
            arrival::Refusal::TierAbsent { rarity: 10 }.name(),
            arrival::Refusal::CountRollOutOfRange { roll: 3 }.name(),
            arrival::Refusal::NoStackSize.name(),
        ];
        for name in &mine {
            assert!(
                !theirs.contains(&name.as_str()),
                "{name} is already the manager's"
            );
        }
    }

    #[test]
    fn the_stay_numbers_come_from_the_modules_that_already_own_them() {
        // Re-exported, not redefined: the four owners must agree by construction.
        assert_eq!(
            crate::citizens::MAX_SATURATION,
            60.0,
            "ICitizenData.java:30"
        );
        assert_eq!(
            crate::entity_ai::visitor::SATURATION_PER_CHECK,
            0.02,
            "EntityAIVisitor.java:95"
        );
        assert_eq!(checks_left(60.0), 3000, "60 / 0.02");
        assert_eq!(seconds_left(60.0), 7500, "3000 x 50 ticks / 20");
        assert_eq!((seconds_left(60.0) / 60) % 60, 5, "two hours and five minutes");
        assert_eq!(seconds_left(60.0) / 3600, 2);
    }
}
