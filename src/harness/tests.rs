//! The harness on the port's own code: the hut, the command, and the fake's rules.

use mod_api::prelude::{BlockEntitiesBackendMut, LevelsBackendMut, ServicesServerHost};
use mod_api::text::TextContent;
use mod_api::{BlockEntityError, Compound, DimensionKey, Flow, LevelRef, SpawnReason, Tag, Text,
    WorldEpoch};

use super::*;
use crate::colony::Colony;
use crate::wiring::KEY_RECORD;
use crate::{citizen, hire, hut, menu};

/// Where the hut stands, in every test.
const HUT: [i32; 3] = [4, 64, -2];

/// The key and the arguments of a line the port showed, as plain text.
fn line(text: &Text) -> (&str, Vec<String>) {
    let TextContent::Translatable { key, arguments, .. } = &text.content else {
        panic!("not a translation: {text:?}");
    };
    let plain = arguments
        .iter()
        .map(|argument| match &argument.content {
            TextContent::Literal(value) => value.clone(),
            other => format!("{other:?}"),
        })
        .collect();
    (key.as_str(), plain)
}

#[test]
fn the_placed_hut_writes_its_compound_and_the_click_reads_it_back() {
    let mut world = Scenario::place(HUT, "east").with_player(7);

    // The Part's answer is what the block entity now holds: five keys written by the
    // port (`hut::initial_data`), not values the reader's defaults would give.
    let data = world.data();
    assert_eq!(data.len(), 5, "style, mirror, blueprint, level, hired");
    assert_eq!(
        data.get(&hut::KEY_STYLE.into()),
        Some(&Tag::String(hut::STYLE_DEFAULT.into()))
    );
    assert_eq!(
        data.get(&hut::KEY_LEVEL.into()),
        Some(&Tag::Int(hut::LEVEL_MIN))
    );

    // A level written by hand, as `/data merge block` does, so the click has
    // something to read that the defaults would not give.
    assert!(world
        .host
        .level
        .merge_at(HUT, Compound::from([(hut::KEY_LEVEL.into(), Tag::Int(3))])));

    assert_eq!(world.click(), Flow::Continue);
    // The click now reads through `wire_click` (`src/wire_click/MANQUANT.md` §1):
    // it finds the block by trying the port's 86 names (eight before the hut), then
    // reads the block entity and its compound once, then shows the line. One read,
    // and the same one a screen would use.
    let expected = [
        "acting_player", "player_level", "level_block",
        "block_key", "block_key", "block_key", "block_key",
        "block_key", "block_key", "block_key", "block_key",
        "block_entity", "block_entity_data", "acting_player", "action_bar",
    ];
    assert_eq!(
        world.host.tags(),
        expected,
        "the click reads through `wire_click`, then shows the line"
    );

    let shown = match world.host.calls().pop() {
        Some(Call::ActionBar(text)) => text,
        other => panic!("the click said nothing: {other:?}"),
    };
    assert_eq!(
        line(&shown),
        (menu::STATUS_KEY, vec!["3".to_owned(), "0/3".to_owned()]),
        "level, then hired/capacity"
    );

    // The dimension is the fake level's, and the host answers it.
    assert_eq!(world.host.level.dimension(), "minecraft:overworld");
    assert_eq!(world.host.levels().list_levels(), vec![world.host.level.level()]);
}

#[test]
fn the_hire_spawns_a_citizen_walks_it_and_merges_the_count_back() {
    let mut world = Scenario::place(HUT, "north").with_player(7);

    // The command tree first: the usage is the one the port declares.
    let commands = world.register();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].usage, hire::USAGE);

    assert_eq!(world.hire(), Flow::Cancel, "the port answered the command");
    assert_eq!(
        world.host.tags(),
        [
            "acting_player", "player_level", "block_key", "level_block", "block_entity",
            "block_entity_data", "level_block_property", "spawn_mob",
            // `spawn_mob` fires `entity_join_level` inside the spawn
            // (`crates/horizon-mod-vocab/src/host/levels.rs:793-816`): the citizen is
            // disarmed and named before the hire orders its walk.
            "entity", "mob", "mob_goals", "remove_goal", "remove_goal", "remove_goal",
            "remove_goal", "set_persistence_required", "set_custom_name",
            "mob", "move_to", "block_entity_merge_data", "feedback",
        ]
    );

    let (mut spawned, mut walked, mut merged) = (None, None, None);
    for call in world.host.calls() {
        match call {
            Call::Spawn { kind, at } => spawned = Some((kind, at)),
            Call::MoveTo { at, speed } => walked = Some((at, speed)),
            Call::Merge { data, .. } => merged = Some(data),
            _ => {}
        }
    }

    let (kind, at) = spawned.expect("a mob was spawned");
    assert_eq!(kind, citizen::KIND);
    assert_eq!(at, hut::spawn_at(HUT, "north"), "one block in front, centred");
    assert_eq!(
        walked,
        Some((hut::walk_to(HUT, "north"), citizen::SPEED)),
        "four blocks out, at the citizen's own speed"
    );

    // The merge payload carries one key, so the rest of the compound survives — and
    // the count in the level is the one the hire worked out.
    let merged = merged.expect("the hire wrote the count back");
    assert_eq!(merged.len(), 1, "merged, not replaced");
    assert_eq!(merged.get(&hut::KEY_HIRED.into()), Some(&Tag::Int(1)));
    let state = world.state();
    assert_eq!(state.hired, 1);
    assert_eq!(state.style, hut::STYLE_DEFAULT, "the other keys are untouched");

    // The citizen itself: no goal left, persistent, and named.
    let mob = world.host.level.mob(1).expect("the citizen is in the level");
    assert!(mob.goals.is_empty(), "every goal kind was removed");
    assert!(mob.persistent);
    assert_eq!(
        mob.name.as_ref().map(line).map(|(key, _)| key.to_owned()),
        Some(citizen::NAME_KEY.to_owned())
    );

    // And the player was told how many the hut holds.
    let told = world
        .host
        .calls()
        .into_iter()
        .find_map(|call| match call {
            Call::Feedback(text) => Some(text),
            _ => None,
        })
        .expect("the command answered");
    assert_eq!(line(&told), (hire::STATUS_KEY, vec!["1".to_owned()]));
}

