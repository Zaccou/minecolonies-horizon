//! What the player reads: the lines of each admin command, in Java's order and
//! with Java's words.
//!
//! Java reference: `CommandCitizenInfo.java:51-147`, `CommandCitizenList.java:59-149`,
//! `CommandCitizenKill.java:61-65`, `CommandGetRanks.java:108-125`,
//! `CommandBackup.java:22-31`, `CommandHelp.java:35-38`, and the keys of
//! `CommandTranslationConstants.java:13-132`. The English behind each key is
//! `assets/minecolonies/lang/manual_en_us.json` — the line numbers below are that
//! file's.
//!
//! **Formatting codes are dropped, the words are not.** Java's lines carry `§2`
//! (dark green) and `§4` (dark red) escapes; a `Text` component has no legacy
//! code parsing (`crates/horizon-mod-vocab/src/text/mod.rs:233-236` says so on
//! `Literal`), so the port keeps the sentence and loses the escape. What it
//! *does* keep is every style the SDK can express: the `RUN_COMMAND` click that
//! teleports (`CommandCitizenInfo.java:158-161`), the gold bold page buttons
//! (`:133-140`, `CommandGetRanks.java:117-121`) and the `OPEN_URL` links of the
//! help page (`CommandHelp.java:36-38`).
//!
//! **Lines the world must answer first are not built here.** Three commands
//! print something only *after* acting: `kill` of animals prints the count it
//! killed (`:33`), `backup` prints whether the backup ran
//! (`CommandBackup.java:23-30`) and `spawnNew` prints the name of the citizen it
//! created (`CommandCitizenSpawnNew.java:34-35`). The port's `Answer` cannot know
//! any of the three, so it carries the `Effect` alone and [`killed`],
//! [`backup`] and [`spawn`] build Java's line when the host answers.

use mod_api::text::{TextClick, TextContent};
use mod_api::Text;

use crate::colony::{Colony, Rank};

use super::target::{self, Citizen, Sheet};
use super::{Refusal, Session};

/// Java's message keys, kept verbatim (`CommandTranslationConstants.java`), with
/// the English of `manual_en_us.json` minus the formatting escapes.
pub mod key {
    use crate::commands::reply::Msg;

    // `CommandTranslationConstants.java:19`.
    pub const CITIZEN_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.notfound",
        english: "Wrong citizen ID, no citizen found.",
    };
    // `:21`.
    pub const CITIZEN_NOT_LOADED: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.notloaded",
        english: "Citizen entity not loaded!",
    };
    // `:27` (lang `:441`).
    pub const CITIZEN_INFO: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.desc",
        english: "ID:  %d  Name:  %s",
    };
    // `:29`.
    pub const CITIZEN_POSITION: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.pos",
        english: "Citizen position: x=%s y=%s z=%s",
    };
    // `:31`.
    pub const CITIZEN_HOME: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.homepos",
        english: "Home position: x=%s y=%s z=%s",
    };
    // `:33`.
    pub const CITIZEN_HEALTH: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.health",
        english: "Health: %s Max Health: %s",
    };
    // `:37`.
    pub const CITIZEN_WORK: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.workpos",
        english: "Work position: x=%s y=%s z=%s",
    };
    // `:39`.
    pub const CITIZEN_NO_WORK: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.workposnull",
        english: "Work position: No work position found!",
    };
    // `:41`.
    pub const CITIZEN_JOB: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.job",
        english: "Job: %s",
    };
    // `:45`.
    pub const CITIZEN_NO_JOB: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.jobnull",
        english: "Job: Unemployed",
    };
    // `:47`.
    pub const CITIZEN_ACTIVITY: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.activity",
        english: "Citizen state: %s Job: %s Jobstate: %s",
    };
    // `:49`.
    pub const CITIZEN_NO_ACTIVITY: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.noactivity",
        english: "No activity is being desired or executed!",
    };
    // `:43`.
    pub const CITIZEN_FOOD: Msg = Msg {
        key: "com.minecolonies.command.citizeninfo.food",
        english: "Full food history: %s, Quality: %d, Diversity: %d, Last Eaten: %s",
    };
    // `:51`.
    pub const KILL_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.citizenkill.success",
        english: "Has been killed.",
    };
    // `:53`.
    pub const LIST_TOP: Msg = Msg {
        key: "com.minecolonies.command.citizenlist.pagetop",
        english: "   ------------------ page %d of %d ------------------",
    };
    // `:55`.
    pub const LIST_LINE: Msg = Msg {
        key: "com.minecolonies.command.citizenlist.pageline",
        english: " ----------------",
    };
    // `:57`.
    pub const LIST_STYLE: Msg = Msg {
        key: "com.minecolonies.command.citizenlist.pagestyle",
        english: " | ",
    };
    // `:59`.
    pub const LIST_PREV: Msg = Msg {
        key: "com.minecolonies.command.citizenlist.prev",
        english: " <- prev",
    };
    // `:61`.
    pub const LIST_NEXT: Msg = Msg {
        key: "com.minecolonies.command.citizenlist.next",
        english: "next -> ",
    };
    // `:65`.
    pub const RELOAD_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.citizenreload.success",
        english: "Updated entity for citizen ID %s.",
    };
    // `:67`.
    pub const SPAWN_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.citizenspawn.success",
        english: "Spawned new citizen (%s).",
    };
    // `:126`.
    pub const BACKUP_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.backup.success",
        english: "Successfully backed up colony data!",
    };
    // `:128`.
    pub const BACKUP_FAILED: Msg = Msg {
        key: "com.minecolonies.command.backup.failed",
        english: "Failed to back up colony data!",
    };
    // `:130`.
    pub const HELP_WIKI: Msg = Msg {
        key: "com.minecolonies.command.help.wiki",
        english: "Check out the wiki to learn more: ",
    };
    // `:132`.
    pub const HELP_DISCORD: Msg = Msg {
        key: "com.minecolonies.command.help.discord",
        english: "Join the community at  ",
    };
    // `:13`.
    pub const NOT_OPERATOR: Msg = Msg {
        key: "com.minecolonies.command.notop",
        english: "Must be OP to use this command.",
    };
    // `:15`.
    pub const DISABLED_IN_CONFIG: Msg = Msg {
        key: "com.minecolonies.command.notenabledinconfig",
        english: "This command is disabled in the config.",
    };
    // `:25`, and the English is Java's (`manual_en_us.json:470`). The sibling
    // module's copy of this key carries a paraphrase ("There is no player named
    // %s"); the sentence a player reads is this one, and a fallback is what the
    // player reads until the key is translated, so this module keeps Java's words.
    pub const PLAYER_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.playernotfound",
        english: "Player %s could not be found.",
    };
    // `CommandTranslationConstants.java:17` (`COMMAND_COLONY_ID_NOT_FOUND`), the
    // sentence of `manual_en_us.json:468`. Same reason as the key above: the
    // sibling's copy of this key says "There is no colony %s", which is not
    // Java's text and would be the only thing a player ever reads.
    pub const COLONY_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.colonyidnotfound",
        english: "Colony with ID %s could not be found in this dimension!",
    };
    // `ColonyIdArgument.ERROR_UNKNOWN_COLONY` (`:32-33`), `manual_en_us.json:393`.
    pub const NO_COLONY_HERE: Msg = Msg {
        key: "com.minecolonies.command.argument.colony.unknown",
        english: "There is no colony here",
    };
}

