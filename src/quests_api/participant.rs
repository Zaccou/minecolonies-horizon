//! The two Java interfaces nobody had ported: `IQuestParticipant` and
//! `IQuestGiver` — what a citizen owes a quest, and what the colony owes a
//! participant.
//!
//! Java reference: `api/quests/IQuestParticipant.java` (44 lines, five methods),
//! `api/quests/IQuestGiver.java` (13 lines, one method on top of them), their only
//! implementation `core/colony/CitizenData.java:2027-2085`, and the two loops that
//! notify participants when a quest ends — `QuestInstance.java:161-183`
//! (`onDeletion`) and `:231-249` (`onCompletion`).
//!
//! | Java | Here |
//! | --- | --- |
//! | `addQuestParticipation` (`IQuestParticipant.java:14`) | [`Participant::add_quest_participation`] |
//! | `onQuestDeletion` (`:20`) | [`Participant::on_quest_deletion`] |
//! | `isParticipantOfQuest` (`:27`) | [`Participant::is_participant_of_quest`] |
//! | `openDialogue` (`:34`) | [`Participant::open_dialogue`] |
//! | `getName` (`:40`) | [`Participant::name`] |
//! | `assignQuest` (`IQuestGiver.java:12`) | [`Giver::assign_quest`] |
//! | the two lists and the two finished lists (`CitizenData.java:307-322`) | [`Carnet`] |
//! | `onQuestCompletion` (`:2067-2079`) | [`Carnet::on_quest_completion`] |
//! | `hasQuestAssignment` (`:2082-2085`) | [`Carnet::has_quest_assignment`] |
//!
//! **Why a trait and not just a number.** `src/quests` keeps participants as
//! `i32` citizen ids (`Instance::participants`), which is all the model needs: it
//! asks `isValid` and `getParticipant` and nothing else. A mod that wants to
//! *notify* a participant needs the five methods, and the colony needs a collection
//! of them — [`Trombinoscope`] — to walk the giver and the participants in the
//! order `onDeletion` walks them.
//!
//! **Three behaviours of `CitizenData` are counter-intuitive and all three are
//! kept.**
//!
//! 1. **Neither list deduplicates.** `addQuestParticipation` is `List.add`
//!    (`:2048-2051`) and `assignQuest` is `List.add` (`:2027-2030`), so the same
//!    quest can be held twice; `onQuestDeletion` is `List.remove(Object)`
//!    (`:2056-2057`), which removes **one** occurrence. A citizen that
//!    participated twice therefore keeps a participation after the quest is gone.
//! 2. **A citizen in both lists only finishes the giver's one.**
//!    `onQuestCompletion` (`:2067-2079`) is an `if` / `else if`: when the id is in
//!    `availableQuests` it leaves that list for `finishedQuests` and
//!    `participatingQuests` is **not touched**. Java leaves the zombie; so does
//!    [`Carnet`].
//! 3. **The sentinel is checked by one caller and not the other.** `onDeletion`
//!    tests `questGiver != Integer.MIN_VALUE` (`:163`); `onCompletion` does not
//!    (`:235`) and lets `getCivilian(MIN_VALUE)` answer `null`. Both are
//!    [`Trombinoscope::announce_deletion`] and
//!    [`Trombinoscope::announce_completion`], and a test compares the two bilans.
//!
//! **`openDialogue` chooses the interaction class, and that choice is visible.**
//! `CitizenData.java:2036-2043` asks whether the objective at that index is an
//! `IQuestDeliveryObjective` and stores a `QuestDeliveryInteraction` if so, a
//! `QuestDialogueInteraction` otherwise. [`Exchange`] is that binary, and
//! [`ouvrir`] is the three dereferences of `startObjective`
//! (`DialogueObjectiveTemplateTemplate.java:109-120`) with a refusal for each.

use std::collections::BTreeMap;

use mod_api::Identifier;

use crate::quests::instance::{Instance, NO_GIVER};
use crate::quests::objective::{Objective, Target};
use crate::quests::template::Template;

use super::refus::Refus;

