//! The happiness surface: which modifier a saved name means, which ones a
//! citizen carries, and where the number comes from.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenHappinessHandler.java`
//! (74 lines, **8** methods) and `core/entity/citizen/citizenhandlers/
//! CitizenHappinessHandler.java` (312 lines). Ported in full by
//! [`crate::citizens::happiness`] — the ten birth modifiers, the five event ones,
//! the formula with its `NaN`, the fifteen-day threshold, the nightly pass. **None
//! of it is copied here**; this file is the contract and the one adapter Java has
//! that the port did not: `getModifier(String)`.
//!
//! **Why the adapter is needed.** Java's modifiers are kept in a
//! `Map<String, IHappinessModifier>` keyed by the string of
//! `HappinessConstants`, so the API, the save file and the town hall all speak
//! **names** (`"homelessness"`, `"raidwithoutdeath"`). The port keys them by
//! [`Source`], a closed enum — which is the better type and a different door. So
//! [`source`] is the translation, and its refusal is the one thing the enum buys:
//! a name that is not one of the fifteen is *named*, where Java silently keeps the
//! defaults (`CitizenHappinessHandler.java:174-181`).
//!
//! **`getModifiers()` has an order in this port and none in Java.** Java returns
//! the `HashMap`'s key list, whose order is arbitrary; [`names`] returns the
//! fifteen in `HappinessConstants`' declaration order, filtered to the ones
//! carried. Nothing reads the list positionally, and a stable order is what makes
//! two colonies comparable in a test.
//!
//! **What is not here.** The codec (`:160-198`; `citizens::happiness::MANQUANT.md`
//! §4), the cached value (`:43`, `:139` — dropped on purpose, recomputation is
//! cheaper than a dirty flag) and the chat lines a day end raises (`:124-131`).

use crate::citizens::happiness::{Happiness, Source};

/// The eight methods of `ICitizenHappinessHandler`, in declaration order.
pub const CONTRACT: [(&str, &str); 8] = [
    ("addModifier(IHappinessModifier)", "Happiness::add"),
    ("resetModifier(String)", "Happiness::reset"),
    ("getModifier(String)", "carries"),
    ("processDailyHappiness(ICitizenData)", "Happiness::night_fall"),
    ("getHappiness(IColony, ICitizenData)", "Happiness::total"),
    ("read(CompoundTag, boolean)", "gap:codec"),
    ("write(CompoundTag, boolean)", "gap:codec"),
    ("getModifiers()", "names"),
];

/// Why a name a caller passed is not a happiness modifier.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// Not one of the fifteen `HappinessConstants` ids. Java keeps the defaults
    /// and says nothing.
    UnknownModifier { name: String },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::UnknownModifier { .. } => "citizen_handlers.refusal.unknown_modifier",
        }
    }
}

/// `getModifier(String)`'s first half: the id a name means.
pub fn source(name: &str) -> Result<Source, Refusal> {
    Source::from_name(name).ok_or_else(|| Refusal::UnknownModifier {
        name: name.to_owned(),
    })
}

/// `getModifier(String)` (`:109-114`) as a question a caller can act on.
pub fn carries(happiness: &Happiness, name: &str) -> Result<bool, Refusal> {
    Ok(happiness.modifier(source(name)?).is_some())
}

/// `getModifiers()` (`:200-203`): every id in force, in declaration order.
pub fn names(happiness: &Happiness) -> Vec<&'static str> {
    Source::ALL
        .iter()
        .filter(|source| happiness.modifier(**source).is_some())
        .map(|source| source.name())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citizens::happiness::Modifier;

    #[test]
    fn the_contract_lists_eight_methods_and_no_method_twice() {
        assert_eq!(CONTRACT.len(), 8);
        let mut methods: Vec<&str> = CONTRACT.iter().map(|(java, _)| *java).collect();
        methods.sort_unstable();
        methods.dedup();
        assert_eq!(methods.len(), 8);
        assert_eq!(
            CONTRACT
                .iter()
                .filter(|(_, port)| *port == "gap:codec")
                .count(),
            2,
            "read and write are the only gaps"
        );
    }

    #[test]
    fn every_method_points_at_a_live_symbol_or_a_named_gap() {
        for (java, port) in CONTRACT {
            assert!(
                port.starts_with("Happiness::") || port == "carries" || port == "names"
                    || port.starts_with("gap:"),
                "{java} points at {port}"
            );
        }
    }

    #[test]
    fn a_name_is_one_of_the_fifteen_or_it_is_refused_by_name() {
        assert_eq!(source("homelessness"), Ok(Source::Homelessness));
        assert_eq!(source("raidwithoutdeath"), Ok(Source::RaidWithoutDeath));
        match source("boredom") {
            Err(refusal) => {
                assert_eq!(refusal.name(), "citizen_handlers.refusal.unknown_modifier");
                assert_eq!(
                    refusal,
                    Refusal::UnknownModifier {
                        name: "boredom".to_owned()
                    }
                );
            }
            Ok(source) => panic!("boredom is not a modifier, got {source:?}"),
        }
    }

    #[test]
    fn a_fresh_citizen_carries_the_ten_of_its_birth_in_declaration_order() {
        let happiness = Happiness::new();
        let carried = names(&happiness);
        assert_eq!(carried.len(), 10, "CitizenHappinessHandler.java:53-80");
        assert_eq!(carried.first(), Some(&"homelessness"));
        assert!(carries(&happiness, "slepttonight").unwrap());
        assert!(
            !carries(&happiness, "damage").unwrap(),
            "the event modifiers are not in force before the event"
        );
    }

    #[test]
    fn an_event_modifier_joins_the_list_and_a_reset_does_not_remove_it() {
        let mut happiness = Happiness::new();
        happiness.add(Modifier::damage());
        assert_eq!(names(&happiness).len(), 11);
        assert!(carries(&happiness, "damage").unwrap());

        happiness.reset(Source::SleptTonight);
        assert_eq!(names(&happiness).len(), 11, ":99 resets a counter, not a list");
        assert_eq!(
            carries(&happiness, "boredom"),
            Err(Refusal::UnknownModifier {
                name: "boredom".to_owned()
            })
        );
    }
}
