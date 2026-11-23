//! The **contract** of a quest: what an objective must expose, what a participant
//! may answer, where an objective ends, and the refusals Java expresses as a
//! `NullPointerException`.
//!
//! Java reference: `com.minecolonies.api.quests` — **17 files, 967 lines**, the
//! public surface a mod or an addon codes against. None of it is a machine: the
//! interfaces declare, `core/quests/` implements. `src/quests` already ports the
//! model (templates, instances, the seven objectives, the eight rewards, the six
//! triggers, the file reader) and `src/manager_09/quests` the colony's book, so
//! this module adds **only** what neither of them answers, and calls them for
//! everything else.
//!
//! | Java file | Lines | Where its content lives now |
//! | --- | ---: | --- |
//! | `IQuestParticipant.java` | 44 | **[`participant`]** — [`Participant`], [`Carnet`], [`Trombinoscope`] |
//! | `IQuestGiver.java` | 13 | **[`participant`]** — [`Giver`], `Carnet::assign_quest` |
//! | `IObjectiveInstance.java` | 22 | **[`objectif`]** — [`Expose`], which delegates to `quests::objective::Progress` |
//! | `IFinalQuestDialogueAnswer.java` | 17 | **[`reponse`]** — [`repondre`]'s three terminal outcomes |
//! | `IQuestPositiveDialogueAnswer.java` | 9 | **[`reponse`]** — the delivery gate, the only positive answer |
//! | `IQuestDialogueAnswer.java` | 71 | `quests::objective::{Answer, Effect}` (the three classes) + **[`reponse`]** (what they do) |
//! | `IDialogueObjectiveTemplate.java` | 138 | `quests::objective::{Dialogue, Reply}` + **[`reponse::Tour`]** |
//! | `IQuestDeliveryObjective.java` | 29 | `quests::objective::Objective::{has_item, take_item, delivery_tree}` + **[`reponse`]**'s gate |
//! | `IQuestObjectiveTemplate.java` | 69 | `quests::objective::Objective` + **[`Expose`]**, **[`fin`]** |
//! | `IQuestTemplate.java` | 68 | `quests::template::Template` |
//! | `IQuestInstance.java` | 124 | `quests::instance::Instance` + **[`terminer`]** (the one-argument overload) |
//! | `IQuestManager.java` | 130 | `manager_09::quests::{QuestBook, Registry}` + **[`Refus::QuestNotHeld`]** |
//! | `IQuestRewardTemplate.java` | 18 | `quests::reward::Reward` |
//! | `IQuestTriggerTemplate.java` | 140 | `quests::trigger::{Trigger, Order}` |
//! | `ITriggerReturnData.java` | 19 | `quests::trigger::Return` (`is_positive`, `citizen`) |
//! | `FinishedQuest.java` | 11 | `manager_09::quests::Finished` |
//! | `QuestParseConstant.java` | 45 | the constants of `quests::{template, objective, trigger, reward}` |
//!
//! **The six names a brief would say are missing are four interfaces and their two
//! neighbours**, and all six are now either a type here or a documented
//! delegation: `IQuestParticipant` → [`Participant`], `IQuestGiver` → [`Giver`],
//! `IObjectiveInstance` → [`Expose`] (the pair "objective + counter", which the
//! model keeps as a bare [`Progress`](crate::quests::objective::Progress) value),
//! `IFinalQuestDialogueAnswer` → [`repondre`], and
//! `IQuestPositiveDialogueAnswer`/`IQuestDialogueAnswer` → the delivery gate and
//! `quests::objective::Answer`.
//!
//! **Twelve of the seventeen files were already ported before this module
//! existed**, and the ledger above says which file went where: the model is
//! `src/quests` (5 778 lines: template, instance, the seven objectives, the eight
//! rewards, the six triggers, the file reader) and the colony's book is
//! `src/manager_09/quests.rs` (1 246). This module must not be read as "the quests
//! start here".
//!
//! **It already has a consumer**: `src/ui_window_13` describes the quest log's
//! three pages and names `QuestTemplate` eleven times through its
//! `Source::QuestTemplates`, whose `quest_log::Item` is a screen row filled by the
//! caller. Its own `MANQUANT.md` §3 says the port has no `IQuestInstance`,
//! `IQuestTemplate`, `FinishedQuest` or template registry — true when it was
//! written, false since `src/quests` and `manager_09::quests` landed — and its §4
//! asks for the progress text of an open objective, whose *number* is
//! [`Expose::missing`]. Neither file is touched from here.
//!
//! ## What this module is not
//!
//! Not a screen, not a packet, not a clock. Nothing here calls a host function,
//! reads a file or opens a window: the interface half of the domain is data and
//! decisions, and the three things that are neither are in
//! [`MANQUANT.md`](MANQUANT).
//!
//! It is also not a second model. Every counter question goes through
//! `quests::objective::Progress`, every move through
//! `quests::instance::Instance::advance`, every quest-held question through
//! `manager_09::quests::QuestBook`. Two tables that must agree are two tables a
//! test can compare: [`EVERY_JAVA_FILE`] is read back out of `RAPPORT.md` by a
//! test, so a name cannot leave the ledger silently.
//!
//! ## The four answers a brief asks for
//!
//! 1. **What an objective must expose** — [`Expose`]: `isFulfilled`,
//!    `getMissingQuantity`, and the four fields the interface's callers read
//!    (`target`, `unlocks`, `listener`, `next`). Three of the seven types have no
//!    counter at all, and asking them for a number is [`Refus::NoCounter`], not
//!    `0`.
//! 2. **What a participant may answer** — [`Tour::options`] and
//!    [`repondre`]: the replies of the node, in file order, and the four shapes an
//!    answer applies (next node, advance, delete, restart).
//! 3. **How an objective ends** — [`fin`] from the objective alone (`Wait`,
//!    `AdvanceTo`, `Complete`) and [`terminer`] from a live quest (Java's
//!    one-argument `advanceObjective`).
//! 4. **The refusals** — [`Refus`], one variant per Java crash site: an objective
//!    already full (`NoProgressInstance`, `Seen::AlreadyDone` in the model), a
//!    dialogue with no possible answer (`NoReplyOffered`, `ReplyOutOfRange`), a
//!    quest with no giver (`NoGiver`), and seven more.
//!
//! ## Files
//!
//! | File | Question |
//! | --- | --- |
//! | [`refus`] | why the API will not answer, with the Java line it replaces |
//! | [`objectif`] | what an objective exposes, and where it ends |
//! | [`reponse`] | one exchange, one answer, and its effect on the quest |
//! | [`texte`] | the three places `$0`/`$n`/`$d` of a dialogue line |
//! | [`participant`] | the two trait halves, the citizen's lists, the two announcements |

