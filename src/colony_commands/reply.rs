//! What the player reads: the lines of the colony commands, in Java's words.
//!
//! Java reference: the thirteen keys of `CommandTranslationConstants.java:75-120`
//! these commands send, the sentences of `manual_en_us.json:393-471`, and — for the
//! four commands whose templates are **not** keys at all — the literals of
//! `CommandShowClaim.java:76-118` and `CommandColonyChunks.java:56-66`.
//!
//! **The English is Java's own sentence**, copied from the lang file. This crate
//! owns no lang file, so the fallback is the only text a player reads until the key
//! is translated, and a paraphrase would be the one thing they ever see.
//!
//! **Six of these lines are literal in Java, and stay literal here.**
//! `CommandSetRank.java:70` sends `Component.literal("Rank does not exist")` and
//! `:79` sends `"Set player: " + name + " to rank:" + rank` — no key, and no space
//! after the colon, which the port keeps. `CommandShowClaim`'s five templates and
//! `CommandColonyChunks`' two are `Component.translatable` over strings that are
//! **not in the lang file** (`"Claim data of chunk at: %sX %sZ\n"`,
//! `"Ticket types: "`, `"Loaded chunks:"`…), so vanilla renders the template itself
//! — which is exactly the literal the port prints.
//!
//! **The refusal vocabulary is the colony tree's**, and so is its wording:
//! [`refusal`] re-renders nothing `crate::commands::reply::refusal` already words —
//! a missing argument, an unknown colony, a rank that is not a manager and a switch
//! turned off all keep the sentences that module wrote. Only the two the sibling
//! words with **its own** usage list are rebuilt here, because that list names
//! `/colony` and eight words this tree does not have.
//!
//! Two keys are reused rather than re-declared: `COMMAND_PLAYER_NOT_FOUND`
//! (`com.minecolonies.command.playernotfound`) and `COMMAND_TELEPORT_SUCCESS` from
//! `crate::commands::reply::key`, and "Must be OP to use this command." from
//! `commands::citizen_admin::reply::key`.

use mod_api::Text;

use crate::commands::reply::{key as tree_key, Msg};

use super::{Refusal, Subcommand};

pub use crate::commands_general::reply::resolve;

/// The keys these commands send, with Java's own English.
pub mod key {
    use super::Msg;

