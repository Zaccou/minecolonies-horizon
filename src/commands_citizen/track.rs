//! The three commands that move or watch a citizen: `trackPath`, `walk` and
//! `trackPathType`.
//!
//! Java reference: `CommandCitizenTrack.java` (99 lines, `trackPath`),
//! `CommandCitizenTriggerWalkTo.java` (145 lines, `walk` + `walk stop`) and
//! `CommandTrackType.java` (61 lines, `trackPathType`). Their state lives in
//! `PathfindingUtils.java:51` (`trackingMap`: player → entity) and `:56`
//! (`trackByType`: job class → player).
//!
//! **`trackPath` is a toggle, not a command with a flag.** Java asks whether the
//! player already tracks **this** entity (`:66`, compared by uuid) and either
//! stops or starts; tracking a *different* entity is an overwrite, not a stop
//! — the branch only disables when the two uuids are equal. The comparison is
//! [`TrackTarget::is_same_entity`], so it is the same toggle
//! `CommandEntityTrack.java:53-64` applies to any entity, citizen or not
//! ([`execute_track_entity`]); every half has a test.
//!
//! **`walk` has two shapes and only one of them can crash.** A citizen with a
//! colony job gets a one-time AI event that re-issues `walkToPos(…, 4, true)`
//! every tick, gives up after three minutes and pauses the navigator for 100
//! ticks (`:74-102`); an idle citizen just gets `getNavigation().moveTo(…, 1f)`
//! (`:104-107`). The event path reads the sender's uuid (`:76`), which is why a
//! **console** run of `walk` on a *working* citizen throws
//! `IllegalArgumentException: Invalid UUID string: unknown` — while the same
//! console run on an *idle* citizen is fine, because that branch never asks for
//! the uuid. The port refuses the one and allows the other
//! ([`Refusal::NotAnEntity`], `MANQUANT.md` §6).
//!
//! **`walk stop` has no precondition.** Its literal is registered with a bare
//! `executes(this::stop)` (`:126`), not `checkPreConditionAndExecute`, so a
//! stranger may cancel their own order. That is Java's rule and the port keeps
//! it — the executor itself is where a missing sender crashes (`:141`).
//!
//! **`trackPathType` writes a diagnostic map nobody reads here.** The entries are
//! consumed by the path job itself (`PathResult.java:229-268`: a type matches when
//! the job's class name contains it, case-insensitively, and the player must be
//! within 400 blocks of the job start), which the port does not have; the two
//! effects say what the caller must write, and `MANQUANT.md` §5 says what is left.

use super::{
    citizen_id, colony_arg, only, position, required, Actor, Answer, Command, Effect, Refusal,
    Session, Subcommand, TrackTarget,
};
use crate::colony::Colony;
use crate::commands::citizen_admin;
use crate::commands::citizen_admin::target;

/// `20 * 60 * 3` ticks — the three minutes after which the walk event gives up
/// (`CommandCitizenTriggerWalkTo.java:85`).
pub const WALK_DEADLINE_TICKS: u64 = 20 * 60 * 3;

/// `setPauseTicks(100)` — how long the navigator is paused once the order ends
/// (`:90`).
pub const WALK_PAUSE_TICKS: i32 = 100;

/// `walkToPos(entityCitizen, targetPos, 4, true)` — the distance that counts as
/// arrived (`:84`).
pub const WALK_REACH: i32 = 4;

/// `getNavigation().moveTo(x, y, z, 1f)` — the speed of the direct move
/// (`:106`).
pub const DIRECT_SPEED: f32 = 1.0;

/// The one word of `trackPathType` that is not a class name
/// (`CommandTrackType.java:31`).
pub const CLEAR: &str = "clear";

