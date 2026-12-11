//! What the player reads: the lines of each answer, with the real values.
//!
//! Java reference: `CommandColonyInfo.java:47-56` and
//! `CommandListColonies.java:95-125`, which build their lines from **literal**
//! format strings, and `CommandTranslationConstants.java:15-101` for the keys of
//! the messages that are translated.
//!
//! **Two kinds of line, as in Java.** A line Java composes from literals
//! (`ID: 7 Name: Bridgewater`, the page header, the coordinate line) is a
//! [`Text::literal`] here, with the same text in the same order. A line Java
//! takes from the language file is a translatable component carrying the same
//! key, and — because this crate owns no lang file and `src/commands/` may not
//! write one — an English `fallback`, so the line reads as a sentence even
//! before the key is added. The report lists every key.
//!
//! **What a mod can do, and what it cannot.** Java styles the coordinate line
//! green, makes the `list` lines clickable and turns the two delete answers into
//! buttons (`CommandColonyInfo.java:53-55`, `CommandListColonies.java:101-120`,
//! `CommandDeleteColony.java:99-113`). `TextStyle` is `#[non_exhaustive]`, but it
//! implements `Default` and all its fields are public, click included
//! (`crates/horizon-mod-vocab/src/text/mod.rs:106-134`, `:295-312`), so every one
//! of those is reproducible here and is reproduced. What a mod cannot do is what
//! Java does **outside** the component: markup is theirs, the message text ours.
//!
//! **The `english` of a [`Msg`] is Java's own sentence**, copied from
//! `assets/minecolonies/lang/manual_en_us.json` at the line named above each key.
//! It is not a paraphrase: this crate owns no lang file, so a fallback is the only
//! text a player reads until the key is translated, and a paraphrase would be the
//! one thing they ever see.

use mod_api::text::{TextClick, TextContent};
use mod_api::Text;

use crate::building::Kind;
use crate::colony::permissions::{uuid, Refusal as PermissionRefusal};
use crate::colony::Colony;
use crate::colony_buildings::housing::{self, CountedBuilding};
use crate::network::buildings::HiringMode;

use super::rules::{Fleet, owner};
use super::syntax::ColonyCommand;
use super::Refusal;

/// One message: Java's key, and Java's own English for it, which is what a caller
/// reads while the key is not in a language file.
#[derive(Clone, Copy, Debug)]
// exhaustive: static message data, read only
pub struct Msg {
    pub key: &'static str,
    pub english: &'static str,
}

impl Msg {
    /// The component, with `arguments` in the order the template uses them.
    pub fn text(&self, arguments: Vec<Text>) -> Text {
        Text::new(TextContent::Translatable {
            key: self.key.to_owned(),
            fallback: Some(self.english.to_owned()),
            arguments,
        })
    }
}

/// Java's message keys, kept verbatim (`CommandTranslationConstants.java`), with
/// the English of `manual_en_us.json` — the line is named above each one.
pub mod key {
    use super::Msg;

    /// `CommandTranslationConstants.java:69`, raised by
    /// `TeleportHelper.java:177` once the player is standing in the colony.
    pub const TELEPORT_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.teleport.success",
        english: "Teleporting you to colony %s.",
    };
    /// `:75`, sent by `CommandAddOfficer.java:57`.
    pub const OFFICER_ADD_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.addofficer.success",
        english: "Added %s as officer to colony %s",
    };
    /// `:89`, sent by `CommandDeleteColony.java:174` **after** the backup of
    /// `:172` — so the sentence says a backup was taken, and the hook owes one.
    pub const DELETE_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.delete.success",
        english: "Created backup and deleted colony %s.",
    };
    /// `:91`, the first prompt (`CommandDeleteColony.java:112-113`).
    pub const DELETE_CONFIRM_BUILDING: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.building",
        english: "Do you want to %s / %s all placed buildings in the world?",
    };
    /// `:93`, the answer that keeps them.
    pub const DELETE_CONFIRM_BUILDING_KEEP: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.building.keep",
        english: "Keep",
    };
    /// `:95`, the answer that takes them.
    pub const DELETE_CONFIRM_BUILDING_DELETE: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.building.delete",
        english: "Delete",
    };
    /// `:97`, the second prompt (`CommandDeleteColony.java:142-143`). Its first
    /// `%s` is the buildings clause below, empty when they stay.
    pub const DELETE_CONFIRM_FINAL: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.final",
        english: "Are you sure you want to delete the colony? %sThis action is irreversible! Click %s to confirm!",
    };
    /// `:99`, printed only when the buildings go, with the trailing space Java
    /// appends (`CommandDeleteColony.java:139`).
    pub const DELETE_CONFIRM_FINAL_BUILDING: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.final.building",
        english: "Buildings will be deleted. ",
    };
    /// `:101`, the confirmation button.
    pub const DELETE_CONFIRM_FINAL_HERE: Msg = Msg {
        key: "com.minecolonies.command.delete.confirm.final.here",
        english: "Here",
    };
    /// `:15`, sent by `CommandColonyInfo.java:43`, `CommandTeleport.java:37`,
    /// `CommandAddOfficer.java:32` and `CommandDeleteColony.java:152`. It takes
    /// **no** argument: the sentence does not name the switch.
    pub const DISABLED_IN_CONFIG: Msg = Msg {
        key: "com.minecolonies.command.notenabledinconfig",
        english: "This command is disabled in the config.",
    };
    /// `:17`. One of the **two** sentences Java has for an unknown colony; this
    /// one is the number's (`ColonyIdArgument.java:110-112`).
    pub const COLONY_ID_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.colonyidnotfound",
        english: "Colony with ID %s could not be found in this dimension!",
    };
    /// The other one: `ColonyIdArgument.ERROR_UNKNOWN_COLONY` (`:32-33`, raised at
    /// `:123` for an owner and `:142` for `@here`), and it takes no argument.
    pub const NO_COLONY_HERE: Msg = Msg {
        key: "com.minecolonies.command.argument.colony.unknown",
        english: "There is no colony here",
    };
    /// `:25`, sent by `CommandAddOfficer.java:51` — and only for a player the
    /// profile cache **knows** but the server does not have connected (`:48`).
    pub const PLAYER_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.playernotfound",
        english: "Player %s could not be found.",
    };
}

