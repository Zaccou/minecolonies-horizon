//! What the player reads: the lines of the six general commands, in Java's words.
//!
//! Java reference: `CommandWhoAmI.java:34-44`, `CommandWhereAmI.java:30-47`,
//! `CommandResetPlayerSupplies.java:33-47`, `CommandUnloadForcedChunks.java:37`,
//! `CommandPruneWorld.java:69-127` and `ScanCommand.java:122-305`, plus the keys of
//! `CommandTranslationConstants.java:13-154` and of Structurize's
//! `TranslationConstants.java`/`lang/en_us.json:69-108`.
//!
//! **The English is Java's own sentence**, copied from `manual_en_us.json` and
//! Structurize's `en_us.json`: this crate owns no lang file, so the fallback is the
//! only text a player reads until the key is translated, and a paraphrase would be
//! the one thing they ever see.
//!
//! **Three of these lines are literal in Java, and stay literal here.** The unload
//! message (`CommandUnloadForcedChunks.java:37`) and the three prune lines
//! (`:115`, `:120`, `:127`) are `Component.literal`, not keys.
//!
//! **Two lines Java sends through the failure channel**, and the port keeps their
//! colour: `ScanCommand.java:280` and `:305` call `sendFailure`, which renders red,
//! so [`scan_no_permission`] and [`scan_success`] are red. Everything else comes from
//! `MessageUtils`/`sendSuccess` and carries no colour, as in the sibling modules.
//!
//! **What the world must answer first is not built here.** The three prune lines of
//! the loop are printed *while* files are deleted (`:113-121`), so the answer carries
//! the [`super::Effect`] alone and [`prune_deleted`], [`prune_failed`] and
//! [`prune_total`] build the line once the host has an answer. Same rule as
//! `commands::citizen_admin::reply`'s `backup`.

use mod_api::Text;

use crate::commands::reply::Msg;

use super::Refusal;

/// Java's message keys, kept verbatim, with the English of `manual_en_us.json`.
pub mod key {
    use super::Msg;