/// The links the help page prints (`CommandHelp.java:18-19`).
pub const WIKI_URL: &str = "https://wiki.minecolonies.ldtteam.com";
pub const DISCORD_URL: &str = "https://discord.minecolonies.com";

/// The `list` click target: `/minecolonies citizens list %d %d`
/// (`CommandCitizenList.java:33`).
pub fn list_command(colony: i32, page: i32) -> String {
    format!("/minecolonies citizens list {colony} {page}")
}

/// The `info` click target: `/minecolonies citizens info %d %d`
/// (`CommandCitizenList.java:34`).
pub fn info_command(colony: i32, citizen: i32) -> String {
    format!("/minecolonies citizens info {colony} {citizen}")
}

/// The `ranks` click target: `/minecolonies ranks ` + page
/// (`CommandGetRanks.java:32`, `:118`).
pub fn ranks_command(page: i32) -> String {
    format!("/minecolonies ranks {page}")
}

/// The lines of a refusal: Java's sentence when the rule has one, and the port's
/// own detail when Java names neither number it was given.
pub fn refusal(refusal: &Refusal) -> Vec<Text> {
    // Spelled out at each use: `Text::literal` takes `impl Into<String>`, so one
    // binding could not serve both the `&str` and the `String` values below.
    match refusal {
        // The colony tree's own refusals — an unknown colony, a bad argument, a
        // rank that is not a manager — already have their line. The **unknown
        // colony** one is overridden below: the sibling spells it "There is no
        // colony %s", while the key it carries says
        // "Colony with ID %s could not be found in this dimension!"
        // (`manual_en_us.json:468`), and that sentence is what a player reads
        // until the key is translated.
        Refusal::Colony(inner) => colony_refusal(inner),
        Refusal::MissingSubcommand => vec![port_key::USAGE.text(Vec::new())],
        Refusal::UnknownSubcommand { word } => vec![
            port_key::UNKNOWN_SUBCOMMAND.text(vec![Text::literal(word.as_str())]),
            port_key::USAGE.text(Vec::new()),
        ],
        Refusal::NotOperator => vec![key::NOT_OPERATOR.text(Vec::new())],
        Refusal::DisabledInConfig { .. } => vec![key::DISABLED_IN_CONFIG.text(Vec::new())],
        Refusal::NotAPlayer => vec![port_key::NOT_A_PLAYER.text(Vec::new())],
        Refusal::UnknownCitizen { colony, id } => vec![
            key::CITIZEN_NOT_FOUND.text(Vec::new()),
            port_key::NO_SUCH_CITIZEN.text(vec![number(*colony), number(*id)]),
        ],
        Refusal::CitizenNotLoaded { colony, id } => vec![
            key::CITIZEN_NOT_LOADED.text(Vec::new()),
            port_key::NO_ENTITY.text(vec![number(*id), number(*colony)]),
        ],
        Refusal::NoFacts { colony, id } => {
            vec![port_key::NO_FACTS.text(vec![number(*id), number(*colony)])]
        }
        // Java uses the same key for the two, and the two names say which failed.
        Refusal::UnknownPlayer { name } | Refusal::PlayerOffline { name } => {
            vec![key::PLAYER_NOT_FOUND.text(vec![Text::literal(name.as_str())])]
        }
        Refusal::NoArrivalPosition { colony } => {
            vec![port_key::NO_ARRIVAL.text(vec![number(*colony)])]
        }
    }
}

