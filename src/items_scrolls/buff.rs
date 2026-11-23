//! Le parchemin de buff : `scroll_buff`.
//!
//! Référence Java : `ItemScrollBuff.java` (100 lignes). Il se **tient** comme un
//! parchemin ordinaire — 32 ticks, l'animation d'un arc — et il rend de la vie autour du
//! joueur.
//!
//! | Ce qui est décidé | Valeur | Java |
//! | --- | --- | --- |
//! | échec | 1 sur 8 | `:308` |
//! | zone | `inflate(15, 2, 15)` autour du joueur | `:310` |
//! | réussite : citoyens **et** joueur | `REGENERATION`, 60 s | `:340`, `:315` |
//! | particule de réussite | `HEART` sur chaque soigné, plus une pour le joueur | `:318`, `:342` |
//! | son de réussite | `PLAYER_LEVELUP`, 0.2 | `:319` |
//! | échec : le joueur | `BLINDNESS`, 10 s | `:325` |
//! | son d'échec | `TOTEM_USE`, 0.04 | `:326` |
//!
//! **La zone ne prend que des citoyens.** `getEntitiesOfClass(EntityCitizen.class, ...)`
//! (`:310`) : ni les autres joueurs, ni les animaux, ni les gardes d'une autre colonie.
//! Le joueur reçoit le même effet par un appel séparé (`:315`) — c'est le seul soin de ce
//! parchemin qui ne vient pas de la zone.
//!
//! **Une particule de plus pour le joueur, et Java dit pourquoi.**
//! `sendToTrackingEntity(..., entity)` n'envoie pas une particule à l'entité qui la porte
//! (`:341-343`), donc le joueur en reçoit une seconde par `sendToPlayer` (`:316-318`).
//! C'est le commentaire de Java lui-même (« as players do not track themselves ») : le
//! port le garde comme deux [`Shown`] d'audiences différentes au lieu d'un doublon à
//! dédupliquer.
//!
//! **Aucune permission, aucune colonie.** `needsColony()` répond `false` (`:355-359`),
//! donc [`super::scroll::may_use`] ne lit jamais la pile : n'importe qui peut soigner les
//! citoyens de n'importe quelle colonie, où qu'il soit. C'est fidèle, et c'est le genre de
//! règle qui doit être écrite plutôt que découverte.
//!
//! **L'échec se paie sur le joueur seul**, comme pour le surlignage : dix secondes
//! d'aveuglement (`:325`), et rien pour les citoyens qu'on voulait soigner.

use super::{Audience, Effect, Granted, Particle, Played, Shown, Sound, TICKS_SECOND, failure_line, misfires};

/// `world.random.nextInt(8) > 0` (`:308`): seven uses in eight work. The failure is the
/// `== 0` face, which is the same test [`misfires`] asks.
pub const FAILURE_ONE_IN: u32 = 8;

/// `player.getBoundingBox().inflate(15, 2, 15)` (`:310`), axis by axis. Fifteen blocks
/// wide, **two** high.
pub const INFLATE: [f64; 3] = [15.0, 2.0, 15.0];

/// `new MobEffectInstance(MobEffects.REGENERATION, TICKS_SECOND * 60)` (`:340`): one
/// minute, for every healed entity and the player alike.
pub const REGEN_TICKS: i32 = 60 * TICKS_SECOND;

/// `new MobEffectInstance(MobEffects.BLINDNESS, TICKS_SECOND * 10)` (`:325`): ten
/// seconds, on the player only.
pub const BLINDNESS_TICKS: i32 = 10 * TICKS_SECOND;

/// `SoundUtils.playSoundForPlayer(player, PLAYER_LEVELUP, 0.2f, 1.0f)` (`:319`).
pub const SOUND_OK_VOLUME: f32 = 0.2;

/// `SoundUtils.playSoundForPlayer(player, TOTEM_USE, 0.04f, 1.0f)` (`:326`) — the
/// quietest sound of the four items, a fortieth of a unit.
pub const SOUND_FAIL_VOLUME: f32 = 0.04;

/// The pitch both calls pass, `1.0f`.
pub const SOUND_PITCH: f32 = 1.0;

/// What one use did.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the roll's two faces, nothing else
pub enum Answer {
    /// The roll failed: the scroll is spent, the player is blinded, no citizen is healed.
    Misfired { line: String },
    /// The scroll is spent and `citizens` citizens around the player were healed, plus
    /// the player.
    Applied { citizens: usize },
}

impl Answer {
    /// The scroll always leaves the hand: `itemStack.shrink(1)` is outside the `if`
    /// (`:329`), alone among the four items to be unconditional.
    pub fn consumes(&self) -> bool {
        true
    }

    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Answer::Misfired { .. } => "scrolls.buff.misfired",
            Answer::Applied { .. } => "scrolls.buff.applied",
        }
    }
}

/// The effect one healed entity gets: regeneration for a minute (`:340`). The player's
/// is the same call (`:315` goes through `addRegenerationWithParticles` too), so there
/// is one function and not two.
pub fn effect() -> Granted {
    Granted {
        effect: Effect::Regeneration,
        ticks: REGEN_TICKS,
    }
}

