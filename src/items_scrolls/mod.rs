//! Les parchemins et le panneau de colonie : ce qu'ils posent, ce qu'ils demandent, ce
//! qu'ils retiennent, et chaque refus nommé.
//!
//! Référence Java : `core/items/` — `AbstractItemScroll.java` (189 lignes),
//! `ItemScrollColonyAreaTP.java` (150), `ItemScrollHighlight.java` (110),
//! `ItemScrollBuff.java` (100), `ItemColonySign.java` (220) — plus
//! `core/blocks/BlockColonySign.java` (156) pour la pose et
//! `api/util/ItemStackUtils.java:245-248` pour la seule question posée à une pile.
//!
//! | Fichier | Ce qu'il décide | Java |
//! | --- | --- | --- |
//! | `tag` | ce qui est gardé entre deux usages : trois clés de parchemin, deux de panneau | `AbstractItemScroll.java:37-39`, `:132-136` ; `ItemColonySign.java:45`, `:104-105` |
//! | `scroll` | la classe mère : la durée, l'enregistrement sur une hutte, les deux refus de `finishUsingItem` | `AbstractItemScroll.java:54-140` |
//! | `area_tp` | la téléportation de zone : 1 sur 10, la boîte 10×2×10, la particule tous les 5 ticks | `ItemScrollColonyAreaTP.java:44-128` |
//! | `highlight` | le surlignage des ouvriers d'un bâtiment, et son échec qui éclaire 5 minutes | `ItemScrollHighlight.java:196-238` |
//! | `buff` | la régénération autour du joueur, et son échec qui aveugle 10 secondes | `ItemScrollBuff.java:305-331` |
//! | `colony_sign` | le panneau : se lier, relier deux colonies, refuser de se poser | `ItemColonySign.java:57-202`, `BlockColonySign.java:91-130` |
//!
//! **Le partage est le même que partout dans ce port.** Ce module décide *quoi* faire et
//! *pourquoi pas* ; il ne touche ni au monde, ni au hasard, ni à l'horloge : le dé lui est
//! donné en argument, la boîte de chaque joueur aussi, et l'atterrissage d'une
//! téléportation arrive par un `FnOnce` — exactement la forme que `crate::util::teleport`
//! a déjà choisie pour `findAround`. C'est ce qui rend les règles ci-dessous prouvables
//! sans partie, sans wasm et sans ressources.
//!
//! **Ce qui n'est pas ici, et pourquoi.** Les cinq parchemins sont déjà dans
//! [`crate::items::ITEMS`] avec leur pile de 16 (`ModItemsInitializer.java:97-109`), le
//! bloc `colonysign` et son item dans [`crate::blocks`], le block entity du panneau dans
//! [`crate::tile_entities::colony_sign`], la chaîne de panneaux dans
//! [`crate::manager_04::connections`], l'atterrissage dans [`crate::util::teleport`], et
//! les droits dans [`crate::colony::permissions`]. Ce module **appelle** ces cinq-là ;
//! il n'en réécrit aucun.
//!
//! **Ce que ce module ne peut pas faire, et le dit.** Deux gestes de ces items n'ont
//! aucune primitive dans le SDK : le ticket de chunk qui garde la zone d'arrivée chargée
//! (`TeleportHelper.java:167-169`, et l'absence de ticket côté mod est déjà écrite dans
//! `crate::colony_world::engine`), et l'identifiant de registre d'un son vanilla ou d'un
//! effet vanilla, que ce port nomme par la constante Java et laisse à l'appelant. Les
//! deux sont dans `MANQUANT.md`, avec ce qui était voulu.
//!
//! **Aucune valeur du hasard n'est tirée ici.** Java appelle `world.random` six fois sur
//! ces quatre items ; le port reçoit le tirage et le **réduit** par la même arithmétique
//! que Java ([`misfires`], [`failure_line`]), ce qui rend l'échec à 1 sur 10 testable
//! sans graine.

pub mod area_tp;
pub mod buff;
pub mod colony_sign;
pub mod highlight;
pub mod scroll;
pub mod tag;

