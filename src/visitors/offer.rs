//! What the guest asks, what he shows, and which of the three answers does what.
//!
//! Java reference: `core/colony/interactionhandling/RecruitmentInteraction.java`
//! — the answer list (`:62-70`), the client half (`:131-150`) and the server half
//! (`:152-212`).
//!
//! **One dialogue, three answers, and two different worlds reading it.** The
//! inquiry is a chat line carrying the story key (`TavernBuildingModule.java:184-187`,
//! or the datapack's own key at `CustomVisitorListener.java:250-253`), and the
//! answers are, in this order (`:62-65`):
//!
//! | # | Answer | Key |
//! | ---: | --- | --- |
//! | 0 | show me your skills | `com.minecolonies.coremod.gui.chat.showstats` (`:63`) |
//! | 1 | I will take you | `com.minecolonies.coremod.gui.chat.recruit` (`:59`) |
//! | 2 | not now | `com.minecolonies.coremod.gui.chat.notnow` (`:65`) |
//!
//! Only answer 1 is this class's business. Every other one falls through to
//! `super` in both halves (`:142`, `:156`), and the port says so with
//! [`ClientStep::Forward`] and [`ServerStep::Other`] rather than pretending it
//! handled them.
//!
//! **The client checks the purse, the server checks the purse *and* the beds, and
//! they do not use the same number.**
//!
//! - the client compares the citizen count against `colony.getCitizenCountLimit()`
//!   (`:113`), which is `ColonyView.getCitizenCountLimit()` =
//!   `citizenCountWithEmptyGuardTowers` (`ColonyView.java:593-596`) — a capacity
//!   that **includes the guard towers nobody has staffed**;
//! - the server compares it against `getPotentialMaxCitizens()` (`:159`), which is
//!   `max(1, min(potentialMax, research, config))` (`CitizenManager.java:509-512`)
//!   — another total, computed by another manager.
//!
//! So the window can print "no room" for a colony the server would accept, and can
//! print the price for a colony the server will refuse. [`Space`] carries both
//! numbers because the port refuses to fold two measures into one.
//!
//! **Two silences, and one of them is a hole.**
//!
//! 1. The client **tells** the player when the purse is short
//!    (`WARNING_RECRUITMENT_INSUFFICIENT_ITEMS` = `…chat.notenoughitems`,
//!    `TranslationConstants.java:582`) and then sends nothing (`:144-149`).
//! 2. The server says **nothing at all** when the same test fails on its side:
//!    `attemptReduceStackInItemHandler` answers `false` at `:161-163`, the `if`
//!    does not run, there is no `else`, and the method returns before `:205`. A
//!    player whose inventory moved between the click and the packet gets silence.
//!    [`Refusal::ItemsUntaken`] names it; the refusal is the port's, not Java's.
//!
//! **The order on the server is space first** (`:159`), then the purse (`:161`): a
//! full colony costs the player nothing, and the player is told
//! (`WARNING_NO_COLONY_SPACE` = `…chat.nospace`, `TranslationConstants.java:638`).
//!
//! **What the guest offers is an item and a job level, not a menu.** The window
//! shows the price stack and its count (`:105`, `:115`) and, on the skills page,
//! the eleven skills the recruit level seeded (`TavernBuildingModule.java:205`).
//! Neither page exists in this crate — `MANQUANT.md` §1 — so what is here is the
//! **decision** each answer produces, which is what the server acts on.

/// The key of the first answer (`:63`).
pub const SHOW_STATS_KEY: &str = "com.minecolonies.coremod.gui.chat.showstats";
/// The key of the answer this file is about (`:59`).
pub const RECRUIT_KEY: &str = "com.minecolonies.coremod.gui.chat.recruit";
/// The key of the third answer (`:65`).
pub const NOT_NOW_KEY: &str = "com.minecolonies.coremod.gui.chat.notnow";
/// The label printed in place of the price when the colony is full (`:114`).
pub const NO_ROOM_KEY: &str = "com.minecolonies.coremod.gui.chat.nospacerecruit";
/// The label printed with the price (`:113`).
pub const COST_KEY: &str = "com.minecolonies.coremod.gui.chat.recruitcost";
/// The warning the **client** sends when the purse is short (`:146`).
pub const INSUFFICIENT_KEY: &str = "com.minecolonies.coremod.gui.chat.notenoughitems";
/// The warning the **server** sends when the colony has no room (`:209`).
pub const NO_SPACE_KEY: &str = "com.minecolonies.coremod.gui.chat.nospace";