    /// `CommandTranslationConstants.java:85`, sent by `CommandClaimChunks.java:49` —
    /// the sentence names `workingRangeTownHallChunks` while the code compares
    /// `maxColonySize` (`:47`), which is `RAPPORT.md` §5.1.
    pub const CLAIM_TOO_LARGE: Msg = Msg {
        key: "com.minecolonies.command.claim.toolarge",
        english: "Tried to claim a too large area, max size is config workingRangeTownHallChunks * 2",
    };
    /// `:87`, sent by `CommandClaimChunks.java:64`.
    pub const CLAIM_MAX_CHUNKS: Msg = Msg {
        key: "com.minecolonies.command.claim.maxchunks",
        english: "You've reached the maximal claimable chunk count, aborting.",
    };
    /// `:81`, sent by `CommandClaimChunks.java:78`.
    pub const CLAIM_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.claim.success",
        english: "Successfully claimed chunks in every direction.",
    };
    /// `:83`, sent by `CommandClaimChunks.java:82`.
    pub const CLAIM_UNCLAIM: Msg = Msg {
        key: "com.minecolonies.command.claim.unclaim",
        english: "Successfully unclaimed chunks in every direction.",
    };
    /// `:77`, sent by `CommandCanRaiderSpawn.java:44`.
    pub const CAN_RAIDER_SPAWN_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.canspawnraider.success",
        english: "Colony %s can spawn raiders: %s",
    };
    /// `:79`, sent by `CommandChangeOwner.java:57` **and**
    /// `CommandSetAbandoned.java:43` — one sentence, two commands, and the second
    /// fills the first `%s` with the literal `[abandoned]`.
    pub const OWNER_CHANGE_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.ownerchange.success",
        english: "Set %s as owner of colony %s",
    };
    /// `:105`, sent by `CommandSetDeletable.java:34-37`.
    pub const DELETABLE_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.deleteable.success",
        english: "Changed deletable flag of colony ID %s. It is now set to %s.",
    };
    /// `:109`, sent by `CommandExportColony.java:35`.
    ///
    /// **`export` is refused in this port** (`Refusal::Unsupported`, no file system),
    /// so no line of this module sends these three keys. They are declared anyway, with
    /// Java's English, so a caller that one day wires a backup channel writes the right
    /// sentence instead of inventing one.
    pub const EXPORT_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.export.success",
        english: "Exported colony to zip: %s",
    };
    /// `:111`, sent by `CommandLoadBackup.java:35` and
    /// `CommandLoadAllBackups.java:28`. Refused here, like the one above.
    pub const LOAD_BACKUP_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.loadbackup.success",
        english: "Successfully loaded backup.",
    };
    /// `:114`, sent by `CommandColonyResetStats.java:61-62`. Refused here: no
    /// statistics manager is ported (`MANQUANT.md` §3).
    pub const RESET_STATS_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.resetstats.success",
        english: "Reset all statistics for colony %s (%s), including statistics for %s buildings.",
    };
    /// `:116`, sent by `CommandRaid.java:187`.
    pub const RAID_NOW_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.raidnow.success",
        english: "Raid started for colony %s, take care!",
    };
    /// `:118`, sent by `CommandRaid.java:191` — the `%s` is the `RaidSpawnResult`
    /// constant, printed by `String.valueOf`.
    pub const RAID_NOW_FAILURE: Msg = Msg {
        key: "com.minecolonies.command.raidnow.failure",
        english: "Raid aborted for colony %s. Reason %s!",
    };
    /// `:120`, sent by `CommandRaid.java:203`.
    pub const RAID_TONIGHT_SUCCESS: Msg = Msg {
        key: "com.minecolonies.command.raidtonight.success",
        english: "A raid on colony %s is coming tonight!",
    };
    /// The key `CommandRaid.ERROR_INVALID_COLONY_EVENT_TYPE` carries (`:39-40`);
    /// Java throws it inside the handler, so `IMCCommand.java:73-78` swallows it and
    /// no player ever saw this sentence. The port sends it.
    pub const RAID_TYPE_INVALID: Msg = Msg {
        key: "com.minecolonies.command.raid.colony_type.invalid",
        english: "Invalid raid event type %s",
    };
}

/// The lines the port invented, because Java has no key and no readable sentence:
/// a refusal Java leaves to Brigadier, or answers in silence.
pub mod port_key {
    use super::Msg;

    /// A word a sibling module answers. Never shown to a player.
    pub const DELEGATED: Msg = Msg {
        key: "colony.command.delegated",
        english: "%s is answered by module %s, not here",
    };
    /// A command the port cannot run, and why — the whole point of saying it.
    pub const UNSUPPORTED: Msg = Msg {
        key: "colony.command.unsupported",
        english: "%s cannot run in this port: %s",
    };
    /// `CommandClaimChunks.java:56-59` logs `UNABLE_TO_FIND_WORLD_CAP_TEXT` and
    /// answers `0`; the claim book has no capability to lose, so the line is the
    /// port's.
    pub const NO_CHUNK_STORAGE: Msg = Msg {
        key: "colony.command.claim.no_chunk_storage",
        english: "This level has no chunk claim store, so nothing was claimed.",
    };
    /// `TeleportHelper.java:75` sends `COMMAND_COLONY_ID_NOT_FOUND` **with no
    /// argument**, so Java's own line reads "Colony with ID %s could not be found in
    /// this dimension!" with the `%s` still in it. The port sends the sentence that
    /// means what happened.
    pub const NO_OWNED_COLONY: Msg = Msg {
        key: "colony.command.home.no_owned_colony",
        english: "You do not own a colony in this dimension",
    };
    /// `CommandRaid.java:167-171` answers `0` for a third word; the port says which
    /// two exist.
    pub const RAID_TIME_UNKNOWN: Msg = Msg {
        key: "colony.command.raid.time_unknown",
        english: "%s is not a raid time: type now or tonight",
    };
}

