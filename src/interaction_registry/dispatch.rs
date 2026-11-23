//! Who answers a click: the colony, the citizen, the option — and what disappears
//! when a citizen stops being there.
//!
//! Java reference: `core/network/messages/server/colony/InteractionResponse.java:89-102`
//! (the chain), `core/network/messages/server/AbstractColonyServerMessage.java:115-149`
//! (the colony lookup, the `MANAGE_HUTS` gate and the two messages),
//! `core/colony/CitizenData.java:367-375` (`onResponseTriggered`), `:1672-1701`
//! (the tick that removes invalid options) and `:1713-1724` (`triggerInteraction`).
//!
//! **Resolution is by key, never by priority.** A click carries the *id* of the
//! option that was clicked (`InteractionResponse.java:26`, `:85`), and
//! `onResponseTriggered` is one `containsKey` (`CitizenData.java:370`). The
//! descending-priority sort (`CitizenDataView.java:378-379`, ported in
//! `crate::misc_api::book`) decides **what the window shows first**, not who answers.
//! A `CHITCHAT` option answers while a `BLOCKING` one sits in the same book — that is
//! what [`Served::respond`] tests.
//!
//! **The key on the wire is `getId()`, and for a quest that is not the inquiry.**
//! `ServerCitizenInteraction.onClientResponseTriggered` sends `this.getInquiry()`
//! (`:175`), and `getId()` **is** `getInquiry()` for that class (`:219-223`); a quest
//! dialogue overrides `getId()` to a **literal** of the quest id
//! (`QuestDialogueInteraction.java:171-175`) and its client path sends that literal
//! (`:145`, `:152`). The dialogue text and the key are therefore two different
//! strings for the two quest kinds, and a click carrying the text finds nothing.
//! [`to_text`] is the port's comparison, and it inherits one limit of
//! `crate::network::common::Component`: the wire form flattens an argument to a
//! string (`common.rs:521-522`), where Java compares component trees.
//!
//! **Three failures are silent in Java and named here.** A citizen id that is in
//! neither table (`InteractionResponse.java:98`: the `if` simply does not run), an
//! option key the citizen does not have (`CitizenData.java:370`: same), and a
//! response index past the end (`ServerCitizenInteraction.java:132` throws, and the
//! network thread swallows it). Each is a variant of [`Refusal`].
//!
//! **What the tick removes, and what it cannot unlink.** `CitizenData.tick` walks the
//! options, keeps the ones whose `isValid` answers true, and **also removes the ones
//! whose `isValid` throws** (`:1672-1691`). It then tries to unlink a removed parent
//! from the child its answers lead to (`:1697-1700`) — a loop that cannot fire:
//! `getResponseResult` answers `null` for every one of the four standard answers
//! (`AbstractInteractionResponseHandler.java:78-82`, and every tuple is built with a
//! `null` second element), and `genChildInteractions` is `Collections.emptyList()` in
//! all seven classes, so no child ever exists either. The port keeps the removal and
//! proves the unlink empty in `the_unlink_loop_of_the_tick_cannot_fire`.
//!
//! **Nothing survives its target.** A book lives in [`Served`] under a citizen id;
//! [`Served::remove`] takes it out and answers what it held, and a click on that id
//! afterwards is `NoCitizen` — Java's `CitizenData` object is dropped by the manager
//! and the map goes with it, which is the same statement without a `Drop`.

use mod_api::Text;

use crate::colony::{Action, Colony};
use crate::colony::Refusal as PermissionRefusal;
use crate::colony_modules::interaction::TypeKey;
use crate::misc_api::{Book, Chat, Refusal as BookRefusal};
use crate::network::Component;
use crate::network::citizens::InteractionResponse;

/// `TranslationConstants.HUT_BLOCK_MISSING_COLONY` (`api/util/constant/TranslationConstants.java:460`),
/// sent at `AbstractColonyServerMessage.java:147`.
pub const NO_COLONY_MESSAGE: &str = "com.minecolonies.coremod.gui.nocolony";

/// `ToolTranslationConstants.TOOL_PERMISSION_SCEPTER_PERMISSION_DENY`
/// (`api/util/constant/translation/ToolTranslationConstants.java:108`), sent at
/// `:129`.
pub const DENY_MESSAGE: &str = "com.minecolonies.coremod.item.permissionscepter.permission.deny";

