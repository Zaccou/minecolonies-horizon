//! Le parchemin de surlignage : `scroll_highlight`.
//!
//! Référence Java : `ItemScrollHighlight.java` (110 lignes). Il ne s'utilise pas en le
//! tenant : c'est un **clic droit en s'accroupissant sur une hutte** (`:198-238`), et il
//! allume les ouvriers du bâtiment.
//!
//! | Ce qui est décidé | Valeur | Java |
//! | --- | --- | --- |
//! | geste | clic droit, accroupi, sur un `TileEntityColonyBuilding` | `:201-206` |
//! | échec | 1 sur 10 | `:211` |
//! | échec : le joueur | `GLOWING`, 300 s | `:217` |
//! | réussite : chaque ouvrier | `GLOWING` **et** `MOVEMENT_SPEED`, 120 s | `:229-230` |
//! | son d'échec | `ENDER_CHEST_OPEN`, 0.3 | `:218` |
//! | son de réussite | `PLAYER_LEVELUP`, 0.3 | `:234` |
//!
//! **Les ouvriers sont ceux du bâtiment, pas ceux de la colonie.** Java lit
//! `building.getColony().getServerBuildingManager().getBuilding(pos).getAllAssignedCitizen()`
//! (`:223`) et n'allume que ceux qui ont une entité (`:227`) — un citoyen assigné mais
//! pas encore apparu ne s'allume pas, et ce n'est pas une erreur.
//!
//! **Un clic sur autre chose est avalé sans rien dire.** Si le bloc cliqué n'a pas de
//! `TileEntityColonyBuilding`, Java saute le bloc et rend `InteractionResult.SUCCESS`
//! (`:237`) : le clic ne va pas plus loin, le parchemin n'est pas consommé, et le joueur
//! n'apprend rien. Le port le nomme [`Answer::NotAColonyBuilding`] au lieu de rendre un
//! `SUCCESS` muet.
//!
//! **Deux défauts mesurés, et ce que le port en fait.**
//!
//! 1. **Java consomme le parchemin avant de pouvoir planter.** `ctx.getItemInHand()
//!    .shrink(1)` est à `:209`, et `getBuilding(ctx.getClickedPos())` peut rendre `null`
//!    à `:223` — un block entity de colonie dont la colonie n'a pas de bâtiment à cette
//!    position (hutte posée, colonie pas encore enregistrée, colonie déchargée) : c'est
//!    une `NullPointerException` au milieu de l'usage, après la consommation. Le port
//!    répond [`Answer::UnknownBuilding`] **sans consommer**.
//! 2. **Un échec n'allume que le joueur, pas les ouvriers.** C'est voulu par le code
//!    (`:217` : `ctx.getPlayer().addEffect(...)` une seule fois) et surprenant pour qui
//!    lit le nom de l'item : un parchemin « de surlignage » qui rate ne surligne rien de
//!    ce qu'on visait. Le port le reproduit et le dit.

use crate::base::Pos;
use crate::colony::Colony;

use super::{Audience, Effect, Granted, Played, Sound, TICKS_SECOND, failure_line, misfires};

/// `ctx.getLevel().random.nextInt(10) == 0` (`:211`): one use in ten fails.
pub const FAILURE_ONE_IN: u32 = 10;

/// `new MobEffectInstance(MobEffects.GLOWING, TICKS_SECOND * 300)` (`:217`): five
/// minutes on the player when the scroll fails.
pub const PLAYER_GLOW_TICKS: i32 = 300 * TICKS_SECOND;

/// `TICKS_SECOND * 120` (`:229`): two minutes of glowing on each worker.
pub const WORKER_GLOW_TICKS: i32 = 120 * TICKS_SECOND;

/// `TICKS_SECOND * 120` (`:230`): the same two minutes of speed. Java gives the two
/// effects the same length from two literal expressions; the port keeps two constants
/// because they can drift.
pub const WORKER_SPEED_TICKS: i32 = 120 * TICKS_SECOND;

/// `SoundUtils.playSoundForPlayer(player, ENDER_CHEST_OPEN, 0.3f, 1.0f)` (`:218`).
pub const SOUND_FAIL_VOLUME: f32 = 0.3;

