//! Le parchemin de téléportation de zone : `scroll_area_tp`.
//!
//! Référence Java : `ItemScrollColonyAreaTP.java` (150 lignes). Le parchemin se tient
//! **64 ticks** (`:44-48`), deux fois plus qu'un parchemin ordinaire, montre une particule
//! toutes les cinq ticks pendant qu'on le tient (`:104-120`), et à la fin : une chance sur
//! dix d'échouer (`:53`), sinon **tous les joueurs de la zone** partent vers la colonie
//! (`:74-81`).
//!
//! | Ce qui est décidé | Valeur | Java |
//! | --- | --- | --- |
//! | durée d'usage | 64 ticks | `:45-48` |
//! | échec | 1 sur 10 | `:53` |
//! | la zone | `inflate(10, 2, 10)` autour du joueur | `:127` |
//! | particule | `INSTANT_EFFECT`, tous les 5 ticks de jeu | `:106-117` |
//! | son d'échec | `EVOKER_PREPARE_SUMMON`, 0.3 | `:69` |
//! | son de réussite | `UI_TOAST_CHALLENGE_COMPLETE`, 0.1 | `:77` |
//!
//! **La zone part de la boîte du joueur, pas d'un point.** `getBoundingBox().inflate(10,
//! 2, 10)` (`:127`) : dix blocs de large, dix de long, **deux** en hauteur. Un joueur sur
//! une tour à quatre blocs au-dessus de vous n'est pas emmené, un joueur à dix blocs sur
//! le côté l'est. Et la liste contient le joueur lui-même — sa propre boîte coupe la
//! sienne — ce qui est ce qui le téléporte.
//!
//! **Un échec jette le reste de la pile.** Java fait `shrink(1)` puis, si la pile n'est
//! pas vide, `drop(itemStack.copy(), true, false)` et `setCount(0)` (`:60-65`) : avec
//! seize parchemins en main, l'échec en consomme un et **fait tomber les quinze autres au
//! sol en un seul objet**. Ce n'est pas une lecture de travers — c'est ce que fait le
//! code, et [`drops_the_rest`] le nomme au lieu de le reproduire en silence.
//!
//! **Deux différences avec Java, nommées.**
//!
//! 1. **Un atterrissage introuvable refuse au lieu de consommer.** `colonyTeleport`
//!    retourne sans rien faire quand `findAround` ne trouve pas de place
//!    (`TeleportHelper.java:161-165`), et l'item joue quand même le son de réussite et
//!    retire le parchemin (`:76-80`) : le joueur paie un parchemin pour rester sur place.
//!    Le port répond [`Refusal::NoLanding`] **avant** que la pile soit touchée.
//! 2. **Le chunk d'arrivée est chargé, ou on refuse.** Java pose un ticket
//!    `POST_TELEPORT` sur le chunk d'arrivée (`TeleportHelper.java:167-169`) ; le SDK n'a
//!    aucune primitive de ticket (`crate::colony_world::engine` le dit déjà), donc le port
//!    demande au lieu de poser : [`Refusal::Unloaded`] quand la zone n'est pas chargée.

use crate::base::Pos;
use crate::colony::Colony;
use crate::util::teleport::colony_teleport_target;

use super::{
    Audience, Box3, Played, Sound, TICKS_SECOND, failure_line, misfires, within,
};
use mod_api::Compound;

/// `ItemScrollColonyAreaTP.getUseDuration` (`:44-48`): 64 ticks.
pub const USE_DURATION: i32 = 64;

/// `world.random.nextInt(10) == 0` (`:53`): one use in ten fails.
pub const FAILURE_ONE_IN: u32 = 10;

/// `user.getBoundingBox().inflate(10, 2, 10)` (`:127`), axis by axis.
pub const INFLATE: [f64; 3] = [10.0, 2.0, 10.0];

/// `worldIn.getGameTime() % 5 == 0` (`:106`): a particle every five game ticks.
pub const PARTICLE_EVERY_TICKS: u64 = 5;