/// The port's own keys: the tree has three subcommands Java has no command for
/// (`remove`, `rename`) and refuses in ways Java leaves to Brigadier or to a
/// silent non-registration, so those lines have no Java key to reuse.
pub mod port_key {
    use super::Msg;

    pub const MEMBERS: Msg = Msg {
        key: "colony.command.info.members",
        english: "Members:",
    };
    pub const MEMBER: Msg = Msg {
        key: "colony.command.info.member",
        english: "%s: %s",
    };
    pub const RENAME_SUCCESS: Msg = Msg {
        key: "colony.command.rename.success",
        english: "The colony is now called %s",
    };
    pub const REMOVE_SUCCESS: Msg = Msg {
        key: "colony.command.remove.success",
        english: "%s was removed from %s",
    };
    pub const UNKNOWN_SUBCOMMAND: Msg = Msg {
        key: "colony.command.unknown_subcommand",
        english: "Unknown colony subcommand: %s",
    };
    pub const USAGE: Msg = Msg {
        key: "colony.command.usage",
        english: "Usage: /colony info, list, here, tp, add, remove, rename, delete",
    };
    pub const MISSING_ARGUMENT: Msg = Msg {
        key: "colony.command.missing_argument",
        english: "Missing argument %s. Usage: %s",
    };
    pub const UNEXPECTED_ARGUMENT: Msg = Msg {
        key: "colony.command.unexpected_argument",
        english: "Unexpected word %s. Usage: %s",
    };
    pub const BAD_ARGUMENT: Msg = Msg {
        key: "colony.command.bad_argument",
        english: "%s cannot be %s (expected %s)",
    };
    pub const BAD_POSITION: Msg = Msg {
        key: "colony.command.bad_position",
        english: "%s is not a block position",
    };
    pub const NOT_A_PLAYER: Msg = Msg {
        key: "colony.command.not_a_player",
        english: "Only a player can run this command",
    };
    pub const NOT_MANAGER: Msg = Msg {
        key: "colony.command.not_manager",
        english: "Your rank (%s) is not a colony manager",
    };
    pub const DENIED_LACKS: Msg = Msg {
        key: "colony.command.denied.action",
        english: "Your rank (%s) is not allowed to %s here",
    };
    pub const DENIED_OWNER: Msg = Msg {
        key: "colony.command.denied.owner",
        english: "The colony's owner can never be demoted or removed",
    };
    pub const DENIED_NOT_MEMBER: Msg = Msg {
        key: "colony.command.denied.not_member",
        english: "That player is not a member of this colony",
    };
    /// The second line of a config refusal: Java's own sentence
    /// (`…notenabledinconfig`) does not say **which** switch is off, so an admin
    /// reading it has nothing to change.
    pub const DISABLED_FLAG: Msg = Msg {
        key: "colony.command.disabled.flag",
        english: "Switched off by %s",
    };
}

/// The lines one command answers. `colony` is the record the words resolved to;
/// it is `None` only for `list`, which reads the whole fleet.
pub fn render(fleet: &Fleet, colony: Option<&Colony>, command: &ColonyCommand) -> Vec<Text> {
    if let ColonyCommand::List { page } = command {
        return list(fleet, *page);
    }
    let Some(colony) = colony else {
        // Unreachable through `run`, which resolves every other subcommand's
        // colony before it renders; an empty answer is better than a lie.
        return Vec::new();
    };
    match command {
        ColonyCommand::Info { .. } => info(fleet, colony),
        // `TeleportHelper.colonyTeleport` sends this line **after** the player is
        // standing in the colony (`:176-177`) and sends nothing at all when no
        // landing was found (`:163-166`) — so the hook owes the same order and the
        // same silence, which `Effect::Teleport` states (see `rules`).
        ColonyCommand::Here { .. } | ColonyCommand::Teleport { .. } => {
            vec![key::TELEPORT_SUCCESS.text(vec![Text::literal(colony.name.as_str())])]
        }
        ColonyCommand::Add { player, .. } => vec![key::OFFICER_ADD_SUCCESS.text(vec![
            Text::literal(player.as_str()),
            Text::literal(colony.name.as_str()),
        ])],
        ColonyCommand::Remove { player, .. } => vec![port_key::REMOVE_SUCCESS.text(vec![
            Text::literal(player.as_str()),
            Text::literal(colony.name.as_str()),
        ])],
        ColonyCommand::Rename { name, .. } => vec![port_key::RENAME_SUCCESS.text(vec![
            Text::literal(name.as_str()),
        ])],
        ColonyCommand::Delete {
            buildings, confirm, ..
        } => delete(colony, *buildings, *confirm),
        // Handled above, so this arm only exists to keep the match exhaustive.
        ColonyCommand::List { .. } => Vec::new(),
    }
}