/// The one colony refusal this module re-words, and the rest delegated.
///
/// **Java has two sentences for an unknown colony, and its own rule picks
/// which**:
///
/// - a **number** is `ColonyIdOption` (`ColonyIdArgument.java:180-195`), and when
///   `getColonyByWorld(id, level)` finds nothing the answer is
///   `COMMAND_COLONY_ID_NOT_FOUND` (`:110-111`) —
///   "Colony with ID %s could not be found in this dimension!"
///   (`manual_en_us.json:468`);
/// - **`@here`, a uuid, a name** take the other four options, whose failure is
///   `ERROR_UNKNOWN_COLONY` (`:32-33`, raised at `:123`, `:142`) —
///   "There is no colony here" (`manual_en_us.json:393`), with no argument.
///
/// `ColonyIdOption.matches` decides a word is an id by parsing it
/// (`:180-188`), so the port asks the same question of the same string.
fn colony_refusal(inner: &crate::commands::Refusal) -> Vec<Text> {
    match inner {
        crate::commands::Refusal::UnknownColony { reference } => {
            if reference.parse::<i32>().is_ok() {
                vec![key::COLONY_NOT_FOUND.text(vec![Text::literal(reference.as_str())])]
            } else {
                vec![key::NO_COLONY_HERE.text(Vec::new())]
            }
        }
        other => crate::commands::reply::refusal(other),
    }
}

/// The port's own keys: the refusals Java leaves to Brigadier, to silence, or to
/// an exception, and the detail lines that name what Java does not.
pub mod port_key {
    use crate::commands::reply::Msg;

    pub const USAGE: Msg = Msg {
        key: "citizen.command.usage",
        english: "Usage: citizens <info|list|kill|teleport|spawnNew|reload>, kill <animals|chicken|cow|monster|pig|sheep>, ranks, backup, help",
    };
    pub const UNKNOWN_SUBCOMMAND: Msg = Msg {
        key: "citizen.command.unknown_subcommand",
        english: "Unknown command: %s",
    };
    pub const NOT_A_PLAYER: Msg = Msg {
        key: "citizen.command.not_a_player",
        english: "Only a player can run this command",
    };
    /// Java's `COMMAND_CITIZEN_NOT_FOUND` names neither the colony nor the id.
    pub const NO_SUCH_CITIZEN: Msg = Msg {
        key: "citizen.command.no_such_citizen",
        english: "Colony %s has no citizen %s.",
    };
    /// The other half of `COMMAND_CITIZEN_NOT_LOADED`.
    pub const NO_ENTITY: Msg = Msg {
        key: "citizen.command.no_entity",
        english: "Citizen %s of colony %s has no loaded entity.",
    };
    pub const NO_FACTS: Msg = Msg {
        key: "citizen.command.no_facts",
        english: "No live record was supplied for citizen %s of colony %s.",
    };
    /// Java dereferences the created citizen without checking it exists
    /// (`CommandCitizenSpawnNew.java:34-35`); the port says why it cannot.
    pub const NO_ARRIVAL: Msg = Msg {
        key: "citizen.command.no_arrival_position",
        english: "Colony %s has no town hall, so a new citizen has nowhere to appear.",
    };
}

/// `ID: %d  Name: %s`, the line both `info` and `list` open with
/// (`CommandCitizenInfo.java:51`, `CommandCitizenList.java:106`).
pub fn desc(citizen: i32, name: &str) -> Text {
    key::CITIZEN_INFO.text(vec![number(citizen), Text::literal(name)])
}

/// The same line with the `list` page's click (`CommandCitizenList.java:107-108`):
/// `/minecolonies citizens info <colony> <citizen>`.
pub fn desc_link(colony: i32, citizen: i32, name: &str) -> Text {
    let mut line = desc(citizen, name);
    line.style.click = Some(TextClick::RunCommand(info_command(colony, citizen)));
    line
}

/// A position line as `list` and `kill` print it — **no** style
/// (`CommandCitizenList.java:112-115`, `CommandCitizenKill.java:62-63`).
pub fn position(at: [i32; 3]) -> Text {
    key::CITIZEN_POSITION.text(vec![number(at[0]), number(at[1]), number(at[2])])
}

/// A position line as `info` prints it: the whole line runs `/tp x y z` on click
/// (`CommandCitizenInfo.java:158-161`).
pub fn teleport_position(body: Text, at: [i32; 3]) -> Text {
    let mut line = body;
    line.style.click = Some(TextClick::RunCommand(format!(
        "/tp {} {} {}",
        at[0], at[1], at[2]
    )));
    line
}