/// Steps 6–7 of `SCENARIO.md`, on the fake host: hire through a hut linked to
/// the town hall, then play the citizen's tick 200 times. The trace this test
/// prints under `--nocapture` is the run the ticket asks to join.
#[test]
fn two_hundred_ticks_after_hire_keep_the_citizen_in_the_town_hall_record() {
    const MAIN: [i32; 3] = [10, 64, 10];
    const COLONY: i32 = 7;
    let mut world = Scenario::place(HUT, "north").with_player(7);
    // The town hall at `MAIN` holds the colony record the hire appends to,
    // written where `wiring` reads it, as in `hire`'s own linked tests.
    let colony = Colony::new(COLONY, "Bridgewater", "minecraft:overworld", MAIN, 7);
    world.host.level.put_block(MAIN, hut::BLOCK_ID, None);
    world.host.level.put_data(
        MAIN,
        Compound::from([(KEY_RECORD.into(), Tag::Compound(colony.to_compound()))]),
    );
    assert!(world.host.level.merge_at(HUT, hut::with_colony(COLONY, MAIN)));

    assert_eq!(world.hire(), Flow::Cancel);
    let record = |world: &Scenario| -> Colony {
        let data = world.host.level.data_at(MAIN).expect("the record stands there");
        let Some(Tag::Compound(inner)) = data.get(&KEY_RECORD.into()) else {
            panic!("no record under {KEY_RECORD}");
        };
        Colony::from_compound(inner)
    };
    assert!(
        record(&world).citizens.iter().any(|c| c.entity == Some(1)),
        "the hire recorded citizen entity 1 in the town hall"
    );

    let before = world.host.calls().len();
    world.tick_citizen(200);
    let tick_calls = &world.host.calls()[before..];
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for call in tick_calls {
        *counts.entry(call.tag()).or_default() += 1;
    }
    let first: Vec<&str> = tick_calls.iter().take(12).map(Call::tag).collect();
    eprintln!(
        "TICK200 total={} first12={:?} counts={:?}",
        tick_calls.len(),
        first,
        counts
    );

    // 1. Still there: the mob stands in the level and the town-hall record
    // still lists it after the loop — the tick did not lose it.
    assert!(world.host.level.mob(1).is_some(), "citizen still exists");
    assert!(
        record(&world).citizens.iter().any(|c| c.entity == Some(1)),
        "citizen still in the town-hall record after 200 ticks"
    );
    // 2. The tick worked: it read the citizen's block position (and the
    // level's hour and weather) on the host, once per tick.
    assert!(
        tick_calls.iter().any(|c| matches!(
            c,
            Call::BlockPosition(_) | Call::Block(_) | Call::MoveTo { .. } | Call::Property { .. }
        )),
        "tick asked a host primitive"
    );
    assert_eq!(
        counts.get("entity_block_position"),
        Some(&200),
        "one position read per tick"
    );
    // 3. No error line reached the player during the loop: the fake records
    // every `feedback`/`action_bar` the port sends, and a refusal or a
    // failure shown to the player would be one of them.
    assert!(
        !tick_calls
            .iter()
            .any(|c| matches!(c, Call::Feedback(_) | Call::ActionBar(_))),
        "no error entry logged during the loop"
    );
}

#[test]
fn a_handle_this_world_never_minted_is_stale_and_a_spawn_elsewhere_is_refused() {
    let mut world = Scenario::place(HUT, "north");
    // Another open of the same level: a different handle, so a different world.
    let elsewhere = LevelRef::with_generation(WorldEpoch::new(EPOCH), DimensionKey::OVERWORLD, 1);
    let handle = mod_api::__private::game::block_entity_ref(elsewhere, HUT, 0);

    assert_eq!(
        world.host.block_entity_merge_data(handle, hut::with_hired(1)),
        Err(BlockEntityError::Stale),
        "a merge never lands in another world's block entity"
    );
    assert!(world.host.level.data_at(HUT).is_some(), "the hut is still there");
    assert_eq!(world.state().hired, 0);

    assert_eq!(
        world
            .host
            .level_spawn_mob(elsewhere, citizen::KIND, [0.0, 64.0, 0.0], SpawnReason::Command),
        None
    );
    assert!(
        world.host.level.mob(1).is_none(),
        "nothing spawned in a level this host does not have"
    );
}
