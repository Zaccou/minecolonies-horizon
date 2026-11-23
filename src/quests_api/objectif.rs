//! What one quest objective must expose, and where it ends.
//!
//! Java reference: `api/quests/IObjectiveInstance.java` (22 lines, the whole
//! contract: `isFulfilled`, `getMissingQuantity`), `IQuestObjectiveTemplate.java`
//! (`startObjective` `:20-21`, `getRewardUnlocks` `:62`, `getTarget` `:68`,
//! `createObjectiveInstance` `:51-55`), and the two places the answers are read:
//! `QuestDialogueInteraction.java:207-210` (`$d` = `getMissingQuantity`) and
//! `:261` (the icon, from `isFulfilled`).
//!
//! **`IObjectiveInstance` is an object in Java and a value here, and that is why
//! this type exists.** The model already has the counter —
//! [`crate::quests::objective::Progress`], which answers `is_fulfilled` and
//! `missing` and round-trips as one `quantity` — but Java's interface is the pair
//! *objective + counter*, because the objective's type decides what the counter
//! means (`:319-329`: a building objective's `missing` is always `0`). [`Expose`]
//! is that pair, built from whichever side the caller holds: a live [`Instance`]
//! ([`Expose::open`]) or a counter value ([`Expose::with`]).
//!
//! **Three of the seven objective types have no counter at all**, and Java says so
//! by answering `null` from `createObjectiveInstance` (`:51-55`, not overridden by
//! the dialogue or delivery types, and explicitly `null` at
//! `ResearchObjectiveTemplate.java:86-102`). `getCurrentObjectiveInstance()` then
//! answers `null`, and **both** methods of `IObjectiveInstance` would throw on it —
//! which is not hypothetical: `processText` guards for exactly that
//! (`QuestDialogueInteraction.java:207`) and leaves `$d` in the text. So asking
//! such an objective for a number is [`Refus::NoCounter`], not `0`.
//!
//! **An objective with a counter can still have no instance**, and that is the
//! index-0 hole: `QuestInstance.java:92` starts objective 0 and drops what it
//! returns, so a counting objective at index 0 has nowhere to count and
//! `BreakBlockObjectiveTemplate.java:140` dereferences `null`. [`Expose`] answers
//! [`Refus::NoProgressInstance`] instead — a different fact from `NoCounter`, and
//! the two are kept apart.
//!
//! **Where an objective ends is a property of the objective alone.**
//! `next-objective` defaults to `-1` (`BreakBlockObjectiveTemplate.java:82`), and
//! `QuestInstance.advanceObjective` reads `-1` as "the quest is done" (`:211-215`)
//! while an index past the last objective is *also* a completion (`:222-226`).
//! [`fin`] answers that without a quest, a colony or a player: [`Fin::Wait`] for a
//! dialogue (its ending is an answer, not a number — `Objective::next` is `None`),
//! [`Fin::Complete`] for `-1`, [`Fin::AdvanceTo`] otherwise. A `next-objective` of
//! `-2` is [`Refus::BadNext`]: Java stores it and throws on the *next* read.
//!
//! **The one-argument overload is new here.** `advanceObjective(player)` is
//! `advanceObjective(player, objectiveProgress + 1)` (`:185-189`) and
//! `crate::quests::instance::Instance` only has the two-argument form;
//! [`terminer`] is the missing overload, and the only thing it adds is the
//! overflow check Java lacks.

use crate::quests::instance::{Advance, Holdings, Instance};
use crate::quests::objective::{Objective, Progress, Subject, Target, FINAL};
use crate::quests::template::Template;

use super::refus::Refus;

/// What `IObjectiveInstance`'s two methods answer, as one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: fulfilled, counting, or no counter to ask about
pub enum Etat {
    /// `isFulfilled()` answered `true`.
    Fulfilled,
    /// Still counting: `done` of `of`.
    Counting { done: i32, of: i32 },
    /// The type owns no counter, so neither method has an answer
    /// (`createObjectiveInstance` → `null`).
    NoCounter,
}

/// One objective plus the counter it is being counted by.
///
/// Java holds this as `currentObjectiveInstance` on the quest
/// (`QuestInstance.java:64`, `:227-228`, `:303-308`); a caller that only has a
/// counter value (a save being replayed, a test) builds it with
/// [`Expose::with`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Expose<'a> {
    index: i32,
    objective: &'a Objective,
    progress: Option<&'a Progress>,
}