/// The permission the message asks for: the abstract base's default
/// (`AbstractColonyServerMessage.java:60-64`), which `InteractionResponse` does not
/// override.
pub const GATE: Action = Action::ManageHuts;

/// `CitizenData.java:1696` — `markDirty(20 * 10)` when the tick removed something.
pub const DIRTY_DELAY: i32 = 20 * 10;

/// Which of the two tables a citizen id was found in. Java asks the civilian
/// manager first and the visitor manager second (`InteractionResponse.java:92-96`),
/// and it never needs to tell them apart afterwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two managers in Java
pub enum Holder {
    Civilian,
    Visitor,
}

impl Holder {
    pub fn name(self) -> &'static str {
        match self {
            Self::Civilian => "interaction.holder.civilian",
            Self::Visitor => "interaction.holder.visitor",
        }
    }
}

/// The server side state of one option, the part `crate::misc_api::book::Chat` does
/// not carry: which kind it is, the validator id it was saved with, and its parents.
///
/// `delay` is deliberately absent: it is a property of the *chat*, and the book
/// already holds it as `display_at`.
#[derive(Clone, Debug, PartialEq)]
pub struct Living {
    /// `getId()` — the same value the book is keyed by.
    pub id: Text,
    pub kind: TypeKey,
    /// The saved validator id, `None` when the save had none
    /// (`crate::interaction_registry::data::read_validator`).
    pub validator: Option<String>,
    /// What `deserializeNBT` loaded — read wrongly, see
    /// `crate::interaction_registry::data::read_parents`.
    pub parents: Vec<String>,
}

impl Living {
    pub fn new(id: Text, kind: TypeKey, validator: Option<String>) -> Living {
        Living {
            id,
            kind,
            validator,
            parents: Vec::new(),
        }
    }

    /// `ServerCitizenInteraction.isValid` (`:104-107`), with the validator
    /// **already resolved** by the caller:
    ///
    /// ```text
    /// (validator == null && !parents.isEmpty()) || (validator != null && validator.test(citizen))
    /// ```
    ///
    /// `resolved` is `None` when the lookup in
    /// `crate::interaction_registry::validators` missed — which is what `null` means
    /// there, since `loadValidator` installs the map's answer directly.
    pub fn verdict(&self, resolved: Option<bool>) -> Verdict {
        match resolved {
            Some(true) => Verdict::Keep,
            Some(false) => Verdict::Invalid,
            None if self.parents.is_empty() => Verdict::Invalid,
            None => Verdict::Keep,
        }
    }
}

/// Why an option left the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two branches of `CitizenData.java:1677-1691`
pub enum Verdict {
    Keep,
    /// `isValid` answered false (`:1679`).
    Invalid,
    /// `isValid` threw (`:1684-1690`): "If anything goes wrong in checking validity,
    /// remove handler."
    Panicked,
}

/// What one sweep took out.
#[derive(Clone, Debug, PartialEq)]
pub struct Sweep {
    /// The options that left, with the verdict that took them.
    pub removed: Vec<(Living, Verdict)>,
    /// Options the rebuilt book refused — the book cannot hold two of one id
    /// (`crate::misc_api::Refusal::AlreadyAsked`), so a duplicate would show here.
    pub refused: Vec<BookRefusal>,
    /// `Some(DIRTY_DELAY)` when anything was removed (`:1694-1697`).
    pub dirty_delay: Option<i32>,
}

impl Sweep {
    pub fn is_empty(&self) -> bool {
        self.removed.is_empty()
    }
}

/// One citizen's chat book plus the server side state of each of its options.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub id: i32,
    pub holder: Holder,
    pub book: Book,
    pub living: Vec<Living>,
}

impl Record {
    pub fn new(id: i32, holder: Holder, book: Book) -> Record {
        Record {
            id,
            holder,
            book,
            living: Vec::new(),
        }
    }

    /// The option with this id, mutably — the book's own lookup.
    pub fn option(&self, id: &Text) -> Option<&Chat> {
        self.book.get(id)
    }