/// What the caller must do so the citizen walks.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the two branches of `CommandCitizenTriggerWalkTo.java:74-107`
pub enum Walk {
    /// No colony job: `getNavigation().moveTo(x, y, z, speed)` (`:106`).
    Navigation { speed: f32 },
    /// With a job: a one-time AI event (`:81-102`) that re-issues
    /// `walkToPos(…, reach, true)` while the order is the current one and the
    /// deadline holds, then pauses the navigator.
    ///
    /// `player` is the key of `walkingPosMap` (`:77`), which is what
    /// `shouldRemove` reads (`:96-99`): a second order for the same player
    /// replaces the first, and `walk stop` removes it.
    JobEvent {
        player: u128,
        start: u64,
        deadline: u64,
        reach: i32,
        pause_ticks: i32,
    },
}

/// `walk <colonyID> <citizenID> <location>` or `walk stop`.
///
/// The word `stop` wins over a colony reference, exactly as Brigadier's literal
/// wins over the `colonyID` argument node (`:126-131`): a player named `stop`
/// cannot be named here, which is Java's own ambiguity and is kept.
pub fn parse_walk(args: &[&str]) -> Result<Command, Refusal> {
    if args.first().copied() == Some("stop") {
        only(args, 1, "citizens walk stop")?;
        return Ok(Command::WalkStop);
    }
    let usage = Subcommand::CitizensWalk.usage();
    let colony = colony_arg(args, 0, &usage)?;
    let citizen = citizen_id(args, 1, &usage)?;
    let at = position(args, 2, &usage)?;
    only(args, 5, &usage)?;
    Ok(Command::Walk {
        colony,
        citizen,
        at,
    })
}

/// `trackPath <colonyID> <citizenID>`.
pub fn parse_track(args: &[&str]) -> Result<Command, Refusal> {
    let usage = Subcommand::CitizensTrack.usage();
    let colony = colony_arg(args, 0, &usage)?;
    let citizen = citizen_id(args, 1, &usage)?;
    only(args, 2, &usage)?;
    Ok(Command::Track { colony, citizen })
}

/// `trackPathType <pathjobname>` — one word, or the word `clear`.
pub fn parse_track_type(args: &[&str]) -> Result<Command, Refusal> {
    let usage = Subcommand::CitizensTrackType.usage();
    let name = required(args, 0, "pathjobname", &usage)?;
    only(args, 1, &usage)?;
    Ok(Command::TrackType {
        name: name.to_owned(),
    })
}

/// `trackPath` (`CommandCitizenTrack.java:40-81`), after the officer gate.
pub fn execute_track(
    session: &Session,
    actor: Actor,
    colony: &Colony,
    citizen: i32,
) -> Result<Answer, Refusal> {
    // `:42-46` — a source with no entity answers 1 and says nothing. The
    // officer precondition lets a level-4 console through (`:24`), so this branch
    // is reachable and is *not* a refusal.
    let Some(player) = actor.player else {
        return Ok(Answer {
            success: true,
            lines: Vec::new(),
            effect: Effect::None,
        });
    };

    // `:49-55` — `getCivilian(id)` on this colony.
    let target = target::citizen(colony, citizen).map_err(Refusal::Ported)?;

    // `:57-63` — `citizenData.getEntity()` must be present.
    let Some(entity) = loaded_entity(session, colony, target.id) else {
        return Err(Refusal::Ported(
            citizen_admin::Refusal::CitizenNotLoaded {
                colony: colony.id,
                id: target.id,
            },
        ));
    };

    // `:66` — `trackingMap.getOrDefault(player, random).equals(entity)`; a random
    // uuid is never equal, which is how Java says "nothing tracked".
    let target = TrackTarget::Citizen {
        colony: colony.id,
        citizen: target.id,
        uuid: entity.uuid,
    };
    Ok(toggle_track(player, session.tracked(player), target))
}

