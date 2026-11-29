//! The tests of the quest contract: every rule of the module docs, one place,
//! with the Java line it comes from in the assertion's message where the rule is
//! surprising.

use mod_api::Identifier;

use crate::inventory::ItemName;
use crate::manager_09::quests::{Instance as BookInstance, QuestBook, Registry};
use crate::quests::instance::{Advance, Holdings, Instance, NO_GIVER, Step};
use crate::quests::objective::{Dialogue, Hand, Progress, Target};
use crate::quests::template::Template;
use crate::quests::trigger::Return;

use super::*;

fn id(text: &str) -> Identifier {
    Identifier::parse(text).expect("a literal is a valid id")
}

fn json(text: &str) -> mod_api::serde_json::Value {
    mod_api::serde_json::from_str(text).expect("the literal parses")
}

fn parse(file: &str) -> Template {
    Template::from_json(id("minecolonies:test/quest"), &json(file)).expect("a valid file")
}

/// Four objectives, one of each shape this module needs: a dialogue with four
/// answers (advance, return, cancel, a deeper node), a break-block counter that
/// goes to 2, a delivery that ends the quest, and a `count-existing` building.
const FILE: &str = r#"{
  "name": "a quest",
  "parents": [],
  "triggers": [],
  "objectives": [
    {"type":"minecolonies:dialogue","target":0,"text":"hi","options":[
      {"answer":"ok","result":{"type":"minecolonies:advanceobjective","go-to":1}},
      {"answer":"later","result":{"type":"minecolonies:return"}},
      {"answer":"bye","result":{"type":"minecolonies:cancel"}},
      {"answer":"more","result":{"type":"minecolonies:dialogue","text":"deeper","options":[]}}
    ]},
    {"type":"minecolonies:breakblock","details":{"target":0,"block":"minecraft:dirt","qty":2,"next-objective":2}},
    {"type":"minecolonies:delivery","details":{"target":1,"item":"minecraft:dirt","qty":1,"next-objective":-1}},
    {"type":"minecolonies:buildbuilding","details":{"target":2,"type":"minecolonies:builder","lvl":3,"qty":0,"count-existing":true}}
  ],
  "rewards": []
}"#;

/// A quest whose **first** objective carries a counter: the state
/// `QuestInstance.java:92` produces by dropping objective 0's instance.
const COUNTER_FIRST: &str = r#"{
  "name": "a quest", "parents": [], "triggers": [],
  "objectives": [
    {"type":"minecolonies:breakblock","details":{"target":0,"block":"minecraft:dirt","qty":2}}
  ],
  "rewards": []
}"#;

/// A dialogue that names a participant the quest does not have.
const TARGET_FIVE: &str = r#"{
  "name": "a quest", "parents": [], "triggers": [],
  "objectives": [
    {"type":"minecolonies:dialogue","target":5,"text":"hi","options":[]}
  ],
  "rewards": []
}"#;

/// A `next-objective` of `-2`: below Java's "the quest ends" sentinel.
const BAD_NEXT: &str = r#"{
  "name": "a quest", "parents": [], "triggers": [],
  "objectives": [
    {"type":"minecolonies:breakblock","details":{"target":0,"block":"minecraft:dirt","qty":1,"next-objective":-2}}
  ],
  "rewards": []
}"#;

/// A dialogue whose only answer ends the quest: `go-to` `-1` is
/// `advanceObjective`'s "the quest ends" (`QuestInstance.java:211-215`).
const CLOSING: &str = r#"{
  "name": "a closing quest", "parents": [], "triggers": [],
  "objectives": [
    {"type":"minecolonies:dialogue","target":0,"text":"done?","options":[
      {"answer":"yes","result":{"type":"minecolonies:advanceobjective","go-to":-1}}
    ]}
  ],
  "rewards": []
}"#;

/// A dialogue with a "back" answer **inside** a nested node, so a test can see
/// that "later" returns to the root of the tree and not to the node it left.
const DIALOGUE_TREE: &str = r#"{
  "name": "a dialogue quest", "parents": [], "triggers": [],
  "objectives": [
    {"type":"minecolonies:dialogue","target":0,"text":"root","options":[
      {"answer":"deeper","result":{"type":"minecolonies:dialogue","text":"deeper","options":[
        {"answer":"back","result":{"type":"minecolonies:return"}}
      ]}},
      {"answer":"later","result":{"type":"minecolonies:return"}},
      {"answer":"ok","result":{"type":"minecolonies:advanceobjective","go-to":1}},
      {"answer":"bye","result":{"type":"minecolonies:cancel"}}
    ]},
    {"type":"minecolonies:breakblock","details":{"target":0,"block":"minecraft:dirt","qty":2,"next-objective":-1}}
  ],
  "rewards": []
}"#;

