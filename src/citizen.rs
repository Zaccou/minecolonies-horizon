//! The citizen: a `minecolonies:citizen` entity is a `minecraft:wandering_trader`
//! wearing this mod's type, and the moment it joins a level it stops being one.
//!
//! Removing the goals is the whole trick: `NoAI` would freeze it and the
//! `aiStep` pause skips its navigation too, so the only switch left is
//! `removeGoal`, one kind at a time
//! (`crates/horizon-mod-vocab/src/host/mobs.rs:278-287`, `:402-412`). The list
//! is read from the mob instead of written here, so a template whose goals
//! change does not break the port.
//!
//! The goals the citizen's own part registered are the exception: they read as
//! their Java class name (`TableGoal::name`, `src/goal_selector/part.rs:66-68`),
//! where a vanilla goal reads as its kind id, and [`goal_ids`] keeps them — the
//! part runs when the mob is built, before this join, so removing them would
//! erase its work every time a citizen enters a level.

use mod_api::{EntityJoinLevelEvent, Flow, MobGoalEntry, ServerHost, Text};

use crate::goal_selector::{Lane, citizen_goals};

/// The citizen's entity type, declared by `data/minecolonies/horizon/entity_type/citizen.json`.
pub const KIND: &str = "minecolonies:citizen";
/// `PathNavigation` speed modifier for the one walk a hire orders: the
/// wandering trader's own movement speed is 0.25 blocks/tick, and 0.6 reads as
/// an ordinary villager's walk, not a sprint.
pub const SPEED: f64 = 0.6;
/// The name a citizen wears, from `assets/minecolonies/lang/`.
pub const NAME_KEY: &str = "entity.minecolonies.citizen";

/// `EntityJoinLevelEvent`: this fires for **every** entity that joins a level
/// (items, orbs, mobs, boats, projectiles, frames...), so the kind is checked
/// before anything else is asked of the host
/// (`crates/horizon-mod-vocab/src/hooks/entity_join_level.rs:27-30`).
pub fn join(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    if event.kind != KIND {
        return Flow::Continue;
    }
    let Some(entity) = host.entity(event.entity) else {
        return Flow::Continue;
    };
    let Some(mob) = host.mob(entity) else {
        return Flow::Continue;
    };
    if let Some(goals) = mob.goals(&*host) {
        for id in goal_ids(&goals) {
            mob.remove_goal(&mut *host, id);
        }
    }
    mob.set_persistence_required(&mut *host);
    let _ = entity.set_custom_name(&mut *host, Some(Text::translate(NAME_KEY, Vec::new())));
    Flow::Continue
}

/// The goal kinds to remove, each once, in the order the selector lists them.
///
/// Vanilla registers the same goal kind at two priorities for some species, and
/// `remove_goal` is `removeAllGoals(<kind>)`: asking twice is wasted work on a
/// mob that has just entered the level. A goal the port's parts registered keeps
/// its place: its id is its Java class name, not a vanilla kind id.
pub fn goal_ids(goals: &[MobGoalEntry]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for goal in goals {
        if is_port_goal(goal.id) || out.contains(&goal.id) {
            continue;
        }
        out.push(goal.id);
    }
    out
}

/// Whether `id` names a goal [`CitizenPart`](crate::goal_selector::CitizenPart)
/// registered: the citizen table's own Java classes. Read from the table so a
/// row's rename moves both sides at once.
fn is_port_goal(id: &str) -> bool {
    [Lane::Goals, Lane::Targets]
        .into_iter()
        .flat_map(citizen_goals)
        .any(|(_, kind)| kind.java_class() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::goal_selector::{CITIZEN_ENTITY, CitizenPart};
    use crate::harness::FakeHost;
    use mod_api::{EntityPart, Goal, GoalRegistrar, GoalRegistrarBackend};

    /// A wandering trader's four kinds: what a citizen joins the level with,
    /// before its part adds its own (`src/harness/host.rs:37-42`).
    const TRADER_GOALS: [(i32, &str); 4] = [
        (0, "float"),
        (1, "panic"),
        (5, "stroll"),
        (6, "look_at_player"),
    ];

    /// A `GoalRegistrar` that only remembers what the part hands it.
    #[derive(Default)]
    struct Recorder {
        goals: Vec<(i32, &'static str)>,
        targets: Vec<(i32, &'static str)>,
    }

    impl GoalRegistrarBackend for Recorder {
        fn add_goal(&mut self, priority: i32, goal: Box<dyn Goal>) {
            self.goals.push((priority, goal.name()));
        }

        fn add_target_goal(&mut self, priority: i32, goal: Box<dyn Goal>) {
            self.targets.push((priority, goal.name()));
        }

        fn mob_id(&self) -> &str {
            CITIZEN_ENTITY
        }
    }

    /// The part registered on `minecolonies:citizen`, with what it handed the
    /// mob at construction.
    fn part_goals() -> Recorder {
        let mut recorder = Recorder::default();
        let mut registrar = GoalRegistrar::new(&mut recorder);
        CitizenPart.register_goals(&mut registrar);
        recorder
    }

    /// A `minecolonies:citizen` of the fake level, spawned with `goals`, then
    /// taken through `join`; the ids left on its selector.
    fn join_goals(goals: Vec<MobGoalEntry>) -> Vec<&'static str> {
        let mut host = FakeHost::new();
        let entity = 1;
        host.level.spawn(entity, KIND, goals);
        let mut event = EntityJoinLevelEvent {
            dimension: "minecraft:overworld",
            entity,
            kind: KIND,
            pos: [0.5, 64.0, 0.5],
            loaded_from_disk: false,
            cancelled: false,
        };
        assert_eq!(join(&mut host, &mut event), Flow::Continue);
        host.level
            .mob(entity)
            .expect("the citizen is in the level")
            .goals
            .iter()
            .map(|goal| goal.id)
            .collect()
    }

    /// The part's goals are in `mob.goals()` under their Java class name, as
    /// `TableGoal::name` renders them (`src/goal_selector/part.rs:66-68`), and
    /// the join leaves every one of them in place.
    #[test]
    fn the_join_keeps_the_five_goals_the_citizen_part_registered() {
        let part = part_goals();
        assert!(part.targets.is_empty(), "the table has no target goal");
        assert_eq!(part.goals.len(), 5, "the five rows of `CITIZEN`");
        let mut goals: Vec<MobGoalEntry> = TRADER_GOALS
            .iter()
            .map(|(priority, id)| MobGoalEntry {
                priority: *priority,
                id,
                running: false,
            })
            .collect();
        goals.extend(part.goals.iter().map(|(priority, name)| MobGoalEntry {
            priority: *priority,
            id: name,
            running: false,
        }));

        let kept = join_goals(goals);
        let expected: Vec<&str> = part.goals.iter().map(|(_, name)| *name).collect();
        assert_eq!(
            kept, expected,
            "the part registers at construction and the join must not undo it"
        );
    }

    /// The file's original role is intact: every vanilla kind goes, in the order
    /// the selector listed it.
    #[test]
    fn the_join_still_removes_the_vanilla_trader_goals() {
        assert_eq!(join_goals(Vec::new()), Vec::<&str>::new());
        let goals = TRADER_GOALS
            .iter()
            .map(|(priority, id)| MobGoalEntry {
                priority: *priority,
                id,
                running: false,
            })
            .collect();
        assert!(join_goals(goals).is_empty());
    }
}