pub use tag::{Registration, SignTag};

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`) : vingt ticks par
/// seconde. Le port n'a pas de constante partagée pour elle — `ai_work_06` a la sienne —
/// donc celle-ci porte sa source et sert aux quatre durées en secondes de ce module.
pub const TICKS_SECOND: i32 = 20;

/// `AbstractItemScroll.FAIL_RESPONSES_TOTAL` (`AbstractItemScroll.java:41`) : dix
/// répliques d'échec, `minecolonies.scroll.failed1` à `…failed10`. Elles existent en
/// langue (`en_us.json`) et l'item en tire une au hasard, séparément du tirage d'échec.
pub const FAIL_RESPONSES_TOTAL: u32 = 10;

/// La clé de la réplique d'échec numéro `line`, de 1 à [`FAIL_RESPONSES_TOTAL`].
///
/// Java : `"minecolonies.scroll.failed" + (random.nextInt(FAIL_RESPONSES_TOTAL) + 1)`
/// (`ItemScrollColonyAreaTP.java:57`, `ItemScrollHighlight.java:215`,
/// `ItemScrollBuff.java:323`). C'est un **second** tirage, indépendant de celui qui a
/// décidé de l'échec ; le port le reçoit comme un nombre et le réduit pareil.
pub fn failure_line(line: u32) -> String {
    format!("minecolonies.scroll.failed{}", 1 + line % FAIL_RESPONSES_TOTAL)
}

/// Whether a roll of `roll` lands on the failing face of a `1 in one_in` draw.
///
/// Java's three draws are the same test written twice:
/// `random.nextInt(10) == 0` fails (`ItemScrollColonyAreaTP.java:53`,
/// `ItemScrollHighlight.java:211`) and `random.nextInt(8) > 0` *succeeds*, so
/// `nextInt(8) == 0` fails (`ItemScrollBuff.java:308`). A uniform draw over
/// `0..one_in` hits zero once; `roll % one_in == 0` is that event, without a source of
/// randomness in this module.
///
/// **`one_in == 0` is not a draw.** Java would throw — `Random.nextInt(0)` is an
/// `IllegalArgumentException` — and the port answers `false`, because the caller asked
/// "did it fail" about nothing. No item passes a zero: the values are 8 and 10.
pub fn misfires(roll: u32, one_in: u32) -> bool {
    one_in != 0 && roll % one_in == 0
}

// ---------------------------------------------------------------------------
// Ce qu'un item envoie, nommé par sa constante Java
// ---------------------------------------------------------------------------

/// The sound an item plays, named by the Java constant that plays it.
///
/// **A name, not a registry id.** `SoundEvents` is vanilla's, and this tree has none of
/// its strings: writing `minecraft:entity.player.levelup` here would be a value with no
/// line above it. The caller resolves the constant through
/// [`crate::network::sounds::PlayAudio`], whose `sound_event` is a registry name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five sounds these four items name
pub enum Sound {
    /// `SoundEvents.EVOKER_PREPARE_SUMMON` — the failed area teleport
    /// (`ItemScrollColonyAreaTP.java:69`).
    EvokerPrepareSummon,
    /// `SoundEvents.UI_TOAST_CHALLENGE_COMPLETE` — the area teleport that worked
    /// (`ItemScrollColonyAreaTP.java:77`).
    UiToastChallengeComplete,
    /// `SoundEvents.ENDER_CHEST_OPEN` — the failed highlight (`ItemScrollHighlight.java:218`).
    EnderChestOpen,
    /// `SoundEvents.PLAYER_LEVELUP` — the highlight that worked (`:234`) and the buff
    /// that worked (`ItemScrollBuff.java:319`).
    PlayerLevelUp,
    /// `SoundEvents.TOTEM_USE` — the failed buff (`ItemScrollBuff.java:326`).
    TotemUse,
}

impl Sound {
    /// The Java constant, spelled the way the source spells it.
    pub fn java(self) -> &'static str {
        match self {
            Sound::EvokerPrepareSummon => "SoundEvents.EVOKER_PREPARE_SUMMON",
            Sound::UiToastChallengeComplete => "SoundEvents.UI_TOAST_CHALLENGE_COMPLETE",
            Sound::EnderChestOpen => "SoundEvents.ENDER_CHEST_OPEN",
            Sound::PlayerLevelUp => "SoundEvents.PLAYER_LEVELUP",
            Sound::TotemUse => "SoundEvents.TOTEM_USE",
        }
    }
}

/// The particle an item shows, named by the Java constant.
///
/// `ParticleTypes.INSTANT_EFFECT` and `ParticleTypes.HEART` are vanilla's; the string a
/// [`crate::network::particles::VanillaParticle`] carries is its registry name, and the
/// caller resolves it (`ParticleTypes.HEART` is `minecraft:heart`, the one pair this
/// tree lets a reader check).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two particles these items show
pub enum Particle {
    /// `ParticleTypes.INSTANT_EFFECT` (`ItemScrollColonyAreaTP.java:112`, `:117`).
    InstantEffect,
    /// `ParticleTypes.HEART` (`ItemScrollBuff.java:318`, `:342`).
    Heart,
}

impl Particle {
    /// The Java constant, spelled the way the source spells it.
    pub fn java(self) -> &'static str {
        match self {
            Particle::InstantEffect => "ParticleTypes.INSTANT_EFFECT",
            Particle::Heart => "ParticleTypes.HEART",
        }
    }
}

/// Who hears a sound, or sees a particle. Java's two calls are
/// `sendToPlayer(…, player)` (one player) and `sendToTrackingEntity(…, entity)` (the
/// entity and whoever tracks it); for the area teleport Java loops the affected players
/// itself (`ItemScrollColonyAreaTP.java:67-70`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two audiences these items address
pub enum Audience {
    /// The user, and only him.
    User,
    /// Every player the item reached — the area teleport's list, which holds the user
    /// too (`:125-128`).
    Affected,
}

/// One sound played at one audience, with the two scalars Java passes to
/// `SoundUtils.playSoundForPlayer(player, event, volume, pitch)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Played {
    pub sound: Sound,
    pub volume: f32,
    pub pitch: f32,
    pub to: Audience,
}