    /// `CommandTranslationConstants.java:154`, sent by
    /// `CommandWhoAmI.java:44` — four arguments, and `%d` for the id.
    pub const WHOAMI_HAS_COLONY: Msg = Msg {
        key: "com.minecolonies.command.whoami.hascolony",
        english: "You are %s. Your colony is %s with ID %d at position %s.",
    };
    /// `:152` (`CommandWhoAmI.java:36`). The template has a
    /// `%s` and **Java passes no argument**: see [`super::reply`] and
    /// `RAPPORT_COMMANDES_GENERALES.md` D1. The port fills it with the player's name,
    /// which is the only reading of the sentence.
    pub const WHOAMI_NO_COLONY: Msg = Msg {
        key: "com.minecolonies.command.whoami.nocolony",
        english: "You are %s. You do not have a colony.",
    };
    /// `:146` (`CommandWhereAmI.java:32`): no colony anywhere near, and no argument.
    pub const WHEREAMI_NO_COLONY: Msg = Msg {
        key: "com.minecolonies.command.whereami.nocolony",
        english: "No close colony.",
    };
    /// `:148` (`CommandWhereAmI.java:40`): one `%.2f`.
    pub const WHEREAMI_CLOSE: Msg = Msg {
        key: "com.minecolonies.command.whereami.colonyclose",
        english: "You're not inside any colony. The closest colony is approx %.2f blocks away.",
    };
    /// `:150` (`CommandWhereAmI.java:47`): the name, the id as a **string**
    /// (`CommandWhereAmI.java:45` builds it with `Integer.toString`), and one `%.2f`.
    pub const WHEREAMI_IN: Msg = Msg {
        key: "com.minecolonies.command.whereami.incolony",
        english: "You're inside colony %s with ID %s. The colony center is approx %.2f blocks away.",
    };
    /// `:136`, sent twice by `CommandResetPlayerSupplies.java:46-47` — to the source,
    /// then to the player whose supplies were reset.
    pub const RESET_SUPPLY: Msg = Msg {
        key: "com.minecolonies.command.resetsupply",
        english: "Successfully reset the Supply Camp and Ship placement.",
    };
    /// `:134` (`CommandPruneWorld.java:71`): one `%d`, the stage to type next.
    pub const PRUNE_NEXT: Msg = Msg {
        key: "com.minecolonies.command.prune.next",
        english: "This command will delete large chunks of your world! Use with care! Make a backup first! If you want to continue, repeat this command with %d as the first parameter.",
    };
    /// `:25`, and the sentence of the three commands that name a player
    /// (`CommandResetPlayerSupplies.java:36`, `:40`).
    pub const PLAYER_NOT_FOUND: Msg = Msg {
        key: "com.minecolonies.command.playernotfound",
        english: "Player %s could not be found.",
    };
    /// `CommandTranslationConstants.java:13`, sent by `IMCOPCommand.java:28-37` — to a
    /// **player** without level 4, and to nobody else. Reused from the sibling module,
    /// which already carries the key and Java's English.
    pub const NOT_OPERATOR: Msg = crate::commands::citizen_admin::reply::key::NOT_OPERATOR;
    /// Structurize's `TranslationConstants.java:14` (`ScanCommand.java:126`), no
    /// argument: the sentence is a whole one.
    pub const SCAN_ANCHOR_OUTSIDE: Msg = Msg {
        key: "item.sceptersteel.badanchorpos",
        english: "The Scan Tool's anchor position is outside the scanned area! Please move it using shift + right-click!",
    };
    /// Structurize's `TranslationConstants.java:11` (`ScanCommand.java:134`): one
    /// `%d`, the configured limit.
    pub const SCAN_TOO_BIG: Msg = Msg {
        key: "item.sceptersteel.toobig",
        english: "Schematic too big, max allowed volume is %d blocks",
    };
    /// Structurize's `ScanCommand.java:46`, sent at `:305` — through `sendFailure`.
    pub const SCAN_SUCCESS: Msg = Msg {
        key: "com.structurize.command.scan.success",
        english: "Scan successfully saved",
    };
    /// Structurize's `ScanCommand.java:41`, sent at `:289` — and its English has no
    /// `%s`, so the name Java passes is dropped by `String.format` and the sentence
    /// does not say who was looked for.
    pub const SCAN_PLAYER_NOT_FOUND: Msg = Msg {
        key: "com.structurize.command.playernotfound",
        english: "Couldn't find player to save the scan!",
    };
    /// Structurize's `ScanCommand.java:51`. **Java builds this one with
    /// `Component.literal`** (`:280`), not `translatable`, so the player reads the key
    /// itself — see [`scan_no_permission`].
    pub const SCAN_NO_PERMISSION: Msg = Msg {
        key: "com.structurize.command.scan.no.perm",
        english: "You don't have permission to scan via commands, use the Scan Tool instead!",
    };
    /// Structurize's `lang/en_us.json:106`, whose template has **one** `%s`.
    pub const SCAN_FORMAT: Msg = Msg {
        key: "item.sceptersteel.scanformat",
        english: "SCAN_%s",
    };
}

/// The port's own keys: the refusals Java leaves to Brigadier, to silence or to an
/// exception, and the detail lines that name what Java does not say.
pub mod port_key {
    use super::Msg;