fn template() -> Template {
    parse(FILE)
}

/// Giver 4, participants 9 and 7 — the order `Instance::new` reads them in.
fn instance() -> Instance {
    Instance::new(
        id("minecolonies:test/quest"),
        12,
        &[
            Return::Citizen(Some(4)),
            Return::Citizen(Some(9)),
            Return::Citizen(Some(7)),
        ],
    )
}

/// A colony with no building and no finished research: no objective is met
/// before it begins.
struct Bare;

const BARE: Bare = Bare;

impl Holdings for Bare {
    fn buildings(&self) -> &[(Identifier, i32)] {
        &[]
    }

    fn research_complete(&self, _: &Identifier) -> bool {
        false
    }
}

fn moved_to(index: i32) -> Instance {
    let mut quest = instance();
    quest
        .advance(index, 12, None, &template(), &BARE)
        .expect("the index is in the file");
    quest
}

/// A pocket that holds one item, and may refuse to give it — the race
/// `QuestDeliveryInteraction.java:60` turns into a silent no-op.
struct Pocket {
    item: ItemName,
    count: u32,
    gives: bool,
}

impl Pocket {
    fn with(count: u32) -> Pocket {
        Pocket {
            item: ItemName::new("minecraft:dirt").expect("a literal item"),
            count,
            gives: true,
        }
    }
}

impl Hand for Pocket {
    fn count(&self, item: &ItemName, _nbt: Option<&str>) -> u32 {
        if item == &self.item {
            self.count
        } else {
            0
        }
    }

    fn drain(&mut self, item: &ItemName, _nbt: Option<&str>, qty: u32) -> bool {
        if !self.gives || item != &self.item || self.count < qty {
            return false;
        }
        self.count -= qty;
        true
    }
}

// ---------------------------------------------------------------- objectif

#[test]
fn expose_opens_on_the_objective_the_instance_is_holding() {
    let template = template();
    let quest = instance();
    let view = Expose::open(&quest, &template).expect("objective 0 exists");
    assert_eq!(view.index(), 0, "getObjectiveIndex() (`:316-320`)");
    assert_eq!(view.target(), Target::Giver, "target 0 is the giver");
    assert!(view.unlocks().is_empty());
    assert!(view.listener().is_none(), "a dialogue registers nothing");

    let later = moved_to(1);
    let view = Expose::open(&later, &template).expect("objective 1 exists");
    assert_eq!(view.index(), 1);
    assert_eq!(
        view.listener(),
        Some(crate::quests::objective::Subject::BlockBroken(id("minecraft:dirt")))
    );
}

/// `createObjectiveInstance` answers `null` for a dialogue
/// (`DialogueObjectiveTemplateTemplate.java:120`), so neither method of
/// `IObjectiveInstance` has an answer — and `$d` is left in the text rather than
/// rendered as `0` (`QuestDialogueInteraction.java:207`).
#[test]
fn a_dialogue_objective_has_no_counter_to_ask_about() {
    let template = template();
    let quest = instance();
    let view = Expose::open(&quest, &template).expect("objective 0 exists");
    assert_eq!(view.fulfilled(), Err(Refus::NoCounter { index: 0 }));
    assert_eq!(view.missing(), Err(Refus::NoCounter { index: 0 }));
    assert_eq!(view.state(), Ok(Etat::NoCounter));
    assert_eq!(view.total(), None);
}

#[test]
fn a_counting_objective_reports_done_of_total_and_what_is_missing() {
    let template = template();
    let quest = moved_to(1);
    let view = Expose::open(&quest, &template).expect("objective 1 exists");
    assert_eq!(view.total(), Some(2), "`qty` is the total");
    assert_eq!(view.state(), Ok(Etat::Counting { done: 0, of: 2 }));
    assert_eq!(view.missing(), Ok(2));
    assert_eq!(view.fulfilled(), Ok(false));
}

#[test]
fn an_objective_already_met_reports_fulfilled_and_nothing_missing() {
    let template = template();
    let objective = template.objective(1).expect("objective 1");
    let counter = Progress::with_done(2);
    let view = Expose::with(objective, Some(&counter), 1);
    assert_eq!(view.state(), Ok(Etat::Fulfilled));
    assert_eq!(view.fulfilled(), Ok(true));
    assert_eq!(view.missing(), Ok(0));
}

/// `QuestInstance.java:92` starts objective 0 and throws the instance away: a
/// counter at index 0 has nowhere to count, and Java dereferences `null` at
/// `BreakBlockObjectiveTemplate.java:140`.
#[test]
fn a_counter_objective_with_no_instance_is_refused_by_name() {
    let template = parse(COUNTER_FIRST);
    let quest = Instance::new(id("minecolonies:test/quest"), 12, &[Return::Matched(true)]);
    assert!(quest.progress().is_none());
    let view = Expose::open(&quest, &template).expect("objective 0 exists");
    assert_eq!(view.total(), Some(2), "the type does own a counter");
    assert_eq!(view.fulfilled(), Err(Refus::NoProgressInstance { index: 0 }));
    assert_eq!(view.missing(), Err(Refus::NoProgressInstance { index: 0 }));
}