/// The `trackPath` toggle itself (`CommandEntityTrack.java:53-64`,
/// `CommandCitizenTrack.java:66-76`): the same entity untracks — the line, the
/// removal and the empty `SyncPathMessage` that wipes the paths already drawn
/// (`:69-71`) — and any other entity (or none tracked: the random-uuid default
/// never equals) is a plain overwrite put (`:63`, `:75-76`), with **nothing
/// removed** first.
fn toggle_track(player: u128, tracked: Option<TrackTarget>, target: TrackTarget) -> Answer {
    if tracked.is_some_and(|tracked| tracked.is_same_entity(target)) {
        Answer {
            success: true,
            lines: vec![super::reply::track_disabled()],
            effect: Effect::UntrackCitizen { player },
        }
    } else {
        Answer {
            success: true,
            lines: vec![super::reply::track_enabled()],
            effect: Effect::TrackCitizen { player, target },
        }
    }
}

/// `trackPath <entity>` (`CommandEntityTrack.java:35-64`) for **one** entity
/// already resolved by the caller: `entities.iterator().next()` (`:52`) — an
/// empty collection is the caller's `COMMAND_ENTITY_NOT_FOUND` (`:45-49`),
/// which cannot happen once an entity is in hand. A source with no player
/// answers 1 and says nothing (`:38-41`), so `player` arrives proven.
///
/// This is the half the citizen command cannot express: the entity need not
/// belong to any colony record, because the target is its bare uuid.
pub fn execute_track_entity(player: u128, tracked: Option<TrackTarget>, entity: u128) -> Answer {
    toggle_track(player, tracked, TrackTarget::Entity(entity))
}

/// `walk <colony> <citizen> <location>` (`CommandCitizenTriggerWalkTo.java:48-111`).
pub fn execute_walk(
    session: &Session,
    actor: Actor,
    colony: &Colony,
    citizen: i32,
    at: [i32; 3],
) -> Result<Answer, Refusal> {
    // `:51-58`.
    let target = target::citizen(colony, citizen).map_err(Refusal::Ported)?;

    // `:60-66`.
    if !loaded(session, colony, target.id) {
        return Err(Refusal::Ported(
            citizen_admin::Refusal::CitizenNotLoaded {
                colony: colony.id,
                id: target.id,
            },
        ));
    }

    // `:72` — `getSource().getLevel() == entityCitizen.level`. Another dimension
    // is not an error: the body is skipped and the command answers 1.
    if session.level() != colony.dimension {
        return Ok(Answer {
            success: true,
            lines: Vec::new(),
            effect: Effect::None,
        });
    }

    let sheet = session.inner().sheet(colony.id, target.id);
    let order = if sheet.and_then(|sheet| sheet.job.as_ref()).is_some() {
        // `:76` — `UUID.fromString("unknown")` for a source with no entity, which
        // is an `IllegalArgumentException` in Java. The port names it.
        let Some(player) = actor.player else {
            return Err(Refusal::NotAnEntity);
        };
        let start = session.game_time();
        // `:79-102` — the deadline is `start + 20 * 60 * 3`, and the event pauses
        // the navigator for 100 ticks when it ends.
        Walk::JobEvent {
            player,
            start,
            deadline: start + WALK_DEADLINE_TICKS,
            reach: WALK_REACH,
            pause_ticks: WALK_PAUSE_TICKS,
        }
    } else {
        // `:104-107` — no job, so a plain navigation move; the sender's uuid is
        // never read, so a console can run this branch.
        Walk::Navigation { speed: DIRECT_SPEED }
    };

    Ok(Answer {
        success: true,
        lines: Vec::new(),
        effect: Effect::Walk {
            colony: colony.id,
            citizen: target.id,
            at,
            order,
        },
    })
}

/// `walk stop` (`CommandCitizenTriggerWalkTo.java:139-144`): no precondition, no
/// message, and the sender's own entry removed.
pub fn execute_walk_stop(actor: Actor) -> Result<Answer, Refusal> {
    // `:141` — `context.getSource().getEntity() == null ? UUID.fromString("unknown")`,
    // which throws. A named refusal replaces the crash.
    let Some(player) = actor.player else {
        return Err(Refusal::NotAnEntity);
    };
    Ok(Answer {
        success: true,
        lines: Vec::new(),
        effect: Effect::StopWalking { player },
    })
}