    pub const USAGE: Msg = Msg {
        key: "general.command.usage",
        english: "Usage: /minecolonies whoami, whereami, ranks, backup, resetsupplies, forceunloadchunks, prune-world-now, help, scan",
    };
    pub const UNKNOWN_SUBCOMMAND: Msg = Msg {
        key: "general.command.unknown_subcommand",
        english: "Unknown command: %s",
    };
    pub const MISSING_ARGUMENT: Msg = Msg {
        key: "general.command.missing_argument",
        english: "Missing argument %s. Usage: %s",
    };
    pub const UNEXPECTED_ARGUMENT: Msg = Msg {
        key: "general.command.unexpected_argument",
        english: "Unexpected word %s. Usage: %s",
    };
    pub const BAD_ARGUMENT: Msg = Msg {
        key: "general.command.bad_argument",
        english: "%s cannot be %s (expected %s)",
    };
    pub const BAD_POSITION: Msg = Msg {
        key: "general.command.bad_position",
        english: "%s is not a block position",
    };
    /// `CommandUnloadForcedChunks.java:44-48` and `ScanCommand.java:278`: a straight
    /// `false` in Java, with no message for the unload and a *warning that does not
    /// stop the scan* for `/scan`.
    pub const NOT_CREATIVE: Msg = Msg {
        key: "general.command.not_creative",
        english: "Only a player in creative mode can run this command.",
    };
    /// `CommandPruneWorld.java:75`: `IntegerArgumentType.getInteger(context,
    /// RADIUS_ARG)` on a branch where the argument was not given, i.e. an
    /// `IllegalArgumentException` that `IMCCommand.java:73-78` swallows.
    pub const RADIUS_REQUIRED: Msg = Msg {
        key: "general.command.prune.radius_required",
        english: "The radius is missing: type it after the stage, as in /minecolonies prune-world-now 3 100",
    };
    /// `CommandPruneWorld.java:97`: `listFiles()` answered `null` and Java
    /// dereferenced it.
    pub const NO_REGION_FOLDER: Msg = Msg {
        key: "general.command.prune.no_region_folder",
        english: "There is no region folder to prune in %s",
    };
    /// `CommandPruneWorld.java:108-109`: a file name whose second or third part is not
    /// a number, which throws out of the loop in Java.
    pub const BAD_REGION_NAME: Msg = Msg {
        key: "general.command.prune.bad_region_name",
        english: "Region file %s has no numeric position %s (%s)",
    };
    /// `CommandWhereAmI.java:27` and `CommandWhoAmI.java:32` cast the source to a
    /// player; the console has no `blockPosition()` to read.
    pub const NO_POSITION: Msg = Msg {
        key: "general.command.no_position",
        english: "The command source has no position",
    };
    /// Vanilla's `argument.player.unknown`, which is what Brigadier reports for a name
    /// no profile cache answers to (`ScanCommand.java:328`).
    pub const UNKNOWN_PLAYER: Msg = Msg {
        key: "argument.player.unknown",
        english: "That player does not exist",
    };
    /// `ScanCommand.java:299`: no player argument and a source that is not one.
    pub const SCAN_NO_PLAYER: Msg = Msg {
        key: "general.command.scan.no_player",
        english: "Couldn't find player to save the scan!",
    };
    /// A command of this tree answered by `commands::citizen_admin`. Not a refusal a
    /// player should ever read: it says the wiring routed the word to the wrong
    /// module.
    pub const DELEGATED: Msg = Msg {
        key: "general.command.delegated",
        english: "%s is answered by %s, not here",
    };
}

/// `You are %s. Your colony is %s with ID %d at position %s.`
/// (`CommandWhoAmI.java:42-44`).
///
/// The position is Java's own hand-built string, `x: %d y: %d z: %d` — **not** the
/// `x=%d y=%d z=%d` the colony tree prints, which is why it is built here and not
/// borrowed.
pub fn whoami(player: &str, colony: &str, id: i32, center: [i32; 3]) -> Vec<Text> {
    vec![key::WHOAMI_HAS_COLONY.text(vec![
        Text::literal(player),
        Text::literal(colony),
        number(id),
        Text::literal(format!(
            "x: {} y: {} z: {}",
            center[0], center[1], center[2]
        )),
    ])]
}

/// `You are %s. You do not have a colony.` (`CommandWhoAmI.java:36`). Java passes
/// **no** argument to this template; see [`key::WHOAMI_NO_COLONY`].
pub fn whoami_no_colony(player: &str) -> Vec<Text> {
    vec![key::WHOAMI_NO_COLONY.text(vec![Text::literal(player)])]
}

/// `No close colony.` (`CommandWhereAmI.java:32`).
pub fn whereami_no_colony() -> Vec<Text> {
    vec![key::WHEREAMI_NO_COLONY.text(Vec::new())]
}

/// `You're not inside any colony. The closest colony is approx %.2f blocks away.`
/// (`CommandWhereAmI.java:40`).
pub fn whereami_close(distance: f64) -> Vec<Text> {
    vec![key::WHEREAMI_CLOSE.text(vec![blocks(distance)])]
}