/// `BuildBuildingObjectiveTemplate.java:325-329` answers `0` whatever the
/// progress is — including when the objective is not fulfilled. The port keeps
/// it instead of smoothing it into `total - done`.
#[test]
fn a_building_objective_always_misses_zero_even_when_it_is_not_met() {
    let template = template();
    let quest = moved_to(3);
    let view = Expose::open(&quest, &template).expect("objective 3 exists");
    assert_eq!(view.total(), Some(3), "`qty <= 0` counts `lvl` levels");
    assert_eq!(view.fulfilled(), Ok(false));
    assert_eq!(view.missing(), Ok(0), "Java's own answer, not 3");
}

#[test]
fn an_index_past_the_last_objective_is_refused_not_panicked() {
    // `QuestTemplate.getObjective` is `objectives.get(index)` (`:106-109`).
    let template = template();
    let done = moved_to(4);
    assert_eq!(done.objective(), 4, "past the last objective");
    assert_eq!(
        Expose::open(&done, &template).err(),
        Some(Refus::NoSuchObjective { index: 4 })
    );
}

#[test]
fn fin_says_where_a_fulfilled_objective_goes() {
    let template = template();
    assert_eq!(fin(template.objective(0).expect("a dialogue")), Ok(Fin::Wait));
    assert_eq!(
        fin(template.objective(1).expect("break block")),
        Ok(Fin::AdvanceTo(2))
    );
    assert_eq!(
        fin(template.objective(2).expect("delivery")),
        Ok(Fin::Complete),
        "`next-objective: -1` ends the quest (`QuestInstance.java:211-215`)"
    );
    let bad = parse(BAD_NEXT);
    assert_eq!(
        fin(bad.objective(0).expect("break block")),
        Err(Refus::BadNext { next: -2 })
    );
}

/// `QuestInstance.advanceObjective(player)` (`:185-189`) is the one-argument
/// overload: the objective after this one. Past the last, it completes.
#[test]
fn terminating_moves_one_objective_and_completes_at_the_end() {
    let template = template();
    let mut quest = instance();
    let advance = terminer(&mut quest, &template, 12, None, &BARE).expect("it moves");
    assert_eq!(quest.objective(), 1);
    assert!(advance.unlocks.is_empty());
    assert_eq!(
        advance.step,
        Step::Moved {
            index: 1,
            started: true,
            progress: Some(Progress::new())
        }
    );

    let mut last = moved_to(3);
    let advance = terminer(&mut last, &template, 12, None, &BARE).expect("it completes");
    assert_eq!(advance.step, Step::Completed);
}

/// `QuestDialogueInteraction.isValid` (`:269-272`) makes a stale dialogue
/// invisible instead of closing it: the index must still be the quest's.
#[test]
fn a_dialogue_left_behind_is_refused_by_the_index_it_asks_for() {
    let quest = moved_to(1);
    assert_eq!(verifier_index(&quest, 1), Ok(()));
    assert_eq!(
        verifier_index(&quest, 0),
        Err(Refus::ObjectivePassed { held: 1, asked: 0 })
    );
}

// ------------------------------------------------------------------ reponse

#[test]
fn a_turn_offers_the_files_replies_in_file_order() {
    let template = template();
    let pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    assert_eq!(turn.text(), "hi");
    assert_eq!(turn.offered(), 4);
    let options: Vec<&str> = turn.options().collect();
    assert_eq!(options, vec!["ok", "later", "bye", "more"]);
}

#[test]
fn a_reply_past_the_last_option_is_refused_by_name() {
    // `getOptionResult` answers `null` and the interaction ignores it
    // (`:94-98`, `:106-129`).
    let template = template();
    let pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    assert_eq!(
        turn.pick(4).err(),
        Some(Refus::ReplyOutOfRange {
            given: 4,
            offered: 4
        })
    );
    assert_eq!(
        turn.pick(-1).err(),
        Some(Refus::ReplyOutOfRange {
            given: -1,
            offered: 4
        }),
        "a negative index throws in Java, and is refused here"
    );
}

#[test]
fn a_node_with_no_reply_offers_no_answer_at_all() {
    let template = template();
    let mut quest = instance();
    let mut pocket = Pocket::with(0);
    let turn = Tour::of(Dialogue {
        text: "nothing to say".into(),
        replies: Vec::new(),
    });
    let refused = repondre(
        &turn, 0, &mut quest, &template, 12, None, &mut pocket, &BARE,
    );
    assert_eq!(refused, Err(Refus::NoReplyOffered { index: 0 }));
    assert_eq!(quest.objective(), 0, "nothing moved");
}

