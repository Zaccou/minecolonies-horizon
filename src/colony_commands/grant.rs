//! The three commands that rewrite a colony's member list: `setRank`, `setowner`
//! and `setAbandoned`.
//!
//! Java reference: `CommandSetRank.java` (108 lines), `CommandChangeOwner.java` (74),
//! `CommandSetAbandoned.java` (62), over `core/colony/permissions/Permissions.java` —
//! `setPlayerRank` (`:723-754`), `addPlayer` (`:854-868`), `setOwner` (`:499-517`) and
//! `setOwnerAbandoned` (`:518-529`).
//!
//! **Three rules of Java's are sharp, and the port keeps them rather than softening
//! them**, which is why each is a test:
//!
//! 1. **`addPlayer` has no owner guard.** `setRank <owner> Officer` demotes the
//!    owner — `players.remove(id)` then `players.put(id, colonyPlayer)` with whatever
//!    rank the caller asked for (`:854-868`) — and the colony is left with **no**
//!    owner at all, since [`crate::commands::rules::owner`] finds the one member whose
//!    rank is `Owner`. `Permissions.setOwner`'s own removal (`:513`) is the only place
//!    ownership is taken away, and this is not it.
//! 2. **`setOwner` does not demote: it removes.** `players.remove(getOwner())`
//!    (`:513`) takes the old owner out of the list entirely, so a colony handed over
//!    loses its founder's membership. A port that demoted him to `Officer` would be
//!    friendlier and wrong.
//! 3. **`setRank` reads one word out of a greedy argument.** The suggestion is
//!    `"<id> <name>"` (`:101`), so `:52-56` splits on a space and keeps **part 1** —
//!    which means `setRank 7 Bo 1 Officer` works and `setRank 7 Bo Officer One` reads
//!    `One`, a rank that does not exist. A two-word rank name is therefore
//!    unreachable through the command, and the port says so instead of joining them.
//!
//! **`setAbandoned` is the one that writes twice.** `:36` abandons the colony and
//! `:38-41` gives the sender the officer rank back when he was a manager, so the
//! owner who abandons his own colony ends up an **officer of an ownerless colony** —
//! one effect, two writes, in that order.
//!
//! **Nothing here writes `colony::Members` directly**, because [`super::run`] holds a
//! shared [`Session`]: the writes leave as an [`Effect`], and [`apply`] is the
//! reference implementation of them — used by the tests, and by the wiring that has a
//! record to change.

use crate::colony::{Colony, Members, Rank};
use crate::commands::rules;

use super::reply;
use super::{Answer, Effect, Refusal, Session};

/// The uuid Java puts in place of the owner when a colony is abandoned:
/// `ownerUUID = UUID.randomUUID()` (`Permissions.java:523`).
///
/// **The port's own value, because Java's is random and a test needs one answer.**
/// Nothing compares it: what matters is that no account holds it, that the old owner
/// leaves the list, and that the name reads `[abandoned]` — `Permissions.java:522`
/// stores that string, and `crate::colony::Members` stores ranks without names, so
/// [`super::owner_name`] rewrites it.
pub const ABANDONED_OWNER: u128 = u128::MAX;

/// `setRank <colonyID> <playername> <rank>` (`CommandSetRank.java:31-82`).
///
/// The order is Java's, and it is not the obvious one: the **player is resolved and
/// checked first** (`:35-50`), so a bad rank name never tells the caller whether the
/// player exists, and a player who is offline is refused before the rank is read at
/// all.
pub fn set_rank(
    session: &Session,
    colony: &Colony,
    name: &str,
    word: &str,
) -> Result<Answer, Refusal> {
    let player = online(session, name)?;
    // `:52-56`.
    let word = after_the_first_space(word);
    let rank = rank_named(word).ok_or_else(|| Refusal::RankUnknown {
        name: word.to_owned(),
    })?;
    let previous = colony.members.rank_of(player);
    Ok(Answer::changed(
        Effect::SetRank {
            colony: colony.id,
            player,
            previous,
            now: rank,
        },
        // `:79` prints `profile.getName()`, i.e. the roster's spelling, and the word
        // the player typed as the rank — not the rank the table found.
        vec![reply::set_rank_success(
            &display_name(session, player, name),
            word,
        )],
    ))
}

/// `setowner <colonyID> <playername>` (`CommandChangeOwner.java:27-59`).
pub fn set_owner(session: &Session, colony: &Colony, name: &str) -> Result<Answer, Refusal> {
    let player = online(session, name)?;
    let from = rules::owner(colony);
    Ok(Answer::changed(
        Effect::SetOwner {
            colony: colony.id,
            from,
            to: player,
        },
        vec![reply::owner_change_success(
            &display_name(session, player, name),
            &colony.name,
        )],
    ))
}