    /// The tick's sweep — `CitizenData.java:1672-1701`.
    ///
    /// Each option is offered to `decide`, which answers [`Verdict::Keep`] or one of
    /// the two removals. The surviving ids then **rebuild the book**, because
    /// `Book` has no `remove` and a book that still offered a removed option would
    /// be the one state Java cannot reach.
    pub fn sweep(&mut self, decide: impl Fn(&Living) -> Verdict) -> Sweep {
        let mut removed: Vec<(Living, Verdict)> = Vec::new();
        self.living.retain(|living| {
            let verdict = decide(living);
            if verdict == Verdict::Keep {
                true
            } else {
                removed.push((living.clone(), verdict));
                false
            }
        });
        let dirty_delay = if removed.is_empty() { None } else { Some(DIRTY_DELAY) };
        let refused = if removed.is_empty() {
            Vec::new()
        } else {
            self.rebuild()
        };
        Sweep {
            removed,
            refused,
            dirty_delay,
        }
    }

    /// Keeps the book's options whose id is still among the living ones.
    fn rebuild(&mut self) -> Vec<BookRefusal> {
        let kept: Vec<Chat> = {
            let living = &self.living;
            self.book
                .options()
                .iter()
                .filter(|chat| living.iter().any(|option| option.id == chat.id))
                .cloned()
                .collect()
        };
        let mut book = Book::new();
        let mut refused = Vec::new();
        for chat in kept {
            // A child would be re-added here in Java (`CitizenData.java:1718-1721`),
            // and no class ever produces one (`genChildInteractions` is empty
            // everywhere).
            if let Err(refusal) = book.trigger(chat, true, Vec::new()) {
                refused.push(refusal);
            }
        }
        self.book = book;
        refused
    }
}

/// The two tables of the server, keyed by citizen id — Java's
/// `colony.getCitizenManager()` and `colony.getVisitorManager()`, as far as an
/// interaction needs them.
///
/// The two id spaces do not overlap: a visitor's id is handed out by
/// `nextVisitorID--` (`VisitorManager.java:65`, `:300`), so it is negative, and a
/// civilian's is positive. Java still asks the civilian manager first, and
/// [`Served::respond`] does the same — a save that gave a visitor a positive id
/// would be shadowed here exactly as it is there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Served {
    records: Vec<Record>,
}

impl Served {
    pub fn new() -> Served {
        Served {
            records: Vec::new(),
        }
    }

    /// Puts a book in the table, answering the one it replaced.
    ///
    /// Java's managers are maps and `put` replaces (`VisitorManager.java:147`), so a
    /// second book for one citizen is a replacement, not an error; the caller gets
    /// the old one back instead of losing it.
    pub fn install(&mut self, holder: Holder, id: i32, book: Book) -> Option<Book> {
        if let Some(at) = self
            .records
            .iter()
            .position(|record| record.holder == holder && record.id == id)
        {
            return Some(std::mem::replace(&mut self.records[at].book, book));
        }
        self.records.push(Record::new(id, holder, book));
        None
    }

    /// The civilian's record, if the civilian table has one.
    pub fn civilian(&self, id: i32) -> Option<&Record> {
        self.find(Holder::Civilian, id)
    }

    /// The visitor's record, if the visitor table has one.
    pub fn visitor(&self, id: i32) -> Option<&Record> {
        self.find(Holder::Visitor, id)
    }

    /// The record of this holder and id, mutably.
    pub fn record_mut(&mut self, holder: Holder, id: i32) -> Option<&mut Record> {
        self.records
            .iter_mut()
            .find(|record| record.holder == holder && record.id == id)
    }