/// `SoundUtils.playSoundForPlayer(player, PLAYER_LEVELUP, 0.3f, 1.0f)` (`:234`).
pub const SOUND_OK_VOLUME: f32 = 0.3;

/// The pitch both calls pass, `1.0f`.
pub const SOUND_PITCH: f32 = 1.0;

/// One assigned worker, as the building answers `getAllAssignedCitizen()` (`:223`).
///
/// `has_entity` is Java's `citizenData.getEntity().isPresent()` (`:227`): an assigned
/// citizen with no entity in the world is skipped, not an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assigned {
    pub citizen: i32,
    pub has_entity: bool,
}

/// What one shift-right-click on a block does.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: PASS, four answers Java gives with two results
pub enum Answer {
    /// Not ours: Java returns `PASS` when the player is not sneaking, is not there, or
    /// the call is client-side (`:201-204`). Nothing is consumed.
    Pass,
    /// The click was ours and the block has no colony building on it: Java returns
    /// `SUCCESS` having shrunk nothing (`:206-237`). Nothing is consumed.
    NotAColonyBuilding { at: Pos },
    /// The building entity has a colony, and the colony has no building at that
    /// position: Java's `getBuilding(pos).getAllAssignedCitizen()` throws (`:223`) after
    /// the scroll was shrunk (`:209`). Nothing is consumed here.
    UnknownBuilding { at: Pos },
    /// The roll failed: the scroll is spent, the player glows, the workers do not.
    Misfired { line: String },
    /// The scroll is spent and `workers` assigned citizens with an entity glow and
    /// speed up.
    Applied { workers: usize },
}

impl Answer {
    /// Whether the scroll leaves the player's hand: Java's `shrink(1)` at `:209`, which
    /// runs for every answer but the first two.
    pub fn consumes(&self) -> bool {
        matches!(self, Answer::Misfired { .. } | Answer::Applied { .. })
    }

    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Answer::Pass => "scrolls.highlight.pass",
            Answer::NotAColonyBuilding { .. } => "scrolls.highlight.not_a_colony_building",
            Answer::UnknownBuilding { .. } => "scrolls.highlight.unknown_building",
            Answer::Misfired { .. } => "scrolls.highlight.misfired",
            Answer::Applied { .. } => "scrolls.highlight.applied",
        }
    }
}

/// The effect a failed use puts on the player: glowing for five minutes (`:217`).
pub fn misfire_effect() -> Granted {
    Granted {
        effect: Effect::Glowing,
        ticks: PLAYER_GLOW_TICKS,
    }
}

/// The two effects a successful use puts on one worker (`:229-230`), in Java's order:
/// glowing, then speed.
pub fn worker_effects() -> [Granted; 2] {
    [
        Granted {
            effect: Effect::Glowing,
            ticks: WORKER_GLOW_TICKS,
        },
        Granted {
            effect: Effect::MovementSpeed,
            ticks: WORKER_SPEED_TICKS,
        },
    ]
}

/// The sound of a failed use, to the player (`:218`).
pub fn misfire_sound() -> Played {
    Played {
        sound: Sound::EnderChestOpen,
        volume: SOUND_FAIL_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::User,
    }
}

/// The sound of a use that worked, to the player (`:234`).
pub fn success_sound() -> Played {
    Played {
        sound: Sound::PlayerLevelUp,
        volume: SOUND_OK_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::User,
    }
}