/// A component in one of Java's colours, for the two commands that use one
/// (`ChatFormatting.YELLOW` on `chunkstatus`'s values, `DARK_AQUA`/`GOLD` on
/// `claiminfo`'s headings).
fn styled(text: Text, color: &str) -> Text {
    let mut text = text;
    text.style.color = Some(color.to_owned());
    text
}

/// `/minecolonies colony` with no word: `CommandTree.java:27` builds the root with
/// no executor, so Brigadier answers "incomplete command" and never lists anything.
/// The port lists the twenty-two words **from the table**, so the list cannot go
/// stale the day a command is added.
pub fn usage() -> Text {
    let words: Vec<&str> = Subcommand::ALL.iter().map(|kind| kind.name()).collect();
    Text::literal(format!(
        "Usage: /minecolonies colony {} (then its arguments)",
        words.join(", ")
    ))
}

/// The lines of a refusal: the rule that fired, in the words Java uses for it when
/// Java has any.
pub fn refusal(refusal: &Refusal) -> Vec<Text> {
    match refusal {
        Refusal::Tree(inner) => match inner {
            // The two the colony tree words with **its own** usage list, which names
            // `/colony` and eight words: this tree's list is not that one.
            crate::commands::Refusal::MissingSubcommand => vec![usage()],
            crate::commands::Refusal::UnknownSubcommand { word } => vec![
                Text::literal(format!("Unknown colony subcommand: {word}")),
                usage(),
            ],
            other => crate::commands::reply::refusal(other),
        },
        Refusal::Delegated { command, module } => vec![port_key::DELEGATED.text(vec![
            Text::literal(*command),
            Text::literal(*module),
        ])],
        Refusal::Unsupported { command, why } => vec![port_key::UNSUPPORTED.text(vec![
            Text::literal(*command),
            Text::literal(*why),
        ])],
        Refusal::NotOperator => {
            vec![crate::commands::citizen_admin::reply::key::NOT_OPERATOR.text(Vec::new())]
        }
        // `CommandClaimChunks.java:49`: Java's sentence names no number at all, and
        // the two the rule compared are the port's second line.
        Refusal::ClaimTooLarge { id, range, max } => vec![
            key::CLAIM_TOO_LARGE.text(vec![Text::literal(id.to_string())]),
            Text::literal(format!("range {range} is above maxColonySize {max}")),
        ],
        Refusal::ClaimMaxChunks { held, threshold } => vec![
            key::CLAIM_MAX_CHUNKS.text(Vec::new()),
            Text::literal(format!("{held} chunks held, threshold {threshold}")),
        ],
        Refusal::NoChunkStorage => vec![port_key::NO_CHUNK_STORAGE.text(Vec::new())],
        // `CommandAddOfficer.java:51`: one key for "known but not connected", with the
        // name the profile carries.
        Refusal::PlayerOffline { name } => {
            vec![tree_key::PLAYER_NOT_FOUND.text(vec![Text::literal(name.as_str())])]
        }
        // `CommandSetRank.java:70`: `Component.literal("Rank does not exist")`, no key
        // and no name — the port adds the word typed on a second line, because "does
        // not exist" alone leaves nothing to correct.
        Refusal::RankUnknown { name } => vec![
            Text::literal("Rank does not exist"),
            Text::literal(format!("no rank is called {name}")),
        ],
        Refusal::RaidTypeUnknown { name } => {
            vec![key::RAID_TYPE_INVALID.text(vec![Text::literal(name.as_str())])]
        }
        Refusal::RaidTimeUnknown { word } => {
            vec![port_key::RAID_TIME_UNKNOWN.text(vec![Text::literal(word.as_str())])]
        }
        Refusal::NoOwnedColony { .. } => vec![port_key::NO_OWNED_COLONY.text(Vec::new())],
    }
}

// ---------------------------------------------------------------------------
// The answers.
// ---------------------------------------------------------------------------

/// `CommandClaimChunks.java:76-84`: the sentence depends on `add`, and nothing else.
pub fn claim_outcome(add: bool) -> Text {
    if add {
        key::CLAIM_SUCCESS.text(Vec::new())
    } else {
        key::CLAIM_UNCLAIM.text(Vec::new())
    }
}