/// One particle shown, at one audience.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub particle: Particle,
    pub to: Audience,
}

/// A mob effect the item grants, named by the Java constant, with its length in ticks.
///
/// The SDK *can* apply one — `Host::living_add_effect`
/// (`crates/horizon-mod-vocab/src/host/living.rs:357`), over an `ActiveEffect`
/// (`entity/types.rs:277-286`: id, duration, amplifier, ambient, visible, show_icon) —
/// so what is missing is only the id, which is a registry key this tree does not carry.
/// The caller resolves it, exactly as for a sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four effects these items grant
pub enum Effect {
    /// `MobEffects.GLOWING` (`ItemScrollHighlight.java:217`, `:229`).
    Glowing,
    /// `MobEffects.MOVEMENT_SPEED` (`:230`).
    MovementSpeed,
    /// `MobEffects.REGENERATION` (`ItemScrollBuff.java:340`).
    Regeneration,
    /// `MobEffects.BLINDNESS` (`ItemScrollBuff.java:325`).
    Blindness,
}

impl Effect {
    /// The Java constant, spelled the way the source spells it.
    pub fn java(self) -> &'static str {
        match self {
            Effect::Glowing => "MobEffects.GLOWING",
            Effect::MovementSpeed => "MobEffects.MOVEMENT_SPEED",
            Effect::Regeneration => "MobEffects.REGENERATION",
            Effect::Blindness => "MobEffects.BLINDNESS",
        }
    }
}

/// An effect granted for `ticks`, no amplifier: all four Java calls build
/// `new MobEffectInstance(effect, duration)` and none passes a level, so the amplifier is
/// `0` everywhere and the port does not carry a field that is always `0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Granted {
    pub effect: Effect,
    pub ticks: i32,
}

// ---------------------------------------------------------------------------
// Les boîtes, en doubles
// ---------------------------------------------------------------------------

/// An entity's box, given as its two corners: `[[min_x, min_y, min_z], [max_x, max_y,
/// max_z]]`. It is what an entity's `getBoundingBox()` is, and the caller has it — the
/// module has no world to ask.
///
/// **The shape is the SDK's own**, not one invented here: `Host::entity_bounding_box`
/// answers exactly `Option<[[f64; 3]; 2]>` (`crates/horizon-mod-vocab/src/host/entities.rs:262`,
/// documented as the box's two corners). So a caller hands the host's answer straight
/// to [`within`] with no conversion, and a test builds the same shape by hand.
pub type Box3 = [[f64; 3]; 2];

