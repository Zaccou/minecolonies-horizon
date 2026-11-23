//! The two commands that write one boolean each: `setDeleteable` and
//! `canSpawnRaiders`.
//!
//! Java reference: `CommandSetDeletable.java` (54 lines) and
//! `CommandCanRaiderSpawn.java` (53), both `IMCOPCommand`, over
//! `Colony.canBeAutoDeleted` (`core/colony/Colony.java:1361-1364`) and
//! `RaidManager.setCanHaveRaiderEvents` (`:225-229`).
//!
//! **Neither writes the colony record.** `canBeAutoDeleted` is the manager's own map
//! (`crate::manager::index`, `auto_deletable`), and `haveRaiderEvents` belongs to the
//! raid manager `manager_03` ports; the colony record carries neither field
//! (`RAPPORT.md` §4). So both effects name the number that was there **before**, which
//! is what makes the write checkable: an effect with `previous == allowed` is a
//! command that ran and changed nothing.
//!
//! **`setDeleteable` is dead code in Java, and the port keeps it anyway.** Its class
//! carries `// TODO: Unused, maybe drop or add an auto delete feature`
//! (`CommandSetDeletable.java:16`), and nothing in the tree sweeps on
//! `canBeAutoDeleted` — `crate::manager::lifecycle` says the same. A command in the
//! registry is a command a player can type; porting it with its rule is cheaper than
//! arguing with the dispatcher.
//!
//! **`canSpawnRaiders` marks the colony dirty and `setDeleteable` does not**
//! (`CommandCanRaiderSpawn.java:41` against `CommandSetDeletable.java:32-33`). The
//! dirty flag is the manager's business — `raid::Manager::set_can_have_raider_events`
//! deliberately sets none, because Java's setter has none either
//! (`RaidManager.java:225-229`) — so the effect says the value, and the caller marks.

use crate::colony::Colony;

use super::reply;
use super::{Answer, Effect, Refusal, Session};

/// `setDeleteable <colonyID> <deletable>` (`CommandSetDeletable.java:27-40`).
///
/// The message prints the flag **read back from the argument**, not from the colony
/// (`:34-37`), which is the same value in Java and one fewer read here.
pub fn set_deletable(
    session: &Session,
    colony: &Colony,
    allowed: bool,
) -> Result<Answer, Refusal> {
    let previous = session.manager().can_be_auto_deleted(colony.id);
    Ok(Answer::changed(
        Effect::SetDeletable {
            colony: colony.id,
            allowed,
            previous,
        },
        vec![reply::deletable_changed(colony.id, allowed)],
    ))
}