/// One use: `useOn` (`:198-238`), in Java's own order.
///
/// The order is the point, and it is not the order a reader expects:
///
/// 1. not sneaking → `Pass`, before anything is read;
/// 2. no colony building on the block → `NotAColonyBuilding`, nothing consumed;
/// 3. the roll → `Misfired`, **without** touching the building record — Java's
///    `getBuilding(pos)` is at `:223`, after the roll, so a failed roll never reaches
///    the line that can throw;
/// 4. no building record at that position → `UnknownBuilding`;
/// 5. otherwise `Applied` with the number of assigned citizens that have an entity.
///
/// `colony` is the clicked block entity's colony (`None` for a block that is not a
/// colony building at all) and `assigned` is the list the building answered — this
/// module does not read the colony's citizens.
pub fn act(
    sneaking: bool,
    at: Pos,
    colony: Option<&Colony>,
    assigned: &[Assigned],
    roll: u32,
) -> Answer {
    if !sneaking {
        return Answer::Pass;
    }
    let Some(colony) = colony else {
        return Answer::NotAColonyBuilding { at };
    };
    if misfires(roll, FAILURE_ONE_IN) {
        return Answer::Misfired {
            line: failure_line(roll),
        };
    }
    if colony.building_at(at).is_none() {
        return Answer::UnknownBuilding { at };
    }
    Answer::Applied {
        workers: assigned.iter().filter(|worker| worker.has_entity).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Building;

    fn colony() -> Colony {
        let mut colony = Colony::new(3, "Auberge", "minecraft:overworld", [0, 64, 0], 1);
        colony.buildings.push(Building::new("builder", [10, 64, 10], 2));
        colony
    }

    fn workers() -> Vec<Assigned> {
        vec![
            Assigned { citizen: 1, has_entity: true },
            Assigned { citizen: 2, has_entity: false },
            Assigned { citizen: 3, has_entity: true },
        ]
    }

    #[test]
    fn a_click_without_sneaking_is_not_ours_and_costs_nothing() {
        let village = colony();
        let answer = act(false, [10, 64, 10], Some(&village), &workers(), 0);
        assert_eq!(answer, Answer::Pass);
        assert!(!answer.consumes());
    }

    #[test]
    fn a_click_on_a_block_with_no_colony_building_is_named_and_costs_nothing() {
        let answer = act(true, [0, 64, 0], None, &[], 3);
        assert_eq!(answer, Answer::NotAColonyBuilding { at: [0, 64, 0] });
        assert!(!answer.consumes());
        assert_eq!(answer.name(), "scrolls.highlight.not_a_colony_building");
    }

    #[test]
    fn a_failed_roll_glows_the_player_for_five_minutes_and_nobody_else() {
        let village = colony();
        let answer = act(true, [10, 64, 10], Some(&village), &workers(), 0);
        let Answer::Misfired { line } = answer else {
            panic!("a roll of zero fails");
        };
        assert_eq!(line, "minecolonies.scroll.failed1");
        assert_eq!(
            misfire_effect(),
            Granted { effect: Effect::Glowing, ticks: 6000 }
        );
        assert_eq!(PLAYER_GLOW_TICKS / TICKS_SECOND, 300);
        // One effect, on the player: the workers are not lit by a failure (`:217`).
        assert_eq!(misfire_sound().sound, Sound::EnderChestOpen);
        assert_eq!(misfire_sound().to, Audience::User);
    }

    #[test]
    fn a_failed_roll_is_still_a_failure_when_the_building_record_is_missing() {
        // The order matters: Java rolls at `:211` and asks for the building at `:223`,
        // so a failed roll on an unregistered hut never reaches the throwing line.
        let mut village = colony();
        village.buildings.clear();
        let answer = act(true, [10, 64, 10], Some(&village), &workers(), 0);
        assert!(matches!(answer, Answer::Misfired { .. }));
    }

    #[test]
    fn a_missing_building_record_is_refused_instead_of_crashing_and_costs_nothing() {
        let mut village = colony();
        village.buildings.clear();
        let answer = act(true, [10, 64, 10], Some(&village), &workers(), 5);
        assert_eq!(answer, Answer::UnknownBuilding { at: [10, 64, 10] });
        assert!(
            !answer.consumes(),
            "Java shrinks at :209 and then throws at :223 — the port does not spend the scroll"
        );
    }

    #[test]
    fn only_the_assigned_workers_that_have_an_entity_are_counted() {
        let village = colony();
        let answer = act(true, [10, 64, 10], Some(&village), &workers(), 5);
        assert_eq!(answer, Answer::Applied { workers: 2 });
        assert!(answer.consumes());
    }

    #[test]
    fn a_worker_is_lit_and_sped_for_two_minutes_in_that_order() {
        let [lit, sped] = worker_effects();
        assert_eq!((lit.effect, lit.ticks), (Effect::Glowing, 2400));
        assert_eq!((sped.effect, sped.ticks), (Effect::MovementSpeed, 2400));
        assert_eq!(WORKER_GLOW_TICKS / TICKS_SECOND, 120);
        assert_eq!(success_sound().sound, Sound::PlayerLevelUp);
        assert_eq!(success_sound().volume, 0.3);
    }
}
