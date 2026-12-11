//! `printStats`: everything a colony knows about itself, in the eleven lines
//! `CommandColonyPrintStats.java:31-135` prints.
//!
//! Java reference: `CommandColonyPrintStats.java` (140 lines), `CommandColonyInfo.java`
//! for the six lines the two share (`:14-18`), `RaidManager.RaidHistory.toString`
//! (`:1196-1204`) for the raid line and `LocalResearchTree.getCompletedList`
//! (`:118-120`) for the last two.
//!
//! **Why this command is worth porting when `info` is not.** `info` is delegated to
//! `src/commands` (it prints five lines); `printStats` prints the four facts that
//! command does **not**: the away timer, the deletable flag, the buildings with their
//! average level, and the research count. Three of those are already in the port —
//! `crate::manager` keeps the hours and the flag, `crate::research` keeps the tree — so
//! the command is a reporter, not a new rule.
//!
//! **Two of its numbers are Java's own arithmetic, and one of them is `NaN`.**
//! `average level` is `(double) levels / count` (`:100`), where `count` only counts
//! buildings whose level is not 0 — so a colony whose huts are all level 0 divides by
//! zero, and Java prints **`NaN`** in the middle of a sentence. The port prints the same
//! `NaN` rather than a friendlier `0.0`: a test would otherwise be holding the port's
//! opinion instead of Java's line.
//!
//! **Three of its eleven strings have no space where a reader expects one**, and the
//! port keeps them: `ID: 7Name: Bridgewater` (`:49` concatenates `ID_TEXT + id +
//! NAME_TEXT + name`), `Buildings:4 average level:2.5` (`:100` starts a new literal) and
//! `Reasearches completed count:` (`:122`, the typo is Java's).

use mod_api::Text;

use crate::colony::Colony;
use crate::commands_citizen::reply::java_double;

use super::raids;
use super::{owner_name, Answer, Refusal, Session};

/// The namespace every research id carries, `Constants.MOD_ID`
/// (`api/util/constant/Constants.java:13`).
///
/// **A local constant, and not `crate::building::kind::NAMESPACE`**: that module is
/// private (`src/building/mod.rs:44` declares `mod kind;` and re-exports only
/// `Kind`), and the house rule is one `NAMESPACE` per module that needs it — the same
/// constant is re-declared at `src/blocks/mod.rs:74` and
/// `src/building_settings_api/value.rs:44`.
///
/// The two lines it stands on are the writer and the reader of the completed list:
/// `LocalResearchTree.java:375` builds each research id with
/// `new ResourceLocation(Constants.MOD_ID, research.getId().getPath())`, so what
/// `getCompletedList()` answers (`:418-421`) already carries the namespace, and
/// `CommandColonyPrintStats.java:120` prints those `ResourceLocation`s with
/// `toString`.
pub const NAMESPACE: &str = "minecolonies";

/// `CommandColonyPrintStats.CANNOT_BE_RAIDED` (`:27`), the line Java sends when
/// `canHaveRaiderEvents()` is false.
pub const CANNOT_BE_RAIDED: &str = "This colony is unable to be raided";