/// `SoundUtils.playSoundForPlayer(sPlayer, EVOKER_PREPARE_SUMMON, 0.3f, 1.0f)` (`:69`).
pub const SOUND_FAIL_VOLUME: f32 = 0.3;

/// `SoundUtils.playSoundForPlayer(sPlayer, UI_TOAST_CHALLENGE_COMPLETE, 0.1f, 1.0f)`
/// (`:77`).
pub const SOUND_OK_VOLUME: f32 = 0.1;

/// The pitch both calls pass, `1.0f`.
pub const SOUND_PITCH: f32 = 1.0;

/// What one use did.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the roll's two faces, and the refusal that comes before either
pub enum Step {
    /// The roll failed: nobody moves, the sound goes to the whole zone, and the rest of
    /// the stack goes on the ground when there is a rest.
    Misfired { line: String, played: Vec<Played> },
    /// The landing is found and loaded: every player in the zone moves to it, in the
    /// colony's own dimension.
    ///
    /// `players` indexes the entity list the caller handed over. It is the caller's job
    /// to move them — `ServerPlayer.teleport_to_level`, which is what
    /// `crate::wiring` calls for a colony command
    /// (`Player::entity().teleport_to_level(...)`).
    Moved {
        at: Pos,
        dimension: String,
        players: Vec<usize>,
        played: Vec<Played>,
    },
}

/// Why nobody moved.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two ways the world says no before any player moves
pub enum Refusal {
    /// `findAround` found no landing place (`TeleportHelper.java:161-165`). Java returns
    /// silently, plays the success sound anyway and spends the scroll (`:76-80`).
    NoLanding { colony: i32, at: Pos },
    /// The landing is in a chunk that is not loaded, in the colony's dimension. Java
    /// holds it with a `POST_TELEPORT` ticket (`:167-169`); the port cannot, so it asks.
    Unloaded { dimension: String, at: Pos },
}

impl Refusal {
    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NoLanding { .. } => "scrolls.area_tp.no_landing",
            Refusal::Unloaded { .. } => "scrolls.area_tp.unloaded",
        }
    }

    /// Java says nothing on either path — that silence is the defect, not a message the
    /// port could copy. `None` records it.
    pub fn message(&self) -> Option<&'static str> {
        match self {
            Refusal::NoLanding { .. } | Refusal::Unloaded { .. } => None,
        }
    }
}

/// Whether the rest of the stack goes on the ground: Java's
/// `if (!ItemStackUtils.isEmpty(itemStack)) { drop(...); setCount(0); }`
/// (`:60-65`), which runs *after* the `shrink(1)`.
///
/// `count` is the stack **before** the use. A stack of one is consumed and nothing is
/// dropped; a stack of sixteen loses one and drops fifteen, as one item entity.
pub fn drops_the_rest(count: u8) -> bool {
    count > 1
}

/// The sound of a failed use, to the whole zone (`:67-70`).
pub fn misfire_sound() -> Played {
    Played {
        sound: Sound::EvokerPrepareSummon,
        volume: SOUND_FAIL_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::Affected,
    }
}

/// The sound of a use that worked, to the whole zone (`:74-78`).
pub fn success_sound() -> Played {
    Played {
        sound: Sound::UiToastChallengeComplete,
        volume: SOUND_OK_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::Affected,
    }
}

/// Whether the held scroll shows its particle on this tick (`:106`).
pub fn shows_particle(game_time: u64) -> bool {
    game_time % PARTICLE_EVERY_TICKS == 0
}

/// The duration a scroll of this family holds the button, in seconds — 3.2 s here
/// against 1.6 s for the three others, which is the whole reason Java overrides it.
pub fn hold_seconds() -> f64 {
    f64::from(USE_DURATION) / f64::from(TICKS_SECOND)
}