/// The Javadoc says "Will close the interaction" (`IQuestDialogueAnswer.java:6`)
/// and the code resets the node to the start of the tree without finishing it
/// (`QuestDialogueInteraction.java:112-120`). The port says `Restarted`.
#[test]
fn the_return_answer_restarts_the_tree_instead_of_closing_it() {
    let template = template();
    let mut quest = instance();
    let mut pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    let answer = repondre(
        &turn, 1, &mut quest, &template, 12, None, &mut pocket, &BARE,
    )
    .expect("a reply that is offered");
    assert_eq!(answer, Reponse::Restarted);
    assert_eq!(quest.objective(), 0, "and the quest did not move either");
}

#[test]
fn a_nested_reply_opens_the_deeper_node() {
    let template = template();
    let mut quest = instance();
    let mut pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    let answer = repondre(
        &turn, 3, &mut quest, &template, 12, None, &mut pocket, &BARE,
    )
    .expect("a reply that is offered");
    match answer {
        Reponse::Node(deeper) => {
            assert_eq!(deeper.text(), "deeper");
            assert_eq!(deeper.offered(), 0, "and it cannot be answered");
        }
        other => panic!("a dialogue answer opens a node, got {other:?}"),
    }
    assert_eq!(quest.objective(), 0, "the quest has not advanced");
}

#[test]
fn the_advance_answer_moves_the_quest_and_reports_the_advance() {
    let template = template();
    let mut quest = instance();
    let mut pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    let answer = repondre(
        &turn, 0, &mut quest, &template, 12, Some([1, 2, 3, 4]), &mut pocket, &BARE,
    )
    .expect("a reply that is offered");
    match answer {
        Reponse::Advanced(advance) => {
            assert_eq!(advance.unlocks, Vec::<usize>::new());
            assert_eq!(
                advance.step,
                Step::Moved {
                    index: 1,
                    started: true,
                    progress: Some(Progress::new())
                }
            );
        }
        other => panic!("an advance answer moves the quest, got {other:?}"),
    }
    assert_eq!(quest.objective(), 1);
    assert_eq!(quest.player(), Some([1, 2, 3, 4]), "`onStart` stored it");
}

#[test]
fn the_cancel_answer_deletes_the_quest_and_names_who_to_tell() {
    let template = template();
    let mut quest = instance();
    let mut pocket = Pocket::with(0);
    let turn = Tour::open(template.objective(0).expect("a dialogue"), &pocket);
    let answer = repondre(
        &turn, 2, &mut quest, &template, 12, None, &mut pocket, &BARE,
    )
    .expect("a reply that is offered");
    match answer {
        Reponse::Deleted(deletion) => {
            assert_eq!(deletion.giver, 4);
            assert_eq!(deletion.participants, vec![9, 7]);
            assert_eq!(deletion.release, None, "a dialogue had no listener");
        }
        other => panic!("a cancel answer deletes, got {other:?}"),
    }
}