/// `You're inside colony %s with ID %s. The colony center is approx %.2f blocks
/// away.` (`CommandWhereAmI.java:47`).
pub fn whereami_in(colony: &str, id: i32, distance: f64) -> Vec<Text> {
    vec![key::WHEREAMI_IN.text(vec![
        Text::literal(colony),
        Text::literal(id.to_string()),
        blocks(distance),
    ])]
}

/// `Successfully reset the Supply Camp and Ship placement.` — one line, or two when
/// the operator reset his own supplies, because Java sends it to the source
/// (`:46`) **and** to the player (`:47`) and the two are then the same person.
pub fn reset_supplies(twice: bool) -> Vec<Text> {
    let line = || key::RESET_SUPPLY.text(Vec::new());
    if twice {
        vec![line(), line()]
    } else {
        vec![line()]
    }
}

/// `Successfully removed forceload flag!` — a literal in Java
/// (`CommandUnloadForcedChunks.java:37`), verbatim.
pub fn unload_forced_chunks() -> Vec<Text> {
    vec![Text::literal("Successfully removed forceload flag!")]
}

/// `This command will delete large chunks of your world! …` with the stage to type
/// next (`CommandPruneWorld.java:71`, `arg + 1`).
pub fn prune_warning(next_stage: i32) -> Vec<Text> {
    vec![key::PRUNE_NEXT.text(vec![number(next_stage)])]
}

/// `Deleted file:` + the path — Java's literal, one per file (`:120`).
pub fn prune_deleted(path: &str) -> Text {
    Text::literal(format!("Deleted file:{path}"))
}

/// `Could not delete file:` + the path (`:115`).
pub fn prune_failed(path: &str) -> Text {
    Text::literal(format!("Could not delete file:{path}"))
}

/// `Successfully deleted N regions!` (`:127`) — `N` is the count the host deleted.
pub fn prune_total(deleted: usize) -> Text {
    Text::literal(format!("Successfully deleted {deleted} regions!"))
}

/// An **integer** as Java's `%d` renders it (`CommandWhoAmI.java:44`,
/// `CommandPruneWorld.java:71`, `ScanCommand.java:134`).
fn number(value: i32) -> Text {
    Text::literal(value.to_string())
}

/// A distance as `%.2f` renders it: `20.00`, never `20`.
///
/// The value is formatted here rather than left to the template because a component
/// argument is a `Text`, not a number: the translatable template keeps its `%.2f`
/// (that is Java's key), and the argument is already the two-decimal string the
/// player reads.
fn blocks(distance: f64) -> Text {
    Text::literal(format!("{distance:.2}"))
}

/// A line Java sends through `sendFailure`, i.e. red.
fn red(text: Text) -> Text {
    let mut text = text;
    text.style.color = Some("red".to_owned());
    text
}

/// `com.structurize.command.scan.no.perm`, **as the key**, because
/// `ScanCommand.java:280` passes the key string to `Component.literal` instead of
/// `Component.translatable`: a non-creative player reads the key itself. The port
/// reproduces the text the player sees and `RAPPORT_COMMANDES_GENERALES.md` D3 says
/// the Java line to change.
pub fn scan_no_permission() -> Vec<Text> {
    vec![red(Text::literal(key::SCAN_NO_PERMISSION.key))]
}

/// `Schematic too big, max allowed volume is %d blocks` (`ScanCommand.java:134`).
pub fn scan_too_big(limit: i32) -> Text {
    key::SCAN_TOO_BIG.text(vec![number(limit)])
}

/// `The Scan Tool's anchor position is outside the scanned area! …`
/// (`ScanCommand.java:126`).
pub fn scan_anchor_outside() -> Text {
    key::SCAN_ANCHOR_OUTSIDE.text(Vec::new())
}

/// `Scan successfully saved` (`ScanCommand.java:305`) — sent through `sendFailure`,
/// hence the red, and sent even when [`scan_anchor_outside`] or [`scan_too_big`] just
/// said nothing was saved.
pub fn scan_success() -> Text {
    red(key::SCAN_SUCCESS.text(Vec::new()))
}

