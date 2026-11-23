//! The refusals of the quest API: one variant per place where Java dereferences
//! something that can be `null`, indexes past a list, or silently drops an answer.
//!
//! Java reference: **none of these are Java types.** The Java interfaces of
//! `api/quests/` answer `null` or `void` and never say why, and four places then
//! read what came back:
//!
//! | Where | What Java does | Variant |
//! | --- | --- | --- |
//! | `DialogueObjectiveTemplateTemplate.java:113` | `getQuestGiver().openDialogue(...)` on a null giver | [`Refus::NoGiver`] |
//! | `DialogueObjectiveTemplateTemplate.java:117` | `getParticipant(target)` past `getParticipants()` | [`Refus::NotAParticipant`] |
//! | `IDialogueObjectiveTemplate.java:94-98` | `getOptionResult` answers `null`, the interaction ignores it | [`Refus::ReplyOutOfRange`] |
//! | `QuestDialogueInteraction.java:221-224` | no option at all to send back | [`Refus::NoReplyOffered`] |
//! | `QuestDeliveryInteraction.java:58-65` | the item is gone, the positive answer is dropped | [`Refus::ItemNotInHand`], [`Refus::HandRefused`] |
//! | `QuestDialogueInteraction.java:269-272` | an interaction whose index the quest has left is invalid | [`Refus::ObjectivePassed`] |
//! | `QuestInstance.java:322-326` | `getParticipant` indexes the list and throws | [`Refus::NoSuchObjective`] on the objective list |
//! | `BreakBlockObjectiveTemplate.java:140` | `currentProgress` dereferenced, can be `null` | [`Refus::NoProgressInstance`] |
//!
//! **One variant wraps the model's refusal** ([`Refus::Model`]) instead of
//! respelling it: `crate::quests::json::Refusal` already names thirteen ways a
//! file or an objective index can be wrong, and a second vocabulary for the same
//! facts would let the two drift.

use mod_api::Identifier;

use crate::quests::json::Refusal;

/// Why the quest API will not answer. Every variant is a case the Java reaches
/// and mishandles; none is invented.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: one variant per Java crash site, listed in the module doc
pub enum Refus {
    /// The objective carries no counter at all — `createObjectiveInstance`
    /// answers `null` (`DialogueObjectiveTemplateTemplate.java:120`, and the
    /// base's default at `IQuestObjectiveTemplate.java:51-55`), so
    /// `getCurrentObjectiveInstance()` is `null` and both methods of
    /// `IObjectiveInstance` would throw. `$d` survives as text instead.
    NoCounter { index: i32 },
    /// The objective **has** a counter by type and the instance holds none: the
    /// index-0 hole of `QuestInstance.java:92` (the first objective is started
    /// and its instance dropped), which Java then dereferences at
    /// `BreakBlockObjectiveTemplate.java:140`.
    NoProgressInstance { index: i32 },
    /// A reply index the turn does not offer. Java's `getOptionResult` answers
    /// `null` (`IDialogueObjectiveTemplate.java:94-98`) and the interaction
    /// falls through both branches, so **nothing happens and the window stays
    /// open** (`QuestDialogueInteraction.java:106-129`).
    ReplyOutOfRange { given: i32, offered: usize },
    /// A dialogue node with no option: `getPossibleResponses` is empty
    /// (`QuestDialogueInteraction.java:221-224`), so no reply can be sent and
    /// the node cannot be left by an answer.
    NoReplyOffered { index: i32 },
    /// The quest has no quest giver (`questGiver == Integer.MIN_VALUE`,
    /// `QuestInstance.java:39`) and the objective wants to talk to it:
    /// `getQuestGiver()` answers `null` (`:125-128`) and `startObjective`
    /// dereferences it (`DialogueObjectiveTemplateTemplate.java:113`).
    NoGiver { quest: Identifier },
    /// `target` names a participant the quest does not have.
    /// `getParticipant` indexes `questParticipants` with `target - 1` and throws
    /// (`QuestInstance.java:322-326`); `getCivilian` may also answer `null` for
    /// a citizen that was removed.
    NotAParticipant { target: i32, quest: Identifier },
    /// The citizen a dialogue must be opened at is not in the colony any more:
    /// `colony.getCitizenManager().getCivilian(id)` answers `null` and
    /// `CitizenData.openDialogue` is never reached (`QuestInstance.java:131-135`).
    UnknownCitizen { id: i32 },
    /// A `$0`/`$n` place of a dialogue text whose citizen has no name —
    /// `processText` calls `getCitizen(...).getName()` unconditionally
    /// (`QuestDialogueInteraction.java:197-205`) and throws on `null`.
    NoName { placeholder: String },
    /// A positive delivery answer taken while the hand does not hold the stack:
    /// `hasItem` is false, so `QuestDeliveryInteraction.java:60` never applies
    /// the answer — the dialogue neither finishes nor says anything.
    ItemNotInHand { quest: Identifier },
    /// `hasItem` said yes and `tryDiscountItem` said no — Java's `&&` then
    /// applies nothing (`QuestDeliveryInteraction.java:60-65`). A second refusal
    /// because the two are different facts: what the hand *has* and what it
    /// *gives*.
    HandRefused { quest: Identifier },
    /// A dialogue opened at an objective index the quest has left: `isValid`
    /// requires `getObjectiveIndex() == index` (`QuestDialogueInteraction.java:271`),
    /// so Java shows nothing at all instead of the stale tree.
    ObjectivePassed { held: i32, asked: i32 },
    /// An objective index the template does not have. Java's
    /// `QuestTemplate.getObjective` is `objectives.get(index)`
    /// (`QuestTemplate.java:106-109`).
    NoSuchObjective { index: i32 },
    /// A `next-objective` below `-1`. `QuestInstance.advanceObjective` stores it
    /// and throws at `getObjective` (`:221-227`); the model refuses it before the
    /// first write, and so does [`Refus`] when only the objective is in hand.
    BadNext { next: i32 },
    /// `advanceObjective(player)` (`QuestInstance.java:185-189`) adding one to the
    /// last `i32`. Java wraps to a negative index, writes it and throws.
    StepOverflow { index: i32 },
    /// The colony's book no longer holds the quest the interaction was made for:
    /// `getAvailableOrInProgressQuest` answers `null` and both interactions fall
    /// through their guard (`QuestDialogueInteraction.java:102-106`)
    /// — the answer is lost, the quest is not.
    QuestNotHeld { quest: Identifier },
    /// A refusal of the model itself (`crate::quests::json::Refusal`), carried
    /// instead of respelled.
    Model(Refusal),
}