/// The other half of `onServerResponseTriggered` (`:100-130`): the answer must
/// reach the **book's** instance, not a copy of it. The four shapes are applied
/// where Java applies them — the node here, the instance in the book — and an
/// index the turn does not offer writes nothing.
///
/// The tree is the test's own because the "back" answer has to be reachable from
/// a deeper node: that is the only way to see that "later" returns to the
/// **root** and not to the node it came from (`:112-120`).
#[test]
fn dialogue_answer_closes_the_quest() {
    let template = parse(DIALOGUE_TREE);
    let mut pocket = Pocket::with(0);
    let mut book = QuestBook::new();
    book.inject(BookInstance::new(instance().to_compound()))
        .expect("the model's compound carries the quest id");
    let mut exchange = book
        .interact(&template, &pocket)
        .expect("the book holds the quest");
    assert_eq!(exchange.quest(), template.id());
    assert_eq!(exchange.node().text(), "root");

    // `getOptionResult` answers `null` past the end, and nothing is applied.
    let before = book
        .held(template.id())
        .expect("the quest is held")
        .data()
        .clone();
    assert_eq!(
        exchange.answer(&mut book, 9, &template, 12, None, &mut pocket, &BARE),
        Err(Refus::ReplyOutOfRange {
            given: 9,
            offered: 4
        })
    );
    assert_eq!(
        book.held(template.id()).expect("the quest is held").data(),
        &before,
        "a refused index leaves the instance byte for byte"
    );
    assert_eq!(exchange.node().text(), "root", "and the node did not move");

    // A `DialogueElement` shows the next node; the quest does not move.
    let answered = exchange
        .answer(&mut book, 0, &template, 12, None, &mut pocket, &BARE)
        .expect("an offered reply");
    assert!(
        matches!(answered, Reponse::Node(ref node) if node.text() == "deeper"),
        "the deeper node is reported, got {answered:?}"
    );
    assert_eq!(exchange.node().text(), "deeper");
    assert_eq!(
        tenue(&book, &template).expect("held").objective(),
        0,
        "opening a node is not an advance"
    );

    // "back" resets the tree to its **root**, not to the node it came from.
    assert_eq!(
        exchange.answer(&mut book, 0, &template, 12, None, &mut pocket, &BARE),
        Ok(Reponse::Restarted)
    );
    assert_eq!(exchange.node().text(), "root");

    // "ok" is an `Effect::Advance(1)`: the instance the book holds moves.
    let answered = exchange
        .answer(
            &mut book,
            2,
            &template,
            12,
            Some([1, 2, 3, 4]),
            &mut pocket,
            &BARE,
        )
        .expect("an offered reply");
    assert!(
        matches!(
            answered,
            Reponse::Advanced(Advance {
                step: Step::Moved {
                    index: 1,
                    started: true,
                    ..
                },
                ..
            })
        ),
        "the advance is reported, got {answered:?}"
    );
    let moved = tenue(&book, &template).expect("the quest is still held");
    assert_eq!(moved.objective(), 1, "the book's instance is the one moved");
    assert_eq!(moved.player(), Some([1, 2, 3, 4]), "`onStart` stored it");
    assert_eq!(book.available().count(), 0, "accepting moved the offer");
    assert_eq!(book.in_progress().count(), 1);

    // "bye" is `QuestCancellationDialogueAnswer`: `onDeletion` ends in
    // `deleteQuest` (`QuestInstance.java:182`, `QuestManager.java:173-178`).
    let mut book = QuestBook::new();
    book.inject(BookInstance::new(instance().to_compound()))
        .expect("the same quest id");
    let mut exchange = book
        .interact(&template, &pocket)
        .expect("the book holds the quest");
    let answered = exchange
        .answer(&mut book, 3, &template, 12, None, &mut pocket, &BARE)
        .expect("an offered reply");
    match answered {
        Reponse::Deleted(deletion) => assert_eq!(deletion.giver, 4),
        other => panic!("a cancel answer deletes, got {other:?}"),
    }
    assert_eq!(book.held(template.id()), None, "the quest left the book");

    // A `-1` answer completes the quest, and `completeQuest` counts it out.
    let closing = parse(CLOSING);
    let mut book = QuestBook::new();
    book.inject(BookInstance::new(instance().to_compound()))
        .expect("the same quest id");
    let mut exchange = book
        .interact(&closing, &pocket)
        .expect("the book holds the quest");
    let answered = exchange
        .answer(&mut book, 0, &closing, 12, None, &mut pocket, &BARE)
        .expect("an offered reply");
    assert!(
        matches!(
            answered,
            Reponse::Advanced(Advance {
                step: Step::Completed,
                ..
            })
        ),
        "a `-1` answer closes the quest, got {answered:?}"
    );
    assert_eq!(book.held(closing.id()), None, "the quest left the book");
    let mut registry = Registry::new();
    registry.insert(
        closing.id().clone(),
        crate::manager_09::quests::Template {
            max_occurrence: 1,
            parents: Vec::new(),
        },
    );
    assert_eq!(book.finished(&registry).len(), 1);
    assert_eq!(book.finished(&registry)[0].count, 1);
}

/// `QuestDeliveryInteraction.java:130-143` chooses `ready` or `waiting` from the
/// hand, and `:58-65` applies the positive answer only if the hand still holds
/// the stack when the answer arrives.
#[test]
fn a_delivery_answer_without_the_stack_is_refused_and_stops_nothing() {
    let template = template();
    let mut quest = moved_to(2);
    let with_item = Pocket::with(1);
    let turn = Tour::open(template.objective(2).expect("a delivery"), &with_item);
    assert_eq!(
        turn.text(),
        "com.minecolonies.coremod.questobjectives.delivery.ready",
        "the stack was there when the tree was chosen"
    );

    // The player drops the stack between the tree and the answer.
    let mut empty = Pocket::with(0);
    let refused = repondre(
        &turn, 0, &mut quest, &template, 12, None, &mut empty, &BARE,
    );
    assert_eq!(
        refused,
        Err(Refus::ItemNotInHand {
            quest: id("minecolonies:test/quest")
        })
    );
    assert_eq!(quest.objective(), 2, "the quest did not move");
}