/// The effect a failed use puts on the player: blindness for ten seconds (`:325`).
pub fn misfire_effect() -> Granted {
    Granted {
        effect: Effect::Blindness,
        ticks: BLINDNESS_TICKS,
    }
}

/// The particle a healed entity shows (`:342`), and the extra one the player gets
/// (`:318`) because an entity does not track itself.
pub fn particles() -> [Shown; 2] {
    [
        Shown {
            particle: Particle::Heart,
            to: Audience::Affected,
        },
        Shown {
            particle: Particle::Heart,
            to: Audience::User,
        },
    ]
}

/// The sound of a use that worked, to the player (`:319`).
pub fn success_sound() -> Played {
    Played {
        sound: Sound::PlayerLevelUp,
        volume: SOUND_OK_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::User,
    }
}

/// The sound of a failed use, to the player (`:326`).
pub fn misfire_sound() -> Played {
    Played {
        sound: Sound::TotemUse,
        volume: SOUND_FAIL_VOLUME,
        pitch: SOUND_PITCH,
        to: Audience::User,
    }
}

/// One use: `onItemUseSuccess` (`:305-331`).
///
/// `citizens` is how many `EntityCitizen` the zone held — `getEntitiesOfClass` at
/// `:310`, which the caller runs with [`INFLATE`] and hands over here. The player is not
/// one of them: he is healed by a separate call, and counting him as a citizen would
/// make [`Answer::Applied`] answer one too many.
pub fn act(roll: u32, citizens: usize) -> Answer {
    if misfires(roll, FAILURE_ONE_IN) {
        Answer::Misfired {
            line: failure_line(roll),
        }
    } else {
        Answer::Applied { citizens }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::items_scrolls::{Box3, within};

    fn box_at(x: f64) -> Box3 {
        [[x, 64.0, 0.0], [x + 0.6, 65.8, 0.6]]
    }

    #[test]
    fn seven_uses_in_eight_work_and_the_first_face_fails() {
        for roll in 1..8 {
            assert_eq!(act(roll, 3), Answer::Applied { citizens: 3 }, "roll {roll}");
        }
        assert_eq!(
            act(0, 3),
            Answer::Misfired { line: "minecolonies.scroll.failed1".to_owned() }
        );
        assert_eq!(
            act(8, 3),
            Answer::Misfired { line: "minecolonies.scroll.failed9".to_owned() },
            "a second turn of the die fails again — and its line is its own draw"
        );
    }

    #[test]
    fn a_buff_heals_for_a_minute_and_the_player_counts_once() {
        assert_eq!(effect(), Granted { effect: Effect::Regeneration, ticks: 1200 });
        assert_eq!(REGEN_TICKS / TICKS_SECOND, 60);
        // The player is not in the count: `Applied { citizens: 0 }` is a use that healed
        // the player and nobody else.
        assert_eq!(act(4, 0), Answer::Applied { citizens: 0 });
    }

    #[test]
    fn a_failed_buff_blinds_the_player_for_ten_seconds() {
        let answer = act(0, 5);
        assert!(answer.consumes());
        assert_eq!(
            misfire_effect(),
            Granted { effect: Effect::Blindness, ticks: 200 }
        );
        assert_eq!(BLINDNESS_TICKS / TICKS_SECOND, 10);
        assert_eq!(misfire_sound().sound, Sound::TotemUse);
        assert_eq!(misfire_sound().volume, 0.04);
    }

    #[test]
    fn the_scroll_is_spent_on_both_paths_unlike_the_other_three() {
        assert!(act(0, 0).consumes());
        assert!(act(1, 0).consumes());
    }

    #[test]
    fn the_particle_is_a_heart_for_the_zone_and_one_more_for_the_player() {
        let [for_targets, for_player] = particles();
        assert_eq!(for_targets.particle, Particle::Heart);
        assert_eq!(for_targets.to, Audience::Affected);
        assert_eq!(for_player.to, Audience::User);
    }

    #[test]
    fn the_zone_is_fifteen_wide_and_two_high() {
        let user = box_at(0.0);
        // Fifteen blocks east is in, sixteen is out.
        assert_eq!(within(user, &[box_at(15.0)], INFLATE), vec![0]);
        assert!(within(user, &[box_at(16.0)], INFLATE).is_empty());
        // Three blocks up is out: the vertical reach is two, so the region stops at
        // 65.8 + 2 = 67.8 and a box that starts at 68 does not meet it.
        let above: Box3 = [[0.0, 68.0, 0.0], [0.6, 69.8, 0.6]];
        assert!(within(user, &[above], INFLATE).is_empty());
        let near: Box3 = [[0.0, 66.0, 0.0], [0.6, 67.8, 0.6]];
        assert_eq!(within(user, &[near], INFLATE), vec![0]);
    }

    #[test]
    fn the_success_sound_is_the_quiet_level_up() {
        assert_eq!(success_sound().sound, Sound::PlayerLevelUp);
        assert_eq!(success_sound().volume, 0.2);
        assert_eq!(success_sound().to, Audience::User);
    }
}