/// `trackPathType <pathjobname>` (`CommandTrackType.java:23-41`).
pub fn execute_track_type(actor: Actor, name: &str) -> Result<Answer, Refusal> {
    // `IMCOPCommand.checkPreCondition` (`IMCOPCommand.java:22-38`): permission
    // level 4 first, then an oped player; anyone else is refused.
    if !actor.op {
        return Err(Refusal::NotOperator);
    }

    // `:25-28` — a level-4 source with no player answers 1 and says nothing.
    let Some(player) = actor.player else {
        return Ok(Answer {
            success: true,
            lines: Vec::new(),
            effect: Effect::None,
        });
    };

    if name == CLEAR {
        // `:31-36` — every key whose value is this player, removed. The match is
        // `equals`, so `CLEAR` is a class name, not the word.
        Ok(Answer {
            success: true,
            lines: vec![super::reply::track_type_cleared()],
            effect: Effect::ClearTrackedTypes { player },
        })
    } else {
        // `:38-40` — the map is keyed by the **type**, so a second type does not
        // replace the first: one player can track several.
        Ok(Answer {
            success: true,
            lines: vec![super::reply::track_type_enabled(name)],
            effect: Effect::TrackType {
                player,
                name: name.to_owned(),
            },
        })
    }
}

/// `citizenData.getEntity()` — the sibling's sheet, which carries the live
/// entity or nothing.
fn loaded_entity<'a>(
    session: &'a Session,
    colony: &Colony,
    citizen: i32,
) -> Option<&'a target::Loaded> {
    session
        .inner()
        .sheet(colony.id, citizen)
        .and_then(|sheet| sheet.entity.as_ref())
}

/// `citizenData.getEntity().isPresent()`.
fn loaded(session: &Session, colony: &Colony, citizen: i32) -> bool {
    loaded_entity(session, colony, citizen).is_some()
}

#[cfg(test)]
mod tests {
    use super::super::{reply, Config, Fleet, Sheet};
    use super::*;
    use crate::colony::{Citizen as RecordCitizen, Rank};
    use crate::commands::citizen_admin;
    use crate::commands::citizen_admin::target::Loaded;
    use crate::jobs::Job;

    const OWNER: u128 = 1;
    const STRANGER: u128 = 4;

    fn colony() -> crate::colony::Colony {
        let mut colony =
            crate::colony::Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.members.set(STRANGER, Rank::Neutral);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony.citizens.push(RecordCitizen::new(2, "Bram"));
        colony.citizens.push(RecordCitizen::new(3, "Cato"));
        colony
    }

    /// Ada is idle, Bram has a job, Cato has no loaded entity. Ada's entity
    /// is uuid 1001, Bram's 1002 — the toggle compares those.
    fn session() -> Session {
        Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(
                7,
                Sheet::new(1, [0, 64, 0])
                    .with_entity(Loaded::new([1, 64, 1], 20.0, 20.0).with_uuid(1001)),
            )
            .with_sheet(
                7,
                Sheet::new(2, [0, 64, 0])
                    .with_entity(Loaded::new([2, 64, 1], 20.0, 20.0).with_uuid(1002))
                    .with_job(Job::Builder),
            )
            .with_sheet(7, Sheet::new(3, [0, 64, 0]))
            .with_game_time(1200)
    }

    fn run(words: &[&str], session: &Session, actor: Actor, config: Config) -> Answer {
        super::super::run(session, actor, config, words)
    }

    #[test]
    fn walk_reads_a_position_or_the_stop_word() {
        assert_eq!(
            parse_walk(&["7", "1", "10", "64", "-3"]),
            Ok(Command::Walk {
                colony: super::super::ColonyRef::Id(7),
                citizen: 1,
                at: [10, 64, -3]
            })
        );
        assert_eq!(parse_walk(&["stop"]), Ok(Command::WalkStop));
    }