/// One use: `onItemUseSuccess` (`:50-84`), with the world's two answers taken as
/// parameters.
///
/// `entities` is the entity list the world returned for the zone — `getEntitiesOfClass`
/// (`:127`) — and the caller is expected to have asked with a box that already contains
/// the user, which is what that call does. `find_around` is `BlockPosUtil.findAround`
/// and `loaded` is the chunk question the SDK can answer; the landing is searched
/// **once** for the whole zone, which Java also does in effect — its `colonyTeleport`
/// takes the anchor from the colony, not from the player, so sixteen players searched
/// sixteen times for the same answer.
pub fn act(
    colony: &Colony,
    town_hall: Option<Pos>,
    roll: u32,
    user: Box3,
    entities: &[Box3],
    find_around: impl FnOnce(Pos) -> Option<Pos>,
    loaded: impl FnOnce(Pos) -> bool,
) -> Result<Step, Refusal> {
    if misfires(roll, FAILURE_ONE_IN) {
        return Ok(Step::Misfired {
            line: failure_line(roll),
            played: vec![misfire_sound()],
        });
    }
    // The anchor and the spiral are `crate::util::teleport`'s; this module only decides
    // what a search that finds nothing means.
    let at = colony_teleport_target(None, town_hall, colony.center, find_around).ok_or(
        Refusal::NoLanding {
            colony: colony.id,
            at: town_hall.unwrap_or(colony.center),
        },
    )?;
    if !loaded(at) {
        return Err(Refusal::Unloaded {
            dimension: colony.dimension.clone(),
            at,
        });
    }
    Ok(Step::Moved {
        at,
        // `player.getServer().getLevel(colony.getDimension())` (`TeleportHelper.java:155`):
        // the colony's dimension, never the player's. A scroll is a dimension crossing.
        dimension: colony.dimension.clone(),
        players: within(user, entities, INFLATE),
        played: vec![success_sound()],
    })
}