mod objectif;
mod participant;
mod refus;
mod reponse;
mod texte;

#[cfg(test)]
mod tests;

pub use objectif::{fin, terminer, verifier_index, Etat, Expose, Fin};
pub use participant::{ouvrir, Bilan, Carnet, Exchange, Giver, Open, Participant, Trombinoscope};
pub use refus::Refus;
pub use reponse::{repondre, tenue, Reponse, Tour};
pub use texte::{process, Noms};

/// The domain the brief names: `api/quests/` is 17 files.
pub const SOURCE_FILES: usize = 17;

/// Their total, measured with `wc -l` on 23/11/2026.
pub const SOURCE_LINES: usize = 967;

/// The five methods of `IQuestParticipant` (`:14`, `:20`, `:27`, `:34`, `:40`),
/// which [`Participant`] declares one for one.
pub const PARTICIPANT_METHODS: usize = 5;

/// The four shapes an answer can apply — a node of the tree, and the three
/// terminal classes of `IQuestDialogueAnswer.java:16-70`.
pub const ANSWER_SHAPES: usize = 4;

/// The seventeen Java files the domain has, by name, in the order `RAPPORT.md`
/// lists them. A test reads both this table and the report: the ledger cannot
/// lose a name without one of the two failing.
pub const EVERY_JAVA_FILE: [&str; SOURCE_FILES] = [
    "IQuestParticipant.java",
    "IQuestGiver.java",
    "IObjectiveInstance.java",
    "IQuestDialogueAnswer.java",
    "IFinalQuestDialogueAnswer.java",
    "IQuestPositiveDialogueAnswer.java",
    "IDialogueObjectiveTemplate.java",
    "IQuestDeliveryObjective.java",
    "IQuestObjectiveTemplate.java",
    "IQuestTemplate.java",
    "IQuestInstance.java",
    "IQuestManager.java",
    "IQuestRewardTemplate.java",
    "IQuestTriggerTemplate.java",
    "ITriggerReturnData.java",
    "FinishedQuest.java",
    "QuestParseConstant.java",
];