/// `setAbandoned <colonyID>` (`CommandSetAbandoned.java:25-45`).
///
/// **The sender is read before anything is written** (`:30-34`), and he keeps the
/// officer rank only when the rank he holds *now* is a manager's — an operator who is
/// not a member of the colony (`Neutral`) abandons it and is added to nothing.
pub fn set_abandoned(colony: &Colony, actor: crate::commands::rules::Actor) -> Result<Answer, Refusal> {
    let officer = actor
        .player
        .filter(|player| colony.members.rank_of(*player).is_manager());
    Ok(Answer::changed(
        Effect::Abandon {
            colony: colony.id,
            from: rules::owner(colony),
            officer,
        },
        // `:43`: one key with the two commands that change an owner, and the literal
        // `[abandoned]` where the new owner's name would be.
        vec![reply::owner_change_success("[abandoned]", &colony.name)],
    ))
}

/// **The write**, as `Permissions` performs it. Answers whether the effect was one of
/// these three.
///
/// A `Members` is rebuilt rather than patched, because Java's `addPlayer` is a
/// `remove` then a `put` (`:854-858`) and `setOwner` removes the old owner outright
/// (`:513`) — a rank write alone cannot express either.
pub fn apply(colony: &mut Colony, effect: &Effect) -> bool {
    match effect {
        // `:723-754` → `:854-868`: the entry is replaced with the rank asked for, and
        // the owner is no exception.
        Effect::SetRank { player, now, .. } => {
            colony.members.set(*player, *now);
            true
        }
        // `:513-517`: `players.remove(getOwner())`, then the new owner is put with the
        // owner rank — so a player who was already a member is replaced, not
        // duplicated.
        Effect::SetOwner { from, to, .. } => {
            let mut rebuilt = Members::new();
            for (player, rank) in colony.members.iter() {
                if Some(player) == *from || player == *to {
                    continue;
                }
                rebuilt.set(player, rank);
            }
            rebuilt.set(*to, Rank::Owner);
            colony.members = rebuilt;
            true
        }
        // `:518-529` then `:40`: the owner leaves, nobody becomes one, and the sender
        // is put back with the officer rank when he had a manager's.
        Effect::Abandon { from, officer, .. } => {
            let mut rebuilt = Members::new();
            for (player, rank) in colony.members.iter() {
                if Some(player) == *from {
                    continue;
                }
                rebuilt.set(player, rank);
            }
            rebuilt.set(ABANDONED_OWNER, Rank::Owner);
            if let Some(officer) = officer {
                rebuilt.set(*officer, Rank::Officer);
            }
            colony.members = rebuilt;
            true
        }
        _ => false,
    }
}

/// The rank a word names, case-insensitively (`CommandSetRank.java:59-66`, which
/// walks `getRanks()` and compares `toString().toLowerCase(Locale.US)`).
///
/// The port's table is the five stock ranks (`Rank::ALL`); a colony that adds a rank
/// (`Permissions.java:1053-1069`) cannot be named here, and an empty word names
/// nothing — Java guards that with `!rankName.isEmpty()` (`:61`).
pub fn rank_named(word: &str) -> Option<Rank> {
    if word.is_empty() {
        return None;
    }
    Rank::ALL
        .into_iter()
        .find(|rank| rank.name().eq_ignore_ascii_case(word))
}

/// `rankName.split(" ")[1]` (`CommandSetRank.java:53-56`): the second part of a
/// greedy word, and the word itself when it holds no space.
///
/// Rust's `split` and Java's agree on the two cases that matter: `"1  Officer"` gives
/// an **empty** part, and `"1"` never reaches the split because Java tests
/// `contains(" ")` first.
pub fn after_the_first_space(word: &str) -> &str {
    if word.contains(' ') {
        word.split(' ').nth(1).unwrap_or("")
    } else {
        word
    }
}

/// A named player the server actually holds, or the refusal Java sends.
///
/// Two steps, two sentences, and they are **not** the same one:
/// `GameProfileArgument` reads the **profile cache**, which knows players who are
/// offline (`CommandAddOfficer.java:41`), and `:48` then asks the player list for the
/// uuid. A name nobody answers to makes Java dereference `null` and the
/// `NullPointerException` is swallowed by `IMCCommand.java:73-78`; the port names it
/// ([`Refusal::Tree`] over `UnknownPlayer`).
fn online(session: &Session, name: &str) -> Result<u128, Refusal> {
    let player = session
        .players()
        .by_name(name)
        .ok_or_else(|| Refusal::Tree(crate::commands::Refusal::UnknownPlayer { name: name.to_owned() }))?;
    if !session.players().is_online(player) {
        return Err(Refusal::PlayerOffline {
            name: display_name(session, player, name),
        });
    }
    Ok(player)
}