/// The three answers, in the order `responses` declares them (`:62-65`).
///
/// The order **is** the contract: `getPossibleResponses().get(responseId)`
/// (`:135`, `:155`) resolves a button by its index, so a reordered list would make
/// "not now" recruit somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
// exhaustive: the three entries of `responses`, and nothing else
pub enum Answer {
    /// Index 0: the parent shows the citizen's skills page (`:63`).
    ShowStats,
    /// Index 1: the only one this module decides (`:59`).
    Recruit,
    /// Index 2: the parent closes the window (`:65`).
    NotNow,
}

impl Answer {
    /// The three, in Java's order.
    pub const ALL: &'static [Answer] = &[Answer::ShowStats, Answer::Recruit, Answer::NotNow];

    /// Its index in `responses` (`:62-65`).
    pub fn index(self) -> usize {
        match self {
            Self::ShowStats => 0,
            Self::Recruit => 1,
            Self::NotNow => 2,
        }
    }

    /// The answer a saved `responseId` names, or `None` outside `0..3`.
    pub fn from_index(index: usize) -> Option<Answer> {
        Self::ALL.get(index).copied()
    }

    /// The translation key the button shows.
    pub fn key(self) -> &'static str {
        match self {
            Self::ShowStats => SHOW_STATS_KEY,
            Self::Recruit => RECRUIT_KEY,
            Self::NotNow => NOT_NOW_KEY,
        }
    }

    /// Whether this answer is the one that enlists (`:137`, `:156`).
    pub fn is_recruit(self) -> bool {
        self == Self::Recruit
    }
}

/// The two figures that disagree about whether the colony has room.
///
/// `client_limit` is what the window compares (`:113`, `ColonyView.java:593-596`);
/// `potential_max` is what the server compares (`:159`, `CitizenManager.java:509-512`).
/// Both are ≥ 1 in a live colony: `getPotentialMaxCitizens` clamps, and
/// `citizenCountWithEmptyGuardTowers` counts towers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two measures Java compares against, never merged here
pub struct Space {
    /// `getCurrentCitizenCount()` (`:159`).
    pub citizens: i32,
    /// `colony.getCitizenCountLimit()` (`:113`), guard towers included.
    pub client_limit: i32,
    /// `getPotentialMaxCitizens()` (`:159`).
    pub potential_max: i32,
}

impl Space {
    /// What the window prints: the price, or "no room" (`:113-115`).
    ///
    /// Plain `<`: a colony holding exactly its limit is already full.
    pub fn client_shows_no_room(&self) -> bool {
        self.citizens >= self.client_limit
    }

    /// Whether the server would accept the enlistment (`:159`).
    pub fn server_allows(&self) -> bool {
        self.citizens < self.potential_max
    }

    /// The label key the window puts under the inquiry (`:113-115`).
    pub fn label(&self) -> &'static str {
        if self.client_shows_no_room() {
            NO_ROOM_KEY
        } else {
            COST_KEY
        }
    }
}

/// What the client does with one click (`:131-150`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the click either leaves the client or it does not
pub enum ClientStep {
    /// `super.onClientResponseTriggered(...)` — the parent sends the answer to the
    /// server (`:142`, and the fall-through at `:149` for the other answers).
    Forward,
    /// The purse is short, the player is told, and **nothing leaves the client**
    /// (`:144-147`).
    WarnInsufficient,
}

/// What the server does with one packet (`:152-212`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the answer is not ours, it enlists, or it is refused by name
pub enum ServerStep {
    /// Not the recruit answer, or not a visitor record: the parent's business
    /// (`:156`).
    Other,
    /// Space and purse both cleared: hand over to [`super::enlist`] (`:164-166`).
    Enlist,
    /// Refused here, before anything was taken or created.
    Refuse(Refusal),
}