    #[test]
    fn the_stop_word_takes_nothing_else_and_a_position_is_all_or_nothing() {
        assert_eq!(
            parse_walk(&["stop", "7"]),
            Err(Refusal::Tree(
                crate::commands::Refusal::UnexpectedArgument {
                    word: "7".to_owned(),
                    usage: "citizens walk stop".to_owned()
                }
            ))
        );
        assert_eq!(
            parse_walk(&["7", "1", "10"]),
            Err(Refusal::Tree(
                crate::commands::Refusal::MissingArgument {
                    name: "location",
                    usage: Subcommand::CitizensWalk.usage()
                }
            ))
        );
        assert_eq!(
            parse_walk(&["7", "1", "10", "64", "x"]),
            Err(Refusal::Tree(
                crate::commands::Refusal::BadArgument {
                    name: "location",
                    word: "x".to_owned(),
                    expected: "a coordinate"
                }
            ))
        );
    }

    #[test]
    fn a_working_citizen_gets_the_three_minute_event() {
        let answer = run(
            &["walk", "7", "2", "10", "64", "10"],
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert!(answer.success);
        assert_eq!(answer.lines, Vec::new(), "Java answers 1 and says nothing");
        assert_eq!(
            answer.effect,
            Effect::Walk {
                colony: 7,
                citizen: 2,
                at: [10, 64, 10],
                order: Walk::JobEvent {
                    player: OWNER,
                    start: 1200,
                    deadline: 1200 + 3600,
                    reach: 4,
                    pause_ticks: 100
                }
            }
        );
    }

    #[test]
    fn an_idle_citizen_gets_a_plain_navigation_move_even_from_the_console() {
        // `:104-107` never reads the sender's uuid, so the console branch Java
        // crashes on is not reached here.
        let answer = run(
            &["walk", "7", "1", "10", "64", "10"],
            &session(),
            Actor::console(),
            Config::all_enabled(),
        );
        assert!(answer.success);
        assert_eq!(
            answer.effect,
            Effect::Walk {
                colony: 7,
                citizen: 1,
                at: [10, 64, 10],
                order: Walk::Navigation { speed: 1.0 }
            }
        );
    }

    #[test]
    fn a_working_citizen_from_the_console_is_refused_instead_of_crashing() {
        // `:76` — `UUID.fromString("unknown")`.
        assert_eq!(
            run(
                &["walk", "7", "2", "10", "64", "10"],
                &session(),
                Actor::console(),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::NotAnEntity)
        );
    }

    #[test]
    fn walk_refuses_an_unloaded_citizen_and_an_unknown_one() {
        assert_eq!(
            run(
                &["walk", "7", "3", "0", "64", "0"],
                &session(),
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(
                citizen_admin::Refusal::CitizenNotLoaded { colony: 7, id: 3 }
            ))
        );
        assert_eq!(
            run(
                &["walk", "7", "9", "0", "64", "0"],
                &session(),
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::UnknownCitizen {
                colony: 7,
                id: 9
            }))
        );
    }

    #[test]
    fn walk_in_another_dimension_answers_one_and_does_nothing() {
        // **The reference has to be `@mine`, and that is Java's rule, not a
        // convenience.** `:72` guards the body —
        // `if (context.getSource().getLevel() == entityCitizen.level)` — so a
        // colony that resolves but lives elsewhere is reached and skipped. A
        // **number** never gets there: `ColonyIdArgument.getColony` looks the id
        // up with `getColonyByWorld(colonyId, source.getLevel())`
        // (`ColonyIdArgument.java:107`) and throws `COMMAND_COLONY_ID_NOT_FOUND`
        // when the id is not in *that* world (`:109-113`) — the capability it
        // reads is the world's (`ColonyManager.java:233-243`). The owner options
        // go through `resolveByOwner` (`:122-128`) →
        // `getIColonyByOwner(w, uuid)` → `getColonyByOwner(owner)` on a server
        // (`ColonyManager.java:518-521`), which ignores `w` entirely.
        let nether = Session::new(Fleet::new(vec![colony()]), "minecraft:the_nether")
            .with_sheet(
                7,
                Sheet::new(1, [0, 64, 0]).with_entity(Loaded::new([1, 64, 1], 20.0, 20.0)),
            );
        let answer = run(
            &["walk", "@mine", "1", "10", "64", "10"],
            &nether,
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert!(answer.success);
        assert_eq!(answer.lines, Vec::new());
        assert_eq!(answer.effect, Effect::None);

        // The same words with the number are refused by the argument, before
        // `:72` is reached — the other half of the same Java rule.
        assert_eq!(
            run(
                &["walk", "7", "1", "10", "64", "10"],
                &nether,
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::Colony(
                crate::commands::Refusal::UnknownColony {
                    reference: "7".to_owned()
                }
            )))
        );
    }

