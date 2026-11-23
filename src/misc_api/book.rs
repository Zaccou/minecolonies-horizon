//! Who answers an interaction, in which order, and when a snoozed option comes back.
//!
//! Java reference: `core/colony/CitizenDataView.java:378-379` (the sort),
//! `:464-520` (the three gates), `core/colony/CitizenData.java:367-375`
//! (`onResponseTriggered`), `:1713-1724` (`triggerInteraction`),
//! `core/colony/interactionhandling/ServerCitizenInteraction.java:98-161` (the
//! visibility tick and the four standard answers with their delays) and
//! `api/colony/interactionhandling/AbstractInteractionResponseHandler.java:135`
//! (the priority read back from an index).
//!
//! **The registry half of `interactionhandling/` is not here.** The seven kinds, the
//! bare-path `handlertype` and the unknown-kind fallback are
//! `manager_03::interaction` and `colony_modules::interaction` — two ports of one
//! 49-line class already. What neither of them carries is the *order* and the
//! *clock*, which is the whole of this file.
//!
//! **The order is descending priority and nothing else.** Java sorts a copy of the
//! option list with `Comparator.comparingInt(e -> -e.getPriority().getPriority())`
//! (`CitizenDataView.java:379`); `List.sort` is stable, so two options of equal
//! priority keep the order they were read in. That order is **not** a rule of the
//! mod: the client map is a `LinkedHashMap` (`:120`) filled from the network list,
//! and that list comes from the server's `HashMap` (`CitizenData.java:236`), whose
//! iteration order is unspecified. So ties are unordered in Java, and the port says
//! which order it picks — its own, insertion order — instead of pretending Java has
//! one.
//!
//! **The three gates are three thresholds, not three states.** `hasBlockingInteractions`
//! is `>= IMPORTANT` (`:474`), `hasVisibleStatus` is `>= CHITCHAT` (`:498`) and
//! `hasPendingInteractions` is *any primary* (`:516`), and each answers `false` on
//! an empty list before reading a priority (`:467-470`, `:491-494`, `:509-512`).
//! `render::above::above` takes the two priority answers as booleans
//! (`above.rs:123-144`) — this is the code that computes them.
//!
//! **A click is an index into a list, and Java does not bound it.**
//! `ServerCitizenInteraction.onServerResponseTriggered` does
//! `getPossibleResponses().get(responseId)` (`:132`) on an `int` that arrived over
//! the network, and a `List.get` out of range throws. [`Chat::answer`] refuses by
//! name instead, carrying the index and how many were offered.
//!
//! **All four standard answers put the option away, for three different durations.**
//! `tryHandleIgnoreResponse` (`:141-161`), on the *translation key*
//! of the answer — never on its text: ignore is six hours, remind me later one hour,
//! okay and skip five minutes. A literal answer matches nothing, exactly as in Java
//! (only `TranslatableContents` is inspected, `:143`).

use mod_api::Text;
use mod_api::text::TextContent;

use crate::ui_window_05::interaction::ChatPriority;