/// The whole `info` answer, in Java's order (`CommandCitizenInfo.java:51-147`).
///
/// The order is the rule, and it is not the order the fields are declared in:
/// identity, position, health **or** "not loaded", home, work, job (with the
/// activity line inside it), stuck level, food.
pub fn info(colony: &Colony, citizen: &Citizen, sheet: &Sheet) -> Vec<Text> {
    let mut lines = vec![desc(citizen.id, &citizen.name)];

    // `:52-76`. The position is printed either way — the entity's, or the last
    // position the record kept.
    match &sheet.entity {
        Some(entity) => {
            lines.push(teleport_position(
                position(entity.position),
                entity.position,
            ));
            lines.push(key::CITIZEN_HEALTH.text(vec![
                number_f(entity.health),
                number_f(entity.max_health),
            ]));
        }
        None => {
            lines.push(teleport_position(
                position(sheet.last_position),
                sheet.last_position,
            ));
            lines.push(key::CITIZEN_NOT_LOADED.text(Vec::new()));
        }
    }

    // `:78-83`: always a position — the fallback chain is `target::home_position`.
    let home = target::home_position(colony, sheet);
    lines.push(teleport_position(
        key::CITIZEN_HOME.text(vec![number(home[0]), number(home[1]), number(home[2])]),
        home,
    ));

    // `:85-97`.
    match sheet.work {
        Some(at) => lines.push(teleport_position(
            key::CITIZEN_WORK.text(vec![number(at[0]), number(at[1]), number(at[2])]),
            at,
        )),
        None => lines.push(key::CITIZEN_NO_WORK.text(Vec::new())),
    }

    // `:99-120`. The job line needs a **worker** module in the work hut; the
    // activity line additionally needs the entity. Java prints nothing at all
    // when the job exists but the hut carries no worker module (`:104`).
    match sheet.job {
        None => {
            lines.push(key::CITIZEN_NO_JOB.text(Vec::new()));
            lines.push(key::CITIZEN_NO_ACTIVITY.text(Vec::new()));
        }
        Some(job) => {
            let has_module = target::work_hut(colony, sheet).is_some_and(target::has_worker_module);
            if has_module {
                // Java passes the **registry key** as a plain string
                // (`getJobEntry().getTranslationKey()`, `:108`), so the player
                // reads `com.minecolonies.job.builder`; the port reproduces that
                // and `MANQUANT.md` §4 records the bug.
                lines.push(key::CITIZEN_JOB.text(vec![Text::literal(job.translation_key())]));
                if let Some(activity) = sheet.entity.as_ref().and_then(|entity| entity.activity.as_ref())
                {
                    lines.push(key::CITIZEN_ACTIVITY.text(vec![
                        Text::literal(activity.history.as_str()),
                        Text::literal(activity.job.as_str()),
                        Text::literal(activity.state.as_str()),
                    ]));
                }
            }
        }
    }

    // `:122-127`: a literal line, not a key.
    if let Some(entity) = &sheet.entity {
        lines.push(Text::literal(format!("Stuck level: {}", entity.stuck_level)));
    }

    // `:129-147`. Java joins the last eaten foods and then cuts the last two
    // characters (`:139`); with an empty list that `substring(0, -2)` throws and
    // the line is never sent — so the port prints nothing rather than a line
    // Java cannot produce (`MANQUANT.md` §5).
    if let Some(food) = &sheet.food {
        if !food.last_eaten.is_empty() {
            lines.push(key::CITIZEN_FOOD.text(vec![
                Text::literal(food.full_history.to_string()),
                number(food.quality),
                number(food.diversity),
                Text::literal(food.last_eaten.join(", ")),
            ]));
        }
    }

    lines
}

/// The `list` answer: header, two lines per citizen whose entity is loaded, one
/// otherwise, and the page switcher (`CommandCitizenList.java:59-149`).
pub fn list(session: &Session, colony: &Colony, page: i32) -> Vec<Text> {
    /// `CITIZENS_ON_PAGE` (`CommandCitizenList.java:36`).
    const PER_PAGE: i32 = 9;

    let count = colony.citizens.len() as i32;
    // `:66-67`: a partial page counts as one.
    let half = whole(count % PER_PAGE != 0);
    let pages = count / PER_PAGE + half;
    // `:69-72`: a page out of range is the first one.
    let page = if page < 1 || page > pages { 1 } else { page };

    let start = PER_PAGE * (page - 1);
    let stop = (PER_PAGE * page).min(count);
    // `:91-98`: an index outside the list shows nothing rather than panicking.
    let shown: &[crate::colony::Citizen] =
        if start < 0 || start >= count || stop < start as i32 {
            &[]
        } else {
            &colony.citizens[start as usize..stop as usize]
        };

    let mut lines = vec![key::LIST_TOP.text(vec![number(page), number(pages)])];
    for citizen in shown {
        lines.push(desc_link(colony.id, citizen.id, &citizen.name));
        // `:110-115`: the position line only exists when the entity does.
        if let Some(entity) = session
            .sheet(colony.id, citizen.id)
            .and_then(|sheet| sheet.entity.as_ref())
        {
            lines.push(position(entity.position));
        }
    }
    lines.push(page_switcher(colony.id, page, count, half));
    lines
}

/// The `list` page switcher, one composed component
/// (`CommandCitizenList.java:128-149`).
///
/// Java's two click targets are `max(0, page-1)` and
/// `min(page+1, count/9 + half)` (`:130-131`) — **`max(0, …)`, not `max(1, …)`**:
/// the previous button of page one offers page 0, which the clamp turns back into
/// page one. `ranks` does the same with `max(1, …)`; the two are ported as they
/// are written.
fn page_switcher(colony: i32, page: i32, count: i32, half: i32) -> Text {
    let prev = button(
        &key::LIST_PREV,
        list_command(colony, (page - 1).max(0)),
    );
    let next = button(
        &key::LIST_NEXT,
        list_command(colony, (page + 1).min(count / 9 + half)),
    );
    key::LIST_LINE
        .text(Vec::new())
        .append(prev)
        .append(key::LIST_STYLE.text(Vec::new()))
        .append(next)
        .append(key::LIST_LINE.text(Vec::new()))
}

/// The three lines of `kill` (`CommandCitizenKill.java:61-65`), built before the
/// death is ordered: Java sends them, then calls `die` (`:67`).
pub fn kill_lines(citizen: &Citizen, at: [i32; 3]) -> Vec<Text> {
    vec![desc(citizen.id, &citizen.name), position(at), key::KILL_SUCCESS.text(Vec::new())]
}