/// `CommandSetRank.java:79`: `"Set player: " + name + " to rank:" + rank`, the rank
/// **as the player typed it** after the split — not the rank the table found, which
/// is why the port takes the word.
pub fn set_rank_success(name: &str, rank_word: &str) -> Text {
    Text::literal(format!("Set player: {name} to rank:{rank_word}"))
}

/// `CommandChangeOwner.java:57` and `CommandSetAbandoned.java:43`.
pub fn owner_change_success(who: &str, colony: &str) -> Text {
    key::OWNER_CHANGE_SUCCESS.text(vec![Text::literal(who), Text::literal(colony)])
}

/// `CommandCanRaiderSpawn.java:44`: the boolean goes through `%s`, so `true`/`false`.
pub fn raider_events_changed(colony: &str, allowed: bool) -> Text {
    key::CAN_RAIDER_SPAWN_SUCCESS.text(vec![
        Text::literal(colony),
        Text::literal(allowed.to_string()),
    ])
}

/// `CommandSetDeletable.java:34-37`: the id, then the **new** value read back.
pub fn deletable_changed(id: i32, allowed: bool) -> Text {
    key::DELETABLE_SUCCESS.text(vec![
        Text::literal(id.to_string()),
        Text::literal(allowed.to_string()),
    ])
}

/// `CommandRaid.java:187`, sent once per colony the attempt succeeded for.
pub fn raid_now_success(colony: &str) -> Text {
    key::RAID_NOW_SUCCESS.text(vec![Text::literal(colony)])
}

/// `CommandRaid.java:191`: the reason is `RaidSpawnResult`'s name, printed by
/// `String.valueOf` — `manager_03::raid::SpawnResult::name` is the port's spelling.
pub fn raid_now_failure(colony: &str, reason: &str) -> Text {
    key::RAID_NOW_FAILURE.text(vec![Text::literal(colony), Text::literal(reason)])
}

/// `CommandRaid.java:203`, sent once per colony.
pub fn raid_tonight_success(colony: &str) -> Text {
    key::RAID_TONIGHT_SUCCESS.text(vec![Text::literal(colony)])
}

/// `TeleportHelper.java:177`, sent by the caller that moved the player.
pub fn teleport_success(colony: &str) -> Text {
    tree_key::TELEPORT_SUCCESS.text(vec![Text::literal(colony)])
}

/// `CommandColonyChunks.java:56-60`: two lines, and **the yellow is on the values,
/// one node down**. Java builds `Component.literal("ID: ")` and *appends* two more
/// literals, each carrying `withStyle(ChatFormatting.YELLOW)` (`:57`, `:59`) — the
/// labels `ID: `, ` Name: ` and `Loaded chunks:` stay unstyled. The port keeps that
/// component tree, so a caller that walks the text finds the colour on a child and
/// not on the line. The third line of that command is not here: `Ticket types:` reads
/// a field of Minecraft's private distance manager and no port of it exists
/// (`MANQUANT.md` §2).
pub fn chunk_status(id: i32, name: &str, loaded: usize) -> Vec<Text> {
    vec![
        Text::literal("ID: ")
            .append(styled(Text::literal(id.to_string()), "yellow"))
            .append(Text::literal(" Name: "))
            .append(styled(Text::literal(name), "yellow")),
        // `:60`: `Component.literal("Loaded chunks:")` — no lang key, so the literal
        // is what a player reads, and only the count is yellow.
        Text::literal("Loaded chunks:")
            .append(styled(Text::literal(format!(" {loaded}")), "yellow")),
    ]
}