/// The denominator of `Citizens: n/max`: Java's `getMaxCitizens` =
/// `max(1, min(housing, research, config))` (`CitizenManager.java:503-506`),
/// as [`housing::max_citizens`] applies it. The housing ceiling is calculated
/// from `colony.buildings` ([`housing::calculate_max_citizens`]); the colony
/// record carries no research effect, so `research` is `None`, and the
/// configuration is taken at its default,
/// [`housing::MAX_CITIZEN_PER_COLONY_DEFAULT`] = 250
/// (`ServerConfiguration.java:129`) — the borne applied here is therefore
/// `max(1, min(housing, 250))`. A researched `CITIZEN_CAP` below the housing
/// ceiling would lower Java's maximum; that remainder is `MANQUANT.md` §2.
/// The record carries no per-building assigned count or hiring mode either,
/// so a counted building gets `assigned: 0` and `HiringMode::Default`, and a
/// kind string the registry does not know is skipped, as Java skips it.
pub(crate) fn citizen_max(colony: &Colony) -> i32 {
    let counted: Vec<CountedBuilding> = colony
        .buildings
        .iter()
        .filter_map(|building| {
            Kind::from_path(&building.kind).map(|kind| CountedBuilding {
                kind,
                level: building.level,
                assigned: 0,
                hiring_mode: HiringMode::Default,
            })
        })
        .collect();
    housing::max_citizens(
        housing::calculate_max_citizens(&counted).max_citizens,
        None,
        housing::MAX_CITIZEN_PER_COLONY_DEFAULT,
    )
}

/// The summary: Java's first four lines, then one line per member.
///
/// Java prints **five** lines and a conditional sixth
/// (`CommandColonyInfo.java:48-61`): id and name, mayor, `Citizens: n/max`,
/// coordinates, `Last contact … hours ago`, and "This colony is unable to be
/// raided" when that holds. The port prints the first four — the maximum of
/// `Citizens: n/max` is [`citizen_max`]: the housing ceiling from
/// `colony_buildings::housing`, bounded by the default configuration above,
/// the research not being in the colony record — and skips the last two
/// because the record carries neither fact (`MANQUANT.md` §1-2). The member
/// list is the port's, not Java's: `info` prints no roster.
fn info(fleet: &Fleet, colony: &Colony) -> Vec<Text> {
    let center = colony.center;
    let mut lines = vec![
        Text::literal(format!("ID: {} Name: {}", colony.id, colony.name)),
        Text::literal(format!("Mayor: {}", name_of(fleet, owner(colony)))),
        Text::literal(format!(
            "Citizens: {}/{}",
            colony.citizens.len(),
            citizen_max(colony)
        )),
        // `CommandColonyInfo.java:53-55`: `Style.EMPTY.withColor(GREEN)`.
        styled(
            Text::literal(format!(
                "Coordinates: x={} y={} z={}",
                center[0], center[1], center[2]
            )),
            "green",
            false,
            None,
        ),
        port_key::MEMBERS.text(Vec::new()),
    ];
    for (player, rank) in colony.members.iter() {
        lines.push(port_key::MEMBER.text(vec![
            Text::literal(rank.name()),
            Text::literal(name_of(fleet, Some(player))),
        ]));
    }
    lines
}