/// Which interaction a citizen opens — `CitizenData.java:2036-2043`'s single
/// `instanceof IQuestDeliveryObjective` test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two interaction classes of the mod
pub enum Exchange {
    /// `QuestDialogueInteraction` (`:2042`), the ordinary tree.
    Dialogue,
    /// `QuestDeliveryInteraction` (`:2038`), which also hands an item over.
    Delivery,
}

impl Exchange {
    /// The class the objective asks for (`:2036`).
    pub fn of(objective: &Objective) -> Exchange {
        match objective {
            Objective::Delivery { .. } => Exchange::Delivery,
            Objective::Dialogue { .. }
            | Objective::BreakBlock { .. }
            | Objective::PlaceBlock { .. }
            | Objective::KillEntity { .. }
            | Objective::BuildBuilding { .. }
            | Objective::Research { .. } => Exchange::Dialogue,
        }
    }
}

/// The dialogue a citizen currently offers — Java's entry in
/// `citizenChatOptions` (`CitizenData.java:2038`, `:2042`), which is a
/// `Component` key plus an interaction object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub quest: Identifier,
    /// The objective index the tree is about (`getObjectiveIndex()`, passed at
    /// `:2038`).
    pub index: i32,
    pub exchange: Exchange,
}

/// `IQuestParticipant` (`:8-41`).
///
/// Infallible on purpose: none of the five Java methods answers anything but
/// `void`, `boolean` or `String`. The refusals of this API live with the caller
/// that has to dereference something — [`ouvrir`] — not in the trait.
pub trait Participant {
    /// `addQuestParticipation(quest)` (`:14`): from now on this citizen is part of
    /// the quest. Java adds to `participatingQuests` (`CitizenData.java:2050`).
    fn add_quest_participation(&mut self, quest: &Identifier);

    /// `onQuestDeletion(questId)` (`:20`): the quest is gone, forget it. Java
    /// removes **one** occurrence from each list (`:2056-2057`).
    fn on_quest_deletion(&mut self, quest: &Identifier);

    /// `isParticipantOfQuest(questId)` (`:27`): in either list
    /// (`CitizenData.java:2061-2064`) — a giver is a participant.
    fn is_participant_of_quest(&self, quest: &Identifier) -> bool;

    /// `openDialogue(quest, index)` (`:34`): the citizen now offers that tree.
    fn open_dialogue(&mut self, quest: &Identifier, index: i32, exchange: Exchange);

    /// `getName()` (`:40`). Java's `ICitizen.getName` is a `String` too, and it is
    /// what the `$0`/`$n` places of a dialogue text are filled with.
    fn name(&self) -> &str;
}

/// `IQuestGiver` (`:6-13`): a participant that also **hands out** quests. In Java
/// it adds one method and inherits the five.
pub trait Giver: Participant {
    /// `assignQuest(quest)` (`:12`): the quest is now on offer at this citizen.
    /// Java adds to `availableQuests` (`CitizenData.java:2027-2030`).
    fn assign_quest(&mut self, quest: &Identifier);
}

/// One citizen's quest memory: the four lists of `CitizenData.java:307-322` and
/// the open dialogue of `:2038`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carnet {
    name: String,
    /// `availableQuests` (`:307`): quests this citizen may hand out.
    available: Vec<Identifier>,
    /// `participatingQuests` (`:312`): quests this citizen is part of.
    participating: Vec<Identifier>,
    /// `finishedQuests` (`:317`): the ones it handed out and saw completed.
    finished: Vec<Identifier>,
    /// `finishedQuestParticipation` (`:322`): the ones it took part in.
    finished_participation: Vec<Identifier>,
    /// `citizenChatOptions`, the one entry a quest can put there
    /// (`CitizenData.java:2038`, `:2042`).
    open: Option<Open>,
}

impl Carnet {
    /// A citizen with no quest at all, named as the colony names it.
    pub fn new(name: &str) -> Carnet {
        Carnet {
            name: name.to_owned(),
            ..Carnet::default()
        }
    }

    /// `getAvailableQuests`, as far as a quest can see it: what this citizen may
    /// hand out. Java exposes the list through `hasQuestAssignment` only
    /// (`:2082-2085`), which is ported; the slice is here so a test and a screen
    /// can read it.
    pub fn available(&self) -> &[Identifier] {
        &self.available
    }