/// The name Java's expression gives a scan nobody named (`ScanCommand.java:143`).
///
/// The two arguments are Java's: the empty string and the clock. The template has
/// **one** `%s`, so the empty string fills it and the stamp is dropped — the answer
/// is `SCAN_`, every time, and [`super::scan::file_name`] then appends `.blueprint`.
/// `RAPPORT_COMMANDES_GENERALES.md` D4 says both halves: the dropped stamp, and the
/// fact that Java never reaches this line — the four branches that take no file name
/// pass `null` and `slot.getName().isEmpty()` (`:141`) throws first. The port builds
/// the name the code meant; see the module doc of [`super::scan`].
pub fn default_scan_name(stamp: &str) -> String {
    resolve(&key::SCAN_FORMAT.text(vec![
        Text::literal(""),
        Text::literal(stamp),
    ]))
}

/// One line as one string, resolving a translation to its fallback — the same
/// question `commands::reply::plain` answers, with the three conversions these six
/// commands' templates use: `%s`, `%d` and `%.2f`.
///
/// The siblings are `#[cfg(test)]`; this one is not, because
/// [`default_scan_name`] is a *file name* the answer depends on and no test-only
/// helper may decide it.
pub fn resolve(text: &Text) -> String {
    use mod_api::text::TextContent;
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
                if character != '%' {
                    rendered.push(character);
                    continue;
                }
                let Some(specifier) = characters.peek().copied() else {
                    rendered.push('%');
                    break;
                };
                // `%.2f`: the precision is part of the conversion and is skipped
                // here, because the argument already carries its two decimals.
                if specifier == '.' {
                    characters.next();
                    while matches!(characters.peek(), Some(next) if next.is_ascii_digit()) {
                        characters.next();
                    }
                    if characters.peek() == Some(&'f') {
                        characters.next();
                        if let Some(argument) = arguments.next() {
                            rendered.push_str(&resolve(argument));
                        }
                        continue;
                    }
                    rendered.push_str("%.");
                    continue;
                }
                if matches!(specifier, 's' | 'd' | 'f') {
                    characters.next();
                    if let Some(argument) = arguments.next() {
                        rendered.push_str(&resolve(argument));
                    }
                    continue;
                }
                rendered.push('%');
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
        out.push_str(&resolve(child));
    }
    out
}