/// The page of the colony list, with Java's own arithmetic: nine a page
/// (`COLONIES_ON_PAGE`, `CommandListColonies.java:38`), a page out of range falls
/// back to the first (`:74-77`), and the slice is `[9*(page-1), min(9*page,
/// count))` (`:79-93`).
fn list(fleet: &Fleet, page: i32) -> Vec<Text> {
    const PER_PAGE: i32 = 9;
    let colonies: Vec<&Colony> = fleet.iter().collect();
    let count = colonies.len() as i32;
    let half = if count % PER_PAGE == 0 { 0 } else { 1 };
    let pages = count / PER_PAGE + half;
    let page = if page < 1 || page > pages { 1 } else { page };

    let start = (PER_PAGE * (page - 1)).max(0) as usize;
    let stop = ((PER_PAGE * page) as usize).min(colonies.len());
    let shown: &[&Colony] = if start >= colonies.len() {
        &[]
    } else {
        &colonies[start..stop]
    };

    let mut lines = vec![Text::literal(format!(
        "   ------------------ page {page} of {pages} ------------------"
    ))];
    for colony in shown {
        let center = colony.center;
        // `CommandListColonies.java:101-104`: the line runs `/minecolonies colony
        // info <id>` on click (`COMMAND_COLONY_INFO`, `:37`).
        lines.push(styled(
            Text::literal(format!(
                "ID: {}  Name: {} Mayor: {}",
                colony.id,
                colony.name,
                name_of(fleet, owner(colony))
            )),
            "",
            false,
            Some(format!("/minecolonies colony info {}", colony.id)),
        ));
        // `:107-112`: the count, then a **gold bold** coordinates part that runs
        // `/minecolonies colony teleport <id>` (`TELEPORT_COMMAND`, `:29`).
        lines.push(
            Text::literal(format!("Citizens:{} ", colony.citizens.len())).append(styled(
                Text::literal(format!(
                    "Coordinates: x={} y={} z={}",
                    center[0], center[1], center[2]
                )),
                "gold",
                true,
                Some(format!("/minecolonies colony teleport {}", colony.id)),
            )),
        );
    }
    // `:81-82`: the floor of the previous page is 1, the ceiling of the next is
    // `count/9 + half` — so the first page's `prev` and the last page's `next`
    // both point at a page that exists. `:115-125`: the two buttons are gold,
    // bold, and run `/minecolonies colony list <page>` (`:28`).
    let prev = (page - 1).max(1);
    let next = (page + 1).min(count / PER_PAGE + half);
    let mut footer = Text::literal(" ----------------").append(styled(
        Text::literal(" <- prev"),
        "gold",
        true,
        Some(format!("/minecolonies colony list {prev}")),
    ));
    footer = footer.append(Text::literal(" | ")).append(styled(
        Text::literal("next -> "),
        "gold",
        true,
        Some(format!("/minecolonies colony list {next}")),
    ));
    lines.push(footer.append(Text::literal(" ----------------")));
    lines
}

/// The guided deletion, one step per missing answer
/// (`CommandDeleteColony.java:92-146`).
fn delete(colony: &Colony, buildings: Option<bool>, confirm: Option<bool>) -> Vec<Text> {
    match (buildings, confirm) {
        // `:112-113`: the sentence is sent as one grey component whose two
        // arguments are the two buttons.
        (None, _) => vec![styled(
            key::DELETE_CONFIRM_BUILDING.text(vec![
                button(
                    &key::DELETE_CONFIRM_BUILDING_KEEP,
                    format!("/minecolonies colony delete {} false", colony.id),
                    "dark_green",
                ),
                button(
                    &key::DELETE_CONFIRM_BUILDING_DELETE,
                    format!("/minecolonies colony delete {} true", colony.id),
                    "dark_red",
                ),
            ]),
            "gray",
            false,
            None,
        )],
        // `:136-143`: the buildings clause is bold and printed only when they go,
        // the confirmation button is the same dark red one.
        (Some(buildings), None) => {
            let detail = if buildings {
                styled(
                    key::DELETE_CONFIRM_FINAL_BUILDING.text(Vec::new()),
                    "",
                    true,
                    None,
                )
            } else {
                Text::literal("")
            };
            vec![styled(
                key::DELETE_CONFIRM_FINAL.text(vec![
                    detail,
                    button(
                        &key::DELETE_CONFIRM_FINAL_HERE,
                        format!(
                            "/minecolonies colony delete {} {} true",
                            colony.id, buildings
                        ),
                        "dark_red",
                    ),
                ]),
                "gray",
                false,
                None,
            )]
        }
        // Both answers given. Java deletes on `true`, and on `false` it returns
        // 1 **without a message** (`CommandDeleteColony.java:167-170`): the
        // cancellation is silent, and the port keeps it silent.
        (Some(_), Some(false)) => Vec::new(),
        (Some(_), Some(true)) => vec![key::DELETE_SUCCESS.text(vec![Text::literal(
            colony.name.as_str(),
        )])],
    }
}

/// A component with Java's style, written through the public fields of
/// `TextStyle` — which is `#[non_exhaustive]`, so it is built from `Default` and
/// then filled, never as a struct literal
/// (`crates/horizon-mod-vocab/src/text/mod.rs:106-134`, `:295-312`).
///
/// `color` empty and `bold` false mean "inherit": an unset field of `TextStyle`
/// is what lets the enclosing line keep its colour and weight.
fn styled(mut text: Text, color: &str, bold: bool, command: Option<String>) -> Text {
    if !color.is_empty() {
        text.style.color = Some(color.to_owned());
    }
    if bold {
        text.style.bold = Some(true);
    }
    if let Some(command) = command {
        text.style.click = Some(TextClick::RunCommand(command));
    }
    text
}

/// A button: the label between square brackets, in its own colour, with the
/// command the click runs (`CommandDeleteColony.java:81-110`).
fn button(label: &Msg, command: String, color: &str) -> Text {
    styled(Text::literal("["), "", false, None)
        .append(styled(label.text(Vec::new()), color, true, Some(command)))
        .append(Text::literal("]"))
}