use super::Refusal;

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`).
pub const TICKS_SECOND: i32 = 20;

/// `StandardInteraction.INTERACTION_R_OKAY` (`:22`).
pub const KEY_OKAY: &str = "com.minecolonies.coremod.gui.chat.okay";
/// `INTERACTION_R_IGNORE` (`:23`).
pub const KEY_IGNORE: &str = "com.minecolonies.coremod.gui.chat.ignore";
/// `INTERACTION_R_REMIND` (`:24`).
pub const KEY_REMIND: &str = "com.minecolonies.coremod.gui.chat.remindmelater";
/// `INTERACTION_R_SKIP` (`:25`).
pub const KEY_SKIP: &str = "com.minecolonies.coremod.gui.chat.skipchitchat";

/// Six hours, from `displayAtWorldTick = gameTime + TICKS_SECOND * 60 * 60 * 6`
/// (`ServerCitizenInteraction.java:147-149`).
pub const IGNORE_DELAY: i32 = TICKS_SECOND * 60 * 60 * 6;

/// One hour (`:152-154`).
pub const REMIND_DELAY: i32 = TICKS_SECOND * 60 * 60;

/// Five minutes (`:156-159`), for both "okay" and "skip".
pub const ACK_DELAY: i32 = TICKS_SECOND * 60 * 5;

/// The translation key of a component, or `None` for anything that is not a
/// translation — `tryHandleIgnoreResponse`'s `instanceof TranslatableContents`
/// (`:143`).
fn key_of(label: &Text) -> Option<&str> {
    match &label.content {
        TextContent::Translatable { key, .. } => Some(key.as_str()),
        _ => None,
    }
}

/// One option in a citizen's chat list.
///
/// `id` is the option's **identity**, not its text: `ServerCitizenInteraction.getId`
/// answers `getInquiry()` (`:219-223`), and the book is keyed by it
/// (`CitizenData.java:370`, `:1715`). Two inquiries with the same key but different
/// arguments are therefore two options, which is Java's `Component.equals` too.
#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    /// `getId()`.
    pub id: Text,
    /// `isPrimary()` — `hasPendingInteractions` asks only this (`CitizenDataView.java:516`).
    pub primary: bool,
    /// `getPriority()`.
    pub priority: ChatPriority,
    /// `getPossibleResponses()`, in insertion order
    /// (`AbstractInteractionResponseHandler.java:34`, `:92-95`).
    pub responses: Vec<Text>,
    /// `displayAtWorldTick` (`ServerCitizenInteraction.java:46`): `0` means now.
    display_at: i32,
}

impl Chat {
    /// An option that is visible now.
    pub fn new(id: Text, primary: bool, priority: ChatPriority, responses: Vec<Text>) -> Chat {
        Chat {
            id,
            primary,
            priority,
            responses,
            display_at: 0,
        }
    }

    /// When this option is allowed to be shown again; `0` is "always".
    pub fn display_at(&self) -> i32 {
        self.display_at
    }

    /// Whether the option may be shown at `now` — `isVisible`
    /// (`ServerCitizenInteraction.java:98-101`): `displayAtWorldTick == 0 ||
    /// displayAtWorldTick < gameTime`, a strict `<`, so the option comes back on the
    /// tick **after** the one it was given.
    pub fn visible_at(&self, now: i32) -> bool {
        self.display_at == 0 || self.display_at < now
    }

    /// The answer at `index` — `getPossibleResponses().get(responseId)`
    /// (`:132`), which throws in Java and refuses here.
    ///
    /// `usize` cannot be negative, so the `-1` a hand-written network packet could
    /// carry is refused where the caller converts it, not here.
    pub fn answer(&self, index: usize) -> Result<&Text, Refusal> {
        self.responses.get(index).ok_or(Refusal::NoSuchResponse {
            index,
            offered: self.responses.len(),
        })
    }

    /// How long the answer puts the option away for — `tryHandleIgnoreResponse`
    /// (`:141-161`), by translation key. `None` means the answer changes nothing,
    /// which is Java's behaviour for a label it does not know.
    pub fn delay_of(label: &Text) -> Option<i32> {
        match key_of(label)? {
            KEY_IGNORE => Some(IGNORE_DELAY),
            KEY_REMIND => Some(REMIND_DELAY),
            KEY_OKAY | KEY_SKIP => Some(ACK_DELAY),
            _ => None,
        }
    }

    /// Answer `label` at `now`: the tick the option comes back, or `None` when the
    /// answer changed nothing.
    ///
    /// Java writes `(int) (gameTime + delay)` (`:148`, `:158`); the tick addition is
    /// saturating here so a save at the end of the `int` range cannot wrap the option
    /// to the past.
    pub fn snooze(&mut self, label: &Text, now: i32) -> Option<i32> {
        let delay = Chat::delay_of(label)?;
        self.display_at = now.saturating_add(delay);
        Some(self.display_at)
    }
}