/// What one chunk says, for [`claim_info`]: the three answers
/// `ColonyUtils.getStaticClaims` / `getOwningColony` / `getAllClaimingBuildings` give
/// `CommandShowClaim.java:84-87`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own view of one chunk's claims
pub struct ClaimReport {
    /// The position asked about, which the heading prints (`:76`).
    pub at: [i32; 3],
    /// `ColonyUtils.getOwningColony(chunk)`, or its `NO_COLONY_ID` sentinel — which
    /// the heading prints as-is, because Java does (`:86`).
    pub owning: i32,
    /// The static claims, with the colony's name when the manager still holds it
    /// (`:89-96`).
    pub static_claims: Vec<(i32, Option<String>)>,
    /// The buildings claimed here, with their display name (`:100-105`).
    pub buildings: Vec<(i32, String)>,
    /// A building claim whose colony exists and whose building does not: Java prints
    /// "Unknown pos" (`:110`).
    pub unknown_building: Vec<(i32, [i32; 3])>,
    /// A building claim whose colony is gone: Java prints "Unknown **Pos**", capital
    /// included (`:114`).
    pub unknown_colony: Vec<(i32, [i32; 3])>,
}

/// `CommandShowClaim.java:76-118`, as one component: the heading, the direct claims,
/// then the building claims, each on its own line and **with the newlines Java embeds
/// in the template**.
pub fn claim_info(report: &ClaimReport) -> Text {
    let mut text = styled(
        Text::literal(format!(
            "Claim data of chunk at: {}X {}Z\n",
            report.at[0], report.at[2]
        )),
        "dark_aqua",
    );
    if !report.static_claims.is_empty() {
        text = text.append(styled(
            Text::literal(format!(
                "OwnerID:{} Direct colony claims:\n",
                report.owning
            )),
            "gold",
        ));
        for (id, name) in &report.static_claims {
            // `:89-96`: a colony the manager no longer holds reads "Unkown Colony",
            // typo included.
            let line = match name {
                Some(name) => format!("ID: {id} Name: {name}\n"),
                None => format!("ID: {id} Name: Unkown Colony\n"),
            };
            text = text.append(Text::literal(line));
        }
    }
    if !report.buildings.is_empty()
        || !report.unknown_building.is_empty()
        || !report.unknown_colony.is_empty()
    {
        text = text.append(styled(Text::literal("Building claims:\n"), "gold"));
    }
    for (id, building) in &report.buildings {
        text = text.append(Text::literal(format!("ID: {id} Building: {building}\n")));
    }
    for (id, position) in &report.unknown_building {
        text = text.append(Text::literal(format!(
            "ID: {id} Building: Unknown pos: {}\n",
            block_pos_text(*position)
        )));
    }
    for (id, position) in &report.unknown_colony {
        text = text.append(Text::literal(format!(
            "ID: {id} Building: Unknown Pos: {}\n",
            block_pos_text(*position)
        )));
    }
    text
}

