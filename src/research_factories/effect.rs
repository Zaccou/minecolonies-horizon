//! The research effect factory: two slots become one strength on a colony.
//!
//! Java reference: `api/research/factories/IResearchEffectFactory.java` — **50
//! lines, an interface with no implementation and no registration**. Measured over
//! the tree: `grep -rln "ResearchEffectFactory"` finds that one file, and the
//! initialiser registers two factories, not three
//! (`core/colony/requestsystem/init/StandardFactoryControllerInitializer.java:68-69`).
//!
//! # What the two slots say, and what they do not
//!
//! | Slot | Java's check | Line |
//! | --- | --- | --- |
//! | 0 | `context[0] instanceof String`, message "supposed to be an ItemStack!" | `:25-28` |
//! | 1 | `context[1] != null`, message "supposed to be an Object!" | `:30-33` |
//!
//! Two things are worth naming. The slot-0 message says **ItemStack** and the code
//! tests `String`; the slot-1 message says **Object** and nothing anywhere says
//! what the object should be. With no implementation to settle it, whoever writes
//! one decides. **The port decides `f64`** and says why: the only effect class in
//! the tree is `GlobalResearchEffect`, its numeric field is `double effect`
//! (`core/research/GlobalResearchEffect.java:60`), and both of its readers take a
//! double (`:93` from NBT, `:124-127` the getter). A mod that meant some other
//! object cannot be ported — that is `MANQUANT.md`, entry 4.
//!
//! # The naming, which is the whole reason this door is worth porting
//!
//! An effect has **three** names in Java and the port keeps two of them apart:
//!
//! | Held by | Spelling | Source |
//! | --- | --- | --- |
//! | the tree's row (`Unlock::effect`) | `levelingmultiplier` | `research::tree` |
//! | `GlobalResearchEffect.getId()` | `minecolonies:effects/levelingmultiplier` | `ResearchConstants.java:129` |
//! | the colony's map (`Effects`) | `levelingmultiplier` | `ResearchEffectManager.java:34` |
//!
//! The factory is handed the **long** one and the manager is keyed by the **short**
//! one, so an effect applied under the id it arrived with is an effect nothing
//! reads: `Effects::strength` would answer 0.0 for it for ever while the map holds
//! a row with no reader. [`short_id`] is that conversion, and it is also the
//! inversion of `research_api::registry::effect_id_of`, the derivation the datagen
//! side uses. A test walks all 106 categories through both directions.

use crate::research::effect;
use crate::research::progress::Effects;

use super::{wrong, Fact, Factory, FactoryError};

/// The namespace and folder every effect id carries:
/// `new ResourceLocation(Constants.MOD_ID, "effects/" + path)`
/// (`ResearchConstants.java:105-181`, `AbstractResearchProvider.java:644`).
pub const PREFIX: &str = "minecolonies:effects/";

/// One effect at one strength, as the door declares it.
#[derive(Clone, Debug, PartialEq)]
pub struct Effect {
    /// The **short** path the colony's map is keyed by, `levelingmultiplier`.
    pub id: String,
    /// `GlobalResearchEffect.effect`, absolute: a level of the category's ladder,
    /// already turned into its number by the loader
    /// (`ResearchListener.java:467-471`), not the level itself.
    pub strength: f64,
}

/// Read the two slots — `getNewInstance(controller, token, context…)`
/// (`IResearchEffectFactory.java:18-38`).
///
/// Refuses three things Java's check cannot see: a `null` strength (Java refuses
/// it, `:30-33`), a strength that is NaN or infinite (`Math.abs(NaN) > x` is false,
/// so such an effect would never be overridden — `GlobalResearchEffect.java:130-133`
/// — and would poison every comparison for ever), and an id no category declares.
pub fn read(facts: &[Fact]) -> Result<Effect, FactoryError> {
    Factory::Effect.check(facts)?;

    let id = match &facts[0] {
        Fact::Id(text) => short_id(text)?.to_string(),
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Effect,
                slot: 0,
            })
        }
        _ => return Err(wrong(Factory::Effect, 0, facts, "an effect id")),
    };
    let strength = match &facts[1] {
        Fact::Number(value) if value.is_finite() => *value,
        Fact::Number(_) => {
            return Err(FactoryError::NotANumber {
                what: "an effect strength",
            })
        }
        Fact::Null => {
            return Err(FactoryError::Null {
                factory: Factory::Effect,
                slot: 1,
            })
        }
        _ => return Err(wrong(Factory::Effect, 1, facts, "a number")),
    };

    Ok(Effect { id, strength })
}

/// The short path of an effect id, however the caller spelled it: with the
/// `minecolonies:effects/` prefix the Java constants write, or bare as the tree's
/// rows spell it.
///
/// Refused: another namespace (`othermod:effects/x` — this port has no ladder for
/// it), and a path no category declares (`research::effect::category`), which is
/// the same refusal `Tree::load` makes for a row
/// (`tree::LoadError::UnknownEffect`).
pub fn short_id(text: &str) -> Result<&str, FactoryError> {
    let unknown = || FactoryError::UnknownEffect {
        id: text.to_string(),
    };
    let path = match text.strip_prefix(PREFIX) {
        Some(path) => path,
        // A bare name is the tree's own spelling; a colon means another namespace,
        // and there is no third form.
        None if text.contains(':') => return Err(unknown()),
        None => text,
    };
    match effect::category(path) {
        Some(category) => Ok(category.id),
        None => Err(unknown()),
    }
}

