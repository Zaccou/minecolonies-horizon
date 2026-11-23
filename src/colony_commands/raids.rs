//! `raid` and `raidhistory`: the two commands that read or write the colony's raid
//! manager.
//!
//! Java reference: `CommandRaid.java` (215 lines, the longest of the subtree) and
//! `CommandColonyRaidsInfo.java` (63), over
//! `core/colony/events/raid/RaidManager.java` — `setRaidNextNight` (`:231-235`),
//! `raiderEvent` (`:254-460`), `getAllRaids` (`:1110-1113`) and `RaidHistory.toString`
//! (`:1196-1204`).
//!
//! **Neither command invents a raid.** `manager_03::raid` already ports the rules —
//! the difficulty ladder, the six requestable types, the spawn result — and this
//! module only does what a command does around it: read the argument, check the type
//! against the **registry**, and hand the settings to the caller.
//!
//! **Two different type lists exist, and confusing them is the trap.** The command
//! validates against the **eight** registered raid events
//! (`ModColonyEventTypeInitializer.java:30-37`); the ladder only honours the **six** of
//! [`crate::manager_03::raid::REQUESTABLE_RAID_TYPES`], because it *produces* the two
//! ship raids and never compares an incoming type against them
//! (`RaidManager.java:346-445`). So `raid <id> now norsemen_ship_raid` is a **valid
//! command** that the ladder answers `NoSpawnPoint`, and a port that used
//! `known_raid_type` here would refuse a word Java accepts. A test holds both.
//!
//! **`raid now` has no line to send yet.** Java answers per colony with
//! `COMMAND_RAID_NOW_SUCCESS` or `COMMAND_RAID_NOW_FAILURE` **after** `raiderEvent`
//! returned (`:180-194`), and the result needs the world's spawn search. So the answer
//! carries [`super::Effect::StartRaid`] and no line; [`super::reply::raid_now_success`]
//! and [`super::reply::raid_now_failure`] build the two lines once the caller has the
//! result. `raid tonight` *is* complete: `setRaidNextNight` cannot fail, so the one
//! line per colony is sent here.
//!
//! **A quoted raid type is not representable, and nothing is lost.** Java's argument
//! is `StringArgumentType.string()`, which accepts `"a type with spaces"`; the port's
//! parser splits words, so a quoted type would be three arguments. No registered type
//! contains a space (`ModColonyEventTypeInitializer.java:30-37`), so no valid command
//! becomes unreachable.

use crate::colony::Colony;
use crate::commands_citizen::reply::java_double;
use crate::manager_03::raid;

use super::reply;
use super::{Answer, ColonySelection, Effect, RaidTime, Refusal, Session, Source};

/// `RaidManager.TICKS_DAY` — the divisor `RaidHistory.toString` applies to `raidTime`
/// (`:1198`, `raidTime / 24000L`), a Minecraft day in ticks.
pub const TICKS_PER_DAY: i64 = 24_000;

/// The **eight** raid event types the registry holds, in
/// `ModColonyEventTypeInitializer.java:30-37`'s order, each with the constant it is
/// registered under.
///
/// These are the paths, not the type ids: `ResourceLocation(MOD_ID, path)`, and the
/// command builds exactly that from the word the player types
/// (`CommandRaid.java:120`).
pub const RAID_EVENT_TYPES: [&str; 8] = [
    "pirate_raid",         // PirateRaidEvent.java:27
    "barbarian_raid",      // BarbarianRaidEvent.java:30
    "egyptian_raid",       // EgyptianRaidEvent.java:33
    "amazon_raid",         // AmazonRaidEvent.java:33
    "norsemen_raid",       // NorsemenRaidEvent.java:30
    "norsemen_ship_raid",  // NorsemenShipRaidEvent.java:27
    "pirate_ground_raid",  // PirateGroundRaidEvent.java:30
    "drowned_pirate_raid", // DrownedPirateRaidEvent.java:37
];