/// `CommandColonyPrintStats.printStats` (`:40-135`).
pub fn print_stats(session: &Session, colony: &Colony) -> Result<Answer, Refusal> {
    let mut lines = Vec::new();

    // `:48-49`: `ID_TEXT + colony.getID() + NAME_TEXT + colony.getName()` — **no space
    // between the id and `Name:`**, which is Java's concatenation.
    lines.push(Text::literal(format!(
        "ID: {}Name: {}",
        colony.id, colony.name
    )));
    // `:50-51`: `getOwnerName()`, which the port reads off the roster (`owner_name`).
    lines.push(Text::literal(format!("Mayor: {}", owner_name(session, colony))));
    // `:52-54`: Java prints `Citizens: n/max`, and the maximum is
    // `max(1, min(housing, research, config))` (`CitizenManager.java:503-506`) —
    // the same bound `info` prints, via `crate::commands::reply::citizen_max`:
    // the housing ceiling is calculated from `colony.buildings`, the research
    // effect is not in the record (so no research bound is applied), and the
    // configuration is taken at its default 250 (`ServerConfiguration.java:129`).
    lines.push(Text::literal(format!(
        "Citizens: {}/{}",
        colony.citizens.len(),
        crate::commands::reply::citizen_max(colony)
    )));
    // `:55-58`: the coordinates, in green (`Style.EMPTY.withColor(GREEN)`).
    let center = colony.center;
    let mut coordinates = Text::literal(format!(
        "Coordinates: x={} y={} z={}",
        center[0], center[1], center[2]
    ));
    coordinates.style.color = Some("green".to_owned());
    lines.push(coordinates);
    // `:59`: the away timer, which `crate::manager::lifecycle` counts.
    lines.push(Text::literal(format!(
        "Last contact with Owner or Officer: {} hours ago!",
        session.manager().hours(colony.id).unwrap_or(0)
    )));
    // `:60`: `IS_DELETABLE + !colony.canBeAutoDeleted()` — the double negative is
    // Java's, and so is the sentence.
    let deletable = session.manager().can_be_auto_deleted(colony.id).unwrap_or(true);
    lines.push(Text::literal(format!(
        "If true this colony cannot be deleted: {}",
        !deletable
    )));
    // `:62-65`.
    if !session.raider_events(colony.id) {
        lines.push(Text::literal(CANNOT_BE_RAIDED));
    }
    // `:67-71`: `getLastRaid()`, when there is one.
    if let Some(last) = session
        .raid_manager(colony.id)
        .and_then(crate::manager_03::raid::Manager::last_raid)
    {
        lines.push(Text::literal(raids::history_text(last)));
    }
    // `:73-106`: only when the colony has buildings at all.
    if !colony.buildings.is_empty() {
        let mut count = 0;
        let mut levels = 0;
        for building in &colony.buildings {
            if building.level != 0 {
                count += 1;
                levels += building.level;
            }
        }
        // `:100`: `(double) levels / count`, and `NaN` when no hut has a level.
        let average = f64::from(levels) / f64::from(count);
        lines.push(Text::literal(format!(
            "Buildings:{} average level:{}",
            colony.buildings.len(),
            java_double(average)
        )));
        // `:101-105`: one line, and Java puts the level straight after the name with no
        // space — `getSchematicName() + getBuildingLevel()`.
        let listing = colony
            .buildings
            .iter()
            .filter(|building| building.level != 0)
            .map(|building| {
                format!(
                    "{}{} pos:{}",
                    building.kind,
                    building.level,
                    raids::short_position(building.at)
                )
            })
            .collect::<Vec<String>>()
            .join("\n");
        lines.push(Text::literal(listing));
    }
    // `:118-120`: `LocalResearchTree.getCompletedList()` — the ids
    // `LocalResearchTree.java:375` built with `Constants.MOD_ID`, so each one reads as
    // `minecolonies:civilian/academic` and Java's `toString` prints it whole.
    let completed: Vec<String> = session
        .research(colony.id)
        .map(|progress| {
            progress
                .finished()
                .map(|id| format!("{NAMESPACE}:{id}"))
                .collect()
        })
        .unwrap_or_default();
    // `:122`: the typo is Java's.
    lines.push(Text::literal(format!(
        "Reasearches completed count:{}",
        completed.len()
    )));
    // `:123`: the joined list, which is the empty string when the colony researched
    // nothing — Java sends an empty component rather than skipping the line.
    lines.push(Text::literal(completed.join("\n")));

    Ok(Answer::reported(lines))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Rank};
    use crate::colony_commands::{reply, run, Source};
    use crate::commands::rules::Config;
    use crate::commands_general::Players;
    use crate::manager::Manager;
    use crate::manager_03::raid;
    use crate::research::{Progress, State, Tree};

    const OVERWORLD: &str = "minecraft:overworld";
    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony
            .buildings
            .push(Building::new("minecolonies:townhall", [0, 70, 0], 3));
        colony
            .buildings
            .push(Building::new("minecolonies:builder", [20, 70, 4], 2));
        colony.members.set(FRIEND, Rank::Friend);
        // Two citizens, so the `Citizens:` line has a number the test can hold.
        colony.citizens.push(crate::colony::Citizen::new(1, "Ada"));
        colony.citizens.push(crate::colony::Citizen::new(2, "Bo"));
        colony
    }

    fn session(colony: Colony) -> Session {
        let mut manager = Manager::new();
        manager.insert(colony).expect("a free id");
        Session::new(manager, OVERWORLD).with_players(
            Players::new()
                .with_name(OWNER, "Ada")
                .with_name(FRIEND, "Cy")
                .with_online(OWNER),
        )
    }

    fn lines(answer: &Answer) -> Vec<String> {
        answer.lines.iter().map(reply::resolve).collect()
    }

    #[test]
    fn the_printout_is_javas_ten_lines_for_a_colony_with_no_raid_on_record() {
        // Eleven with a raid (`:67-71`), ten without, and the two lines of the
        // building listing and of the research list are single components.
        let session = session(colony());
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        assert_eq!(printed[0], "ID: 7Name: Bridgewater", "`:` then the name, no space");
        assert_eq!(printed[1], "Mayor: Ada");
        assert_eq!(
            printed[2], "Citizens: 2/1",
            "no housing in the record, so the maximum is `max(1, min(0, 250))`"
        );
        assert_eq!(printed[3], "Coordinates: x=0 y=70 z=0");
        assert_eq!(
            printed[4],
            "Last contact with Owner or Officer: 0 hours ago!"
        );
        assert_eq!(
            printed[5],
            "If true this colony cannot be deleted: false",
            "canBeAutoDeleted starts true, and the sentence is a double negative"
        );
        assert_eq!(printed[6], "Buildings:2 average level:2.5");
        assert_eq!(
            printed[7],
            "minecolonies:townhall3 pos:0, 70, 0\nminecolonies:builder2 pos:20, 70, 4"
        );
        assert_eq!(printed[8], "Reasearches completed count:0");
        assert_eq!(printed[9], "", "the joined list of nothing");
        assert_eq!(printed.len(), 10, "nine lines plus the raid one Java skips");
    }

    #[test]
    fn citizens_over_the_housing_ceiling_are_printed_without_a_lower_bound() {
        // Java does not bound below: the count may exceed the maximum
        // (`ICitizenManager.java:105`). Two level-3 residences house three
        // citizens each (`LivingBuildingModule.java:103-106`), so twelve
        // citizens over a ceiling of six reads exactly `Citizens: 12/6`,
        // the same case `commands::reply` holds for `info`.
        let mut colony = colony();
        colony.buildings.clear();
        colony
            .buildings
            .push(Building::new("minecolonies:residence", [1, 71, 1], 3));
        colony
            .buildings
            .push(Building::new("minecolonies:residence", [4, 71, 4], 3));
        for id in 3..=12 {
            colony
                .citizens
                .push(crate::colony::Citizen::new(id, "Citizen"));
        }
        let session = session(colony);
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        assert_eq!(printed[2], "Citizens: 12/6");
    }

    #[test]
    fn the_coordinates_are_green_and_nothing_else_is() {
        let session = session(colony());
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = print_stats(&session, colony).expect("an operator command");
        assert_eq!(
            answer.lines[3].style.color.as_deref(),
            Some("green"),
            "CommandColonyPrintStats.java:65-68 colours the coordinates"
        );
        assert_eq!(answer.lines[0].style.color, None);
    }

    #[test]
    fn a_colony_whose_huts_are_all_level_zero_prints_nan_like_java() {
        // `:100`: `(double) 0 / 0` — and `String.valueOf(Double.NaN)` is `NaN`.
        let mut colony = colony();
        for building in &mut colony.buildings {
            building.level = 0;
        }
        let session = session(colony);
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        assert_eq!(printed[6], "Buildings:2 average level:NaN");
        assert_eq!(printed[7], "", "no hut with a level, so the listing is empty");
    }

    #[test]
    fn a_colony_that_cannot_be_raided_says_so_on_its_own_line() {
        let mut raids = raid::Manager::new();
        raids.set_can_have_raider_events(false);
        let session = session(colony()).with_raid_manager(7, raids);
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        assert!(printed.contains(&CANNOT_BE_RAIDED.to_owned()), "{printed:?}");
    }

    #[test]
    fn a_colony_that_has_been_raided_prints_the_last_record() {
        // `:67-71`: `getLastRaid()` and `RaidHistory.toString`.
        let mut raids = raid::Manager::new();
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
            .raider_event(
                &raid::Settings {
                    forced: true,
                    raider_amount: Some(4),
                    ..raid::Settings::default()
                },
                &env,
                24_000,
            )
            .expect("a forced raid with a point starts");
        let session = session(colony()).with_raid_manager(7, raids);
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        let raid_line = printed
            .iter()
            .find(|line| line.starts_with("Raid on: "))
            .expect("the last raid is printed");
        assert!(raid_line.contains("Raiders spawned: 4"), "{raid_line}");
        assert!(
            raid_line.contains("Type: minecolonies:barbarian_raid pos: 0, 70, 0"),
            "{raid_line}"
        );
    }

    #[test]
    fn the_research_count_is_the_colonys_and_each_id_carries_the_namespace() {
        // `:118-120`: `getCompletedList()` answers resource locations.
        let tree = Tree::load().expect("the shipped table reads");
        let research = tree.get("civilian/academic").expect("a known research");
        let mut progress = Progress::new();
        progress.record(research, State::Finished, 0);
        let session = session(colony()).with_research(7, progress);
        let colony = session.manager().record(7).expect("Bridgewater");
        let printed = lines(&print_stats(&session, colony).expect("an operator command"));
        assert!(
            printed.contains(&"Reasearches completed count:1".to_owned()),
            "{printed:?}"
        );
        assert!(
            printed.contains(&"minecolonies:civilian/academic".to_owned()),
            "{printed:?}"
        );
    }

    #[test]
    fn printstats_is_operator_only_where_info_is_a_manager_command() {
        // `CommandColonyPrintStats.java:31` is an `IMCOPCommand`; `CommandColonyInfo`
        // is not (`:22`).
        let session = session(colony());
        let refused = run(
            &session,
            &Source::player(FRIEND, [0, 70, 0]),
            Config::all_enabled(),
            &["printStats", "7"],
        );
        assert!(!refused.success);
        assert_eq!(refused.lines, reply::refusal(&super::super::Refusal::NotOperator));
        assert!(run(
            &session,
            &Source::operator(OWNER, [0, 70, 0]),
            Config::all_enabled(),
            &["printStats", "7"]
        )
        .success);
    }
}