#[test]
fn a_delivery_answer_with_the_stack_hands_it_over_and_ends_the_quest() {
    let template = template();
    let mut quest = moved_to(2);
    let mut pocket = Pocket::with(1);
    let turn = Tour::open(template.objective(2).expect("a delivery"), &pocket);
    let answer = repondre(
        &turn, 0, &mut quest, &template, 12, None, &mut pocket, &BARE,
    )
    .expect("a reply that is offered");
    match answer {
        Reponse::Advanced(advance) => assert_eq!(
            advance.step,
            Step::Completed,
            "the delivery's `next-objective` is -1"
        ),
        other => panic!("a delivery answer advances, got {other:?}"),
    }
    assert_eq!(pocket.count, 0, "the stack left the pocket");
}

/// The second half of Java's `&&`: `hasItem` said yes and `tryDiscountItem` said
/// no, so the answer is dropped silently (`:60-65`).
#[test]
fn a_pocket_that_counts_the_stack_but_refuses_it_stops_the_answer() {
    let template = template();
    let mut quest = moved_to(2);
    let mut pocket = Pocket::with(1);
    let turn = Tour::open(template.objective(2).expect("a delivery"), &pocket);
    pocket.gives = false;
    let refused = repondre(
        &turn, 0, &mut quest, &template, 12, None, &mut pocket, &BARE,
    );
    assert_eq!(
        refused,
        Err(Refus::HandRefused {
            quest: id("minecolonies:test/quest")
        })
    );
    assert_eq!(quest.objective(), 2);
    assert_eq!(pocket.count, 1, "and the stack is untouched");
}

// -------------------------------------------------------------- participant

#[test]
fn a_quest_without_a_giver_cannot_open_its_first_dialogue() {
    // `getQuestGiver()` answers `null` (`QuestInstance.java:125-128`) and
    // `startObjective` dereferences it (`DialogueObjectiveTemplateTemplate.java:113`).
    let template = template();
    let quest = Instance::new(id("minecolonies:test/quest"), 12, &[Return::Matched(true)]);
    assert_eq!(quest.giver(), NO_GIVER);
    let mut roster = Trombinoscope::new();
    roster.enrol(4, "Ann");
    assert_eq!(
        ouvrir(&quest, &template, &mut roster),
        Err(Refus::NoGiver {
            quest: id("minecolonies:test/quest")
        })
    );
}

#[test]
fn a_target_past_the_participants_is_refused_by_name() {
    // `getParticipant` is `questParticipants.get(target - 1)` (`:322-326`).
    let template = parse(TARGET_FIVE);
    let quest = instance();
    let mut roster = Trombinoscope::new();
    for (citizen, name) in [(4, "Ann"), (9, "Bo"), (7, "Cy")] {
        roster.enrol(citizen, name);
    }
    assert_eq!(
        ouvrir(&quest, &template, &mut roster),
        Err(Refus::NotAParticipant {
            target: 5,
            quest: id("minecolonies:test/quest")
        })
    );
}

#[test]
fn a_citizen_the_colony_lost_is_refused_when_the_dialogue_opens() {
    // `getCivilian(id)` answers `null` (`QuestInstance.java:131-135`).
    let template = template();
    let quest = instance();
    let mut roster = Trombinoscope::new();
    roster.enrol(9, "Bo");
    assert_eq!(
        ouvrir(&quest, &template, &mut roster),
        Err(Refus::UnknownCitizen { id: 4 })
    );
}

/// `CitizenData.java:2036-2043`: the objective's own class picks the interaction,
/// and that choice is what a caller needs to open the right screen.
#[test]
fn opening_records_which_interaction_class_the_objective_asks_for() {
    let template = template();
    let mut roster = Trombinoscope::new();
    for (citizen, name) in [(4, "Ann"), (9, "Bo"), (7, "Cy")] {
        roster.enrol(citizen, name);
    }

    let first = instance();
    assert_eq!(
        ouvrir(&first, &template, &mut roster),
        Ok(Exchange::Dialogue),
        "a dialogue objective opens the ordinary interaction"
    );
    let opened = roster.get(4).expect("Ann").open().expect("a dialogue");
    assert_eq!(
        opened,
        &Open {
            quest: id("minecolonies:test/quest"),
            index: 0,
            exchange: Exchange::Dialogue
        }
    );

    let delivery = moved_to(2);
    assert_eq!(
        ouvrir(&delivery, &template, &mut roster),
        Ok(Exchange::Delivery),
        "a delivery objective opens the delivery interaction, at participant 1"
    );
    let opened = roster.get(9).expect("Bo").open().expect("a dialogue");
    assert_eq!(opened.index, 2);
    assert_eq!(opened.exchange, Exchange::Delivery);
}

