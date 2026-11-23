//! What a participant can answer, and what an answer does to the quest.
//!
//! Java reference: `api/quests/IQuestDialogueAnswer.java` (71 lines: the
//! interface and its three terminal classes), `IFinalQuestDialogueAnswer.java`
//! (17), `IQuestPositiveDialogueAnswer.java` (9),
//! `IDialogueObjectiveTemplate.DialogueElement` (`:32-99`), and the two
//! interactions that read an answer — `QuestDialogueInteraction.java:100-130`
//! and `QuestDeliveryInteraction.java:44-86`.
//!
//! **The interface is four shapes, and only three of them end the interaction.**
//! `DialogueElement` is itself an `IQuestDialogueAnswer` (`:32`): answering it
//! opens the next node of the same tree. The three terminal classes are
//! `CloseUIDialogueAnswer` (change nothing), `NextObjectiveDialogueAnswer`
//! (advance) and `QuestCancellationDialogueAnswer` (delete) — and
//! `NextObjectiveDialogueAnswer` is the only `IQuestPositiveDialogueAnswer`, which
//! is what the delivery interaction tests for before handing the item over
//! (`QuestDeliveryInteraction.java:58`).
//!
//! The model already says what an answer *means* —
//! [`crate::quests::objective::Answer`] and its
//! [`effect`](crate::quests::objective::Answer::effect) — and
//! [`crate::quests::objective::Dialogue`] is the tree. What follows is the other
//! half: the exchange a player sees ([`Tour`]) and the four things an answer
//! **does** to a live quest ([`Reponse`]).
//!
//! **An answer out of range does nothing at all.** `getOptionResult` answers
//! `null` for `responseId >= answers.size()` (`:94-98`), and the interaction's
//! `if (result instanceof IFinalQuestDialogueAnswer) … else if (result instanceof
//! DialogueElement)` has no third branch (`:108-128`): the response is swallowed,
//! `finished` stays false, and the window is still open. [`Refus::ReplyOutOfRange`]
//! is that silence with a name.
//!
//! **"Close" restarts.** `CloseUIDialogueAnswer.applyToQuest` is empty and its
//! Javadoc says "Will close the interaction" (`:6`, `:16-23`), but the caller
//! resets `currentElement = startElement` and does **not** set `finished`
//! (`:112-120`). So "later" walks back to the first node of the tree, and a player
//! can loop on it as long as they keep choosing it. [`Reponse::Restarted`] says
//! so instead of pretending the screen closed.
//!
//! **A delivery hands the item over twice-checked.** The positive answer is only
//! applied when both `hasItem(player, quest)` **and** `tryDiscountItem(player,
//! quest)` are true (`QuestDeliveryInteraction.java:58-65`), and a failure of
//! either is silent: the quest does not move and the dialogue does not finish.
//! The two are separate refusals because they are separate facts — what the hand
//! holds, and what it will give.
//!
//! **Nothing here needs a player object.** Java passes `Player` to `applyToQuest`
//! and to both delivery methods, and reads it for nothing but its inventory
//! (`DeliveryObjectiveTemplateTemplate.java:120-130`); a hand, a player id and a
//! day are what the port asks for instead.

use crate::manager_09::quests::QuestBook;
use crate::quests::instance::{Advance, Deletion, Holdings, Instance};
use crate::quests::objective::{Answer, Dialogue, Effect, Hand, Objective, Reply};
use crate::quests::template::Template;

use super::refus::Refus;

/// The quest the colony's book still holds, re-read from its compound — the first
/// of the three conditions of
/// `QuestDialogueInteraction.isValid` (`:269-272`):
/// `getAvailableOrInProgressQuest(questId) != null`.
///
/// The book keeps an instance as an opaque compound
/// (`crate::manager_09::quests::Instance`) exactly as Java does
/// (`QuestManager.java:213-225` hands `QuestInstance.serializeNBT()` through
/// untouched), so reading it back is the model's
/// [`Instance::read`](crate::quests::instance::Instance::read). A quest the book
/// does not hold is [`Refus::QuestNotHeld`] — Java answers `null` and both
/// interactions then fall through their guard without a word, losing the answer
/// and keeping the quest.
pub fn tenue(book: &QuestBook, template: &Template) -> Result<Instance, Refus> {
    let held = book
        .held(template.id())
        .ok_or_else(|| Refus::QuestNotHeld {
            quest: template.id().clone(),
        })?;
    Instance::read(held.data(), template).map_err(Refus::Model)
}

/// One exchange of a dialogue tree — `currentElement`
/// (`QuestDialogueInteraction.java:74`), which is a `DialogueElement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tour {
    dialogue: Dialogue,
}

impl Tour {
    /// The node the citizen is showing.
    pub fn of(dialogue: Dialogue) -> Tour {
        Tour { dialogue }
    }