/// The lines of a refusal: the rule that fired, and what to type instead when
/// the usage is what was wrong.
pub fn refusal(refusal: &Refusal) -> Vec<Text> {
    // `Text::literal` is spelled out at each use: it takes `impl Into<String>`,
    // so one binding could not serve both the `&str` and the `String` values
    // below.
    match refusal {
        Refusal::MissingSubcommand => vec![port_key::USAGE.text(Vec::new())],
        Refusal::UnknownSubcommand { word } => vec![
            port_key::UNKNOWN_SUBCOMMAND.text(vec![Text::literal(word.as_str())]),
            port_key::USAGE.text(Vec::new()),
        ],
        Refusal::MissingArgument { name, usage } => {
            vec![port_key::MISSING_ARGUMENT.text(vec![
                Text::literal(*name),
                Text::literal(usage.as_str()),
            ])]
        }
        Refusal::UnexpectedArgument { word, usage } => {
            vec![port_key::UNEXPECTED_ARGUMENT.text(vec![
                Text::literal(word.as_str()),
                Text::literal(usage.as_str()),
            ])]
        }
        Refusal::BadArgument {
            name,
            word,
            expected,
        } => vec![port_key::BAD_ARGUMENT.text(vec![
            Text::literal(*name),
            Text::literal(word.as_str()),
            Text::literal(*expected),
        ])],
        Refusal::BadPosition { word } => vec![port_key::BAD_POSITION.text(vec![Text::literal(
            word.as_str(),
        )])],
        // **Two sentences, and Java's own rule picks which** — the same rule
        // `ColonyIdOption.matches` applies (`ColonyIdArgument.java:178-189`): a
        // word that parses as an integer is the number option, and its failure is
        // `COMMAND_COLONY_ID_NOT_FOUND` with the number (`:107-113`); every other
        // option's failure is `ERROR_UNKNOWN_COLONY`, with no argument (`:123`,
        // `:142`). Sending the id sentence for `@here` would print
        // "Colony with ID @here could not be found in this dimension!".
        Refusal::UnknownColony { reference } => {
            if reference.parse::<i32>().is_ok() {
                vec![key::COLONY_ID_NOT_FOUND.text(vec![Text::literal(reference.as_str())])]
            } else {
                vec![key::NO_COLONY_HERE.text(Vec::new())]
            }
        }
        Refusal::UnknownPlayer { name } => vec![key::PLAYER_NOT_FOUND.text(vec![
            Text::literal(name.as_str()),
        ])],
        Refusal::NotAPlayer => vec![port_key::NOT_A_PLAYER.text(Vec::new())],
        Refusal::NotManager { rank } => {
            vec![port_key::NOT_MANAGER.text(vec![Text::literal(rank.name())])]
        }
        Refusal::Denied(denied) => match denied {
            PermissionRefusal::LacksAction { rank, action } => {
                vec![port_key::DENIED_LACKS.text(vec![
                    Text::literal(rank.name()),
                    Text::literal(format!("{action:?}")),
                ])]
            }
            PermissionRefusal::TargetIsOwner => vec![port_key::DENIED_OWNER.text(Vec::new())],
            PermissionRefusal::NotManager { rank } => {
                vec![port_key::NOT_MANAGER.text(vec![Text::literal(rank.name())])]
            }
            PermissionRefusal::NotAMember => vec![port_key::DENIED_NOT_MEMBER.text(Vec::new())],
        },
        // `CommandColonyInfo.java:43` and the four siblings send the key alone:
        // Java's sentence names no switch. The port keeps that sentence first and
        // adds the switch on a second line, which is the port-wide habit of
        // naming the rule that fired (`citizen_admin/RAPPORT_AUDIT.md`, K2) — the
        // flag survives here instead of being dropped or smuggled into Java's
        // sentence.
        Refusal::DisabledInConfig { flag } => vec![
            key::DISABLED_IN_CONFIG.text(Vec::new()),
            port_key::DISABLED_FLAG.text(vec![Text::literal(*flag)]),
        ],
    }
}

/// A player's name, or the uuid the record knows them by when no name was
/// given: a real value either way, never a guess.
fn name_of(fleet: &Fleet, player: Option<u128>) -> String {
    match player {
        Some(player) => fleet
            .name_of(player)
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::to_text(player)),
        None => "?".to_owned(),
    }
}