    pub fn participating(&self) -> &[Identifier] {
        &self.participating
    }

    /// `finishedQuests` (`:317`): completions of quests this citizen gave.
    pub fn finished(&self) -> &[Identifier] {
        &self.finished
    }

    /// `finishedQuestParticipation` (`:322`).
    pub fn finished_participation(&self) -> &[Identifier] {
        &self.finished_participation
    }

    /// The dialogue currently on offer, if any.
    pub fn open(&self) -> Option<&Open> {
        self.open.as_ref()
    }

    /// `hasQuestAssignment()` (`:2082-2085`): the citizen trigger's `on_quest`
    /// flag (`CitizenQuestTriggerTemplate.java:78-83`). Both lists count, so a
    /// citizen that only *gives* a quest is busy too.
    pub fn has_quest_assignment(&self) -> bool {
        !self.available.is_empty() || !self.participating.is_empty()
    }

    /// `onQuestCompletion(questId)` (`:2067-2079`), with an answer Java does not
    /// give back: whether a list actually moved.
    ///
    /// The `else if` is the point — a citizen in both lists leaves the giver's
    /// list only, and keeps its participation for good.
    pub fn on_quest_completion(&mut self, quest: &Identifier) -> bool {
        if self.available.iter().any(|held| held == quest) {
            remove_one(&mut self.available, quest);
            self.finished.push(quest.clone());
            true
        } else if self.participating.iter().any(|held| held == quest) {
            remove_one(&mut self.participating, quest);
            self.finished_participation.push(quest.clone());
            true
        } else {
            false
        }
    }
}

/// `List.remove(Object)`: the **first** occurrence, not all of them
/// (`CitizenData.java:2056-2057`).
fn remove_one(list: &mut Vec<Identifier>, quest: &Identifier) {
    if let Some(position) = list.iter().position(|held| held == quest) {
        list.remove(position);
    }
}

impl Participant for Carnet {
    fn add_quest_participation(&mut self, quest: &Identifier) {
        // `List.add`, no dedupe (`:2050`).
        self.participating.push(quest.clone());
    }

    fn on_quest_deletion(&mut self, quest: &Identifier) {
        remove_one(&mut self.available, quest);
        remove_one(&mut self.participating, quest);
    }

    fn is_participant_of_quest(&self, quest: &Identifier) -> bool {
        self.available.iter().any(|held| held == quest)
            || self.participating.iter().any(|held| held == quest)
    }

    fn open_dialogue(&mut self, quest: &Identifier, index: i32, exchange: Exchange) {
        self.open = Some(Open {
            quest: quest.clone(),
            index,
            exchange,
        });
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl Giver for Carnet {
    fn assign_quest(&mut self, quest: &Identifier) {
        self.available.push(quest.clone());
    }
}

/// What one notification loop reached — the half of `onDeletion`/`onCompletion`
/// that Java throws away.
///
/// A citizen the colony no longer has is **not** an error: both loops test
/// `getCivilian(id) != null` and skip
/// (`QuestInstance.java:165`, `:171`, `:243`, `:250`). The two lists are kept
/// apart because the two loops disagree about the sentinel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bilan {
    /// The ids whose carnet was updated, in the order Java walks them (the giver
    /// first, then every participant as written in the list).
    pub told: Vec<i32>,
    /// The ids the colony does not have any more.
    pub missing: Vec<i32>,
}

/// The colony's participants, by citizen id.
///
/// Java reaches them through `colony.getCitizenManager().getCivilian(id)` on
/// every call (`QuestInstance.java:126`, `:131`, `:165`, `:243`); a wasm mod has
/// no live colony, so the table is passed in. `BTreeMap` and not `HashMap`: the
/// order of a `Bilan` comes from the quest's list, not from this table, and a
/// deterministic table is one less thing that can differ between two runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trombinoscope {
    carnets: BTreeMap<i32, Carnet>,
}

impl Trombinoscope {
    pub fn new() -> Trombinoscope {
        Trombinoscope::default()
    }

    /// Enrol a citizen. Answers what was there, like a map insert.
    pub fn enrol(&mut self, id: i32, name: &str) -> Option<Carnet> {
        self.carnets.insert(id, Carnet::new(name))
    }

