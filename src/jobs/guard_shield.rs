//! The guard's raised shield: which damage a knight or a cavalryman does not
//! take, and the colony banner the raised shield carries.
//!
//! Java reference: `core/colony/jobs/guard/JobKnight.java:80-101`
//! (`ignoresDamage`, explosions only) and
//! `core/colony/jobs/guard/JobCavalry.java:114-139` (`ignoresDamage`,
//! explosions **or** projectiles, plus `decreaseSaturationForContinuousAction`
//! at `:135`). Both gate on the same two conditions: the `SHIELD_USAGE`
//! research effect is above zero, and a shield is in the citizen's inventory.
//! Both then put the shield in the off hand, start using it, and write the
//! colony flag's layers into the shield under `TAG_BANNER_PATTERNS`
//! (`JobKnight.java:90-97`, `JobCavalry.java:120-133`).
//!
//! **A rule, not a hook.** Nothing here touches a host, an inventory or an
//! item stack: the caller hands in the job, the damage kind, the research
//! effect ([`crate::entity_ai::facts::Research::shield_usage`]) and whether a
//! shield was found, and gets the answer back. Wiring that answer into
//! `living_damage_pre` is future work: the host receives neither the damage
//! type's tags nor a way to read them yet (`src/permissions_api/MANQUANT.md`
//! §10, `src/cavalry/MANQUANT.md:141`), so no caller can build a
//! [`DamageKind`] from a live damage source today. The shield's own
//! `TAG_BANNER_PATTERNS` write into an item's NBT is likewise not done here:
//! [`shield_banner`] only returns the layers that write will need, in order.

use crate::tile_entities::colony_flag::{BannerLayer, ColonyFlag};

use super::job::Job;

/// What a blow is made of, as far as the two shield rules read it.
///
/// Java asks the damage source two tag questions —
/// `damageSource.is(DamageTypeTags.IS_EXPLOSION)` and
/// `damageSource.is(DamageTypeTags.IS_PROJECTILE)` — and both `ignoresDamage`
/// implementations are written against those answers. This port names the
/// answers instead of carrying two booleans: one kind per tag, plus [`Other`]
/// for everything neither tag covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageKind {
    /// `DamageTypeTags.IS_EXPLOSION`.
    Explosion,
    /// `DamageTypeTags.IS_PROJECTILE`.
    Projectile,
    /// Neither tag: melee and every other damage type.
    Other,
}

impl DamageKind {
    /// `source.is(DamageTypeTags.IS_EXPLOSION)`.
    pub fn is_explosion(self) -> bool {
        matches!(self, DamageKind::Explosion)
    }

    /// `source.is(DamageTypeTags.IS_PROJECTILE)`.
    pub fn is_projectile(self) -> bool {
        matches!(self, DamageKind::Projectile)
    }
}

/// What a raised shield does to a blow it ignores (`JobKnight.java:80-101`,
/// `JobCavalry.java:114-139`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShieldResponse {
    /// The caller burns the guard's saturation
    /// (`worker.decreaseSaturationForContinuousAction()`,
    /// `JobCavalry.java:135`). Only the cavalryman pays it; the knight's rule
    /// has no such line.
    pub saturation: bool,
}

/// `ignoresDamage` (`JobKnight.java:80-101`, `JobCavalry.java:114-139`): does
/// this guard's raised shield make `damage` not hurt him?
///
/// `shield_usage` is the `SHIELD_USAGE` research effect
/// ([`crate::entity_ai::facts::Research::shield_usage`]) and `has_shield` is
/// the inventory search Java ends both rules with
/// (`InventoryUtils.findFirstSlotInItemHandlerWith(...)`).
///
/// `None` — the blow lands as usual — when the job is neither
/// [`Job::Knight`] nor [`Job::Cavalry`], when `shield_usage` is not above
/// zero, when no shield is carried, or when the kind is one this job does
/// not ignore: a knight shrugs off explosions only, so a projectile returns
/// `None` for him, while a cavalryman ignores both kinds. An ignored blow
/// returns `Some` with `saturation` set for the cavalryman only.
pub fn ignored(
    job: Job,
    damage: DamageKind,
    shield_usage: f64,
    has_shield: bool,
) -> Option<ShieldResponse> {
    if !(shield_usage > 0.0) || !has_shield {
        return None;
    }
    match job {
        Job::Knight => match damage {
            DamageKind::Explosion => Some(ShieldResponse { saturation: false }),
            DamageKind::Projectile | DamageKind::Other => None,
        },
        Job::Cavalry => match damage {
            DamageKind::Explosion | DamageKind::Projectile => {
                Some(ShieldResponse { saturation: true })
            }
            DamageKind::Other => None,
        },
        _ => None,
    }
}