/// `raid <colonyID|@all> <raidtime> [raidtype [allowships [raidamount [raidlocation]]]]`
/// (`CommandRaid.java:135-166`).
pub fn raid(
    session: &Session,
    selection: &ColonySelection,
    time: RaidTime,
    settings: &raid::Settings,
    source: &Source,
) -> Result<Answer, Refusal> {
    // `getRaidType` (`:117-126`): `new ResourceLocation(MOD_ID, word)`, then the
    // registry, then `isRaidEvent()`. Java throws a `CommandSyntaxException` from
    // inside the handler and `IMCCommand.java:73-78` eats it; the port names the type.
    if let Some(name) = &settings.raid_type {
        if !RAID_EVENT_TYPES.contains(&name.as_str()) {
            return Err(Refusal::RaidTypeUnknown { name: name.clone() });
        }
    }
    let colonies = targets(session, selection, source)?;
    let ids: Vec<i32> = colonies.iter().map(|colony| colony.id).collect();
    match time {
        // `startRaidNow` (`:174-196`): one `raiderEvent` per colony, and the answer
        // depends on the result — which is the caller's, because the spawn search is
        // the world's.
        RaidTime::Now => Ok(Answer::changed(
            Effect::StartRaid {
                colonies: ids,
                settings: settings.clone(),
            },
            Vec::new(),
        )),
        // `startRaidTonight` (`:198-206`): `setRaidNextNight` cannot fail, so Java's
        // line is unconditional and so is this one.
        RaidTime::Tonight => {
            let lines: Vec<mod_api::Text> = colonies
                .iter()
                .map(|colony| reply::raid_tonight_success(&colony.name))
                .collect();
            Ok(Answer::changed(
                Effect::ScheduleRaid {
                    colonies: ids,
                    settings: settings.clone(),
                },
                lines,
            ))
        }
    }
}

/// `raidhistory <colonyID>` (`CommandColonyRaidsInfo.java:29-58`).
///
/// One line per record, oldest first (`getAllRaids` answers the list as it stands,
/// `:1110-1113`), and the number of hours is Java's own rounding:
/// `Math.round(100 * delta / 72000) / 100.0` (`:41`) — hundredths of an hour, then a
/// `double`, which prints as `1.5` and **not** as `1.5` vs `2` depending on the
/// language. `java_double` is the port's shared answer to that.
///
/// The switch this command reads (`canPlayerUseShowColonyInfoCommand`, `:31-38`)
/// **can never fire**: the class is an `IMCOPCommand`, so a source that is not an
/// operator was already refused by `IMCOPCommand.java:20-38`, and the switch's own
/// test is `!hasPermission(OP_PERM_LEVEL) && !config` (`:33`). The port keeps the gate
/// in the table ([`super::Subcommand::gate`]) and a test proves it is unreachable
/// rather than deleting a line Java has.
pub fn history(session: &Session, colony: &Colony) -> Result<Answer, Refusal> {
    let Some(manager) = session.raid_manager(colony.id) else {
        // No raid manager was handed in: the colony has never been raided *in this
        // session*, which is Java's empty list on a fresh colony, and `getAllRaids` on
        // an empty list prints nothing (`:44`).
        return Ok(Answer::reported(Vec::new()));
    };
    let now = session.now();
    let lines = manager
        .history()
        .iter()
        .map(|record| {
            mod_api::Text::literal(format!(
                "{} hours ago:{}",
                // `:41`: `Math.round(100 * (gameTime - raidTime) / (20.0 * 60 * 60)) / 100.0`.
                java_double(hours_since(now, record.raid_time)),
                history_text(record)
            ))
        })
        .collect();
    Ok(Answer::reported(lines))
}

/// `Math.round(100 * (gameTime - raidTime) / (20.0 * 60 * 60)) / 100.0`
/// (`CommandColonyRaidsInfo.java:41`), in hundredths of an hour.
///
/// `20 * 60 * 60` is the ticks in an hour, which the constant spells out:
/// [`crate::manager::TICKS_HOUR`] is the manager's own copy of it, and this module uses
/// the command's arithmetic rather than a second reading of the same number.
pub fn hours_since(now: i64, raid_time: i64) -> f64 {
    let delta = (now - raid_time) as f64;
    let hundredths = (100.0 * delta / (crate::manager::TICKS_HOUR as f64)).round();
    hundredths / 100.0
}