/// A citizen's chat options, in the order they were added — the port's
/// `citizenChatOptions` (`CitizenData.java:236`), kept ordered because the Java
/// `HashMap` has no order to keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    options: Vec<Chat>,
}

impl Book {
    /// An empty book.
    pub fn new() -> Book {
        Book { options: Vec::new() }
    }

    /// How many options it holds.
    pub fn len(&self) -> usize {
        self.options.len()
    }

    /// Whether it holds none — the state every gate reads first.
    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
    }

    /// The options, in insertion order.
    pub fn options(&self) -> &[Chat] {
        &self.options
    }

    /// The option with this id, if there is one. `citizenChatOptions.get(key)`.
    pub fn get(&self, id: &Text) -> Option<&Chat> {
        self.options.iter().find(|chat| &chat.id == id)
    }

    /// The option with this id, mutably — what a response needs in order to snooze.
    pub fn get_mut(&mut self, id: &Text) -> Option<&mut Chat> {
        self.options.iter_mut().find(|chat| &chat.id == id)
    }

    /// Add an option — `triggerInteraction` (`CitizenData.java:1713-1724`).
    ///
    /// Java's condition is `handler.isValid(this) && !citizenChatOptions.containsKey(
    /// handler.getId())`, and both failures are silent: an invalid option is dropped,
    /// an option already in the book is ignored. Each is a [`Refusal`] here, because
    /// "the citizen never said it" and "the citizen can never say it twice" are two
    /// different bugs in a colony log.
    ///
    /// **The children do not obey either rule.** Java `put`s each of them
    /// (`:1718-1721`) without asking whether it is valid, and a `put` on a key
    /// already there **replaces** the option — so a child can overwrite its own
    /// parent's neighbour. That is kept: a child is a continuation of the
    /// interaction being added, not a new claim on the book.
    pub fn trigger(&mut self, chat: Chat, valid: bool, children: Vec<Chat>) -> Result<(), Refusal> {
        if !valid {
            return Err(Refusal::NotValid);
        }
        if self.get(&chat.id).is_some() {
            return Err(Refusal::AlreadyAsked);
        }
        self.options.push(chat);
        for child in children {
            match self.options.iter().position(|known| known.id == child.id) {
                Some(at) => self.options[at] = child,
                None => self.options.push(child),
            }
        }
        Ok(())
    }

    /// The options the window shows, loudest first — `sortedInteractions`
    /// (`CitizenDataView.java:378-379`).
    ///
    /// Descending priority, and `sort_by` is stable, so equal priorities keep
    /// insertion order. See the module doc for why that tie order is the port's
    /// and not Java's.
    pub fn ordered(&self) -> Vec<&Chat> {
        let mut ordered: Vec<&Chat> = self.options.iter().collect();
        ordered.sort_by(|left, right| right.priority.cmp(&left.priority));
        ordered
    }

    /// `hasBlockingInteractions` (`:464-481`): at least one option at or above
    /// `IMPORTANT`.
    pub fn has_blocking(&self) -> bool {
        self.at_least(ChatPriority::Important)
    }

    /// `hasVisibleStatus` (`:483-504`): at least one option at or above `CHITCHAT`,
    /// so a `HIDDEN` one is not a status.
    pub fn has_visible_status(&self) -> bool {
        self.at_least(ChatPriority::ChitChat)
    }

    /// `hasPendingInteractions` (`:506-520`): at least one **primary** option, at any
    /// priority and whether or not it is due — Java reads `isPrimary()` and nothing
    /// else.
    pub fn has_pending(&self) -> bool {
        self.options.iter().any(|chat| chat.primary)
    }

    fn at_least(&self, floor: ChatPriority) -> bool {
        self.options.iter().any(|chat| chat.priority >= floor)
    }
}