    /// The node a fresh interaction opens: `currentElement = getDialogueTree()`
    /// (`QuestDialogueInteraction.java:86`), except that a delivery recomputes it
    /// from the hand first (`QuestDeliveryInteraction.java:130-143`,
    /// `triggerResponseState`) — `ready` when the stack is there, `waiting`
    /// otherwise. Both trees come from
    /// [`Objective::delivery_tree`](crate::quests::objective::Objective::delivery_tree);
    /// for the five other types, [`opening_dialogue`](crate::quests::objective::Objective::opening_dialogue).
    pub fn open(objective: &Objective, hand: &dyn Hand) -> Tour {
        match objective.delivery_tree(hand) {
            Some(tree) => Tour::of(tree.clone()),
            None => Tour::of(objective.opening_dialogue()),
        }
    }

    /// `getText()` (`:75-78`): a translation key, not a rendered sentence.
    pub fn text(&self) -> &str {
        &self.dialogue.text
    }

    /// `getOptions()` (`:84-87`): the replies a player may send, in file order.
    pub fn options(&self) -> impl Iterator<Item = &str> {
        self.dialogue.replies.iter().map(|reply| reply.text.as_str())
    }

    /// How many replies the node offers. Zero is a node nobody can leave by
    /// answering ([`Refus::NoReplyOffered`]).
    pub fn offered(&self) -> usize {
        self.dialogue.replies.len()
    }

    /// `getOptionResult(responseId)` (`:94-98`): `null` past the end, and a
    /// negative index throws on the list access where this answers
    /// [`Refus::ReplyOutOfRange`].
    pub fn pick(&self, index: i32) -> Result<&Reply, Refus> {
        let slot = usize::try_from(index).ok();
        slot.and_then(|slot| self.dialogue.reply(slot))
            .ok_or(Refus::ReplyOutOfRange {
                given: index,
                offered: self.offered(),
            })
    }
}

/// What came of one answer, in the four shapes
/// `onServerResponseTriggered` can take.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: next node, advance, delete, or back to the start
pub enum Reponse {
    /// A `DialogueElement`: the interaction shows this node next (`:121-128`).
    Node(Tour),
    /// A `NextObjectiveDialogueAnswer`: `quest.advanceObjective(player, go-to)`
    /// (`IQuestDialogueAnswer.java:53-57`). What the advance did — moved or
    /// completed — is the model's [`Advance`].
    Advanced(Advance),
    /// A `QuestCancellationDialogueAnswer`: `quest.onDeletion()`
    /// (`:63-70`), which is the deletion the model already describes.
    Deleted(Deletion),
    /// A `CloseUIDialogueAnswer`: nothing was applied and the caller reset the
    /// node to the start of the tree (`:112-120`) — see the module doc.
    Restarted,
}

/// Take reply `index` of `tour` and apply it to `instance` — the server half of
/// `QuestDialogueInteraction.onServerResponseTriggered` (`:100-130`) and
/// `QuestDeliveryInteraction.onServerResponseTriggered` (`:44-86`).
///
/// `today` and `player` are what `onStart` writes when the answer leaves the first
/// objective (`QuestInstance.java:109-123`); `holdings` is what the new
/// objective's own `startObjective` scans. `hand` is the answering player's
/// inventory, read only by a delivery.
///
/// The order is Java's and it is observable: the reply is resolved **first**
/// (a bad index applies nothing), then a delivery is asked for the item **before**
/// the advance, and only then does the quest move.
pub fn repondre(
    tour: &Tour,
    index: i32,
    instance: &mut Instance,
    template: &Template,
    today: i32,
    player: Option<[i32; 4]>,
    hand: &mut dyn Hand,
    holdings: &dyn Holdings,
) -> Result<Reponse, Refus> {
    // `getPossibleResponses` empty (`:221-224`): there is no reply to send.
    if tour.offered() == 0 {
        return Err(Refus::NoReplyOffered {
            index: instance.objective(),
        });
    }
    let reply = tour.pick(index)?.clone();
    match reply.answer.effect() {
        // `IQuestDialogueAnswer` without `IFinal…`: the next node of the tree.
        Effect::Nothing => match &reply.answer {
            Answer::Dialogue(child) => Ok(Reponse::Node(Tour::of((**child).clone()))),
            // `CloseUIDialogueAnswer`: applied nothing, and the caller reset the
            // tree instead of closing it.
            _ => Ok(Reponse::Restarted),
        },
        Effect::Advance(go_to) => {
            let held = instance.objective();
            let objective = template
                .objective(held)
                .ok_or(Refus::NoSuchObjective { index: held })?;
            // `QuestDeliveryInteraction.java:58-65`: a positive answer is only
            // applied when the hand both has the stack and gives it, and the
            // two tests are made in that order.
            if matches!(objective, Objective::Delivery { .. }) {
                if !objective.has_item(hand) {
                    return Err(Refus::ItemNotInHand {
                        quest: instance.template().clone(),
                    });
                }
                if !objective.take_item(hand) {
                    return Err(Refus::HandRefused {
                        quest: instance.template().clone(),
                    });
                }
            }
            instance
                .advance(go_to, today, player, template, holdings)
                .map(Reponse::Advanced)
                .map_err(Refus::Model)
        }
        // `QuestCancellationDialogueAnswer.applyToQuest` → `quest.onDeletion()`.
        Effect::Cancel => Ok(Reponse::Deleted(instance.delete(template))),
    }
}