/// `Updated entity for citizen ID %s.` (`CommandCitizenReload.java:41`).
pub fn reload(citizen: i32) -> Text {
    key::RELOAD_SUCCESS.text(vec![number(citizen)])
}

/// `Spawned new citizen (%s).` — the name is the host's answer
/// (`CommandCitizenSpawnNew.java:35`).
pub fn spawn(name: &str) -> Text {
    key::SPAWN_SUCCESS.text(vec![Text::literal(name)])
}

/// Which of the two backup lines Java prints (`CommandBackup.java:23-30`).
pub fn backup(succeeded: bool) -> Text {
    if succeeded {
        key::BACKUP_SUCCESS.text(Vec::new())
    } else {
        key::BACKUP_FAILED.text(Vec::new())
    }
}

/// The `ranks` page: header, one line per colony the player is not neutral in,
/// footer (`CommandGetRanks.java:108-125`).
///
/// The colony line is Java's `String.format("ID: %s  Name: %s  Rank: %s", …)`
/// (`:29`, `:114`) — a **literal**, with two spaces after the id. The two
/// coordinate constants of that file (`:30-31`) are never used by it; a port that
/// printed coordinates would be adding a field Java does not show.
pub fn ranks(session: &Session, player: u128, page: i32) -> Vec<Text> {
    /// `COLONIES_ON_PAGE` (`CommandGetRanks.java:40`).
    const PER_PAGE: i32 = 10;

    let colonies: Vec<&Colony> = session
        .fleet
        .iter()
        // `:81`: every colony where the player's rank is not the neutral one.
        .filter(|colony| colony.members.rank_of(player) != Rank::Neutral)
        .collect();
    let count = colonies.len() as i32;
    let half = whole(count % PER_PAGE != 0);
    let pages = count / PER_PAGE + half;
    let page = if page < 1 || page > pages { 1 } else { page };

    let start = PER_PAGE * (page - 1);
    let stop = (PER_PAGE * page).min(count);
    let shown: &[&Colony] = if start < 0 || start >= count {
        &[]
    } else {
        &colonies[start as usize..stop as usize]
    };

    let mut lines = vec![Text::literal(format!(
        "   ------------------ page {page} of {pages} ------------------"
    ))];
    for colony in shown {
        lines.push(Text::literal(format!(
            "ID: {}  Name: {}  Rank: {}",
            colony.id,
            colony.name,
            colony.members.rank_of(player).name()
        )));
    }
    // `:117-125`: two literal buttons, gold and bold, each running
    // `/minecolonies ranks <page>`; `prev` is `max(1, page-1)` here (`:94`).
    let prev = button_literal(" <- prev", ranks_command((page - 1).max(1)));
    let next = button_literal("next -> ", ranks_command((page + 1).min(pages)));
    lines.push(
        Text::literal(" ----------------")
            .append(prev)
            .append(Text::literal(" | "))
            .append(next)
            .append(Text::literal(" ----------------")),
    );
    lines
}

/// The four lines of `help` (`CommandHelp.java:35-38`): a sentence, the wiki,
/// another sentence, the Discord.
///
/// Java appends a `"\n"` component to the wiki link (`:36`) as a chat-spacing
/// hack; the port's four lines are four lines already, so the newline is not
/// repeated. `ForgeHooks.newChatWithLinks` makes both URLs clickable; the port
/// sets the click itself.
pub fn help() -> Vec<Text> {
    vec![
        key::HELP_WIKI.text(Vec::new()),
        link(WIKI_URL),
        key::HELP_DISCORD.text(Vec::new()),
        link(DISCORD_URL),
    ]
}

/// A URL as `newChatWithLinks` renders it: the address, and a click that opens it.
fn link(url: &str) -> Text {
    let mut text = Text::literal(url);
    text.style.click = Some(TextClick::OpenUrl(url.to_owned()));
    text
}

/// A gold, bold button from a key (`CommandCitizenList.java:133-140`).
fn button(label: &crate::commands::reply::Msg, command: String) -> Text {
    styled(label.text(Vec::new()), command)
}

/// A gold, bold button from a literal (`CommandGetRanks.java:117-121`).
fn button_literal(label: &str, command: String) -> Text {
    styled(Text::literal(label), command)
}

/// `withBold(true).withColor(ChatFormatting.GOLD)` plus the click.
fn styled(mut text: Text, command: String) -> Text {
    text.style.bold = Some(true);
    text.style.color = Some("gold".to_owned());
    text.style.click = Some(TextClick::RunCommand(command));
    text
}

/// Java's `halfPage`: `1` for `true`, `0` for `false`
/// (`CommandCitizenList.java:66`, `CommandGetRanks.java:84`).
fn whole(flag: bool) -> i32 {
    if flag {
        1
    } else {
        0
    }
}

/// An integer as Java's `%d`/`%s` renders it.
fn number(value: i32) -> Text {
    Text::literal(value.to_string())
}

/// A float as `Float.toString` renders it: `20.0`, not `20`.
fn number_f(value: f32) -> Text {
    if value.is_finite() && value == value.trunc() {
        Text::literal(format!("{value:.1}"))
    } else {
        Text::literal(format!("{value}"))
    }
}