/// `applyEffect(effect)` on the colony's map — `ResearchEffectManager.java:32-45`,
/// which keeps the strongest by magnitude. Delegated, not re-implemented:
/// `Effects::apply` owns the rule (and equal keeps what is held, because Java's
/// `overrides` is a strict `>` on `Math.abs`, `GlobalResearchEffect.java:130-133`).
pub fn apply(effects: &mut Effects, effect: &Effect) {
    effects.apply(&effect.id, effect.strength);
}

impl Effect {
    /// Would this effect replace what the colony holds?
    ///
    /// The question `applyEffect` asks before putting (`:34-45`), asked from the
    /// outside: a caller who wants to log "this stronger effect wins" cannot read
    /// it out of [`Effects`], which only ever shows the winner.
    pub fn would_replace(&self, effects: &Effects) -> bool {
        self.strength.abs() > effects.strength(&self.id).abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::EFFECTS;
    use crate::research_api::registry::effect_id_of;

    /// Two spellings, one short path — and two ids that are refused because the
    /// port has no ladder behind them.
    #[test]
    fn the_id_is_the_short_path_however_it_is_spelled() {
        assert_eq!(
            short_id("minecolonies:effects/levelingmultiplier"),
            Ok("levelingmultiplier")
        );
        assert_eq!(short_id("levelingmultiplier"), Ok("levelingmultiplier"));
        for refused in [
            "minecolonies:effects/nosuchthing",
            "othermod:effects/levelingmultiplier",
            "minecolonies:levelingmultiplier",
            "",
        ] {
            assert_eq!(
                short_id(refused),
                Err(FactoryError::UnknownEffect {
                    id: refused.to_string()
                }),
                "{refused:?}"
            );
        }
    }

    /// The factory's naming is the exact inverse of the derivation the datagen side
    /// uses: `effect_id_of` writes `ns:effects/path`, `short_id` reads it back — for
    /// all 106 declared categories, so a category added on one side alone breaks it.
    #[test]
    fn the_short_path_inverts_the_registry_derivation() {
        assert_eq!(EFFECTS.len(), 106);
        for category in EFFECTS {
            let long = effect_id_of(&format!("minecolonies:{}", category.id))
                .expect("a namespaced path derives");
            assert_eq!(long, format!("{PREFIX}{}", category.id));
            assert_eq!(short_id(&long), Ok(category.id));
        }
    }

    /// A `null` strength is Java's own refusal; a NaN is one Java cannot make and
    /// the port must, and a slot of the wrong class names the slot.
    #[test]
    fn a_null_a_nan_and_a_wrong_class_are_refused() {
        let id = Fact::Id("minecolonies:effects/levelingmultiplier".into());
        assert_eq!(
            read(&[id.clone(), Fact::Null]),
            Err(FactoryError::Null {
                factory: Factory::Effect,
                slot: 1,
            })
        );
        for poison in [f64::NAN, f64::INFINITY] {
            assert_eq!(
                read(&[id.clone(), Fact::Number(poison)]),
                Err(FactoryError::NotANumber {
                    what: "an effect strength",
                })
            );
        }
        assert_eq!(
            read(&[id.clone(), Fact::Text("0.25".into())]),
            Err(FactoryError::WrongType {
                factory: Factory::Effect,
                slot: 1,
                wanted: "a number",
                found: "a translation key",
            })
        );
        assert_eq!(
            read(&[Fact::Null, Fact::Number(0.25)]),
            Err(FactoryError::Null {
                factory: Factory::Effect,
                slot: 0,
            })
        );
    }

    /// The reason `short_id` exists: an effect applied under the id it arrived with
    /// is an effect nothing reads, and that is measurable on the map itself.
    #[test]
    fn the_effect_lands_where_the_colony_reads_it() {
        let mut effects = Effects::new();
        let effect = read(&[
            Fact::Id("minecolonies:effects/levelingmultiplier".into()),
            Fact::Number(0.5),
        ])
        .expect("two slots read");
        assert_eq!(effect.id, "levelingmultiplier");
        apply(&mut effects, &effect);
        assert_eq!(effects.strength("levelingmultiplier"), 0.5);
        assert_eq!(
            effects.strength("minecolonies:effects/levelingmultiplier"),
            0.0,
            "the long id is not the key"
        );
        assert_eq!(effects.len(), 1);
    }

    /// `applyEffect` keeps the strongest by magnitude, so an equal magnitude does
    /// not replace what is held and a negative of the same magnitude does not win
    /// either — `would_replace` says the same thing before the write.
    #[test]
    fn an_equal_magnitude_does_not_replace() {
        let mut effects = Effects::new();
        let held = Effect {
            id: "levelingmultiplier".into(),
            strength: 0.5,
        };
        apply(&mut effects, &held);
        assert!(!held.would_replace(&effects), "equal does not override");
        let stronger = Effect {
            id: "levelingmultiplier".into(),
            strength: 0.6,
        };
        assert!(stronger.would_replace(&effects));
        let mirrored = Effect {
            id: "levelingmultiplier".into(),
            strength: -0.6,
        };
        assert!(mirrored.would_replace(&effects), "magnitude, not value");
        apply(&mut effects, &mirrored);
        assert_eq!(effects.strength("levelingmultiplier"), -0.6);
        apply(&mut effects, &held);
        assert_eq!(
            effects.strength("levelingmultiplier"),
            -0.6,
            "the weaker one loses, whatever its sign"
        );
    }
}