/// The priority a saved index names — `ChatPriority.values()[compound.getInt(
/// TAG_PRIORITY)]` (`AbstractInteractionResponseHandler.java:135`), which throws
/// `ArrayIndexOutOfBoundsException` for anything outside `0..5` and builds an
/// option with **no** priority.
pub fn priority_at(index: i32) -> Result<ChatPriority, Refusal> {
    if index < 0 {
        return Err(Refusal::PriorityIndex { index });
    }
    ChatPriority::ALL
        .get(index as usize)
        .copied()
        .ok_or(Refusal::PriorityIndex { index })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(key: &str) -> Text {
        Text::translate(key, Vec::new())
    }

    fn okay() -> Text {
        Text::translate(KEY_OKAY, Vec::new())
    }

    fn standard() -> Vec<Text> {
        [
            KEY_OKAY, KEY_IGNORE, KEY_REMIND, KEY_SKIP,
        ]
        .into_iter()
        .map(|key| Text::translate(key, Vec::new()))
        .collect()
    }

    fn chat(key: &str, priority: ChatPriority) -> Chat {
        Chat::new(asked(key), true, priority, standard())
    }

    #[test]
    fn the_order_is_descending_priority_and_insertion_for_a_tie() {
        // `CitizenDataView.java:378-379` — loudest first.
        let mut book = Book::new();
        book.trigger(chat("chitchat", ChatPriority::ChitChat), true, Vec::new())
            .expect("valid and new");
        book.trigger(chat("blocking", ChatPriority::Blocking), true, Vec::new())
            .expect("valid and new");
        book.trigger(chat("pending", ChatPriority::Pending), true, Vec::new())
            .expect("valid and new");
        book.trigger(chat("hidden", ChatPriority::Hidden), true, Vec::new())
            .expect("valid and new");
        let order: Vec<ChatPriority> = book.ordered().iter().map(|chat| chat.priority).collect();
        assert_eq!(
            order,
            vec![
                ChatPriority::Blocking,
                ChatPriority::Pending,
                ChatPriority::ChitChat,
                ChatPriority::Hidden
            ]
        );
        // The book itself is untouched: `ordered` sorts a copy, as Java does.
        assert_eq!(book.options()[0].priority, ChatPriority::ChitChat);

        // Two of the same priority keep the order they were added in.
        let mut tied = Book::new();
        let first = Text::translate("a", Vec::new());
        let second = Text::translate("b", Vec::new());
        tied.trigger(Chat::new(first.clone(), true, ChatPriority::Pending, Vec::new()), true, Vec::new())
            .expect("valid");
        tied.trigger(Chat::new(second.clone(), true, ChatPriority::Pending, Vec::new()), true, Vec::new())
            .expect("valid");
        assert_eq!(
            tied.ordered().iter().map(|chat| chat.id.clone()).collect::<Vec<Text>>(),
            vec![first, second]
        );
    }

    #[test]
    fn the_three_gates_are_three_thresholds_and_an_empty_book_fails_all_of_them() {
        // `:467-470`, `:491-494`, `:509-512` — the empty answer comes before any read.
        let empty = Book::new();
        assert!(!empty.has_blocking());
        assert!(!empty.has_visible_status());
        assert!(!empty.has_pending());

        let mut hidden_chitchat = Book::new();
        hidden_chitchat
            .trigger(chat("hidden", ChatPriority::Hidden), true, Vec::new())
            .expect("valid");
        assert!(!hidden_chitchat.has_blocking(), "HIDDEN is below IMPORTANT");
        assert!(!hidden_chitchat.has_visible_status(), "HIDDEN is below CHITCHAT");
        assert!(hidden_chitchat.has_pending(), "primary, whatever the priority");
    }

    #[test]
    fn blocking_and_visible_status_sit_on_their_two_java_thresholds() {
        // `:474` is `>= IMPORTANT`, `:498` is `>= CHITCHAT`.
        for (priority, blocking, visible) in [
            (ChatPriority::Hidden, false, false),
            (ChatPriority::ChitChat, false, true),
            (ChatPriority::Pending, false, true),
            (ChatPriority::Important, true, true),
            (ChatPriority::Blocking, true, true),
        ] {
            let mut book = Book::new();
            book.trigger(chat("one", priority), true, Vec::new())
                .expect("valid");
            assert_eq!(book.has_blocking(), blocking, "{priority:?}");
            assert_eq!(book.has_visible_status(), visible, "{priority:?}");
        }
    }

    #[test]
    fn an_invalid_option_is_refused_named_and_an_answered_one_cannot_ask_again() {
        // `CitizenData.java:1715` — `isValid` false is a silent drop in Java.
        let mut book = Book::new();
        assert_eq!(
            book.trigger(chat("sick", ChatPriority::Blocking), false, Vec::new()),
            Err(Refusal::NotValid)
        );
        assert!(book.is_empty(), "a refused option leaves nothing behind");

        book.trigger(chat("sick", ChatPriority::Blocking), true, Vec::new())
            .expect("valid");
        assert_eq!(
            book.trigger(chat("sick", ChatPriority::Blocking), true, Vec::new()),
            Err(Refusal::AlreadyAsked),
            "the same inquiry is the same option"
        );
        assert_eq!(book.len(), 1);
        // The id is the inquiry *with its arguments*, as `Component.equals` compares.
        let with_argument =
            Text::translate("sick", vec![Text::literal("Ada")]);
        book.trigger(Chat::new(with_argument, true, ChatPriority::Blocking, Vec::new()), true, Vec::new())
            .expect("a different component is a different option");
        assert_eq!(book.len(), 2);
    }

    #[test]
    fn a_child_is_added_without_being_validated_and_replaces_an_option_of_the_same_id() {
        // `:1718-1721` — `put` for each child, no `isValid`, no `containsKey`.
        let mut book = Book::new();
        let parent = chat("parent", ChatPriority::Pending);
        let sibling = chat("sibling", ChatPriority::Pending);
        let mut child = chat("child", ChatPriority::Blocking);
        child.responses.clear();
        book.trigger(parent, true, vec![sibling, child]).expect("valid");
        assert_eq!(book.len(), 3);
        assert_eq!(
            book.get(&asked("child")).map(|chat| chat.responses.len()),
            Some(0),
            "the child is the one that was passed, not a copy of its parent"
        );

        // A second trigger whose child has a known id replaces that option.
        let mut replacement = chat("sibling", ChatPriority::Blocking);
        replacement.responses.clear();
        book.trigger(chat("other", ChatPriority::ChitChat), true, vec![replacement])
            .expect("valid");
        assert_eq!(book.len(), 4, "replaced, not added");
        assert_eq!(
            book.get(&asked("sibling")).map(|chat| chat.priority),
            Some(ChatPriority::Blocking),
            "the later child won the key"
        );
    }

    #[test]
    fn an_answer_is_an_index_into_the_list_and_java_bounds_it_with_a_throw() {
        // `ServerCitizenInteraction.java:132`.
        let option = chat("one", ChatPriority::Pending);
        assert_eq!(option.answer(0), Ok(&Text::translate(KEY_OKAY, Vec::new())));
        assert_eq!(option.answer(3), Ok(&Text::translate(KEY_SKIP, Vec::new())));
        assert_eq!(
            option.answer(4),
            Err(Refusal::NoSuchResponse { index: 4, offered: 4 })
        );
        assert_eq!(
            Refusal::NoSuchResponse { index: 4, offered: 4 }.name(),
            "misc_api.refusal.response"
        );
        // An option with no response at all refuses index 0.
        let silent = Chat::new(asked("silent"), true, ChatPriority::Pending, Vec::new());
        assert_eq!(
            silent.answer(0),
            Err(Refusal::NoSuchResponse { index: 0, offered: 0 })
        );
    }

    #[test]
    fn the_four_standard_answers_snooze_for_six_hours_one_hour_and_five_minutes() {
        // `ServerCitizenInteraction.java:147-159`, in ticks of 20.
        assert_eq!(IGNORE_DELAY, 432_000);
        assert_eq!(REMIND_DELAY, 72_000);
        assert_eq!(ACK_DELAY, 6_000);
        assert_eq!(Chat::delay_of(&Text::translate(KEY_IGNORE, Vec::new())), Some(IGNORE_DELAY));
        assert_eq!(Chat::delay_of(&Text::translate(KEY_REMIND, Vec::new())), Some(REMIND_DELAY));
        assert_eq!(Chat::delay_of(&okay()), Some(ACK_DELAY));
        assert_eq!(Chat::delay_of(&Text::translate(KEY_SKIP, Vec::new())), Some(ACK_DELAY));
        // A label Java does not know changes nothing.
        assert_eq!(Chat::delay_of(&Text::translate("com.minecolonies.coremod.gui.chat.unknown", Vec::new())), None);
        // A *literal* answer is never inspected: `:143` casts to `TranslatableContents`.
        assert_eq!(Chat::delay_of(&Text::literal(KEY_IGNORE)), None);
    }

    #[test]
    fn snoozing_writes_the_tick_it_comes_back_and_a_strict_less_than_governs_it() {
        let mut option = chat("one", ChatPriority::Pending);
        assert!(option.visible_at(0), "displayAtWorldTick == 0 means now");
        assert_eq!(option.snooze(&okay(), 1_000), Some(7_000));
        assert_eq!(option.display_at(), 7_000);
        // `:100` is `< gameTime`, so the option is hidden up to and including its tick.
        assert!(!option.visible_at(6_999));
        assert!(!option.visible_at(7_000));
        assert!(option.visible_at(7_001));

        // An unknown label leaves the tick alone.
        let mut untouched = chat("two", ChatPriority::Pending);
        assert_eq!(untouched.snooze(&Text::literal("ok"), 10), None);
        assert_eq!(untouched.display_at(), 0);
        assert!(untouched.visible_at(0));

        // The addition saturates instead of wrapping a save near `i32::MAX`.
        let mut far = chat("three", ChatPriority::Pending);
        assert_eq!(far.snooze(&okay(), i32::MAX - 1), Some(i32::MAX));
    }

    #[test]
    fn a_saved_priority_is_an_index_into_the_five_value_enum() {
        // `AbstractInteractionResponseHandler.java:117` writes `getPriority()`,
        // which is the ordinal (`ChatPriority.java:20-23`); `:135` reads it back
        // with `values()[i]`.
        for (index, expected) in ChatPriority::ALL.iter().enumerate() {
            assert_eq!(priority_at(index as i32), Ok(*expected));
            assert_eq!(expected.rank(), index as i32, "the ordinal and the rank agree");
        }
        assert_eq!(
            priority_of(ChatPriority::Blocking),
            4,
            "BLOCKING is written as 4"
        );
        assert_eq!(priority_at(5), Err(Refusal::PriorityIndex { index: 5 }));
        assert_eq!(priority_at(-1), Err(Refusal::PriorityIndex { index: -1 }));
        assert_eq!(
            Refusal::PriorityIndex { index: 5 }.name(),
            "misc_api.refusal.priority"
        );
    }

    /// The writing side of the same number, kept next to the reading side so the
    /// pair cannot drift.
    fn priority_of(priority: ChatPriority) -> i32 {
        priority.rank()
    }

    #[test]
    fn the_book_finds_an_option_by_id_and_by_id_only() {
        let mut book = Book::new();
        let id = asked("one");
        book.trigger(Chat::new(id.clone(), true, ChatPriority::Pending, Vec::new()), true, Vec::new())
            .expect("valid");
        assert!(book.get(&id).is_some());
        assert!(book.get(&asked("two")).is_none());
        // The mutable find is what a response uses to snooze the option it answered.
        let answered = book
            .get_mut(&id)
            .expect("just added")
            .snooze(&okay(), 100)
            .expect("okay snoozes");
        assert_eq!(answered, 6_100);
        assert_eq!(book.get(&id).map(Chat::display_at), Some(6_100));
    }
}