/// A line as one string, resolving a translation to its English: what a test can
/// compare against, and what the player reads until the key is translated. Both
/// specifiers Java's language files use are filled, in order.
#[cfg(test)]
pub(crate) fn plain(text: &Text) -> String {
    let mut out = match &text.content {
        TextContent::Literal(value) => value.clone(),
        TextContent::Translatable {
            key,
            fallback,
            arguments,
        } => {
            let template = fallback.as_deref().unwrap_or(key.as_str());
            let mut rendered = String::new();
            let mut arguments = arguments.iter();
            let mut characters = template.chars().peekable();
            while let Some(character) = characters.next() {
                if character == '%' {
                    if let Some(specifier) = characters.peek().copied() {
                        if matches!(specifier, 's' | 'd' | 'f') {
                            characters.next();
                            if let Some(argument) = arguments.next() {
                                rendered.push_str(&plain(argument));
                            }
                            continue;
                        }
                    }
                }
                rendered.push(character);
            }
            rendered
        }
        TextContent::Keybind(value) => value.clone(),
        TextContent::Selector { pattern, .. } => pattern.clone(),
        TextContent::Score { name, objective } => format!("{name}:{objective}"),
        TextContent::Nbt { path, .. } => path.clone(),
        TextContent::Object(_) => String::new(),
    };
    for child in &text.children {
        out.push_str(&plain(child));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen as RecordCitizen};
    use crate::commands::Fleet;
    use crate::commands::Refusal as ColonyRefusal;
    use crate::jobs::Job;
    use super::target::Loaded;
    // `TextContent` comes from the module's own `use` (line 28) through
    // `super::*`: the API crate exports it under `mod_api::text`, not at its root.

    const OWNER: u128 = 1;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony
    }

    fn target(id: i32, name: &str) -> Citizen {
        Citizen {
            colony: 7,
            id,
            name: name.to_owned(),
        }
    }

    fn text_of(lines: &[Text]) -> Vec<String> {
        lines.iter().map(plain).collect()
    }

    #[test]
    fn info_prints_javas_lines_in_javas_order() {
        let mut colony = colony();
        colony
            .buildings
            .push(Building::new("minecolonies:blockhutbuilder", [10, 64, 10], 1));
        let sheet = Sheet::new(1, [0, 0, 0])
            .with_entity(Loaded::new([1, 64, 2], 20.0, 20.0).with_stuck_level(3))
            .with_home([2, 65, 2])
            .with_work([10, 64, 10])
            .with_job(Job::Builder);
        assert_eq!(
            text_of(&info(&colony, &target(1, "Ada"), &sheet)),
            [
                "ID:  1  Name:  Ada",
                "Citizen position: x=1 y=64 z=2",
                "Health: 20.0 Max Health: 20.0",
                "Home position: x=2 y=65 z=2",
                "Work position: x=10 y=64 z=10",
                "Job: com.minecolonies.job.builder",
                "Stuck level: 3",
            ]
        );
    }

    #[test]
    fn an_unloaded_citizen_prints_the_last_position_and_no_health() {
        // `CommandCitizenInfo.java:68-76`.
        let sheet = Sheet::new(1, [0, 0, 0]).with_job(Job::Farmer);
        assert_eq!(
            text_of(&info(&colony(), &target(1, "Ada"), &sheet)),
            [
                "ID:  1  Name:  Ada",
                "Citizen position: x=0 y=0 z=0",
                "Citizen entity not loaded!",
                "Home position: x=0 y=70 z=0",
                "Work position: No work position found!",
            ],
            "a job with no work hut prints neither the job nor the activity (:104)"
        );
    }

    #[test]
    fn a_jobless_citizen_says_unemployed_and_that_nothing_is_being_done() {
        // `:99-103`.
        let lines = text_of(&info(&colony(), &target(1, "Ada"), &Sheet::new(1, [0, 0, 0])));
        assert!(lines.contains(&"Job: Unemployed".to_owned()), "{lines:?}");
        assert!(
            lines.contains(&"No activity is being desired or executed!".to_owned()),
            "{lines:?}"
        );
    }

    #[test]
    fn the_activity_line_needs_the_entity_and_prints_its_three_strings() {
        // `:110-119`.
        let mut colony = colony();
        colony
            .buildings
            .push(Building::new("minecolonies:blockhutfarmer", [3, 70, 3], 1));
        let sheet = Sheet::new(1, [0, 0, 0])
            .with_entity(Loaded::new([1, 64, 1], 20.0, 20.0).with_activity(target::Activity {
                history: "walking".to_owned(),
                job: "Farmer".to_owned(),
                state: "idle".to_owned(),
            }))
            .with_work([3, 70, 3])
            .with_job(Job::Farmer);
        let lines = text_of(&info(&colony, &target(1, "Ada"), &sheet));
        assert!(
            lines.contains(&"Citizen state: walking Job: Farmer Jobstate: idle".to_owned()),
            "{lines:?}"
        );
    }

    #[test]
    fn the_food_line_is_printed_only_when_the_list_is_not_empty() {
        // `:131-146`, and the `substring(0, -2)` that throws on an empty list.
        let food = target::Food {
            full_history: true,
            quality: 4,
            diversity: 2,
            last_eaten: vec!["Bread".to_owned(), "Cheese".to_owned()],
        };
        let sheet = Sheet::new(1, [0, 0, 0]).with_food(food);
        let lines = text_of(&info(&colony(), &target(1, "Ada"), &sheet));
        assert!(
            lines.contains(&"Full food history: true, Quality: 4, Diversity: 2, Last Eaten: Bread, Cheese".to_owned()),
            "{lines:?}"
        );

        let empty = Sheet::new(1, [0, 0, 0]).with_food(target::Food {
            full_history: false,
            quality: 0,
            diversity: 0,
            last_eaten: Vec::new(),
        });
        let lines = text_of(&info(&colony(), &target(1, "Ada"), &empty));
        assert!(
            !lines.iter().any(|line| line.starts_with("Full food history")),
            "Java throws before sending it: {lines:?}"
        );
    }

    #[test]
    fn the_position_lines_of_info_are_a_clickable_teleport() {
        // `CommandCitizenInfo.java:158-161`.
        let sheet = Sheet::new(1, [0, 0, 0]).with_entity(Loaded::new([4, 65, -2], 20.0, 20.0));
        let lines = info(&colony(), &target(1, "Ada"), &sheet);
        assert_eq!(plain(&lines[1]), "Citizen position: x=4 y=65 z=-2");
        assert_eq!(
            lines[1].style.click,
            Some(TextClick::RunCommand("/tp 4 65 -2".to_owned()))
        );
    }

    #[test]
    fn list_prints_a_header_three_citizens_in_order_and_a_footer() {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony.citizens.push(RecordCitizen::new(2, "Bram"));
        colony.citizens.push(RecordCitizen::new(3, "Cato"));
        let session = Session::new(Fleet::new(vec![colony.clone()]), "minecraft:overworld")
            .with_sheet(7, Sheet::new(2, [0, 0, 0]).with_entity(Loaded::new([1, 64, 1], 20.0, 20.0)));

        let lines = text_of(&list(&session, &colony, 1));
        assert_eq!(
            lines,
            [
                "   ------------------ page 1 of 1 ------------------",
                "ID:  1  Name:  Ada",
                "ID:  2  Name:  Bram",
                "Citizen position: x=1 y=64 z=1",
                "ID:  3  Name:  Cato",
                " ---------------- <- prev | next ->  ----------------",
            ],
            "Java's page count is `count / 9 + half`, not a rounded-up division"
        );
    }

    #[test]
    fn the_list_page_count_is_nine_a_page_and_a_page_out_of_range_is_the_first() {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        for id in 1..=10 {
            colony.citizens.push(RecordCitizen::new(id, &format!("C{id}")));
        }
        let session = Session::new(Fleet::new(vec![colony.clone()]), "minecraft:overworld");
        let first = list(&session, &colony, 1);
        assert_eq!(plain(&first[0]), "   ------------------ page 1 of 2 ------------------");
        assert_eq!(first.len(), 1 + 9 + 1, "header, nine citizens, footer");
        let second = list(&session, &colony, 2);
        assert_eq!(plain(&second[0]), "   ------------------ page 2 of 2 ------------------");
        assert_eq!(second.len(), 3);
        assert_eq!(
            plain(&list(&session, &colony, 9)[0]),
            "   ------------------ page 1 of 2 ------------------",
            "a page past the end is clamped to one (:69-72)"
        );
    }

    #[test]
    fn a_citizen_line_of_the_list_runs_the_info_command_on_click() {
        // `CommandCitizenList.java:107-108`.
        let colony = colony();
        let session = Session::new(Fleet::new(vec![colony.clone()]), "minecraft:overworld");
        let lines = list(&session, &colony, 1);
        assert_eq!(
            lines[1].style.click,
            Some(TextClick::RunCommand(
                "/minecolonies citizens info 7 1".to_owned()
            ))
        );
    }

    #[test]
    fn the_page_buttons_are_gold_bold_and_run_the_list_command() {
        // `CommandCitizenList.java:133-140`; page one's previous button offers
        // page zero, as `max(0, page-1)` does (`:130`).
        let colony = colony();
        let session = Session::new(Fleet::new(vec![colony.clone()]), "minecraft:overworld");
        let lines = list(&session, &colony, 1);
        let footer = lines.last().expect("a footer");
        assert_eq!(footer.children.len(), 4, "prev, style, next, line");
        let prev = &footer.children[0];
        assert_eq!(prev.style.bold, Some(true));
        assert_eq!(prev.style.color.as_deref(), Some("gold"));
        assert_eq!(
            prev.style.click,
            Some(TextClick::RunCommand(
                "/minecolonies citizens list 7 0".to_owned()
            ))
        );
    }

    #[test]
    fn kill_prints_the_identity_the_position_and_the_one_sentence_that_has_no_arguments() {
        // `CommandCitizenKill.java:61-65`; the kill key takes no argument even
        // though Java passes the position to it.
        let lines = text_of(&kill_lines(&target(2, "Bram"), [3, 64, 4]));
        assert_eq!(
            lines,
            [
                "ID:  2  Name:  Bram",
                "Citizen position: x=3 y=64 z=4",
                "Has been killed.",
            ]
        );
    }

    #[test]
    fn ranks_shows_the_three_fields_of_javas_literal_line() {
        // `CommandGetRanks.java:29`, `:108-125`.
        let mut colony = colony();
        colony.members.set(2, Rank::Officer);
        let session = Session::new(Fleet::new(vec![colony]), "minecraft:overworld");
        let lines = text_of(&ranks(&session, 2, 1));
        assert_eq!(
            lines,
            [
                "   ------------------ page 1 of 1 ------------------",
                "ID: 7  Name: Bridgewater  Rank: Officer",
                " ---------------- <- prev | next ->  ----------------",
            ],
            "no coordinates: the file's two coordinate constants are unused"
        );
    }

    #[test]
    fn a_player_who_is_neutral_in_a_colony_does_not_see_it() {
        // `:81`.
        let mut other = Colony::new(8, "Rivertown", "minecraft:overworld", [9, 70, 0], 5);
        other.members.set(2, Rank::Friend);
        let session = Session::new(
            Fleet::new(vec![colony(), other]),
            "minecraft:overworld",
        );
        let lines = text_of(&ranks(&session, 2, 1));
        assert_eq!(lines.len(), 3, "one colony of the two: {lines:?}");
        assert!(lines[1].contains("Rivertown"), "{lines:?}");
    }

    #[test]
    fn ranks_pages_ten_at_a_time_with_max_one_on_the_previous_button() {
        // `:40`, `:94`, `:95`.
        let colonies: Vec<Colony> = (1..=11)
            .map(|id| {
                let mut colony = Colony::new(id, &format!("C{id}"), "minecraft:overworld", [0, 70, 0], 5);
                colony.members.set(2, Rank::Friend);
                colony
            })
            .collect();
        let session = Session::new(Fleet::new(colonies), "minecraft:overworld");
        let first = ranks(&session, 2, 1);
        assert_eq!(plain(&first[0]), "   ------------------ page 1 of 2 ------------------");
        assert_eq!(first.len(), 1 + 10 + 1);
        let prev = &first.last().expect("footer").children[0];
        assert_eq!(
            prev.style.click,
            Some(TextClick::RunCommand("/minecolonies ranks 1".to_owned())),
            "max(1, page-1), not max(0, …)"
        );
        let second = ranks(&session, 2, 2);
        assert_eq!(plain(&second[0]), "   ------------------ page 2 of 2 ------------------");
    }

    #[test]
    fn help_prints_the_two_sentences_and_the_two_clickable_urls() {
        // `CommandHelp.java:35-38`.
        let lines = help();
        assert_eq!(
            text_of(&lines),
            [
                "Check out the wiki to learn more: ",
                "https://wiki.minecolonies.ldtteam.com",
                "Join the community at  ",
                "https://discord.minecolonies.com",
            ]
        );
        assert_eq!(
            lines[1].style.click,
            Some(TextClick::OpenUrl(WIKI_URL.to_owned()))
        );
    }

    #[test]
    fn the_two_backup_answers_are_javas_two_keys() {
        assert_eq!(
            plain(&backup(true)),
            "Successfully backed up colony data!"
        );
        assert_eq!(plain(&backup(false)), "Failed to back up colony data!");
    }

    #[test]
    fn spawn_and_reload_answer_with_the_value_the_host_returned() {
        assert_eq!(plain(&spawn("Dee")), "Spawned new citizen (Dee).");
        assert_eq!(plain(&reload(3)), "Updated entity for citizen ID 3.");
    }

    #[test]
    fn every_refusal_says_the_rule_that_fired_and_is_namespaced() {
        let cases: Vec<(Refusal, Vec<&str>)> = vec![
            (
                Refusal::Colony(ColonyRefusal::UnknownColony {
                    reference: "9".to_owned(),
                }),
                vec!["Colony with ID 9 could not be found in this dimension!"],
            ),
            (
                // `@here`, a uuid and a name fail through `ERROR_UNKNOWN_COLONY`
                // (`ColonyIdArgument.java:32-33`), which carries no argument.
                Refusal::Colony(ColonyRefusal::UnknownColony {
                    reference: "@here".to_owned(),
                }),
                vec!["There is no colony here"],
            ),
            (
                Refusal::MissingSubcommand,
                vec![port_key::USAGE.english],
            ),
            (
                Refusal::UnknownSubcommand {
                    word: "spawn".to_owned(),
                },
                vec!["Unknown command: spawn", port_key::USAGE.english],
            ),
            (
                Refusal::NotOperator,
                vec!["Must be OP to use this command."],
            ),
            (
                Refusal::DisabledInConfig {
                    flag: "canPlayerUseKillCitizensCommand",
                },
                vec!["This command is disabled in the config."],
            ),
            (
                Refusal::NotAPlayer,
                vec!["Only a player can run this command"],
            ),
            (
                Refusal::UnknownCitizen { colony: 7, id: 99 },
                vec![
                    "Wrong citizen ID, no citizen found.",
                    "Colony 7 has no citizen 99.",
                ],
            ),
            (
                Refusal::CitizenNotLoaded { colony: 7, id: 4 },
                vec![
                    "Citizen entity not loaded!",
                    "Citizen 4 of colony 7 has no loaded entity.",
                ],
            ),
            (
                Refusal::NoFacts { colony: 7, id: 4 },
                vec!["No live record was supplied for citizen 4 of colony 7."],
            ),
            (
                Refusal::UnknownPlayer {
                    name: "Zoe".to_owned(),
                },
                vec!["Player Zoe could not be found."],
            ),
            (
                Refusal::PlayerOffline {
                    name: "Ada".to_owned(),
                },
                vec!["Player Ada could not be found."],
            ),
            (
                Refusal::NoArrivalPosition { colony: 7 },
                vec!["Colony 7 has no town hall, so a new citizen has nowhere to appear."],
            ),
        ];
        for (case, expected) in cases {
            assert_eq!(text_of(&refusal(&case)), expected, "{case:?}");
            let name = case.name();
            assert!(
                name.starts_with("citizen.command.") || name.starts_with("colony.command."),
                "{name} is not namespaced"
            );
        }
    }

    #[test]
    fn the_info_line_is_two_spaces_after_the_colon_and_after_the_name() {
        // `§2ID: §f %d §2 Name: §f %s` with the escapes removed leaves two
        // spaces on each side, and the port keeps them.
        assert_eq!(plain(&desc(7, "Ada")), "ID:  7  Name:  Ada");
        let content = &desc(7, "Ada").content;
        assert!(matches!(content, TextContent::Translatable { .. }));
    }
}