impl<'a> Expose<'a> {
    /// The objective the quest is holding, plus the counter it holds for it —
    /// `getCurrentObjectiveInstance()` and its template read together.
    ///
    /// An index the template does not have is [`Refus::NoSuchObjective`]:
    /// `QuestTemplate.getObjective` is `objectives.get(index)`
    /// (`QuestTemplate.java:106-109`). The instance reaches that state by
    /// completing its last objective (`QuestInstance.java:221-226`).
    pub fn open(instance: &'a Instance, template: &'a Template) -> Result<Expose<'a>, Refus> {
        let index = instance.objective();
        let objective = template
            .objective(index)
            .ok_or(Refus::NoSuchObjective { index })?;
        Ok(Expose {
            index,
            objective,
            progress: instance.progress(),
        })
    }

    /// The same pair from a counter value instead of a quest. `index` is kept
    /// because three of the seven refusals name it and a caller replaying a save
    /// has no quest to ask.
    pub fn with(objective: &'a Objective, progress: Option<&'a Progress>, index: i32) -> Expose<'a> {
        Expose {
            index,
            objective,
            progress,
        }
    }

    /// The objective index this view is for — Java's `getObjectiveIndex()`
    /// (`QuestInstance.java:316-320`), kept because it is the refusals' subject.
    pub fn index(&self) -> i32 {
        self.index
    }

    pub fn objective(&self) -> &'a Objective {
        self.objective
    }

    /// `IObjectiveInstance.isFulfilled()` (`:15`).
    ///
    /// The two refusals are the two ways Java reaches `null` here: an objective
    /// type without a counter, and a counter objective whose instance the
    /// index-0 hole dropped.
    pub fn fulfilled(&self) -> Result<bool, Refus> {
        match (self.objective.total(), self.progress) {
            (None, _) => Err(Refus::NoCounter { index: self.index }),
            (Some(_), None) => Err(Refus::NoProgressInstance { index: self.index }),
            (Some(_), Some(progress)) => Ok(progress.is_fulfilled(self.objective)),
        }
    }

    /// `IObjectiveInstance.getMissingQuantity()` (`:21`), delegated to
    /// [`Progress::missing`] — including the building objective's permanent `0`
    /// (`BuildBuildingObjectiveTemplate.java:325-329`), which is *not* a bug of
    /// this port and must not be smoothed into `of - done`.
    pub fn missing(&self) -> Result<i32, Refus> {
        match (self.objective.total(), self.progress) {
            (None, _) => Err(Refus::NoCounter { index: self.index }),
            (Some(_), None) => Err(Refus::NoProgressInstance { index: self.index }),
            (Some(_), Some(progress)) => Ok(progress.missing(self.objective)),
        }
    }

    /// The two methods above, as one value — what a progress line or a `$d`
    /// substitution wants.
    pub fn state(&self) -> Result<Etat, Refus> {
        match (self.objective.total(), self.progress) {
            (None, _) => Ok(Etat::NoCounter),
            (Some(_), None) => Err(Refus::NoProgressInstance { index: self.index }),
            (Some(of), Some(progress)) => Ok(if progress.is_fulfilled(self.objective) {
                Etat::Fulfilled
            } else {
                Etat::Counting {
                    done: progress.done(),
                    of,
                }
            }),
        }
    }

    /// The total the counter counts to, `None` for the three types that have none
    /// (`createObjectiveInstance`). Delegated, not respelled.
    pub fn total(&self) -> Option<i32> {
        self.objective.total()
    }

    /// `IQuestObjectiveTemplate.getTarget()` (`:68`): `0` is the giver, `n` the
    /// `n`-th participant.
    pub fn target(&self) -> Target {
        self.objective.target()
    }

    /// `getRewardUnlocks()` (`:62`): indices into the quest's `rewards`.
    pub fn unlocks(&self) -> &'a [usize] {
        self.objective.unlocks()
    }

    /// The event the objective is registered for, from
    /// `QuestObjectiveEventHandler`'s point of view (`Subject` in the model).
    pub fn listener(&self) -> Option<Subject> {
        self.objective.listener()
    }
}

/// `QuestDialogueInteraction.isValid`'s third condition (`:271`), without a
/// citizen or a player: the interaction is only valid while the quest still is on
/// the objective it was opened at.
///
/// Java does not close a stale dialogue, it makes it **invisible**
/// (`isVisible`/`isValid`), so the answer a player cannot give any more is refused
/// here by name.
pub fn verifier_index(instance: &Instance, asked: i32) -> Result<(), Refus> {
    let held = instance.objective();
    if held == asked {
        Ok(())
    } else {
        Err(Refus::ObjectivePassed { held, asked })
    }
}

/// Where a fulfilled objective sends the quest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: wait for an answer, advance, or end the quest
pub enum Fin {
    /// A dialogue: no `next-objective` to read (`Objective::next` is `None`); the
    /// quest moves when an answer says so (`IQuestDialogueAnswer`, `:39-58`).
    Wait,
    /// `next-objective` of `n`: `quest.advanceObjective(player, n)`.
    AdvanceTo(i32),
    /// `-1` (`:82`) — "the quest ends" (`QuestInstance.java:211-215`).
    Complete,
}

/// `fin(objective)`: the three endings of an objective, from the objective alone.
///
/// An index below `-1` is [`Refus::BadNext`]: Java stores it at `:221` and throws
/// when it reads the objective back (`:227`), which is what
/// `crate::quests::instance::Instance::advance` already refuses before writing.
pub fn fin(objective: &Objective) -> Result<Fin, Refus> {
    match objective.next() {
        None => Ok(Fin::Wait),
        Some(FINAL) => Ok(Fin::Complete),
        Some(next) if next < FINAL => Err(Refus::BadNext { next }),
        Some(next) => Ok(Fin::AdvanceTo(next)),
    }
}

/// `QuestInstance.advanceObjective(player)` (`:185-189`): the **one-argument**
/// overload, which is `advanceObjective(player, objectiveProgress + 1)`.
///
/// Everything else is [`Instance::advance`]; this adds the `+ 1` and refuses the
/// wrap Java would take (a quest on `i32::MAX` is not a state the game reaches,
/// but `+ 1` panicking in a debug build is worse than a named refusal).
pub fn terminer(
    instance: &mut Instance,
    template: &Template,
    today: i32,
    player: Option<[i32; 4]>,
    holdings: &dyn Holdings,
) -> Result<Advance, Refus> {
    let index = instance.objective();
    let next = index
        .checked_add(1)
        .ok_or(Refus::StepOverflow { index })?;
    instance
        .advance(next, today, player, template, holdings)
        .map_err(Refus::Model)
}