    pub fn get(&self, id: i32) -> Option<&Carnet> {
        self.carnets.get(&id)
    }

    pub fn get_mut(&mut self, id: i32) -> Option<&mut Carnet> {
        self.carnets.get_mut(&id)
    }

    /// `getCivilian(id).getName()` — what a `$0`/`$n` place needs.
    pub fn name(&self, id: i32) -> Option<&str> {
        self.carnets.get(&id).map(Carnet::name)
    }

    pub fn len(&self) -> usize {
        self.carnets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.carnets.is_empty()
    }

    /// `QuestInstance.onDeletion`'s two loops (`:161-183`): the giver **if the
    /// sentinel says there is one** (`:163`), then every participant, skipping
    /// the ones the colony lost.
    pub fn announce_deletion(&mut self, instance: &Instance) -> Bilan {
        let mut bilan = Bilan::default();
        for id in roster(instance) {
            // `questGiver != Integer.MIN_VALUE` (`:163`).
            if id == NO_GIVER {
                continue;
            }
            match self.carnets.get_mut(&id) {
                Some(carnet) => {
                    carnet.on_quest_deletion(instance.template());
                    bilan.told.push(id);
                }
                None => bilan.missing.push(id),
            }
        }
        bilan
    }

    /// `QuestInstance.onCompletion`'s two loops (`:231-249`): the same walk
    /// **without** the sentinel test — `getCivilian(Integer.MIN_VALUE)` answers
    /// `null` and the id lands in [`Bilan::missing`], where the deletion loop had
    /// dropped it.
    pub fn announce_completion(&mut self, instance: &Instance) -> Bilan {
        let mut bilan = Bilan::default();
        for id in roster(instance) {
            match self.carnets.get_mut(&id) {
                Some(carnet) => {
                    carnet.on_quest_completion(instance.template());
                    bilan.told.push(id);
                }
                None => bilan.missing.push(id),
            }
        }
        bilan
    }
}

/// The giver and then every participant, in the order the quest stores them —
/// `once(questGiver).chain(questParticipants)`.
fn roster(instance: &Instance) -> impl Iterator<Item = i32> + '_ {
    std::iter::once(instance.giver()).chain(instance.participants().iter().copied())
}

/// `DialogueObjectiveTemplateTemplate.startObjective` (`:109-120`): open the
/// dialogue of the objective the quest is holding, at the citizen it names.
///
/// The three things Java dereferences, in its order: the objective
/// (`getObjective(index)` → `objectives.get(index)`), the citizen
/// (`getQuestGiver()` or `getParticipant(target)`), and the citizen manager
/// (`getCivilian(id)`). Each has a refusal here; Java has a `null`.
///
/// Deliberately **not** the screen: this decides *which* interaction a citizen now
/// offers ([`Exchange`]), which is the model's share of
/// `CitizenData.openDialogue` (`:2032-2045`). Opening the window is `MANQUANT.md`
/// §1.
pub fn ouvrir(
    instance: &Instance,
    template: &Template,
    roster: &mut Trombinoscope,
) -> Result<Exchange, Refus> {
    let index = instance.objective();
    let objective = template
        .objective(index)
        .ok_or(Refus::NoSuchObjective { index })?;
    let target = objective.target();
    let citizen = match target {
        // `getQuestGiver()` answers `null` when no trigger named one
        // (`QuestInstance.java:125-128`, `:39`).
        Target::Giver => instance
            .citizen(Target::Giver)
            .ok_or_else(|| Refus::NoGiver {
                quest: instance.template().clone(),
            })?,
        // `getParticipant(target)` is `questParticipants.get(target - 1)`.
        Target::Participant(number) => {
            instance
                .citizen(target)
                .ok_or_else(|| Refus::NotAParticipant {
                    target: number,
                    quest: instance.template().clone(),
                })?
        }
    };
    let exchange = Exchange::of(objective);
    let carnet = roster
        .get_mut(citizen)
        .ok_or(Refus::UnknownCitizen { id: citizen })?;
    carnet.open_dialogue(instance.template(), index, exchange);
    Ok(exchange)
}