/// The scroll's own stack, for a caller that wants to test [`act`] without a world: the
/// four keys a registered scroll carries. Re-exported so an item module does not have to
/// reach across for it.
pub fn registered_stack(colony: i32, dimension: &str, at: Pos) -> Compound {
    let mut data = Compound::new();
    super::tag::write(
        &mut data,
        &super::Registration {
            colony,
            dimension: dimension.to_owned(),
            building: Some(at),
            name: None,
        },
    );
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colony() -> Colony {
        Colony::new(3, "Auberge", "minecraft:overworld", [0, 64, 0], 1)
    }

    fn user() -> Box3 {
        [[0.0, 64.0, 0.0], [0.6, 65.8, 0.6]]
    }

    fn at(x: f64) -> Box3 {
        [[x, 64.0, 0.0], [x + 0.6, 65.8, 0.6]]
    }

    #[test]
    fn the_area_scroll_draws_for_sixty_four_ticks_which_is_three_point_two_seconds() {
        assert_eq!(USE_DURATION, 64);
        assert!((hold_seconds() - 3.2).abs() < 1e-9);
        // Twice `AbstractItemScroll`'s 32, which is the only override in the family.
        assert_eq!(hold_seconds() / 2.0, super::super::scroll::USE_DURATION as f64 / 20.0);
    }

    #[test]
    fn one_use_in_ten_fails_and_the_other_nine_do_not() {
        let village = colony();
        let failed = act(&village, None, 0, user(), &[user()], |_| Some([0, 64, 0]), |_| true);
        assert!(matches!(failed, Ok(Step::Misfired { .. })));
        for roll in 1..10 {
            let answer = act(&village, None, roll, user(), &[user()], |_| Some([0, 64, 0]), |_| true);
            assert!(matches!(answer, Ok(Step::Moved { .. })), "roll {roll} must not fail");
        }
        assert!(misfires(10, FAILURE_ONE_IN));
    }

    #[test]
    fn a_failed_use_jettison_the_rest_of_the_stack_only_when_there_is_one() {
        assert!(!drops_the_rest(1), "the last scroll is consumed, not dropped");
        assert!(drops_the_rest(2));
        assert!(drops_the_rest(16));
    }

    #[test]
    fn a_failed_use_moves_nobody_and_sounds_for_the_whole_zone() {
        let village = colony();
        let answer = act(&village, None, 0, user(), &[user(), at(3.0)], |_| Some([0, 64, 0]), |_| true);
        let Ok(Step::Misfired { line, played }) = answer else {
            panic!("a roll of zero fails");
        };
        assert_eq!(line, "minecolonies.scroll.failed1");
        assert_eq!(
            played,
            vec![Played {
                sound: Sound::EvokerPrepareSummon,
                volume: 0.3,
                pitch: 1.0,
                to: Audience::Affected
            }]
        );
    }

    #[test]
    fn a_landing_that_cannot_be_found_is_refused_instead_of_spending_the_scroll() {
        let village = colony();
        let answer = act(&village, Some([5, 70, 5]), 1, user(), &[user()], |_| None, |_| true);
        assert_eq!(answer, Err(Refusal::NoLanding { colony: 3, at: [5, 70, 5] }));
        assert_eq!(Refusal::NoLanding { colony: 3, at: [0, 0, 0] }.name(), "scrolls.area_tp.no_landing");
        // Java plays the success sound and spends the scroll here (`:76-80`); the port
        // answers a refusal, and says it has no line for it because Java has none.
        assert_eq!(Refusal::NoLanding { colony: 3, at: [0, 0, 0] }.message(), None);
    }

    #[test]
    fn a_landing_in_an_unloaded_chunk_is_refused_with_the_dimension() {
        let village = colony();
        let answer = act(&village, None, 1, user(), &[user()], |_| Some([0, 64, 0]), |_| false);
        assert_eq!(
            answer,
            Err(Refusal::Unloaded {
                dimension: "minecraft:overworld".to_owned(),
                at: [0, 64, 0]
            })
        );
    }

    #[test]
    fn the_search_starts_at_the_town_hall_and_falls_back_to_the_centre() {
        let village = colony();
        let seen = std::cell::Cell::new([0, 0, 0]);
        let _ = act(&village, Some([9, 70, 9]), 1, user(), &[user()], |anchor| {
            seen.set(anchor);
            Some(anchor)
        }, |_| true);
        assert_eq!(seen.get(), [9, 70, 9], "a colony with a town hall aims at it");
        let _ = act(&village, None, 1, user(), &[user()], |anchor| {
            seen.set(anchor);
            Some(anchor)
        }, |_| true);
        assert_eq!(seen.get(), [0, 64, 0], "no town hall, no preferred block: the centre");
    }

    #[test]
    fn everyone_the_box_reaches_moves_and_the_user_is_one_of_them() {
        let village = colony();
        let entities = [user(), at(3.0), at(40.0)];
        let answer = act(&village, None, 1, user(), &entities, |_| Some([0, 64, 0]), |_| true);
        let Ok(Step::Moved { at: landing, dimension, players, played }) = answer else {
            panic!("a roll of one moves the zone");
        };
        assert_eq!(landing, [0, 64, 0]);
        assert_eq!(dimension, "minecraft:overworld");
        assert_eq!(players, vec![0, 1], "the user and the neighbour, not the one forty blocks out");
        assert_eq!(played[0].sound, Sound::UiToastChallengeComplete);
        assert_eq!(played[0].to, Audience::Affected);
    }

    #[test]
    fn the_held_scroll_shows_a_particle_every_five_ticks() {
        assert!(shows_particle(0));
        assert!(!shows_particle(1));
        assert!(shows_particle(5));
        assert!(!shows_particle(9));
        assert!(shows_particle(10));
    }

    #[test]
    fn a_stack_registered_by_this_module_is_the_one_the_gate_accepts() {
        let village = colony();
        let data = registered_stack(3, "minecraft:overworld", [1, 64, 1]);
        let player = 1;
        let allowed = super::super::scroll::may_use(
            super::super::scroll::Needs::Colony,
            &data,
            player,
            |_, _| Some(&village),
        );
        assert!(allowed.is_ok(), "the four keys this module writes are the four it reads");
    }
}
