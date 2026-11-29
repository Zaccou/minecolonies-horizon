//! The click on a hut: what it tells the player, and where the menu comes from.
//!
//! **The menu is not opened here, and that is deliberate.** The hut's template
//! is `minecraft:crafting_table`, whose class is in the closed list
//! `BlockBehaviour.useWithoutItem` opens a menu for
//! (`crates/horizon-world/src/level/interact.rs:441-466`); the level event it
//! emits reaches `open_mod_menu`
//! (`crates/horizon-client/src/game.rs:3643`, `:3954`), which sizes the block
//! entity's slots and sets the container
//! (`crates/horizon-client/src/game/native_hooks/shared.rs:2916-2930`). Every
//! click that answered `Success` from this hook would skip that path and open
//! nothing: a cancelled `right_click_block` ends the click instead of the
//! block's use (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:5-20`).
//!
//! What this hook adds is the read side: the click says what the hut holds, so a
//! player who placed one can see the compound is there without a command, and
//! the port proves on the server that `block_entity` + `_data` answer.
//!
//! **A hut that belongs to a colony says what the colony is.** The click reads
//! the hut's link, follows it to the main building, and appends the lines
//! `/colony info` answers with (`crate::commands::reply`) to the status line —
//! one action-bar message, because that is the one text channel a right click
//! has (`PlayerRef::action_bar`). A hut with no link shows the status line alone,
//! with no extra host call.

use crate::{hut, wiring};
use mod_api::{Flow, HostSide, RightClickBlockEvent, Text};

/// The line a click on a hut shows, from `assets/minecolonies/lang/`.
pub const STATUS_KEY: &str = "block.minecolonies.blockhutbuilder.status";