/// The name the profile carries, which is what Java prints; the word the player typed
/// when the roster knows no better.
fn display_name(session: &Session, player: u128, typed: &str) -> String {
    session
        .players()
        .name_of(player)
        .map(str::to_owned)
        .unwrap_or_else(|| typed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::rules::Actor;
    use crate::commands_general::Players;
    use crate::manager::Manager;

    const OVERWORLD: &str = "minecraft:overworld";
    const OWNER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const OFFLINE: u128 = 4;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony
    }

    fn session() -> Session {
        let mut manager = Manager::new();
        manager.insert(colony()).expect("a free id");
        Session::new(manager, OVERWORLD).with_players(
            Players::new()
                .with_name(OWNER, "Ada")
                .with_name(OFFICER, "Bo")
                .with_name(FRIEND, "Cy")
                .with_name(OFFLINE, "Dee")
                .with_online(OWNER)
                .with_online(OFFICER)
                .with_online(FRIEND),
        )
    }

    fn record(session: &Session) -> Colony {
        session.manager().record(7).expect("7 is Bridgewater").clone()
    }

    #[test]
    fn setowner_takes_the_old_owner_out_of_the_list_instead_of_demoting_him() {
        // `Permissions.java:513`: `players.remove(getOwner())`, not a rank write.
        let session = session();
        let colony = record(&session);
        let answer = set_owner(&session, &colony, "Bo").expect("Bo is online");
        let Effect::SetOwner { from, to, .. } = &answer.effect else {
            panic!("setowner writes an owner");
        };
        assert_eq!(*from, Some(OWNER));
        assert_eq!(*to, OFFICER);

        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert_eq!(rules::owner(&after), Some(OFFICER));
        assert!(
            !after.members.contains(OWNER),
            "the old owner leaves the list entirely (Permissions.java:513)"
        );
        assert_eq!(
            after.members.rank_of(FRIEND),
            Rank::Friend,
            "and nobody else moves"
        );
    }

    #[test]
    fn an_owner_who_hands_the_colony_to_himself_stays_its_owner() {
        // `:513` removes him, `:516` puts him back: one line, one same answer.
        let session = session();
        let colony = record(&session);
        let answer = set_owner(&session, &colony, "Ada").expect("Ada is online");
        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert_eq!(rules::owner(&after), Some(OWNER));
        assert_eq!(after.members.rank_of(OWNER), Rank::Owner);
    }

    #[test]
    fn setrank_reads_the_second_part_of_a_suggestion_and_ignores_the_id() {
        // The suggestion is `"<id> <name>"` (`:101`) and `:53-56` keeps part 1.
        assert_eq!(after_the_first_space("1 Officer"), "Officer");
        assert_eq!(after_the_first_space("Officer"), "Officer");
        assert_eq!(after_the_first_space("1  Officer"), "", "Java's split agrees");
        assert_eq!(rank_named("officer"), Some(Rank::Officer));
        assert_eq!(rank_named("OFFICER"), Some(Rank::Officer));
        assert_eq!(rank_named(""), None);

        let session = session();
        let colony = record(&session);
        let answer = set_rank(&session, &colony, "Cy", "1 Officer").expect("Cy is online");
        assert_eq!(
            answer.effect,
            Effect::SetRank {
                colony: 7,
                player: FRIEND,
                previous: Rank::Friend,
                now: Rank::Officer,
            }
        );
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Set player: Cy to rank:Officer",
            "the word typed, not the rank found"
        );
    }

    #[test]
    fn a_two_word_rank_name_is_unreachable_because_java_keeps_the_second_word() {
        // `CommandSetRank.java:52-56`: `rankName.split(" ")[1]` keeps the **second**
        // part, so `Senior Officer` asks for `Officer` — the `Senior` prefix is
        // silently dropped, not the other way round — and `:79` echoes the part it
        // kept, not the word the player typed.
        let session = session();
        let colony = record(&session);
        let answer = set_rank(&session, &colony, "Cy", "Senior Officer")
            .expect("`Officer` is the second part, and it names a rank");
        assert_eq!(
            answer.effect,
            Effect::SetRank {
                colony: 7,
                player: FRIEND,
                previous: Rank::Friend,
                now: Rank::Officer,
            },
            "Java wrote Officer, and the `Senior` never existed"
        );
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Set player: Cy to rank:Officer",
            ":79 prints `finalRankName`, which is the split's answer"
        );

        // Three words are where it really breaks: `[1]` is the **middle** one, so
        // `1 Chief Officer` asks for `Chief` and no rank is called that.
        assert_eq!(
            set_rank(&session, &colony, "Cy", "1 Chief Officer"),
            Err(Refusal::RankUnknown {
                name: "Chief".to_owned()
            })
        );
        assert_eq!(
            reply::resolve(&reply::refusal(&Refusal::RankUnknown {
                name: "Chief".to_owned()
            })[0]),
            "Rank does not exist"
        );
    }

    #[test]
    fn setrank_demotes_the_owner_because_addplayer_has_no_owner_guard() {
        // `:854-868` replaces the entry with the rank asked for, and the colony is
        // then ownerless — `rules::owner` finds nobody.
        let session = session();
        let colony = record(&session);
        let answer = set_rank(&session, &colony, "Ada", "Friend").expect("Ada is online");
        assert_eq!(
            answer.effect,
            Effect::SetRank {
                colony: 7,
                player: OWNER,
                previous: Rank::Owner,
                now: Rank::Friend,
            }
        );
        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert_eq!(after.members.rank_of(OWNER), Rank::Friend);
        assert_eq!(rules::owner(&after), None, "Java leaves no owner at all");
    }

    #[test]
    fn a_known_but_offline_player_is_refused_with_javas_sentence() {
        // `CommandSetRank.java:45-50`, `CommandChangeOwner.java:40-45`.
        let session = session();
        let colony = record(&session);
        assert_eq!(
            set_rank(&session, &colony, "Dee", "Officer"),
            Err(Refusal::PlayerOffline {
                name: "Dee".to_owned()
            })
        );
        assert_eq!(
            set_owner(&session, &colony, "Dee"),
            Err(Refusal::PlayerOffline {
                name: "Dee".to_owned()
            })
        );
        assert_eq!(
            reply::resolve(&reply::refusal(&Refusal::PlayerOffline {
                name: "Dee".to_owned()
            })[0]),
            "Player Dee could not be found."
        );
    }

    #[test]
    fn a_name_nobody_knows_is_java_swallowed_nullpointer_and_the_ports_named_refusal() {
        let session = session();
        let colony = record(&session);
        assert_eq!(
            set_owner(&session, &colony, "Nobody"),
            Err(Refusal::Tree(crate::commands::Refusal::UnknownPlayer {
                name: "Nobody".to_owned()
            }))
        );
    }

    #[test]
    fn setabandoned_by_the_owner_leaves_him_an_officer_of_an_ownerless_colony() {
        // `:36` then `:38-41`: abandon, then give the manager his officer rank back.
        let session = session();
        let colony = record(&session);
        let answer =
            set_abandoned(&colony, Actor::player(OWNER)).expect("an officer command");
        let Effect::Abandon { from, officer, .. } = &answer.effect else {
            panic!("setAbandoned abandons");
        };
        assert_eq!(*from, Some(OWNER));
        assert_eq!(
            *officer,
            Some(OWNER),
            "he was a manager, so he is added back (:31-34)"
        );
        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert_eq!(after.members.rank_of(OWNER), Rank::Officer);
        assert_eq!(after.members.rank_of(ABANDONED_OWNER), Rank::Owner);
        assert_eq!(
            super::super::owner_name(&session, &after),
            "[abandoned]",
            "Permissions.java:522 stores that name"
        );
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Set [abandoned] as owner of colony Bridgewater"
        );
    }

    #[test]
    fn setabandoned_by_an_operator_who_is_not_a_member_adds_nobody() {
        // `:31`: `getRank(sender).isColonyManager()` is false for a stranger, even at
        // permission level 4 — the check is the rank, not the permission.
        let session = session();
        let colony = record(&session);
        let answer = set_abandoned(&colony, Actor::operator(9)).expect("an officer command");
        let Effect::Abandon { officer, .. } = &answer.effect else {
            panic!("setAbandoned abandons");
        };
        assert_eq!(*officer, None);
        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert!(!after.members.contains(9));
        assert_eq!(rules::owner(&after), Some(ABANDONED_OWNER));
    }

    #[test]
    fn setabandoned_by_an_officer_keeps_him_an_officer_and_drops_the_owner() {
        let session = session();
        let colony = record(&session);
        let answer = set_abandoned(&colony, Actor::player(OFFICER)).expect("an officer command");
        let mut after = colony.clone();
        assert!(apply(&mut after, &answer.effect));
        assert_eq!(after.members.rank_of(OFFICER), Rank::Officer);
        assert!(!after.members.contains(OWNER));
    }

    #[test]
    fn apply_ignores_an_effect_it_did_not_make() {
        let mut colony = colony();
        assert!(!apply(&mut colony, &Effect::None));
        assert!(!apply(
            &mut colony,
            &Effect::SetDeletable {
                colony: 7,
                allowed: false,
                previous: Some(true)
            }
        ));
        assert_eq!(colony.members.rank_of(OWNER), Rank::Owner);
    }
}