/// The lines of a refusal: the rule that fired, in the words Java uses for it when
/// Java has any.
pub fn refusal(refusal: &Refusal) -> Vec<Text> {
    match refusal {
        Refusal::Colony(inner) => crate::commands::reply::refusal(inner),
        Refusal::MissingSubcommand => vec![port_key::USAGE.text(Vec::new())],
        Refusal::UnknownSubcommand { word } => vec![
            port_key::UNKNOWN_SUBCOMMAND.text(vec![Text::literal(word.as_str())]),
            port_key::USAGE.text(Vec::new()),
        ],
        Refusal::MissingArgument { name, usage } => vec![port_key::MISSING_ARGUMENT.text(vec![
            Text::literal(*name),
            Text::literal(usage.as_str()),
        ])],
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
        Refusal::NotOperator => vec![key::NOT_OPERATOR.text(Vec::new())],
        Refusal::NotCreative => vec![port_key::NOT_CREATIVE.text(Vec::new())],
        Refusal::NotAPlayer => vec![crate::commands::reply::port_key::NOT_A_PLAYER.text(Vec::new())],
        Refusal::NoPosition => vec![port_key::NO_POSITION.text(Vec::new())],
        // `CommandResetPlayerSupplies.java:36-42`: **one** key for both, because
        // `PlayerList.getPlayerByName` answers `null` for an unknown name and for a
        // player who is not connected, and Java does not tell the two apart.
        Refusal::UnknownPlayer { name } => vec![key::PLAYER_NOT_FOUND.text(vec![Text::literal(
            name.as_str(),
        )])],
        Refusal::NoScanPlayer => vec![key::SCAN_PLAYER_NOT_FOUND.text(Vec::new())],
        Refusal::ProfileUnknown { name } => {
            vec![port_key::UNKNOWN_PLAYER.text(vec![Text::literal(name.as_str())])]
        }
        Refusal::RadiusRequired => vec![port_key::RADIUS_REQUIRED.text(Vec::new())],
        Refusal::NoRegionFolder { dimension } => {
            vec![port_key::NO_REGION_FOLDER.text(vec![Text::literal(dimension.as_str())])]
        }
        Refusal::BadRegionName {
            file,
            part,
            word,
        } => vec![port_key::BAD_REGION_NAME.text(vec![
            Text::literal(file.as_str()),
            Text::literal(*part),
            Text::literal(word.as_str()),
        ])],
        Refusal::Delegated { command, module } => vec![port_key::DELEGATED.text(vec![
            Text::literal(*command),
            Text::literal(*module),
        ])],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::reply::plain as colony_plain;

    fn lines(lines: &[Text]) -> Vec<String> {
        lines.iter().map(resolve).collect()
    }

    #[test]
    fn whoami_speaks_javas_four_arguments_in_its_own_position_format() {
        let read = lines(&whoami("Ada", "Bridgewater", 7, [0, 70, 4]));
        assert_eq!(
            read,
            ["You are Ada. Your colony is Bridgewater with ID 7 at position x: 0 y: 70 z: 4."]
        );
        assert!(
            !read[0].contains("x="),
            "the colony tree prints `x=`, this command prints `x: `"
        );
    }

    #[test]
    fn the_two_whereami_sentences_carry_two_decimals() {
        assert_eq!(
            lines(&whereami_in("Bridgewater", 7, 20.0)),
            ["You're inside colony Bridgewater with ID 7. The colony center is approx 20.00 blocks away."]
        );
        assert_eq!(
            lines(&whereami_close(0.5)),
            ["You're not inside any colony. The closest colony is approx 0.50 blocks away."]
        );
        assert_eq!(lines(&whereami_no_colony()), ["No close colony."]);
    }

    #[test]
    fn the_reset_line_is_printed_twice_when_the_operator_reset_his_own_supplies() {
        // `CommandResetPlayerSupplies.java:46-47`: once to the source, once to the
        // player, and they are the same person.
        assert_eq!(lines(&reset_supplies(true)).len(), 2);
        assert_eq!(lines(&reset_supplies(false)).len(), 1);
        assert_eq!(
            lines(&reset_supplies(false)),
            ["Successfully reset the Supply Camp and Ship placement."]
        );
    }

    #[test]
    fn the_unload_and_prune_lines_are_the_literals_java_builds() {
        assert_eq!(
            lines(&unload_forced_chunks()),
            ["Successfully removed forceload flag!"]
        );
        assert_eq!(resolve(&prune_deleted("region/r.5.5.mca")), "Deleted file:region/r.5.5.mca");
        assert_eq!(
            resolve(&prune_failed("region/r.5.5.mca")),
            "Could not delete file:region/r.5.5.mca"
        );
        assert_eq!(resolve(&prune_total(3)), "Successfully deleted 3 regions!");
    }

    #[test]
    fn the_prune_warning_names_the_next_stage() {
        assert!(lines(&prune_warning(1))[0].ends_with("repeat this command with 1 as the first parameter."));
        assert!(lines(&prune_warning(3))[0].contains(" with 3 as the first parameter."));
    }

    /// `ScanCommand.java:143` with the template of `structurize/lang/en_us.json:106`:
    /// two arguments into one `%s`, so the empty string wins and the clock is lost.
    ///
    /// Java itself never gets this far — `null` reaches `:141` first and throws (D4) —
    /// so this is the name Java's "fixed" line would build, and the port builds it on
    /// purpose rather than crashing.
    #[test]
    fn the_default_scan_name_is_what_javas_line_builds_when_it_runs() {
        assert_eq!(default_scan_name("1732000000000"), "SCAN_");
        assert_eq!(default_scan_name("1"), default_scan_name("2"), "the stamp never matters");
        assert_eq!(
            super::super::scan::file_name(None, &default_scan_name("1")),
            "SCAN_.blueprint"
        );
    }

    #[test]
    fn the_two_scan_lines_java_sends_as_failures_are_red() {
        let no_permission = scan_no_permission();
        assert_eq!(no_permission[0].style.color.as_deref(), Some("red"));
        assert_eq!(
            lines(&no_permission),
            ["com.structurize.command.scan.no.perm"],
            "Java passes the key to `Component.literal`, so the key is the text"
        );
        let success = scan_success();
        assert_eq!(success.style.color.as_deref(), Some("red"));
        assert_eq!(resolve(&success), "Scan successfully saved");
        assert_eq!(resolve(&scan_too_big(100000)), "Schematic too big, max allowed volume is 100000 blocks");
        assert_eq!(
            resolve(&scan_anchor_outside()),
            "The Scan Tool's anchor position is outside the scanned area! Please move it using shift + right-click!"
        );
    }

    /// The three conversions of these templates are filled in order, and a `%d` is
    /// not mistaken for a `%s`.
    #[test]
    fn the_renderer_fills_s_d_and_a_precision_in_order() {
        let text = Msg {
            key: "test.mixed",
            english: "%s then %d then %.2f then %s",
        }
        .text(vec![
            Text::literal("a"),
            number(2),
            blocks(3.5),
            Text::literal("d"),
        ]);
        assert_eq!(resolve(&text), "a then 2 then 3.50 then d");
    }

    #[test]
    fn every_refusal_answers_at_least_one_line_or_is_a_silent_java_case() {
        let cases: Vec<(Refusal, Vec<&str>)> = vec![
            (
                Refusal::UnknownSubcommand {
                    word: "raids".to_owned(),
                },
                vec![
                    "Unknown command: raids",
                    port_key::USAGE.english,
                ],
            ),
            (
                Refusal::NotOperator,
                vec!["Must be OP to use this command."],
            ),
            (
                Refusal::NotCreative,
                vec!["Only a player in creative mode can run this command."],
            ),
            (
                Refusal::NotAPlayer,
                vec!["Only a player can run this command"],
            ),
            (
                Refusal::NoPosition,
                vec!["The command source has no position"],
            ),
            (
                Refusal::UnknownPlayer {
                    name: "Zoe".to_owned(),
                },
                vec!["Player Zoe could not be found."],
            ),
            (
                Refusal::NoScanPlayer,
                vec!["Couldn't find player to save the scan!"],
            ),
            (
                Refusal::ProfileUnknown {
                    name: "Ghost".to_owned(),
                },
                vec!["That player does not exist"],
            ),
            (
                Refusal::RadiusRequired,
                vec![port_key::RADIUS_REQUIRED.english],
            ),
            (
                Refusal::NoRegionFolder {
                    dimension: "minecraft:overworld".to_owned(),
                },
                vec!["There is no region folder to prune in minecraft:overworld"],
            ),
            (
                Refusal::BadRegionName {
                    file: "r.zero.0.mca".to_owned(),
                    part: "x",
                    word: "zero".to_owned(),
                },
                vec!["Region file r.zero.0.mca has no numeric position x (zero)"],
            ),
            (
                Refusal::Delegated {
                    command: "ranks",
                    module: "commands::citizen_admin",
                },
                vec!["ranks is answered by commands::citizen_admin, not here"],
            ),
        ];
        for (case, expected) in cases {
            assert_eq!(lines(&refusal(&case)), expected, "{case:?}");
            let name = case.name();
            assert!(name.starts_with("general.command."), "{name} is not namespaced");
        }
    }

    #[test]
    fn a_colony_refusal_carries_the_sibling_lines_unchanged() {
        let inner = crate::commands::Refusal::NotAPlayer;
        assert_eq!(
            lines(&refusal(&Refusal::Colony(inner))),
            vec![colony_plain(&crate::commands::reply::refusal(
                &crate::commands::Refusal::NotAPlayer
            )[0])]
        );
        assert_eq!(
            lines(&refusal(&Refusal::Colony(crate::commands::Refusal::NotAPlayer))),
            ["Only a player can run this command"]
        );
    }
}