/// `Level.getEntitiesOfClass(ServerPlayer.class, user.getBoundingBox().inflate(10, 2, 10))`
/// (`ItemScrollColonyAreaTP.java:127`), and the same call with `(15, 2, 15)` in
/// `ItemScrollBuff.java:310`.
///
/// **The test is Java's**: grow the user's box by `inflate` on each of the six sides,
/// then ask `AABB.intersects`, which is strict on both ends — two boxes that merely
/// touch do **not** intersect. `y` grows by 2 and not by 10, which is why a player on a
/// tower above you is out of a scroll's reach while one at the same height ten blocks
/// away is in.
pub fn overlaps(user: Box3, other: Box3, inflate: [f64; 3]) -> bool {
    (0..3).all(|axis| {
        let low = user[0][axis] - inflate[axis];
        let high = user[1][axis] + inflate[axis];
        other[0][axis] < high && other[1][axis] > low
    })
}

/// Every box of `others` that `user`'s box reaches, as indices into `others`.
///
/// `others` is the list the world answered, and it **includes the user** — Java's
/// `getEntitiesOfClass` returns him too, and the area teleport moves him with the rest.
/// A caller that forgets him moves nobody, so a test pins that his own box always
/// overlaps itself.
pub fn within(user: Box3, others: &[Box3], inflate: [f64; 3]) -> Vec<usize> {
    others
        .iter()
        .enumerate()
        .filter(|(_, other)| overlaps(user, **other, inflate))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draw_fails_on_its_first_face_and_never_on_a_zero_sized_one() {
        // `nextInt(10) == 0` and `nextInt(8) == 0`: one face in ten, one in eight.
        assert!(misfires(0, 10));
        assert!(misfires(10, 10));
        assert!(!misfires(1, 10));
        assert!(!misfires(9, 10));
        assert!(misfires(0, 8));
        assert!(!misfires(7, 8));
        // `Random.nextInt(0)` throws in Java; the port answers "no failure" instead of
        // dividing by zero, and no item asks.
        assert!(!misfires(0, 0));
    }

    #[test]
    fn the_failure_line_cycles_over_the_ten_java_has() {
        assert_eq!(failure_line(0), "minecolonies.scroll.failed1");
        assert_eq!(failure_line(9), "minecolonies.scroll.failed10");
        assert_eq!(failure_line(10), "minecolonies.scroll.failed1");
        assert_eq!(failure_line(3), "minecolonies.scroll.failed4");
    }

    #[test]
    fn the_box_grows_by_ten_and_two_and_touching_is_not_meeting() {
        let user = [[0.0, 0.0, 0.0], [0.6, 1.8, 0.6]];
        // Ten blocks east is in; just past the inflated edge is out.
        assert!(overlaps(user, [[10.0, 0.0, 0.0], [10.6, 1.8, 0.6]], [10.0, 2.0, 10.0]));
        assert!(!overlaps(user, [[10.61, 0.0, 0.0], [11.21, 1.8, 0.6]], [10.0, 2.0, 10.0]));
        // Two blocks up is in, four is out: the vertical reach is 2, not 10.
        assert!(overlaps(user, [[0.0, 2.0, 0.0], [0.6, 3.8, 0.6]], [10.0, 2.0, 10.0]));
        assert!(!overlaps(user, [[0.0, 4.0, 0.0], [0.6, 5.8, 0.6]], [10.0, 2.0, 10.0]));
        // Touching is not intersecting: Java's `AABB.intersects` is strict.
        assert!(!overlaps(user, [[10.6, 0.0, 0.0], [11.2, 1.8, 0.6]], [10.0, 2.0, 10.0]));
    }

    #[test]
    fn the_users_own_box_is_always_in_his_own_list() {
        let user = [[3.0, 64.0, -7.0], [3.6, 65.8, -6.4]];
        let found = within(user, &[user], [10.0, 2.0, 10.0]);
        assert_eq!(found, vec![0]);
    }

    #[test]
    fn the_effect_and_sound_names_are_the_java_ones() {
        assert_eq!(Sound::TotemUse.java(), "SoundEvents.TOTEM_USE");
        assert_eq!(Effect::MovementSpeed.java(), "MobEffects.MOVEMENT_SPEED");
        assert_eq!(Particle::Heart.java(), "ParticleTypes.HEART");
    }
}