/// A line as one string, resolving a translation to its fallback: what a test
/// can compare against, and what the player reads until the key is translated.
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
            let mut rendered = template.to_owned();
            for argument in arguments {
                rendered = rendered.replacen("%s", &plain(argument), 1);
            }
            rendered
        }
        TextContent::Keybind(key) => key.clone(),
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
    use crate::colony::{Building, Citizen, Rank};
    use crate::commands::syntax::ColonyRef;

    const OWNER: u128 = 1;
    const FRIEND: u128 = 3;

    fn colony(id: i32) -> Colony {
        let mut colony = Colony::new(
            id,
            &format!("Colony {id}"),
            "minecraft:overworld",
            [id, 70, 0],
            OWNER,
        );
        colony.members.set(FRIEND, Rank::Friend);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony
            .buildings
            .push(Building::new("minecolonies:townhall", [1, 71, 1], 1));
        colony
    }

    fn lines(colony: Option<&Colony>, command: &ColonyCommand) -> Vec<String> {
        render(&Fleet::new(Vec::new()), colony, command).iter().map(plain).collect()
    }

    #[test]
    fn info_prints_javas_four_lines_then_one_line_per_member() {
        let colony = colony(7);
        let fleet = Fleet::new(vec![]).with_name(OWNER, "Ada");
        let command = ColonyCommand::Info {
            colony: ColonyRef::Id(7),
        };
        let read: Vec<String> = render(&fleet, Some(&colony), &command)
            .iter()
            .map(plain)
            .collect();
        assert_eq!(
            read,
            [
                "ID: 7 Name: Colony 7",
                "Mayor: Ada",
                "Citizens: 1/1",
                "Coordinates: x=7 y=70 z=0",
                "Members:",
                "Owner: Ada",
                "Friend: 00000000-0000-0000-0000-000000000003",
            ],
            "a member without a known name is shown by uuid, not by a guess"
        );
    }

    #[test]
    fn info_prints_citizens_over_the_housing_ceiling_even_above_it() {
        // Java does not bound below: the count may exceed the maximum
        // (`ICitizenManager.java:105`). Two level-3 residences house three
        // citizens each (`LivingBuildingModule.java:103-106`), so twelve
        // citizens over a ceiling of six reads exactly `Citizens: 12/6`.
        let mut colony = colony(9);
        colony.citizens.clear();
        for id in 1..=12 {
            colony.citizens.push(Citizen::new(id, "Citizen"));
        }
        colony.buildings.clear();
        colony
            .buildings
            .push(Building::new("minecolonies:residence", [1, 71, 1], 3));
        colony
            .buildings
            .push(Building::new("minecolonies:residence", [4, 71, 4], 3));
        let command = ColonyCommand::Info {
            colony: ColonyRef::Id(9),
        };
        let read = lines(Some(&colony), &command);
        assert_eq!(read[2], "Citizens: 12/6");
    }

    #[test]
    fn list_shows_nine_colonies_a_page_and_clamps_a_page_that_does_not_exist() {
        let fleet = Fleet::new((1..=10).map(colony).collect()).with_name(OWNER, "Ada");
        let page_one = list(&fleet, 1);
        assert_eq!(
            plain(&page_one[0]),
            "   ------------------ page 1 of 2 ------------------"
        );
        assert_eq!(page_one.len(), 2 + 9 * 2, "header, 18 lines, footer");
        assert_eq!(
            plain(&page_one[1]),
            "ID: 1  Name: Colony 1 Mayor: Ada",
            "two spaces after the id, as Java writes it"
        );
        assert_eq!(
            plain(&page_one[2]),
            "Citizens:1 Coordinates: x=1 y=70 z=0"
        );
        assert_eq!(
            plain(&page_one[page_one.len() - 1]),
            " ---------------- <- prev | next ->  ----------------"
        );

        let page_two = list(&fleet, 2);
        assert_eq!(
            plain(&page_two[0]),
            "   ------------------ page 2 of 2 ------------------"
        );
        assert_eq!(page_two.len(), 4, "header, one colony, footer");

        let beyond = list(&fleet, 9);
        assert_eq!(plain(&beyond[0]), plain(&page_one[0]), "a page out of range is page one");
    }

    #[test]
    fn an_empty_fleet_is_page_one_of_zero_with_no_colony_line() {
        let fleet = Fleet::new(Vec::new());
        let lines = list(&fleet, 1);
        assert_eq!(lines.len(), 2, "header and footer");
        assert_eq!(
            plain(&lines[0]),
            "   ------------------ page 1 of 0 ------------------",
            "Java's own arithmetic: floor(0/9) + 0"
        );
    }

    #[test]
    fn the_delete_prompt_names_both_answers_and_the_confirmation() {
        let colony = colony(7);
        let step_one = lines(
            Some(&colony),
            &ColonyCommand::Delete {
                colony: ColonyRef::Id(7),
                buildings: None,
                confirm: None,
            },
        );
        assert_eq!(
            step_one,
            ["Do you want to [Keep] / [Delete] all placed buildings in the world?"],
            "`manual_en_us.json:423-425`, the two buttons in Java's capitals"
        );

        let step_two = lines(
            Some(&colony),
            &ColonyCommand::Delete {
                colony: ColonyRef::Id(7),
                buildings: Some(true),
                confirm: None,
            },
        );
        assert_eq!(
            step_two,
            ["Are you sure you want to delete the colony? Buildings will be deleted. This action is irreversible! Click [Here] to confirm!"],
            "`manual_en_us.json:426-428`, and the clause of `CommandDeleteColony.java:139`"
        );

        let kept = lines(
            Some(&colony),
            &ColonyCommand::Delete {
                colony: ColonyRef::Id(7),
                buildings: Some(false),
                confirm: None,
            },
        );
        assert_eq!(
            kept,
            ["Are you sure you want to delete the colony? This action is irreversible! Click [Here] to confirm!"],
            "the buildings clause is added only when they go: {}",
            kept[0]
        );

        let done = lines(
            Some(&colony),
            &ColonyCommand::Delete {
                colony: ColonyRef::Id(7),
                buildings: Some(true),
                confirm: Some(true),
            },
        );
        assert_eq!(done, ["Created backup and deleted colony Colony 7."]);
    }

    /// `CommandDeleteColony.java:99-110`: the two answers are buttons, each with
    /// its own colour and the boolean it puts on the command line (`:72`).
    #[test]
    fn the_delete_answers_are_coloured_buttons_that_type_their_own_answer() {
        let colony = colony(7);
        let prompt_lines = render(
            &Fleet::new(Vec::new()),
            Some(&colony),
            &ColonyCommand::Delete {
                colony: ColonyRef::Id(7),
                buildings: None,
                confirm: None,
            },
        );
        let prompt = &prompt_lines[0];
        assert_eq!(prompt.style.color.as_deref(), Some("gray"), ":113");
        let TextContent::Translatable { arguments, .. } = &prompt.content else {
            panic!("the first prompt is a translatable component");
        };
        assert_eq!(
            arguments.len(),
            2,
            "the sentence is the component, the two buttons its arguments (`:112`)"
        );
        // Each argument is `[` + the label + `]`.
        let keep = &arguments[0].children[0];
        let delete = &arguments[1].children[0];
        assert_eq!(keep.style.color.as_deref(), Some("dark_green"), ":101");
        assert_eq!(
            keep.style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony delete 7 false".to_owned()
            )),
            ":102 — the keep button types `false`"
        );
        assert_eq!(delete.style.color.as_deref(), Some("dark_red"), ":106");
        assert_eq!(
            delete.style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony delete 7 true".to_owned()
            )),
            ":107 — the delete button types `true`"
        );
        assert_eq!(keep.style.bold, Some(true));
    }

    /// `CommandColonyInfo.java:53-55`: the coordinate line is green, and it is the
    /// only line of `info` that is styled.
    #[test]
    fn the_coordinates_of_info_are_green_and_nothing_else_is() {
        let colony = colony(7);
        let read = render(
            &Fleet::new(Vec::new()).with_name(OWNER, "Ada"),
            Some(&colony),
            &ColonyCommand::Info {
                colony: ColonyRef::Id(7),
            },
        );
        assert_eq!(read[3].style.color.as_deref(), Some("green"));
        for (index, line) in read.iter().enumerate() {
            if index == 3 {
                continue;
            }
            assert_eq!(line.style.color, None, "{:?}", plain(line));
        }
    }

    /// `CommandListColonies.java:101-120`: two clicks per colony and two on the
    /// footer, with the pages Java's arithmetic names (`:81-82`).
    #[test]
    fn the_list_lines_click_and_the_footer_carries_the_pages_java_computes() {
        let fleet = Fleet::new((1..=10).map(colony).collect()).with_name(OWNER, "Ada");
        let page_two = list(&fleet, 2);
        assert_eq!(
            page_two[1].style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony info 10".to_owned()
            )),
            "`:103-104`, `COMMAND_COLONY_INFO` at `:37`"
        );
        let coordinates = &page_two[2].children[0];
        assert_eq!(coordinates.style.color.as_deref(), Some("gold"), ":109");
        assert_eq!(coordinates.style.bold, Some(true));
        assert_eq!(
            coordinates.style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony teleport 10".to_owned()
            )),
            "`:110`, `TELEPORT_COMMAND` at `:29`"
        );
        let footer = page_two.last().expect("a footer");
        assert_eq!(
            footer.children[0].style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony list 1".to_owned()
            )),
            "`max(1, page-1)` (`:81`)"
        );
        assert_eq!(
            footer.children[2].style.click,
            Some(TextClick::RunCommand(
                "/minecolonies colony list 2".to_owned()
            )),
            "`min(page+1, count/9 + half)` is 2 on the last page (`:82`)"
        );
    }

    /// The twelve keys of Java, verbatim: `manual_en_us.json`, line by line. A
    /// paraphrase here is the only text a player ever reads, because this crate
    /// owns no lang file.
    #[test]
    fn every_java_key_carries_javas_own_english() {
        let cases = [
            (&key::TELEPORT_SUCCESS, ":419", "Teleporting you to colony %s."),
            (&key::OFFICER_ADD_SUCCESS, ":413", "Added %s as officer to colony %s"),
            (&key::DELETE_SUCCESS, ":420", "Created backup and deleted colony %s."),
            (
                &key::DELETE_CONFIRM_BUILDING,
                ":423",
                "Do you want to %s / %s all placed buildings in the world?",
            ),
            (&key::DELETE_CONFIRM_BUILDING_KEEP, ":424", "Keep"),
            (&key::DELETE_CONFIRM_BUILDING_DELETE, ":425", "Delete"),
            (
                &key::DELETE_CONFIRM_FINAL,
                ":426",
                "Are you sure you want to delete the colony? %sThis action is irreversible! Click %s to confirm!",
            ),
            (&key::DELETE_CONFIRM_FINAL_BUILDING, ":427", "Buildings will be deleted. "),
            (&key::DELETE_CONFIRM_FINAL_HERE, ":428", "Here"),
            (&key::DISABLED_IN_CONFIG, ":471", "This command is disabled in the config."),
            (
                &key::COLONY_ID_NOT_FOUND,
                ":468",
                "Colony with ID %s could not be found in this dimension!",
            ),
            (&key::NO_COLONY_HERE, ":393", "There is no colony here"),
            (&key::PLAYER_NOT_FOUND, ":470", "Player %s could not be found."),
        ];
        for (message, line, expected) in cases {
            assert_eq!(message.english, expected, "{} at {line}", message.key);
            assert!(
                message.key.starts_with("com.minecolonies.command."),
                "{}",
                message.key
            );
        }
    }

    #[test]
    fn each_refusal_says_the_rule_that_fired() {
        let cases = [
            (
                Refusal::MissingSubcommand,
                "Usage: /colony info, list, here, tp, add, remove, rename, delete",
            ),
            (
                Refusal::UnknownSubcommand {
                    word: "destroy".to_owned(),
                },
                "Unknown colony subcommand: destroy",
            ),
            (
                Refusal::MissingArgument {
                    name: "colonyID",
                    usage: "colony info <colonyID:word>".to_owned(),
                },
                "Missing argument colonyID. Usage: colony info <colonyID:word>",
            ),
            (
                Refusal::BadPosition {
                    word: "~".to_owned(),
                },
                "~ is not a block position",
            ),
            // A number is `ColonyIdOption`, whose failure is the id sentence
            // (`ColonyIdArgument.java:107-113`, `manual_en_us.json:468`).
            (
                Refusal::UnknownColony {
                    reference: "8".to_owned(),
                },
                "Colony with ID 8 could not be found in this dimension!",
            ),
            // Any other option's failure is `ERROR_UNKNOWN_COLONY`
            // (`:123`, `:142`), with no argument (`manual_en_us.json:393`).
            (
                Refusal::UnknownColony {
                    reference: "@here".to_owned(),
                },
                "There is no colony here",
            ),
            (
                Refusal::UnknownColony {
                    reference: "Cy".to_owned(),
                },
                "There is no colony here",
            ),
            (
                Refusal::UnknownPlayer {
                    name: "Zoe".to_owned(),
                },
                "Player Zoe could not be found.",
            ),
            (
                Refusal::NotManager { rank: Rank::Friend },
                "Your rank (Friend) is not a colony manager",
            ),
            (
                Refusal::Denied(PermissionRefusal::LacksAction {
                    rank: Rank::Friend,
                    action: crate::colony::Action::EditPermissions,
                }),
                "Your rank (Friend) is not allowed to EditPermissions here",
            ),
            (
                Refusal::Denied(PermissionRefusal::TargetIsOwner),
                "The colony's owner can never be demoted or removed",
            ),
        ];
        for (case, expected) in cases {
            assert_eq!(plain(&refusal(&case)[0]), expected, "{case:?}");
            assert!(
                case.name().starts_with("colony.command."),
                "{} is not namespaced",
                case.name()
            );
        }
        assert_eq!(Refusal::NotAPlayer.name(), "colony.command.not_a_player");
    }

    /// `CommandColonyInfo.java:43`: Java's sentence first, then the switch, so an
    /// admin knows what to change (`manual_en_us.json:471` takes no argument).
    #[test]
    fn a_config_refusal_says_javas_sentence_then_names_the_switch() {
        let read = refusal(&Refusal::DisabledInConfig {
            flag: "canPlayerUseDeleteColonyCommand",
        })
        .iter()
        .map(plain)
        .collect::<Vec<_>>();
        assert_eq!(
            read,
            [
                "This command is disabled in the config.",
                "Switched off by canPlayerUseDeleteColonyCommand",
            ]
        );
    }

    #[test]
    fn a_teleport_add_and_rename_answer_with_the_values_they_used() {
        let colony = colony(7);
        let teleport = lines(
            Some(&colony),
            &ColonyCommand::Teleport {
                colony: ColonyRef::Id(7),
            },
        );
        assert_eq!(teleport, ["Teleporting you to colony Colony 7."]);

        let added = lines(
            Some(&colony),
            &ColonyCommand::Add {
                colony: ColonyRef::Id(7),
                player: "Cy".to_owned(),
            },
        );
        assert_eq!(added, ["Added Cy as officer to colony Colony 7"]);

        let renamed = lines(
            Some(&colony),
            &ColonyCommand::Rename {
                colony: ColonyRef::Id(7),
                name: "New Bridge".to_owned(),
            },
        );
        assert_eq!(renamed, ["The colony is now called New Bridge"]);
    }

    #[test]
    fn an_answer_that_names_no_colony_is_empty_rather_than_invented() {
        // `run` resolves the colony of every subcommand but `list` before it
        // renders, so this path is a programming error, and an empty answer is
        // better than a line about a colony nobody named.
        assert!(render(
            &Fleet::new(Vec::new()),
            None,
            &ColonyCommand::Info {
                colony: crate::commands::ColonyRef::Id(7),
            },
        )
        .is_empty());
        // `list` is the one command whose answer is not about one colony.
        assert_eq!(
            render(
                &Fleet::new(Vec::new()),
                None,
                &ColonyCommand::List { page: 1 }
            )
            .len(),
            2
        );
    }
}