/// Why the server did not enlist the guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `:159` — the colony is at `getPotentialMaxCitizens()`; the player is told
    /// (`:209`) and **the price is not taken**.
    NoSpace { max: i32 },
    /// `:161-163` — the items could not be taken. Java sends **no message at
    /// all** here; the port names it so the silence is at least attributable.
    ItemsUntaken { needed: i32, held: i32 },
}

impl Refusal {
    /// The namespaced name, values included.
    pub fn name(self) -> String {
        match self {
            Self::NoSpace { max } => format!("visitors.offer.refusal.no_space({max})"),
            Self::ItemsUntaken { needed, held } => {
                format!("visitors.offer.refusal.items_untaken({needed}.{held})")
            }
        }
    }

    /// The line Java sends for this refusal, or `None` for the one it sends
    /// nothing for.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Self::NoSpace { .. } => Some(NO_SPACE_KEY),
            Self::ItemsUntaken { .. } => None,
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl std::error::Error for Refusal {}

/// The client's half of one click (`:133-150`).
///
/// `held` is `getItemCountInItemHandler(...)` for the price's item and `needed` is
/// the price's count. Java tests `player.isCreative() || held >= needed` and only
/// then calls `super`; a short purse is a warning and a swallowed click. **Java's
/// test is `>=`, not `>`**: paying the exact price is paying.
pub fn client_answer(answer: Answer, creative: bool, held: i32, needed: i32) -> ClientStep {
    if !answer.is_recruit() {
        return ClientStep::Forward;
    }
    if creative || held >= needed {
        ClientStep::Forward
    } else {
        ClientStep::WarnInsufficient
    }
}

/// The server's half of one packet (`:156-212`).
///
/// **Space first, purse second** (`:159`, then `:161`): a colony with no room takes
/// nothing. The answer 1 test comes before both, so "not now" reaches neither.
pub fn server_answer(
    answer: Answer,
    creative: bool,
    held: i32,
    needed: i32,
    space: Space,
) -> ServerStep {
    if !answer.is_recruit() {
        return ServerStep::Other;
    }
    if !space.server_allows() {
        return ServerStep::Refuse(Refusal::NoSpace {
            max: space.potential_max,
        });
    }
    if !creative && held < needed {
        return ServerStep::Refuse(Refusal::ItemsUntaken { needed, held });
    }
    ServerStep::Enlist
}

/// The two figures an enlistment will be checked against, in one value.
///
/// A helper so a caller cannot pass the citizen count twice under two names.
pub fn space_of(citizens: i32, client_limit: i32, potential_max: i32) -> Space {
    Space {
        citizens,
        client_limit,
        potential_max,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_answers_keep_their_java_order_because_the_index_is_the_contract() {
        // `:62-65` — `getPossibleResponses().get(responseId)`.
        assert_eq!(Answer::ALL.len(), 3);
        for answer in Answer::ALL {
            assert_eq!(Answer::from_index(answer.index()), Some(*answer));
        }
        assert_eq!(Answer::ShowStats.index(), 0);
        assert_eq!(Answer::Recruit.index(), 1);
        assert_eq!(Answer::NotNow.index(), 2);
        assert_eq!(Answer::from_index(3), None);
        assert_ne!(Answer::Recruit.key(), Answer::NotNow.key());
        assert_ne!(Answer::ShowStats.key(), Answer::NotNow.key());
    }

    #[test]
    fn paying_the_exact_price_is_paying() {
        // `:139-140` — `>=`, not `>`.
        assert_eq!(
            client_answer(Answer::Recruit, false, 5, 5),
            ClientStep::Forward
        );
        assert_eq!(
            client_answer(Answer::Recruit, false, 4, 5),
            ClientStep::WarnInsufficient
        );
        assert_eq!(
            client_answer(Answer::Recruit, true, 0, 45),
            ClientStep::Forward,
            "creative ignores the purse"
        );
        assert_eq!(
            client_answer(Answer::Recruit, false, 0, 0),
            ClientStep::Forward,
            "a free guest is always affordable"
        );
    }

    #[test]
    fn the_client_tells_the_player_and_sends_nothing_when_the_purse_is_short() {
        // `:144-149`: the warning, then `return true` — the server is never asked.
        assert_eq!(
            client_answer(Answer::Recruit, false, 1, 2),
            ClientStep::WarnInsufficient
        );
        assert_eq!(
            INSUFFICIENT_KEY,
            "com.minecolonies.coremod.gui.chat.notenoughitems",
            "TranslationConstants.java:582"
        );
    }

    #[test]
    fn an_answer_that_is_not_the_recruit_one_belongs_to_the_parent() {
        // `:142` and `:149`, `:156` — `super` handles both buttons.
        for answer in [Answer::ShowStats, Answer::NotNow] {
            assert_eq!(
                client_answer(answer, false, 0, 45),
                ClientStep::Forward,
                "the client forwards to the parent"
            );
            assert_eq!(
                server_answer(
                    answer,
                    false,
                    0,
                    45,
                    space_of(99, 10, 10)
                ),
                ServerStep::Other,
                "and a full colony does not turn it into a refusal"
            );
        }
    }

    #[test]
    fn the_window_and_the_server_read_two_different_capacities() {
        // `:113` reads `citizenCountWithEmptyGuardTowers`, `:159` reads
        // `getPotentialMaxCitizens`.
        let tower_space = space_of(10, 10, 12);
        assert!(tower_space.client_shows_no_room(), "the window says full");
        assert!(tower_space.server_allows(), "the server would still take him");
        assert_eq!(tower_space.label(), NO_ROOM_KEY);

        let other_way = space_of(11, 12, 11);
        assert!(!other_way.client_shows_no_room(), "the window shows a price");
        assert!(!other_way.server_allows(), "and the server refuses");
        assert_eq!(other_way.label(), COST_KEY);
    }

    #[test]
    fn a_full_colony_refuses_before_it_touches_the_purse() {
        // `:159` precedes `:161`.
        assert_eq!(
            server_answer(Answer::Recruit, false, 0, 45, space_of(10, 10, 10)),
            ServerStep::Refuse(Refusal::NoSpace { max: 10 })
        );
        assert_eq!(
            Refusal::NoSpace { max: 10 }.key(),
            Some(NO_SPACE_KEY),
            "the player is told (`:209`)"
        );
    }

    #[test]
    fn the_server_says_nothing_when_it_cannot_take_the_items() {
        // `:161-163`: no `else`, and the method returns before `:205`.
        let step = server_answer(Answer::Recruit, false, 3, 45, space_of(1, 10, 10));
        assert_eq!(
            step,
            ServerStep::Refuse(Refusal::ItemsUntaken { needed: 45, held: 3 })
        );
        if let ServerStep::Refuse(refusal) = step {
            assert_eq!(refusal.key(), None, "Java sends no line for this one");
            assert!(refusal.name().starts_with("visitors.offer.refusal."));
        }
    }

    #[test]
    fn space_and_purse_cleared_hands_over_to_the_enlistment() {
        assert_eq!(
            server_answer(Answer::Recruit, false, 45, 45, space_of(1, 10, 10)),
            ServerStep::Enlist
        );
        assert_eq!(
            server_answer(Answer::Recruit, true, 0, 45, space_of(1, 10, 10)),
            ServerStep::Enlist,
            "creative takes the guest for nothing"
        );
    }

    #[test]
    fn every_key_this_dialogue_shows_is_the_one_java_names() {
        // `RecruitmentInteraction.java:59-65`, `:113-114`, and the two translation
        // constants it sends.
        assert_eq!(SHOW_STATS_KEY, "com.minecolonies.coremod.gui.chat.showstats");
        assert_eq!(RECRUIT_KEY, "com.minecolonies.coremod.gui.chat.recruit");
        assert_eq!(NOT_NOW_KEY, "com.minecolonies.coremod.gui.chat.notnow");
        assert_eq!(COST_KEY, "com.minecolonies.coremod.gui.chat.recruitcost");
        assert_eq!(NO_ROOM_KEY, "com.minecolonies.coremod.gui.chat.nospacerecruit");
        assert_eq!(NO_SPACE_KEY, "com.minecolonies.coremod.gui.chat.nospace");
    }
}