/// The layers the raised shield carries (`JobKnight.java:90-97`,
/// `JobCavalry.java:120-133`): the colony flag's own layers, in the flag's
/// order, ready to be written under `TAG_BANNER_PATTERNS`.
///
/// The flag is the colony's stored layers
/// ([`ColonyFlag::layers`]) — the same list the flag block displays — copied
/// as they stand. No compound written by Java is read back: the port stores
/// the banner as data, so there is nothing to migrate.
pub fn shield_banner(flag: &ColonyFlag) -> Vec<BannerLayer> {
    flag.layers().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_answers_its_damage_type_tag() {
        // The two constants the Java rules test, and no third one.
        assert!(DamageKind::Explosion.is_explosion());
        assert!(!DamageKind::Explosion.is_projectile());
        assert!(DamageKind::Projectile.is_projectile());
        assert!(!DamageKind::Projectile.is_explosion());
        assert!(!DamageKind::Other.is_explosion());
        assert!(!DamageKind::Other.is_projectile());
    }

    #[test]
    fn knight_with_shield_usage_ignores_explosion_but_not_projectile() {
        assert_eq!(
            ignored(Job::Knight, DamageKind::Explosion, 1.0, true),
            Some(ShieldResponse { saturation: false })
        );
        assert_eq!(
            ignored(Job::Knight, DamageKind::Projectile, 1.0, true),
            None
        );
        assert_eq!(ignored(Job::Knight, DamageKind::Other, 1.0, true), None);
    }

    #[test]
    fn cavalry_with_shield_usage_ignores_explosion_and_projectile_and_pays_saturation() {
        let response = ShieldResponse { saturation: true };
        assert_eq!(
            ignored(Job::Cavalry, DamageKind::Explosion, 1.0, true),
            Some(response)
        );
        assert_eq!(
            ignored(Job::Cavalry, DamageKind::Projectile, 1.0, true),
            Some(response)
        );
        assert_eq!(ignored(Job::Cavalry, DamageKind::Other, 1.0, true), None);
    }

    #[test]
    fn without_shield_usage_no_damage_is_ignored_even_with_a_shield() {
        for job in [Job::Knight, Job::Cavalry] {
            for damage in [
                DamageKind::Explosion,
                DamageKind::Projectile,
                DamageKind::Other,
            ] {
                assert_eq!(ignored(job, damage, 0.0, true), None);
                assert_eq!(ignored(job, damage, -1.0, true), None);
            }
        }
    }

    #[test]
    fn without_a_shield_no_damage_is_ignored_even_with_shield_usage() {
        for job in [Job::Knight, Job::Cavalry] {
            for damage in [DamageKind::Explosion, DamageKind::Projectile] {
                assert_eq!(ignored(job, damage, 1.0, false), None);
            }
        }
    }

    #[test]
    fn a_job_without_the_shield_rule_never_ignores_damage() {
        for damage in [
            DamageKind::Explosion,
            DamageKind::Projectile,
            DamageKind::Other,
        ] {
            assert_eq!(ignored(Job::Builder, damage, 1.0, true), None);
        }
    }

    #[test]
    fn shield_banner_returns_the_flag_layers_in_order() {
        let layers = vec![
            BannerLayer::new("mc:cross", 14),
            BannerLayer::new("minecraft:border", 15),
        ];
        let mut flag = ColonyFlag::new();
        flag.set_layers(layers.clone());

        assert_eq!(shield_banner(&flag), layers);
    }
}