/// `canSpawnRaiders <colonyID> <canSpawn>` (`CommandCanRaiderSpawn.java:28-47`).
///
/// The message names the **colony**, where `setDeleteable` names the id
/// (`:44` against `CommandSetDeletable.java:35`), and prints the boolean through `%s`.
pub fn set_raider_events(
    session: &Session,
    colony: &Colony,
    allowed: bool,
) -> Result<Answer, Refusal> {
    let previous = session.raider_events(colony.id);
    Ok(Answer::changed(
        Effect::SetRaiderEvents {
            colony: colony.id,
            allowed,
            previous,
        },
        vec![reply::raider_events_changed(&colony.name, allowed)],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Rank;
    use crate::colony_commands::{run, Source};
    use crate::commands::rules::Config;
    use crate::commands_general::Players;
    use crate::manager::Manager;
    use crate::manager_03::raid;

    const OVERWORLD: &str = "minecraft:overworld";
    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;

    fn manager() -> Manager {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony.members.set(FRIEND, Rank::Friend);
        let mut manager = Manager::new();
        manager.insert(colony).expect("a free id");
        manager
    }

    fn session() -> Session {
        Session::new(manager(), OVERWORLD).with_players(
            Players::new()
                .with_name(OWNER, "Ada")
                .with_name(FRIEND, "Cy")
                .with_online(OWNER),
        )
    }

    #[test]
    fn setdeleteable_names_the_id_and_the_new_value_and_carries_the_old_one() {
        // `CommandSetDeletable.java:34-37`. A colony the manager inserted starts
        // `deletable`, which is what `Colony.canBeAutoDeleted` reads back as `true`
        // (`Colony.java:1361-1364`).
        let session = session();
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = set_deletable(&session, colony, false).expect("an operator command");
        assert_eq!(
            answer.effect,
            Effect::SetDeletable {
                colony: 7,
                allowed: false,
                previous: Some(true),
            }
        );
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Changed deletable flag of colony ID 7. It is now set to false."
        );
    }

    #[test]
    fn canspawnraiders_names_the_colony_and_starts_from_javas_initial_true() {
        // `RaidManager.java:130-160`: a fresh colony may be raided.
        let session = session();
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = set_raider_events(&session, colony, false).expect("an operator command");
        assert_eq!(
            answer.effect,
            Effect::SetRaiderEvents {
                colony: 7,
                allowed: false,
                previous: true,
            }
        );
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Colony Bridgewater can spawn raiders: false"
        );
    }

    #[test]
    fn canspawnraiders_reads_the_value_a_recorded_raid_manager_holds() {
        let mut raids = raid::Manager::new();
        raids.set_can_have_raider_events(false);
        let session = session().with_raid_manager(7, raids);
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = set_raider_events(&session, colony, true).expect("an operator command");
        assert_eq!(
            answer.effect,
            Effect::SetRaiderEvents {
                colony: 7,
                allowed: true,
                previous: false,
            },
            "previous is what the manager holds, not Java's default"
        );
    }

    #[test]
    fn both_are_operator_commands_so_a_friend_is_told_and_a_console_passes() {
        // `CommandSetDeletable.java:20` and `CommandCanRaiderSpawn.java:17` are both
        // `IMCOPCommand` (`IMCOPCommand.java:20-38`).
        let session = session();
        for words in [
            vec!["setDeleteable", "7", "true"],
            vec!["canSpawnRaiders", "7", "true"],
        ] {
            let refused = run(
                &session,
                &Source::player(FRIEND, [0, 70, 0]),
                Config::all_enabled(),
                &words,
            );
            assert!(!refused.success, "{words:?}");
            assert_eq!(
                refused.lines,
                reply::refusal(&Refusal::NotOperator),
                "{words:?}"
            );

            let answer = run(&session, &Source::console(), Config::all_enabled(), &words);
            assert!(answer.success, "{words:?} runs from the console");
        }
    }

    #[test]
    fn a_boolean_that_is_not_true_or_false_is_refused_before_the_command_runs() {
        // `BoolArgumentType.bool()`: Brigadier's own refusal, which the port names.
        let session = session();
        let answer = run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            Config::all_enabled(),
            &["setDeleteable", "@mine", "1"],
        );
        assert!(!answer.success);
        assert_eq!(
            answer.lines,
            reply::refusal(&Refusal::Tree(crate::commands::Refusal::BadArgument {
                name: "deletable",
                word: "1".to_owned(),
                expected: "true or false",
            }))
        );
    }

    #[test]
    fn both_refuse_a_colony_that_does_not_exist() {
        // `ColonyIdArgument.getColony` (`:75-90`) reports the id and throws.
        let session = session();
        for words in [
            vec!["setDeleteable", "99", "true"],
            vec!["canSpawnRaiders", "99", "true"],
        ] {
            let answer = run(
                &session,
                &Source::operator(OWNER, [0, 70, 0]),
                Config::all_enabled(),
                &words,
            );
            assert!(!answer.success, "{words:?}");
            assert_eq!(
                answer.lines,
                reply::refusal(&Refusal::Tree(crate::commands::Refusal::UnknownColony {
                    reference: "99".to_owned(),
                })),
                "{words:?}"
            );
        }
    }
}