#[test]
fn the_two_lists_of_a_citizen_are_the_two_the_java_keeps() {
    // `availableQuests` `:307`, `participatingQuests` `:312`.
    let quest = id("minecolonies:test/quest");
    let mut carnet = Carnet::new("Ann");
    assert!(!carnet.has_quest_assignment());
    carnet.assign_quest(&quest);
    carnet.add_quest_participation(&quest);
    assert_eq!(carnet.available(), &[quest.clone()]);
    assert_eq!(carnet.participating(), &[quest.clone()]);
    assert!(carnet.is_participant_of_quest(&quest));
    assert!(carnet.has_quest_assignment(), "`:2082-2085`");
    assert_eq!(carnet.name(), "Ann");
}

#[test]
fn a_deletion_removes_and_a_completion_moves_to_the_finished_list() {
    let quest = id("minecolonies:test/quest");
    let mut carnet = Carnet::new("Ann");

    carnet.assign_quest(&quest);
    carnet.on_quest_deletion(&quest);
    assert!(carnet.available().is_empty());
    assert!(!carnet.on_quest_completion(&quest), "nothing left to finish");

    carnet.assign_quest(&quest);
    assert!(carnet.on_quest_completion(&quest));
    assert!(carnet.available().is_empty());
    assert_eq!(carnet.finished(), &[quest.clone()], "`:2072`");

    carnet.add_quest_participation(&quest);
    assert!(carnet.on_quest_completion(&quest));
    assert!(carnet.participating().is_empty());
    assert_eq!(carnet.finished_participation(), &[quest], "`:2077`");
}

/// `addQuestParticipation` is `List.add` and `onQuestDeletion` is
/// `List.remove(Object)`: one occurrence, so a double participation outlives the
/// quest by one entry.
#[test]
fn a_double_participation_survives_one_deletion() {
    let quest = id("minecolonies:test/quest");
    let mut carnet = Carnet::new("Ann");
    carnet.add_quest_participation(&quest);
    carnet.add_quest_participation(&quest);
    assert_eq!(carnet.participating().len(), 2, "Java does not deduplicate");
    carnet.on_quest_deletion(&quest);
    assert_eq!(carnet.participating(), &[quest.clone()]);
    assert!(
        carnet.is_participant_of_quest(&quest),
        "the quest is gone and the citizen still holds it"
    );
}

/// `onQuestCompletion` is an `if` / `else if` (`CitizenData.java:2067-2079`): a
/// citizen in both lists leaves the giver's one only.
#[test]
fn a_citizen_in_both_lists_only_finishes_the_givers_list() {
    let quest = id("minecolonies:test/quest");
    let mut carnet = Carnet::new("Ann");
    carnet.assign_quest(&quest);
    carnet.add_quest_participation(&quest);
    assert!(carnet.on_quest_completion(&quest));
    assert!(carnet.available().is_empty());
    assert_eq!(carnet.finished(), &[quest.clone()]);
    assert_eq!(
        carnet.participating(),
        &[quest],
        "the participation is never cleaned"
    );
    assert!(carnet.finished_participation().is_empty());
}

/// `onDeletion` tests the sentinel (`:163`) and `onCompletion` does not
/// (`:235`): the same quest, two different bilans.
#[test]
fn the_two_announcements_disagree_about_the_missing_giver() {
    let headless = Instance::new(id("minecolonies:test/quest"), 12, &[]);
    assert_eq!(headless.giver(), NO_GIVER);
    let mut roster = Trombinoscope::new();

    assert_eq!(
        roster.announce_deletion(&headless),
        Bilan {
            told: Vec::new(),
            missing: Vec::new()
        },
        "Java skips `Integer.MIN_VALUE` for a deletion"
    );
    assert_eq!(
        roster.announce_completion(&headless),
        Bilan {
            told: Vec::new(),
            missing: vec![NO_GIVER]
        },
        "and asks `getCivilian(MIN_VALUE)` for a completion, which answers null"
    );
}

#[test]
fn a_deletion_tells_the_giver_and_every_participant_it_can_reach() {
    let quest = instance();
    let mut roster = Trombinoscope::new();
    for (citizen, name) in [(4, "Ann"), (9, "Bo")] {
        roster.enrol(citizen, name);
    }
    // The quest is not in the book, so nothing is in the lists; the loop is what
    // is measured here, not the effect on a carnet.
    let bilan = roster.announce_deletion(&quest);
    assert_eq!(bilan.told, vec![4, 9]);
    assert_eq!(bilan.missing, vec![7], "the colony has no citizen 7");
    assert_eq!(
        roster.get(9).expect("Bo").open(),
        None,
        "nothing was opened by a notification"
    );
}