/// `RaidHistory.toString()` (`:1196-1204`), field for field.
///
/// The spawn lines are `RaidSpawnInfo.toString` (`:1248-1251`), which prints the
/// **full** type id (`minecolonies:barbarian_raid`) and `BlockPos.toShortString()` —
/// `x, y, z`, with no `BlockPos` prefix, unlike `claiminfo`'s `%s`.
pub fn history_text(record: &raid::History) -> String {
    let spawns = record
        .spawns
        .iter()
        .map(|point| {
            format!(
                "Type: {}:{} pos: {}",
                raid::RAID_NAMESPACE,
                point.raid_type.as_deref().unwrap_or_default(),
                short_position(point.at)
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    format!(
        "Raid on: {}\nRaiders spawned: {}\nRaiders killed: {}\nCitizens lost: {}\nDifficulty: {}\nSpawns:{}",
        record.raid_time / TICKS_PER_DAY,
        record.raider_amount,
        record.dead_raiders,
        record.lost_citizens,
        java_double(record.difficulty),
        spawns
    )
}

/// `BlockPos.toShortString()`: `x, y, z`, which is what `RaidSpawnInfo` prints.
pub fn short_position(at: [i32; 3]) -> String {
    format!("{}, {}, {}", at[0], at[1], at[2])
}

/// The colonies a `raid` names: the one the reference resolves, or every colony of the
/// dimension for `@all`.
///
/// `MultiColonyIdArgument.AllOption` answers `getAllColonies()` and then `getColonies`
/// filters with `getColonyByWorld(id, source.getLevel())` (`:80-88`), so a colony of
/// another dimension is dropped by its own absence — which is what the filter says.
fn targets<'a>(
    session: &'a Session,
    selection: &ColonySelection,
    source: &Source,
) -> Result<Vec<&'a Colony>, Refusal> {
    match selection {
        ColonySelection::One(reference) => {
            let colony = super::resolve(session, reference, source.actor, source.at)?;
            Ok(vec![colony])
        }
        ColonySelection::All => Ok(session
            .manager()
            .colonies()
            .filter(|colony| colony.dimension == session.level())
            .collect()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Rank;
    use crate::colony_commands::{run, Subcommand};
    use crate::commands::rules::Config;
    use crate::commands_general::Players;
    use crate::manager::Manager;
    use crate::manager_03::raid;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;

    fn manager() -> Manager {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony.members.set(FRIEND, Rank::Friend);
        let mut other = Colony::new(8, "Netherhall", NETHER, [0, 70, 0], FRIEND);
        other.members.set(FRIEND, Rank::Owner);
        let mut manager = Manager::new();
        manager.insert(colony).expect("a free id");
        manager.insert(other).expect("a free id");
        manager
    }

    fn session() -> Session {
        Session::new(manager(), OVERWORLD)
            .with_players(
                Players::new()
                    .with_name(OWNER, "Ada")
                    .with_name(FRIEND, "Cy")
                    .with_online(OWNER)
                    .with_online(FRIEND),
            )
            .with_now(2 * 24_000)
    }

    /// A raid manager with **one** record, produced by the ladder itself rather than
    /// built by hand: `manager_03::raid::Manager`'s fields are private, so the only
    /// honest way to a history is to run the raid.
    fn one_raid() -> raid::Manager {
        let mut raids = raid::Manager::new();
        let settings = raid::Settings {
            forced: true,
            raider_amount: Some(12),
            location: Some([0, 70, 0]),
            ..raid::Settings::default()
        };
        let points = [raid::Point::new([0, 70, 0], Some("barbarian_raid"))];
        let env = raid::Env {
            world_present: true,
            can_raid: true,
            raid_level: 100,
            max_raiders: 20,
            players: 2,
            roll: 0.5,
            config_raid_difficulty: 5.0,
            vanilla_difficulty: 2.0,
            points: &points,
        };
        raids
            .raider_event(&settings, &env, 24_000)
            .expect("a forced raid with one point starts");
        raids
    }

    fn settings(count: Option<i32>) -> raid::Settings {
        raid::Settings {
            forced: true,
            raider_amount: count,
            ..raid::Settings::default()
        }
    }

    #[test]
    fn raid_now_orders_a_forced_attempt_and_leaves_the_two_lines_to_the_caller() {
        // `:174-196`: Java's line depends on `RaidSpawnResult`, which needs the world.
        let session = session();
        let source = Source::operator(OWNER, [0, 70, 0]);
        let answer = raid(
            &session,
            &ColonySelection::One(super::super::ColonyRef::Id(7)),
            RaidTime::Now,
            &settings(None),
            &source,
        )
        .expect("an operator command");
        assert!(
            answer.lines.is_empty(),
            "the caller sends the line, with the reason it got"
        );
        assert_eq!(
            answer.effect,
            Effect::StartRaid {
                colonies: vec![7],
                settings: settings(None),
            }
        );
    }

    #[test]
    fn raid_tonight_writes_the_settings_and_one_line_per_colony() {
        // `:198-206`: `setRaidNextNight` then the sentence, per colony.
        let session = session();
        let source = Source::operator(OWNER, [0, 70, 0]);
        let answer = raid(
            &session,
            &ColonySelection::All,
            RaidTime::Tonight,
            &settings(Some(8)),
            &source,
        )
        .expect("an operator command");
        assert_eq!(
            answer.effect,
            Effect::ScheduleRaid {
                colonies: vec![7],
                settings: settings(Some(8)),
            },
            "@all is filtered by dimension, so the nether colony is not here"
        );
        assert_eq!(answer.lines.len(), 1);
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "A raid on colony Bridgewater is coming tonight!"
        );
    }

    #[test]
    fn all_of_a_dimension_with_no_colony_runs_and_says_nothing() {
        // `:199-205`: the loop over an empty list runs zero times and the method
        // returns 1 — a success that changed nothing.
        let session = Session::new(Manager::new(), OVERWORLD);
        let answer = raid(
            &session,
            &ColonySelection::All,
            RaidTime::Tonight,
            &settings(None),
            &Source::operator(OWNER, [0, 70, 0]),
        )
        .expect("an operator command");
        assert!(answer.success);
        assert!(answer.lines.is_empty());
        assert_eq!(
            answer.effect,
            Effect::ScheduleRaid {
                colonies: Vec::new(),
                settings: settings(None),
            }
        );
    }

    #[test]
    fn the_eight_registered_types_are_accepted_and_only_six_of_them_can_land() {
        // The command's list is the registry's (`ModColonyEventTypeInitializer.java:30-37`),
        // the ladder's is `RaidManager.java:346-445`.
        assert_eq!(RAID_EVENT_TYPES.len(), 8);
        for name in RAID_EVENT_TYPES {
            let session = session();
            let answer = raid(
                &session,
                &ColonySelection::One(super::super::ColonyRef::Id(7)),
                RaidTime::Tonight,
                &raid::Settings {
                    raid_type: Some(name.to_owned()),
                    ..settings(None)
                },
                &Source::operator(OWNER, [0, 70, 0]),
            );
            assert!(answer.is_ok(), "the command accepts {name}");
        }
        // The two ship raids are produced by the ladder and never compared against.
        for name in ["norsemen_ship_raid", "pirate_ground_raid"] {
            assert!(RAID_EVENT_TYPES.contains(&name));
            assert!(
                !raid::known_raid_type(name),
                "{name} cannot be requested, and the command still accepts it"
            );
        }
        for name in ["barbarian_raid", "pirate_raid", "egyptian_raid"] {
            assert!(raid::known_raid_type(name), "{name} can land");
        }
    }

    #[test]
    fn an_unknown_type_is_named_where_java_swallows_the_exception() {
        // `:117-126` throws inside the handler, and `IMCCommand.java:73-78` eats it.
        let session = session();
        let answer = raid(
            &session,
            &ColonySelection::One(super::super::ColonyRef::Id(7)),
            RaidTime::Now,
            &raid::Settings {
                raid_type: Some("dragon_raid".to_owned()),
                ..settings(None)
            },
            &Source::operator(OWNER, [0, 70, 0]),
        );
        assert_eq!(
            answer,
            Err(Refusal::RaidTypeUnknown {
                name: "dragon_raid".to_owned()
            })
        );
        assert_eq!(
            reply::resolve(&reply::refusal(&Refusal::RaidTypeUnknown {
                name: "dragon_raid".to_owned()
            })[0]),
            "Invalid raid event type dragon_raid"
        );
    }

    #[test]
    fn raid_is_operator_only_and_a_friend_is_told_so() {
        let session = session();
        let refused = run(
            &session,
            &Source::player(FRIEND, [0, 70, 0]),
            Config::all_enabled(),
            &["raid", "@all", "tonight"],
        );
        assert!(!refused.success);
        assert_eq!(refused.lines, reply::refusal(&Refusal::NotOperator));
        assert!(run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            Config::all_enabled(),
            &["raid", "@all", "tonight"]
        )
        .success);
    }

    #[test]
    fn raid_history_of_a_colony_nothing_raided_is_a_success_with_no_line() {
        let session = session();
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = history(&session, colony).expect("an operator command");
        assert!(answer.success);
        assert!(answer.lines.is_empty());
        assert_eq!(answer.effect, Effect::None);
    }

    #[test]
    fn raid_history_prints_javas_hours_then_the_record_field_for_field() {
        // `:41` for the hours, `:1196-1204` for the record, `:1248-1251` for a spawn.
        let session = session().with_raid_manager(7, one_raid());
        let record = session
            .raid_manager(7)
            .expect("the session declared one")
            .history()[0]
            .clone();
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = history(&session, colony).expect("an operator command");
        assert_eq!(answer.lines.len(), 1);
        let rendered = reply::resolve(&answer.lines[0]);
        // now = 2 * 24 000, raidTime = 24 000 → one third of an hour, in Java's own
        // hundredths.
        assert_eq!(hours_since(48_000, 24_000), 0.33, "{rendered}");
        assert!(rendered.starts_with("0.33 hours ago:Raid on: 1\n"), "{rendered}");
        assert!(rendered.contains("\nRaiders spawned: 12\n"), "{rendered}");
        assert!(rendered.contains("\nRaiders killed: 0\n"), "{rendered}");
        assert!(rendered.contains("\nCitizens lost: 0\n"), "{rendered}");
        // The difficulty is the ladder's number, printed the way Java prints a double.
        assert!(
            rendered.contains(&format!(
                "\nDifficulty: {}\n",
                java_double(record.difficulty)
            )),
            "{rendered}"
        );
        assert!(
            rendered.contains("\nSpawns:Type: minecolonies:barbarian_raid pos: 0, 70, 0"),
            "{rendered}"
        );
    }

    #[test]
    fn the_hour_count_is_hundredths_rounded_like_java_math_round() {
        // `Math.round(100 * delta / 72000) / 100.0`: half-up, and the ticks in an hour
        // are 20 * 60 * 60.
        assert_eq!(crate::manager::TICKS_HOUR, 72_000);
        assert_eq!(hours_since(72_000, 0), 1.0);
        assert_eq!(hours_since(108_000, 0), 1.5);
        assert_eq!(hours_since(0, 0), 0.0);
        assert_eq!(hours_since(36_000, 0), 0.5);
        assert_eq!(hours_since(360, 0), 0.01, "one tick is not zero");
        assert_eq!(java_double(hours_since(72_000, 0)), "1.0");
        assert_eq!(java_double(hours_since(108_000, 0)), "1.5");
    }

    #[test]
    fn the_showinfo_switch_of_raidhistory_cannot_fire() {
        // `:31-38` tests `!hasPermission(4) && !config`, and the class is an
        // `IMCOPCommand`: a source that is not an operator never reaches this line.
        let session = session().with_raid_manager(7, one_raid());
        let off = Config {
            show_info: false,
            ..Config::default()
        };
        assert!(!off.allows(super::super::Subcommand::RaidHistory.gate()));
        // With the switch **off**, an operator still reads the history, because
        // `rules::gate` honours `hasPermission(OP_PERM_LEVEL)` exactly as Java does.
        let answer = run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            off,
            &["raidhistory", "7"],
        );
        assert!(answer.success, "the op clause of IMCOP comes first");
        assert_eq!(answer.lines.len(), 1);
        assert_eq!(
            Subcommand::RaidHistory.gate(),
            super::super::Gate::ShowInfo
        );
    }

    #[test]
    fn raid_history_refuses_a_colony_of_another_dimension_by_its_number() {
        let session = session().with_raid_manager(7, one_raid());
        let answer = run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            Config::all_enabled(),
            &["raidhistory", "8"],
        );
        assert!(!answer.success);
        assert_eq!(
            answer.lines,
            reply::refusal(&Refusal::Tree(crate::commands::Refusal::UnknownColony {
                reference: "8".to_owned()
            }))
        );
    }
}