    /// Takes a citizen out of whichever table held it, answering what it held.
    ///
    /// This is the whole of "no entry survives its target": Java drops the
    /// `CitizenData` and its `citizenChatOptions` map with it; the port drops the
    /// record, and [`Served::respond`] can no longer find the citizen.
    pub fn remove(&mut self, holder: Holder, id: i32) -> Option<Record> {
        let at = self
            .records
            .iter()
            .position(|record| record.holder == holder && record.id == id)?;
        Some(self.records.remove(at))
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    fn find(&self, holder: Holder, id: i32) -> Option<&Record> {
        self.records
            .iter()
            .find(|record| record.holder == holder && record.id == id)
    }

    fn book(&self, holder: Holder, id: i32) -> Option<&Book> {
        self.find(holder, id).map(|record| &record.book)
    }

    /// The resolution of one click — `InteractionResponse.onExecute`
    /// (`:89-102`) with the gate of `AbstractColonyServerMessage` (`:115-149`)
    /// around it, in the order Java runs them.
    ///
    /// `colony` is the answer of `IColonyManager.getColonyByDimension(colonyId,
    /// dimension)` (`:119`), which is the caller's lookup; the port still checks the
    /// id and the dimension against the colony it was handed, because a caller that
    /// looked up the wrong one is exactly the bug this chain exists to prevent.
    pub fn respond(
        &self,
        click: &InteractionResponse,
        colony: Option<&Colony>,
        player: u128,
    ) -> Result<Answer, Refusal> {
        let named = Refusal::NoColony {
            colony: click.colony_id,
            dimension: click.dimension.as_str().to_owned(),
            message: NO_COLONY_MESSAGE,
        };
        let Some(colony) = colony else {
            return Err(named);
        };
        if colony.id != click.colony_id || colony.dimension != click.dimension.as_str() {
            return Err(named);
        }
        // `:122-131` — the gate, then the refusal message.
        if let Err(reason) = colony.may(player, GATE) {
            return Err(Refusal::NoPermission {
                reason,
                message: DENY_MESSAGE,
            });
        }
        let holder = if colony.citizens.iter().any(|citizen| citizen.id == click.citizen_id) {
            Holder::Civilian
        } else if self.visitor(click.citizen_id).is_some() {
            Holder::Visitor
        } else {
            return Err(Refusal::NoCitizen {
                citizen: click.citizen_id,
            });
        };
        let id = to_text(&click.key);
        let Some(book) = self.book(holder, click.citizen_id) else {
            return Err(Refusal::NoOption {
                citizen: click.citizen_id,
                key: click.key.text.clone(),
            });
        };
        let Some(chat) = book.get(&id) else {
            return Err(Refusal::NoOption {
                citizen: click.citizen_id,
                key: click.key.text.clone(),
            });
        };
        let index =
            usize::try_from(click.response_id).map_err(|_| Refusal::NegativeAnswer {
                value: click.response_id,
            })?;
        let response = chat.answer(index).map_err(Refusal::Answer)?.clone();
        Ok(Answer {
            holder,
            citizen: click.citizen_id,
            index,
            response,
        })
    }
}

/// What a click resolved to, before any effect is applied.
///
/// The seven classes' `onServerResponseTriggered` bodies — cancel a request, consume
/// a recruit cost, advance a dialogue tree, snooze a standard answer — are **not**
/// here: they reach the request system, the visitor enlistment and the quest
/// manager, each of which is another module's business (`MANQUANT.md` §3).
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub holder: Holder,
    pub citizen: i32,
    /// The index that was clicked, already bounded.
    pub index: usize,
    /// The answer's text (`getPossibleResponses().get(index)`).
    pub response: Text,
}

/// Why a click did not resolve, named.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: Java's silent branches, its throw, and its two messages
pub enum Refusal {
    /// No colony for that dimension and id: `AbstractColonyServerMessage.java:119-121`,
    /// then `:145-148` sends `HUT_BLOCK_MISSING_COLONY` to the player.
    NoColony {
        colony: i32,
        dimension: String,
        message: &'static str,
    },
    /// The gate refused: `:122-131`, and the reason is the permission layer's own.
    NoPermission {
        reason: PermissionRefusal,
        message: &'static str,
    },
    /// Neither table has this id, and Java answers **nothing**
    /// (`InteractionResponse.java:98`).
    NoCitizen { citizen: i32 },
    /// The citizen exists and has no option under that key — `CitizenData.java:370`,
    /// also silent.
    NoOption { citizen: i32, key: String },
    /// A negative index, which the wire's `int` can carry and `List.get` throws on.
    NegativeAnswer { value: i32 },
    /// The index is past the end — `ServerCitizenInteraction.java:132`, the book's own
    /// refusal.
    Answer(BookRefusal),
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Self::NoColony { .. } => "interaction.refusal.no_colony",
            Self::NoPermission { .. } => "interaction.refusal.no_permission",
            Self::NoCitizen { .. } => "interaction.refusal.no_citizen",
            Self::NoOption { .. } => "interaction.refusal.no_option",
            Self::NegativeAnswer { .. } => "interaction.refusal.negative_answer",
            Self::Answer(_) => "interaction.refusal.answer",
        }
    }
}