    #[test]
    fn walk_needs_a_manager_but_walk_stop_does_not() {
        let session = session();
        assert_eq!(
            run(
                &["walk", "7", "1", "0", "64", "0"],
                &session,
                Actor::player(STRANGER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Tree(crate::commands::Refusal::NotManager {
                rank: Rank::Neutral
            }))
        );
        // `:126` — no precondition on the `stop` literal.
        let stop = run(&["walk", "stop"], &session, Actor::player(STRANGER), Config::default());
        assert!(stop.success);
        assert_eq!(stop.effect, Effect::StopWalking { player: STRANGER });
    }

    #[test]
    fn track_path_enables_tracking_and_says_so() {
        let answer = run(
            &["trackPath", "7", "1"],
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_enabled()],
                effect: Effect::TrackCitizen {
                    player: OWNER,
                    target: TrackTarget::Citizen {
                        colony: 7,
                        citizen: 1,
                        uuid: Some(1001),
                    },
                }
            }
        );
    }

    #[test]
    fn tracking_the_same_citizen_again_disables_it() {
        // `:66` — the toggle only fires for the citizen already tracked, by uuid.
        let tracking = session().with_tracking(
            OWNER,
            TrackTarget::Citizen {
                colony: 7,
                citizen: 1,
                uuid: Some(1001),
            },
        );
        let answer = run(
            &["trackPath", "7", "1"],
            &tracking,
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_disabled()],
                effect: Effect::UntrackCitizen { player: OWNER }
            }
        );
    }

    #[test]
    fn tracking_another_citizen_overwrites_instead_of_stopping() {
        // `:53` — a different uuid overwrites (`put`, `:63`) with no removal
        // and no empty `SyncPathMessage` first: the effect is the track, never
        // `UntrackCitizen`.
        let tracking = session().with_tracking(
            OWNER,
            TrackTarget::Citizen {
                colony: 7,
                citizen: 2,
                uuid: Some(1002),
            },
        );
        let answer = run(
            &["trackPath", "7", "1"],
            &tracking,
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_enabled()],
                effect: Effect::TrackCitizen {
                    player: OWNER,
                    target: TrackTarget::Citizen {
                        colony: 7,
                        citizen: 1,
                        uuid: Some(1001),
                    },
                },
            }
        );
    }

    #[test]
    fn tracking_the_same_entity_uuid_disables_it_and_clears_the_paths() {
        // `CommandEntityTrack.java:53-58` — the same uuid: the disabled line,
        // the removal, and the empty `SyncPathMessage` the caller sends with
        // `UntrackCitizen`. The target need not be a citizen.
        let answer = execute_track_entity(OWNER, Some(TrackTarget::Entity(4242)), 4242);
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_disabled()],
                effect: Effect::UntrackCitizen { player: OWNER },
            }
        );
        // The same uuid reached from a citizen target toggles off too: both
        // Java commands compare entity uuids against the one map.
        let answer = execute_track_entity(
            OWNER,
            Some(TrackTarget::Citizen {
                colony: 7,
                citizen: 9,
                uuid: Some(4242),
            }),
            4242,
        );
        assert_eq!(answer.effect, Effect::UntrackCitizen { player: OWNER });
    }

    #[test]
    fn tracking_another_entity_uuid_overwrites_without_untracking() {
        // `:53` else-branch, `:63` — a plain `put`: no `UntrackCitizen`, no
        // empty paths message, whatever shape the previous target had.
        for tracked in [
            TrackTarget::Entity(9999),
            TrackTarget::Citizen {
                colony: 7,
                citizen: 1,
                uuid: Some(9999),
            },
        ] {
            let answer = execute_track_entity(OWNER, Some(tracked), 4242);
            assert_eq!(
                answer,
                Answer {
                    success: true,
                    lines: vec![reply::track_enabled()],
                    effect: Effect::TrackCitizen {
                        player: OWNER,
                        target: TrackTarget::Entity(4242),
                    },
                },
                "previous target {tracked:?}"
            );
        }
    }

    #[test]
    fn tracking_with_no_entry_yet_puts_without_removing_anything() {
        // `:53` — `getOrDefault(player, randomUUID)` never equals the entity,
        // so an absent entry is the overwrite branch with nothing to remove.
        let answer = execute_track_entity(OWNER, None, 4242);
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_enabled()],
                effect: Effect::TrackCitizen {
                    player: OWNER,
                    target: TrackTarget::Entity(4242),
                },
            }
        );
    }

    #[test]
    fn a_citizen_pair_without_uuid_still_toggles_on_the_pair() {
        // The fallback for a caller that reported no entity uuid: the pair is
        // the only identity it gave (`MANQUANT.md` §1).
        let untracked = TrackTarget::Citizen {
            colony: 7,
            citizen: 1,
            uuid: None,
        };
        assert!(untracked.is_same_entity(untracked));
        assert!(!untracked.is_same_entity(TrackTarget::Citizen {
            colony: 7,
            citizen: 2,
            uuid: None,
        }));
        assert!(!untracked.is_same_entity(TrackTarget::Entity(4242)));
    }

    #[test]
    fn track_path_from_the_console_answers_nothing() {
        // `:42-46` — the level-4 console passes the precondition, then returns 1.
        let answer = run(
            &["trackPath", "7", "1"],
            &session(),
            Actor::console(),
            Config::all_enabled(),
        );
        assert!(answer.success);
        assert_eq!(answer.lines, Vec::new());
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn track_path_needs_a_loaded_entity() {
        assert_eq!(
            run(
                &["trackPath", "7", "3"],
                &session(),
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(
                citizen_admin::Refusal::CitizenNotLoaded { colony: 7, id: 3 }
            ))
        );
    }

    #[test]
    fn track_path_type_clear_says_it_removed_the_players_keys() {
        let answer = run(
            &["trackPathType", "clear"],
            &session(),
            Actor::operator(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![reply::track_type_cleared()],
                effect: Effect::ClearTrackedTypes { player: OWNER }
            }
        );
    }

    #[test]
    fn track_path_type_is_exact_about_the_word_clear() {
        // `:31` compares with `equals`, so `CLEAR` is a class name to track.
        let answer = run(
            &["trackPathType", "CLEAR"],
            &session(),
            Actor::operator(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer.effect,
            Effect::TrackType {
                player: OWNER,
                name: "CLEAR".to_owned()
            }
        );
    }

    #[test]
    fn track_path_type_takes_exactly_one_word() {
        assert_eq!(
            parse_track_type(&[]),
            Err(Refusal::Tree(
                crate::commands::Refusal::MissingArgument {
                    name: "pathjobname",
                    usage: Subcommand::CitizensTrackType.usage()
                }
            ))
        );
        assert_eq!(
            parse_track_type(&["PathJobBuilder", "extra"]),
            Err(Refusal::Tree(
                crate::commands::Refusal::UnexpectedArgument {
                    word: "extra".to_owned(),
                    usage: Subcommand::CitizensTrackType.usage()
                }
            ))
        );
    }

    #[test]
    fn track_path_type_refuses_an_unoped_player() {
        assert_eq!(
            run(
                &["trackPathType", "PathJobBuilder"],
                &session(),
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::NotOperator)
        );
    }
}