#[test]
fn a_completion_moves_each_list_the_citizen_holds_the_quest_in() {
    let template = template();
    let quest = instance();
    let quest_id = template.id().clone();
    let mut roster = Trombinoscope::new();
    for (citizen, name) in [(4, "Ann"), (9, "Bo"), (7, "Cy")] {
        roster.enrol(citizen, name);
    }
    let giver = roster.get_mut(4).expect("Ann");
    giver.assign_quest(&quest_id);
    let participant = roster.get_mut(9).expect("Bo");
    participant.add_quest_participation(&quest_id);

    let bilan = roster.announce_completion(&quest);
    assert_eq!(bilan.told, vec![4, 9, 7]);
    assert_eq!(roster.get(4).expect("Ann").finished(), &[quest_id.clone()]);
    assert_eq!(
        roster.get(9).expect("Bo").finished_participation(),
        &[quest_id]
    );
}

// -------------------------------------------------------------------- texte

#[test]
fn the_three_places_are_the_giver_the_participants_and_the_missing_quantity() {
    let names = [
        Some("Bo"),
        Some("Cy"),
    ];
    let noms = Noms {
        giver: Some("Ann"),
        participants: &names,
        missing: Some(3),
    };
    assert_eq!(
        process("$0 says $1 and $2, $d left", Some(&noms)),
        Ok("Ann says Bo and Cy, 3 left".to_owned())
    );
}

#[test]
fn a_text_without_a_place_is_never_looked_up() {
    // `localText.contains("$")` guards the whole block (`:197`).
    let noms = Noms {
        giver: None,
        participants: &[],
        missing: None,
    };
    assert_eq!(
        process("no place here", Some(&noms)),
        Ok("no place here".to_owned())
    );
    assert_eq!(
        process("no place here", None),
        Ok("no place here".to_owned())
    );
}

#[test]
fn a_quest_that_is_not_held_leaves_the_text_alone() {
    // `colonyQuest != null` in both tests (`:197`, `:207`).
    assert_eq!(
        process("$0 and $d", None),
        Ok("$0 and $d".to_owned())
    );
}

/// `String.replace` is exhaustive and the loop counts up, so with ten
/// participants `$10` is half-rewritten by the `$1` pass.
#[test]
fn ten_participants_mangle_the_tenth_place() {
    let names: Vec<Option<&str>> = (1..=10)
        .map(|index| if index == 1 { Some("A") } else { Some("p") })
        .collect();
    let noms = Noms {
        giver: Some("Ann"),
        participants: &names,
        missing: None,
    };
    assert_eq!(process("$10", Some(&noms)), Ok("A0".to_owned()));
}

/// The names are resolved before it is known whether the place is used
/// (`:199-205`), so a lost citizen refuses a text that only mentions `$d`.
#[test]
fn a_lost_citizen_is_refused_even_when_its_place_is_absent() {
    let noms = Noms {
        giver: None,
        participants: &[],
        missing: Some(2),
    };
    assert_eq!(
        process("costs $d", Some(&noms)),
        Err(Refus::NoName {
            placeholder: "$0".into()
        })
    );

    let names = [None];
    let noms = Noms {
        giver: Some("Ann"),
        participants: &names,
        missing: Some(2),
    };
    assert_eq!(
        process("costs $d", Some(&noms)),
        Err(Refus::NoName {
            placeholder: "$1".into()
        })
    );
}

#[test]
fn an_objective_without_a_counter_leaves_the_place_alone() {
    // `getCurrentObjectiveInstance() != null` is part of `$d`'s condition.
    let noms = Noms {
        giver: Some("Ann"),
        participants: &[],
        missing: None,
    };
    assert_eq!(process("$d left", Some(&noms)), Ok("$d left".to_owned()));
}

// ------------------------------------------------------- the two layers meet

/// The colony's book keeps the quest as its own compound; the API reads it back
/// through the model. This is the join `mod.rs` claims, measured.
#[test]
fn the_colony_book_and_the_api_are_two_views_of_one_quest() {
    let template = template();
    let quest = instance();
    let mut book = QuestBook::new();
    assert_eq!(
        tenue(&book, &template),
        Err(Refus::QuestNotHeld {
            quest: id("minecolonies:test/quest")
        })
    );
    book.inject(BookInstance::new(quest.to_compound()))
        .expect("the instance carries its id");
    assert_eq!(tenue(&book, &template), Ok(quest));
}

#[test]
fn the_ledger_names_every_java_file_of_the_domain() {
    let report = include_str!("RAPPORT.md");
    for file in EVERY_JAVA_FILE {
        assert!(
            report.contains(file),
            "RAPPORT.md must keep `{file}` in its ledger"
        );
    }
    assert!(report.contains("967"), "and the line count it was measured at");
    assert_eq!(EVERY_JAVA_FILE.len(), SOURCE_FILES);
    assert_eq!(SOURCE_LINES, 967);
    assert_eq!(PARTICIPANT_METHODS, 5);
    assert_eq!(ANSWER_SHAPES, 4);
}
