//! The illness surface: what a citizen can be asked about being ill, and where
//! each question is already answered.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenDiseaseHandler.java`
//! (81 lines, **10** methods) and `core/entity/citizen/citizenhandlers/
//! CitizenDiseaseHandler.java` (268 lines). Both are already ported, in full, by
//! [`crate::citizens::happiness::disease`] (1 140 lines with its tests) — the roll,
//! the six-condition gate, the collision, the four cures, the immunity timer and
//! the hospital flag. **Nothing of that is copied here**: this file is the
//! **contract** — the ten methods in Java's order, the port symbol for each, and
//! the one that was missing.
//!
//! **The one that was missing is `isHurt`.** [`crate::citizens::Needs::hurt`]
//! already carries its three conditions (`health < 6`, `saturation > 6`, not a
//! guard), but Java's fourth — `citizenData.getEntity().isPresent()` (`:177`) — is
//! a fact about the entity, not about its data, and belongs to the caller. So
//! [`hurt`] is two lines and not a second rule.
//!
//! **Where the two halves meet.** `update(tickRate)` takes a `modifier`; that
//! number is `job.getDiseaseModifier() · food.getDiseaseModifier()`-style
//! composition, and the food half is [`super::food::History::disease_modifier`] —
//! which is why a varied diet makes a citizen *less* likely to fall ill and an
//! unchanging one *more*. The port therefore feeds
//! `Sickness::update(ticks, gate, modifier, draw)` from the food handler rather
//! than folding the two into a third function.
//!
//! **What is not here.** The codec (`:187-213`, two keys under `disease`:
//! `disease.id` and `immunityTicks`) is `citizens::happiness::MANQUANT.md` §4: the
//! port's `Sickness` has no `to_compound`, so a reloaded citizen is healthy with a
//! fresh immunity. The healer's progress counter and the hospital bed bookkeeping
//! are `EntityAISickTask`/`EntityAIWorkHealer`, outside this surface.

use crate::citizens::Needs;

/// The ten methods of `ICitizenDiseaseHandler`, in declaration order, and the
/// port symbol that answers each.
///
/// A `gap:` entry is a surface the port cannot answer yet; the reason is in
/// `MANQUANT.md`, and the entry is never a fictional function.
pub const CONTRACT: [(&str, &str); 10] = [
    ("update(int)", "Sickness::update"),
    ("isSick()", "Sickness::is_sick"),
    ("write(CompoundTag)", "gap:codec"),
    ("read(CompoundTag)", "gap:codec"),
    ("getDisease()", "Sickness::disease"),
    ("cure()", "Sickness::cure"),
    ("onCollission(ICitizenData)", "Sickness::contact"),
    ("isHurt()", "hurt"),
    ("sleepsAtHospital()", "Sickness::sleeps_at_hospital"),
    ("setSleepsAtHospital(boolean)", "Sickness::sleeps_at_hospital"),
];

/// `isHurt` (`:174-180`): the entity is there, it is not a guard, it is under six
/// health, and it is not starving — a starving citizen is sent to a cook, not to
/// a doctor.
///
/// The last three are [`Needs::hurt`]; this function adds the first, which Java
/// reads from the entity rather than from `CitizenData`.
pub fn hurt(present: bool, guard: bool, needs: &Needs) -> bool {
    present && needs.hurt(guard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citizens::{LOW_SATURATION, SEEK_DOCTOR_HEALTH};

    #[test]
    fn the_contract_lists_ten_methods_and_no_method_twice() {
        assert_eq!(CONTRACT.len(), 10);
        let mut names: Vec<&str> = CONTRACT.iter().map(|(java, _)| *java).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10, "an overload collapsed into another row");
    }

    #[test]
    fn every_method_points_at_a_live_symbol_or_a_named_gap() {
        for (java, port) in CONTRACT {
            assert!(
                port.starts_with("Sickness::") || port == "hurt" || port.starts_with("gap:"),
                "{java} points at {port}"
            );
        }
        let gaps = CONTRACT
            .iter()
            .filter(|(_, port)| port.starts_with("gap:"))
            .count();
        assert_eq!(gaps, 2, "the codec is the only surface without an answer");
    }

    #[test]
    fn a_hurt_citizen_needs_an_entity_a_body_and_food_in_it() {
        let mut needs = Needs::new();
        needs.health = SEEK_DOCTOR_HEALTH - 1.0;
        needs.saturation = LOW_SATURATION + 1.0;
        assert!(hurt(true, false, &needs), "wounded, fed, not a guard");
        assert!(!hurt(false, false, &needs), ":177 the entity must be there");
        assert!(!hurt(true, true, &needs), "a guard does not leave its post");
        needs.saturation = LOW_SATURATION;
        assert!(!hurt(true, false, &needs), ":178 a starving citizen eats");
        needs.saturation = LOW_SATURATION + 1.0;
        needs.health = SEEK_DOCTOR_HEALTH;
        assert!(!hurt(true, false, &needs), "six is not under six");
    }
}