/// `right_click_block`: fires on the clicking client and on the server
/// (`crates/horizon-mod-vocab/src/hooks/right_click_block.rs:7-8`). The read and
/// the message are server-side; the client half answers `Continue` so its
/// prediction stays free to send the click on.
pub fn right_click_block(host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    // One read: `wire_click` recognises the block, reads the compound, follows the
    // hut's link to its colony and decides what the click would do. This line uses
    // that read instead of making a second one (`src/wire_click/MANQUANT.md` §1) —
    // except on `Click::Unlisted`, which carries the colony's id without its
    // record and so follows the link a second time, as the comment below says.
    // What it cannot do yet is open the screen: that needs a menu a mod can
    // register, which the pinned SDK does not offer (S3 of `API_MANQUANT.md`).
    let clicked = crate::wire_click::open(HostSide::Server(&mut *host), event);
    let Some(hut_click) = clicked.hut() else {
        // DIAGNOSTIC TEMPORAIRE : le clic n'a pas donne de hutte, et la raison est
        // le seul fait qui distingue « hook jamais appele » de « hook appele et
        // refuse ». A retirer quand la chaine est prouvee.
        if let Some(player) = host.players().acting_player() {
            let text: String = format!("port click: {clicked:?}").chars().take(180).collect();
            let _ = player.action_bar(&mut *host, Text::literal(text));
        }
        return Flow::Continue;
    };
    let state = &hut_click.state;
    let status = Text::translate(
        STATUS_KEY,
        vec![
            Text::literal(state.level.to_string()),
            Text::literal(format!("{}/{}", state.hired, hut::capacity(state.level))),
        ],
    );
    // The colony's summary replaces no line: it is appended to the status the hut
    // already answered, so a broken link still reads as a hut with a level.
    //
    // Only two answers carry a colony's summary. `Click::Open` already has it.
    // `Click::Unlisted` is the other one: `opened()` is `None` there because the
    // colony's record does not list the clicked building. Java's hut reads its
    // colony from the id its block entity stores
    // (`TileEntityColonyBuilding.java:150-168`), not from the colony's building
    // list, so the summary follows that link — the second read this file makes.
    // Every other non-`Open` answer keeps the status line alone: `NoColony` and
    // `ColonyGone` have no colony to summarise, and `Refused` is a refusal, which
    // Java answers with a denial, not with the colony's info
    // (`AbstractColonyBlock.java:222-226`).
    let line = match &clicked {
        crate::wire_click::Click::Open(open) => wiring::summary(status, &open.colony),
        crate::wire_click::Click::Unlisted { .. } => {
            let linked = host
                .players()
                .acting_player()
                .and_then(|player| player.level(&*host))
                .and_then(|level| wiring::colony_of(&*host, level, &hut_click.state));
            match linked {
                Some((colony, _)) => wiring::summary(status, &colony),
                None => status,
            }
        }
        _ => status,
    };
    if let Some(player) = host.players().acting_player() {
        let _ = player.action_bar(&mut *host, line);
    }
    Flow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Colony;
    use crate::commands::reply;
    use crate::harness::{Call, Scenario};
    use crate::wiring::KEY_RECORD;
    use mod_api::text::TextContent;
    use mod_api::{Compound, Tag};

    const OWNER: u128 = 7;
    const COLONY: i32 = 7;
    const HUT: [i32; 3] = [4, 64, -2];
    const MAIN: [i32; 3] = [10, 64, 10];

    #[test]
    fn a_linked_hut_shows_the_colony_summary_after_the_status_line() {
        let mut world = Scenario::place(HUT, "north").with_player(OWNER);
        let colony = Colony::new(COLONY, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        world.host.level.put_block(MAIN, hut::BLOCK_ID, None);
        world.host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]),
        );
        assert!(world
            .host
            .level
            .merge_at(HUT, hut::with_colony(COLONY, MAIN)));

        assert_eq!(world.click(), Flow::Continue, "the engine's menu still opens");
        let Some(Call::ActionBar(shown)) = world.host.calls().pop() else {
            panic!("the click said nothing");
        };
        let TextContent::Translatable { key, arguments, .. } = &shown.content else {
            panic!("the status line is not a translation: {shown:?}");
        };
        assert_eq!(key.as_str(), STATUS_KEY, "the status line stays the root");
        assert_eq!(arguments.len(), 2, "level, then hired/capacity");

        let joined: String = shown.children.iter().map(reply::plain).collect();
        assert!(
            joined.contains("ID: 7 Name: Bridgewater"),
            "the colony's own header: {joined}"
        );
        assert!(joined.contains("Citizens: 0"), "{joined}");
        assert!(
            joined.contains(&format!(
                "Coordinates: x={} y={} z={}",
                MAIN[0], MAIN[1], MAIN[2]
            )),
            "{joined}"
        );
    }

    #[test]
    fn a_hut_that_names_a_colony_that_is_gone_still_answers_its_status() {
        let mut world = Scenario::place(HUT, "north").with_player(OWNER);
        assert!(world
            .host
            .level
            .merge_at(HUT, hut::with_colony(COLONY, MAIN)));

        assert_eq!(world.click(), Flow::Continue);
        let Some(Call::ActionBar(shown)) = world.host.calls().pop() else {
            panic!("the click said nothing");
        };
        assert!(
            shown.children.is_empty(),
            "a link that leads nowhere adds no summary"
        );
    }

    #[test]
    fn a_refused_hut_keeps_the_status_line_and_no_colony_summary() {
        let stranger = 9;
        let mut world = Scenario::place(HUT, "north").with_player(stranger);
        let mut colony = Colony::new(COLONY, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony
            .buildings
            .push(crate::colony::Building::new("minecolonies:builder", HUT, 1));
        world.host.level.put_block(MAIN, hut::BLOCK_ID, None);
        world.host.level.put_data(
            MAIN,
            Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]),
        );
        assert!(world
            .host
            .level
            .merge_at(HUT, hut::with_colony(COLONY, MAIN)));

        assert_eq!(world.click(), Flow::Continue);
        let Some(Call::ActionBar(shown)) = world.host.calls().pop() else {
            panic!("the click said nothing");
        };
        assert!(
            shown.children.is_empty(),
            "a refusal answers the status line alone (`AbstractColonyBlock.java:222-226`)"
        );
    }
}