/// The port's comparison of a wire key with a book id.
///
/// `InteractionResponse` carries `crate::network::common::Component`, whose
/// arguments are already flattened to strings; the book is keyed by `mod_api::Text`.
/// This rebuilds the text Java would have compared — a translatable key with literal
/// arguments, or a literal — so that `Text`'s own `PartialEq` does the work.
pub fn to_text(component: &Component) -> Text {
    if component.translatable {
        Text::translate(
            component.text.as_str(),
            component
                .arguments
                .iter()
                .map(|argument| Text::literal(argument.as_str()))
                .collect(),
        )
    } else {
        Text::literal(component.text.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::Dimension;
    use crate::colony::Citizen;
    use crate::network::Message;
    use crate::ui_window_05::interaction::ChatPriority;

    const DIM: &str = "minecraft:overworld";
    const OWNER: u128 = 42;
    const STRANGER: u128 = 7;

    fn colony() -> Colony {
        let mut colony = Colony::new(1, "Auberge", DIM, [0, 0, 0], OWNER);
        colony.citizens.push(Citizen::new(4, "Anselme"));
        colony
    }

    fn click(citizen: i32, key: &str, response_id: i32) -> InteractionResponse {
        InteractionResponse {
            colony_id: 1,
            dimension: Dimension::from(DIM),
            citizen_id: citizen,
            key: Component::translatable(key),
            response_id,
        }
    }

    fn answers(key: &str, labels: &[&str]) -> Chat {
        Chat::new(
            Text::translate(key, Vec::new()),
            true,
            ChatPriority::ChitChat,
            labels.iter().map(|label| Text::literal(*label)).collect(),
        )
    }

    fn served_with(citizen: i32, key: &str) -> Served {
        let mut served = Served::new();
        assert!(served
            .install(Holder::Civilian, citizen, {
                let mut book = Book::new();
                book.trigger(answers(key, &["okay", "later"]), true, Vec::new())
                    .expect("a fresh book takes its first option");
                book
            })
            .is_none());
        served
    }

    #[test]
    fn the_message_asks_for_manage_huts_and_names_the_two_messages() {
        // `InteractionResponse` extends the abstract base and overrides neither
        // `permissionNeeded` nor `ownerOnly` (`:60-69`), so its own `RULE` is the gate
        // this chain applies.
        assert_eq!(InteractionResponse::RULE, crate::network::Rule::ManageHuts);
        assert_eq!(GATE, Action::ManageHuts);
        assert_eq!(NO_COLONY_MESSAGE, "com.minecolonies.coremod.gui.nocolony");
        assert_eq!(
            DENY_MESSAGE,
            "com.minecolonies.coremod.item.permissionscepter.permission.deny"
        );
    }

    #[test]
    fn no_colony_at_that_dimension_and_id_is_the_message_the_player_gets() {
        let served = served_with(4, "ask");
        let refused = served.respond(&click(4, "ask", 0), None, OWNER);
        assert_eq!(
            refused,
            Err(Refusal::NoColony {
                colony: 1,
                dimension: DIM.to_owned(),
                message: NO_COLONY_MESSAGE
            })
        );
        // A colony that exists at another id or in another dimension is the same
        // refusal: `getColonyByDimension` answers `null` and `:147` sends the message.
        let mut elsewhere = colony();
        elsewhere.dimension = "minecraft:the_nether".to_owned();
        assert!(matches!(
            served.respond(&click(4, "ask", 0), Some(&elsewhere), OWNER),
            Err(Refusal::NoColony { .. })
        ));
        let mut other_id = colony();
        other_id.id = 2;
        assert!(matches!(
            served.respond(&click(4, "ask", 0), Some(&other_id), OWNER),
            Err(Refusal::NoColony { .. })
        ));
        assert_eq!(
            Refusal::NoColony { colony: 1, dimension: DIM.to_owned(), message: NO_COLONY_MESSAGE }.name(),
            "interaction.refusal.no_colony"
        );
    }

    #[test]
    fn a_player_without_manage_huts_is_refused_with_the_permission_message() {
        let served = served_with(4, "ask");
        let colony = colony();
        let refused = served.respond(&click(4, "ask", 0), Some(&colony), STRANGER);
        match refused {
            Err(Refusal::NoPermission { reason, message }) => {
                assert_eq!(message, DENY_MESSAGE);
                assert!(matches!(
                    reason,
                    PermissionRefusal::LacksAction { action: Action::ManageHuts, .. }
                ));
            }
            other => panic!("expected a permission refusal, got {other:?}"),
        }
        // The founder passes the same gate and reaches the option.
        assert!(served.respond(&click(4, "ask", 0), Some(&colony), OWNER).is_ok());
    }

    #[test]
    fn a_citizen_in_neither_table_is_silent_in_java_and_named_here() {
        let served = served_with(4, "ask");
        let colony = colony();
        // Id 9 is neither a civilian of the colony nor in the visitor table.
        assert_eq!(
            served.respond(&click(9, "ask", 0), Some(&colony), OWNER),
            Err(Refusal::NoCitizen { citizen: 9 })
        );
        // A civilian the colony knows but whose book has no such key: the other silent
        // branch (`CitizenData.java:370`).
        assert_eq!(
            served.respond(&click(4, "other", 0), Some(&colony), OWNER),
            Err(Refusal::NoOption {
                citizen: 4,
                key: "other".to_owned()
            })
        );
    }

    #[test]
    fn a_visitor_answers_when_no_civilian_has_that_id() {
        // `nextVisitorID--` (`VisitorManager.java:300`): a visitor id is negative.
        let visitor = -1;
        let mut served = Served::new();
        let mut book = Book::new();
        book.trigger(answers("recruit?", &["recruit", "notnow"]), true, Vec::new())
            .expect("fresh book");
        assert!(served.install(Holder::Visitor, visitor, book).is_none());

        let mut colony = colony();
        colony.citizens.push(Citizen::new(5, "un autre"));
        let answer = served
            .respond(&click(visitor, "recruit?", 1), Some(&colony), OWNER)
            .expect("the visitor answers");
        assert_eq!(answer.holder, Holder::Visitor);
        assert_eq!(answer.index, 1);
        assert_eq!(answer.response, Text::literal("notnow"));
        assert_eq!(Holder::Visitor.name(), "interaction.holder.visitor");
    }

    #[test]
    fn the_civilian_table_is_asked_first_and_shadows_a_visitor() {
        // `InteractionResponse.java:92-96`: `getCivilian(id)`, and only if that is
        // `null` `getVisitor(id)`. Two tables, one id, one winner.
        let mut served = Served::new();
        let mut civilian_book = Book::new();
        civilian_book
            .trigger(answers("civil", &["okay"]), true, Vec::new())
            .expect("fresh book");
        let mut visitor_book = Book::new();
        visitor_book
            .trigger(answers("visitor", &["okay"]), true, Vec::new())
            .expect("fresh book");
        assert!(served.install(Holder::Civilian, 4, civilian_book).is_none());
        assert!(served.install(Holder::Visitor, 4, visitor_book).is_none());

        let colony = colony();
        let answer = served
            .respond(&click(4, "civil", 0), Some(&colony), OWNER)
            .expect("the civilian's book answered");
        assert_eq!(answer.holder, Holder::Civilian);
        assert!(matches!(
            served.respond(&click(4, "visitor", 0), Some(&colony), OWNER),
            Err(Refusal::NoOption { .. })
        ));
    }

    #[test]
    fn priority_decides_no_answer_only_the_window_order() {
        // A `BLOCKING` option and a `CHITCHAT` one in one book: the click names its key,
        // so the quiet one answers (`CitizenData.java:370` is a `containsKey`).
        let mut served = Served::new();
        let mut book = Book::new();
        let loud = Chat::new(
            Text::translate("loud", Vec::new()),
            true,
            ChatPriority::Blocking,
            vec![Text::literal("okay")],
        );
        let quiet = Chat::new(
            Text::translate("quiet", Vec::new()),
            true,
            ChatPriority::ChitChat,
            vec![Text::literal("okay")],
        );
        book.trigger(loud, true, Vec::new()).expect("fresh book");
        book.trigger(quiet, true, Vec::new()).expect("second option");
        assert_eq!(book.ordered()[0].priority, ChatPriority::Blocking, "the window shows the loud one first");
        assert!(served.install(Holder::Civilian, 4, book).is_none());

        let colony = colony();
        let answer = served
            .respond(&click(4, "quiet", 0), Some(&colony), OWNER)
            .expect("the quiet option answers");
        assert_eq!(answer.response, Text::literal("okay"));
    }

    #[test]
    fn a_quest_option_is_keyed_by_its_quest_id_and_not_by_its_dialogue() {
        // `QuestDialogueInteraction.getId()` is `Component.literal(questId.toString())`
        // (`:171-175`) and its client path sends exactly that (`:145`), while its
        // `getInquiry()` is the dialogue line (`:183-187`). The two are different keys.
        let quest_id = "minecolonies:supplies";
        let mut served = Served::new();
        let mut book = Book::new();
        book.trigger(
            Chat::new(
                Text::literal(quest_id),
                true,
                ChatPriority::ChitChat,
                vec![Text::literal("yes"), Text::literal("no")],
            ),
            true,
            Vec::new(),
        )
        .expect("fresh book");
        assert!(served.install(Holder::Civilian, 4, book).is_none());
        let colony = colony();

        let literal = InteractionResponse {
            colony_id: 1,
            dimension: Dimension::from(DIM),
            citizen_id: 4,
            key: Component::literal(quest_id),
            response_id: 0,
        };
        assert!(served.respond(&literal, Some(&colony), OWNER).is_ok());

        // The dialogue text is a translatable, and it is not a key of the book.
        assert_eq!(
            served.respond(&click(4, "com.minecolonies.quest.supplies.line1", 0), Some(&colony), OWNER),
            Err(Refusal::NoOption {
                citizen: 4,
                key: "com.minecolonies.quest.supplies.line1".to_owned()
            })
        );
    }

    #[test]
    fn an_answer_index_is_bounded_before_anything_is_applied() {
        let served = served_with(4, "ask");
        let colony = colony();
        // `ServerCitizenInteraction.java:132` is a `List.get` on an `int` off the wire.
        assert_eq!(
            served.respond(&click(4, "ask", -1), Some(&colony), OWNER),
            Err(Refusal::NegativeAnswer { value: -1 })
        );
        assert_eq!(
            served.respond(&click(4, "ask", 2), Some(&colony), OWNER),
            Err(Refusal::Answer(BookRefusal::NoSuchResponse {
                index: 2,
                offered: 2
            }))
        );
        assert_eq!(
            Refusal::NegativeAnswer { value: -1 }.name(),
            "interaction.refusal.negative_answer"
        );
    }

    #[test]
    fn a_second_book_for_one_citizen_replaces_the_first() {
        // Java's managers are maps: `put` replaces (`VisitorManager.java:147`). The
        // port hands the replaced book back instead of dropping it.
        let mut served = served_with(4, "first");
        let mut second = Book::new();
        second
            .trigger(answers("second", &["okay"]), true, Vec::new())
            .expect("fresh book");
        let replaced = served.install(Holder::Civilian, 4, second).expect("a book was replaced");
        assert_eq!(replaced.len(), 1);
        assert!(replaced.get(&Text::translate("first", Vec::new())).is_some());
        assert_eq!(served.len(), 1, "still one citizen, not two");
        assert_eq!(served.civilian(4).expect("the new book").book.len(), 1);
    }

    #[test]
    fn nothing_survives_the_citizen_it_belongs_to() {
        let mut served = served_with(4, "ask");
        let mut colony = colony();
        assert!(served.respond(&click(4, "ask", 0), Some(&colony), OWNER).is_ok());

        let record = served.remove(Holder::Civilian, 4).expect("the record was there");
        assert_eq!(record.id, 4);
        assert_eq!(record.book.len(), 1, "the book left with it");
        assert!(served.is_empty());

        // The citizen is still in the colony, so the id resolves and the option does
        // not: Java's other silent branch (`CitizenData.java:370`).
        assert_eq!(
            served.respond(&click(4, "ask", 0), Some(&colony), OWNER),
            Err(Refusal::NoOption {
                citizen: 4,
                key: "ask".to_owned()
            })
        );
        // Then the colony drops the citizen, and the same click is `NoCitizen`.
        colony.citizens.retain(|citizen| citizen.id != 4);
        assert_eq!(
            served.respond(&click(4, "ask", 0), Some(&colony), OWNER),
            Err(Refusal::NoCitizen { citizen: 4 })
        );
        // And a second removal of the record finds nothing.
        assert!(served.remove(Holder::Civilian, 4).is_none());
    }

    #[test]
    fn the_tick_removes_an_option_whose_validator_is_not_registered() {
        // `loadValidator` installs the map's answer, which is `null` for an unknown id
        // (`ServerCitizenInteraction.java:216`); `isValid` then answers false (`:106`),
        // and `tick` drops the option (`:1679`).
        let mut served = served_with(4, "ask");
        let record = served.record_mut(Holder::Civilian, 4).expect("the record");
        record
            .living
            .push(Living::new(Text::translate("ask", Vec::new()), TypeKey::Standard, Some("gone".to_owned())));
        let sweep = record.sweep(|living| living.verdict(None));
        assert_eq!(sweep.removed.len(), 1);
        assert_eq!(sweep.removed[0].1, Verdict::Invalid);
        assert_eq!(sweep.dirty_delay, Some(DIRTY_DELAY), "`markDirty(20 * 10)` at `:1696`");
        // The book was rebuilt: the removed option is no longer offered.
        assert!(record.book.is_empty());
        assert!(record.living.is_empty());
        assert!(sweep.refused.is_empty());
        assert_eq!(DIRTY_DELAY, 200);
    }

    #[test]
    fn the_tick_keeps_a_validated_option_and_a_parented_one_and_removes_a_throw() {
        let mut record = Record::new(4, Holder::Civilian, Book::new());
        let validated = Living::new(Text::translate("valid", Vec::new()), TypeKey::Standard, Some("v".to_owned()));
        let mut parented = Living::new(Text::translate("parented", Vec::new()), TypeKey::Standard, None);
        parented.parents.push(String::new());
        let broken = Living::new(Text::translate("broken", Vec::new()), TypeKey::Quest, None);
        record.living = vec![validated.clone(), parented.clone(), broken.clone()];

        // `isValid` answers come from the caller: true, none-but-a-parent, and a throw.
        let sweep = record.sweep(|living| {
            if living.id == broken.id {
                Verdict::Panicked
            } else if living.id == parented.id {
                living.verdict(None)
            } else {
                living.verdict(Some(true))
            }
        });
        assert_eq!(sweep.removed, vec![(broken, Verdict::Panicked)]);
        assert_eq!(record.living, vec![validated, parented]);
        assert_eq!(record.book.len(), 0, "the book never held those ids");
        // An option without a validator but with a parent survives: `:106`'s first
        // branch, which nothing in the mod can fill (`addParent` has no caller).
        assert_eq!(record.living[1].parents.len(), 1);
    }

    #[test]
    fn a_sweep_that_removes_nothing_does_not_mark_the_colony_dirty() {
        // `:1694-1697`: `markDirty` is inside `if (!toRemove.isEmpty())`.
        let mut record = Record::new(4, Holder::Civilian, Book::new());
        record.living.push(Living::new(Text::translate("ask", Vec::new()), TypeKey::Standard, None));
        let sweep = record.sweep(|living| living.verdict(Some(true)));
        assert!(sweep.is_empty());
        assert_eq!(sweep.dirty_delay, None);
        assert_eq!(record.living.len(), 1);
    }

    #[test]
    fn the_unlink_loop_of_the_tick_cannot_fire() {
        // `:1697-1700` re-reads each removed option's answers and removes the parent
        // from whatever `getResponseResult` names. Every one of the seven classes maps
        // each answer to `null` (`:78-82`), so nothing is ever named — the port keeps
        // that as a fact instead of a loop.
        use crate::colony_modules::interaction::Registry as EntryRegistry;
        let entries = EntryRegistry::declared();
        let mut checked = 0;
        for key in TypeKey::ALL {
            let entry = entries.lookup(*key).expect("seven entries are registered");
            let mut labels: Vec<&str> = entry.possible_responses().to_vec();
            if labels.is_empty() {
                // The five classes that fill their map in a constructor: the registry
                // does not know their labels, and neither does it know a next inquiry.
                labels = vec!["com.minecolonies.coremod.gui.chat.okay"];
            }
            for label in labels {
                assert_eq!(entry.next_inquiry(label), None, "{key:?} / {label}");
                checked += 1;
            }
        }
        assert!(checked >= 7, "the four standard answers were all read");
    }
}