/// `BlockPos.toString()`: Java prints `BlockPos{x=1, y=2, z=3}`, and `claiminfo`
/// interpolates the position with `%s` (`CommandShowClaim.java:100-116`).
pub fn block_pos_text(at: [i32; 3]) -> String {
    format!("BlockPos{{x={}, y={}, z={}}}", at[0], at[1], at[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::text::TextContent;

    /// The translation key of a component, which is what a test should hold.
    fn key_of(text: &Text) -> &str {
        if let TextContent::Translatable { key, .. } = &text.content {
            key
        } else {
            panic!("expected a translatable component, got {:?}", text.content)
        }
    }

    #[test]
    fn every_key_carries_java_own_english_from_the_lang_file() {
        assert_eq!(
            resolve(&key::CLAIM_SUCCESS.text(Vec::new())),
            "Successfully claimed chunks in every direction."
        );
        assert_eq!(
            resolve(&key::CLAIM_UNCLAIM.text(Vec::new())),
            "Successfully unclaimed chunks in every direction."
        );
        assert_eq!(
            key_of(&key::RAID_TYPE_INVALID.text(vec![Text::literal("dragon")])),
            "com.minecolonies.command.raid.colony_type.invalid"
        );
        assert_eq!(
            resolve(&key::RAID_TYPE_INVALID.text(vec![Text::literal("dragon")])),
            "Invalid raid event type dragon"
        );
        assert_eq!(
            resolve(&key::CAN_RAIDER_SPAWN_SUCCESS.text(vec![
                Text::literal("Bridgewater"),
                Text::literal("false")
            ])),
            "Colony Bridgewater can spawn raiders: false"
        );
        assert_eq!(
            resolve(&key::OWNER_CHANGE_SUCCESS.text(vec![
                Text::literal("[abandoned]"),
                Text::literal("Bridgewater")
            ])),
            "Set [abandoned] as owner of colony Bridgewater"
        );
    }

    #[test]
    fn the_two_refusals_java_words_keep_java_sentence() {
        // `CommandAddOfficer.java:51`.
        let lines = refusal(&Refusal::PlayerOffline {
            name: "Bo".to_owned(),
        });
        assert_eq!(lines.len(), 1);
        assert_eq!(key_of(&lines[0]), "com.minecolonies.command.playernotfound");
        assert_eq!(resolve(&lines[0]), "Player Bo could not be found.");
        // `IMCOPCommand.java:32`.
        let lines = refusal(&Refusal::NotOperator);
        assert_eq!(key_of(&lines[0]), "com.minecolonies.command.notop");
        assert_eq!(resolve(&lines[0]), "Must be OP to use this command.");
    }

    #[test]
    fn a_bad_rank_keeps_java_literal_and_adds_the_word_typed() {
        let lines = refusal(&Refusal::RankUnknown {
            name: "Algebra".to_owned(),
        });
        assert_eq!(resolve(&lines[0]), "Rank does not exist");
        assert_eq!(resolve(&lines[1]), "no rank is called Algebra");
    }

    #[test]
    fn the_usage_line_lists_the_twenty_two_words_once_each() {
        let text = resolve(&usage());
        assert!(text.starts_with("Usage: /minecolonies colony "), "{text}");
        // Split on the separators the line uses, so `claim` inside `claiminfo` is not
        // counted as `claim`.
        let words: Vec<&str> = text
            .trim_start_matches("Usage: /minecolonies colony ")
            .split(" (then")
            .next()
            .unwrap_or_default()
            .split(", ")
            .collect();
        for kind in Subcommand::ALL {
            assert_eq!(
                words.iter().filter(|word| **word == kind.name()).count(),
                1,
                "{} must appear exactly once in {text}",
                kind.name()
            );
        }
        assert_eq!(words.len(), 22);
    }

    #[test]
    fn a_missing_subcommand_names_this_trees_words_not_the_others() {
        // The colony tree's own line says "/colony info, list, here, tp, …", which is
        // a different tree: the port must not hand it out here.
        let lines = refusal(&Refusal::Tree(
            crate::commands::Refusal::MissingSubcommand,
        ));
        let text = resolve(&lines[0]);
        assert!(text.contains("/minecolonies colony"), "{text}");
        assert!(!text.contains("/colony info"), "{text}");
        assert!(!text.contains("rename"), "{text}");
    }

    #[test]
    fn an_unknown_word_is_named_and_then_the_list_follows() {
        let lines = refusal(&Refusal::Tree(
            crate::commands::Refusal::UnknownSubcommand {
                word: "clai".to_owned(),
            },
        ));
        assert_eq!(lines.len(), 2);
        assert_eq!(resolve(&lines[0]), "Unknown colony subcommand: clai");
        assert!(resolve(&lines[1]).starts_with("Usage:"));
    }

    #[test]
    fn the_claim_answer_is_the_one_java_sends_for_add_and_for_remove() {
        assert_eq!(
            resolve(&claim_outcome(true)),
            "Successfully claimed chunks in every direction."
        );
        assert_eq!(
            resolve(&claim_outcome(false)),
            "Successfully unclaimed chunks in every direction."
        );
    }

    #[test]
    fn a_claim_refusal_keeps_javas_sentence_and_adds_the_two_numbers() {
        let lines = refusal(&Refusal::ClaimTooLarge {
            id: 7,
            range: 11,
            max: 5,
        });
        assert_eq!(
            key_of(&lines[0]),
            "com.minecolonies.command.claim.toolarge"
        );
        assert_eq!(resolve(&lines[1]), "range 11 is above maxColonySize 5");

        let lines = refusal(&Refusal::ClaimMaxChunks {
            held: 5001,
            threshold: 5000,
        });
        assert_eq!(
            key_of(&lines[0]),
            "com.minecolonies.command.claim.maxchunks"
        );
        assert_eq!(resolve(&lines[1]), "5001 chunks held, threshold 5000");
    }

    #[test]
    fn setrank_echoes_the_word_typed_and_keeps_javas_missing_space() {
        // `CommandSetRank.java:79` — "to rank:" and no space after the colon.
        assert_eq!(
            resolve(&set_rank_success("Bo", "Officer")),
            "Set player: Bo to rank:Officer"
        );
    }

    #[test]
    fn chunk_status_prints_two_lines_because_the_third_reads_a_private_field() {
        let lines = chunk_status(7, "Bridgewater", 9);
        assert_eq!(lines.len(), 2);
        assert_eq!(resolve(&lines[0]), "ID: 7 Name: Bridgewater");
        assert_eq!(resolve(&lines[1]), "Loaded chunks: 9");

        // `CommandColonyChunks.java:56-60`: the **values** carry YELLOW, not the line —
        // `Component.literal(…).withStyle(YELLOW)` is a child of the literal that opens
        // it, so the parent stays unstyled and the colour is one node down.
        assert_eq!(lines[0].children.len(), 3, "the id, ` Name: `, and the name");
        assert_eq!(
            lines[0].children[0].style.color.as_deref(),
            Some("yellow"),
            "`:57` colours the id"
        );
        assert_eq!(
            lines[0].children[1].style.color, None,
            "` Name: ` is a plain literal"
        );
        assert_eq!(
            lines[0].children[2].style.color.as_deref(),
            Some("yellow"),
            "`:59` colours the name"
        );
        assert_eq!(lines[1].style.color, None, "the label is not coloured");
        assert_eq!(
            lines[1].children[0].style.color.as_deref(),
            Some("yellow"),
            "`:60` colours the chunk count"
        );
    }

    #[test]
    fn claiminfo_keeps_the_typo_and_javas_block_pos_spelling() {
        let text = claim_info(&ClaimReport {
            at: [1, 64, -3],
            owning: 0,
            static_claims: vec![(7, Some("Bridgewater".to_owned())), (9, None)],
            buildings: vec![(7, "minecolonies:townhall".to_owned())],
            unknown_building: vec![(7, [3, 64, 3])],
            unknown_colony: vec![(8, [2, 64, 3])],
        });
        let rendered = resolve(&text);
        assert!(
            rendered.starts_with("Claim data of chunk at: 1X -3Z\n"),
            "{rendered}"
        );
        assert!(
            rendered.contains("OwnerID:0 Direct colony claims:\n"),
            "{rendered}"
        );
        assert!(rendered.contains("ID: 7 Name: Bridgewater\n"), "{rendered}");
        assert!(
            rendered.contains("ID: 9 Name: Unkown Colony\n"),
            "Java's typo, CommandShowClaim.java:91: {rendered}"
        );
        assert!(rendered.contains("Building claims:\n"), "{rendered}");
        assert!(
            rendered.contains("ID: 7 Building: Unknown pos: BlockPos{x=3, y=64, z=3}\n"),
            "{rendered}"
        );
        assert!(
            rendered.contains("ID: 8 Building: Unknown Pos: BlockPos{x=2, y=64, z=3}\n"),
            "the colony-less branch capitalises Pos, CommandShowClaim.java:114: {rendered}"
        );
    }

    #[test]
    fn an_unclaimed_chunk_prints_the_heading_and_nothing_else() {
        let text = claim_info(&ClaimReport {
            at: [16, 64, 32],
            owning: 0,
            ..ClaimReport::default()
        });
        assert_eq!(resolve(&text), "Claim data of chunk at: 16X 32Z\n");
    }

    #[test]
    fn a_position_reads_as_javas_blockpos_tostring() {
        assert_eq!(block_pos_text([1, 2, 3]), "BlockPos{x=1, y=2, z=3}");
        assert_eq!(block_pos_text([-1, 0, 7]), "BlockPos{x=-1, y=0, z=7}");
    }
}