impl Refus {
    /// The Java line this refusal replaces — or, for [`Refus::Model`], the path
    /// inside the file the model's refusal already carries. A string, because it
    /// is read by a pack author or a report, never matched on.
    pub fn source(&self) -> &str {
        match self {
            Refus::NoCounter { .. } => "DialogueObjectiveTemplateTemplate.java:120",
            Refus::NoProgressInstance { .. } => "BreakBlockObjectiveTemplate.java:140",
            Refus::ReplyOutOfRange { .. } => "IDialogueObjectiveTemplate.java:94-98",
            Refus::NoReplyOffered { .. } => "QuestDialogueInteraction.java:221-224",
            Refus::NoGiver { .. } => "DialogueObjectiveTemplateTemplate.java:113",
            Refus::NotAParticipant { .. } => "QuestInstance.java:322-326",
            Refus::UnknownCitizen { .. } => "QuestInstance.java:131-135",
            Refus::NoName { .. } => "QuestDialogueInteraction.java:197-205",
            Refus::ItemNotInHand { .. } => "QuestDeliveryInteraction.java:60",
            Refus::HandRefused { .. } => "QuestDeliveryInteraction.java:60-65",
            Refus::ObjectivePassed { .. } => "QuestDialogueInteraction.java:271",
            Refus::NoSuchObjective { .. } => "QuestTemplate.java:106-109",
            Refus::BadNext { .. } => "QuestInstance.java:221-227",
            Refus::StepOverflow { .. } => "QuestInstance.java:185-189",
            Refus::QuestNotHeld { .. } => "QuestDialogueInteraction.java:102-106",
            Refus::Model(refusal) => refusal.at(),
        }
    }
}

impl From<Refusal> for Refus {
    fn from(refusal: Refusal) -> Refus {
        Refus::Model(refusal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_refusal_keeps_its_own_path_and_names_it() {
        let refusal = Refusal::NoSuchObjective {
            at: "minecolonies:test/quest".into(),
            index: 7,
        };
        let wrapped: Refus = refusal.clone().into();
        assert_eq!(wrapped, Refus::Model(refusal));
        assert_eq!(
            wrapped.source(),
            "minecolonies:test/quest",
            "a wrapped refusal answers with its own path, not a Java line"
        );
    }

    #[test]
    fn every_own_variant_names_the_line_it_replaces() {
        // The two `Identifier` fields need a value; the rest is a shape check.
        let id = Identifier::parse("minecolonies:test/quest").expect("a literal id");
        let own = [
            Refus::NoCounter { index: 0 },
            Refus::NoProgressInstance { index: 0 },
            Refus::ReplyOutOfRange {
                given: 4,
                offered: 2,
            },
            Refus::NoReplyOffered { index: 1 },
            Refus::NoGiver { quest: id.clone() },
            Refus::NotAParticipant {
                target: 3,
                quest: id.clone(),
            },
            Refus::UnknownCitizen { id: 12 },
            Refus::NoName {
                placeholder: "$1".into(),
            },
            Refus::ItemNotInHand { quest: id.clone() },
            Refus::HandRefused { quest: id.clone() },
            Refus::ObjectivePassed { held: 2, asked: 1 },
            Refus::NoSuchObjective { index: 9 },
            Refus::BadNext { next: -2 },
            Refus::StepOverflow { index: i32::MAX },
            Refus::QuestNotHeld { quest: id },
        ];
        for refusal in own {
            let source = refusal.source();
            assert!(
                source.contains(".java:"),
                "{refusal:?} must name a Java line, got {source:?}"
            );
        }
    }
}
