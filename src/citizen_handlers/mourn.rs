//! Who died, and whether this citizen is in mourning.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenMournHandler.java`
//! (66 lines, 9 methods) and `core/entity/citizen/citizenhandlers/
//! CitizenMournHandler.java` (104 lines).
//!
//! **Two fields that look like one fact and are not.** [`Mourning::should_mourn`]
//! is `!deceasedCitizens.isEmpty()` (`:96-99`) and [`Mourning::is_mourning`] is a
//! boolean of its own (`:60`, `:90-94`). Nothing links them: the funeral AI reads
//! `shouldMourn`, sets `setMourning(true)`, and clearing the deceased list on the
//! way out does **not** stop the citizen from mourning — the flag survives, and
//! that is what a save writes (`:46`). A port that derived one from the other
//! would end a wake early.
//!
//! **A `Set<String>` of names, saved as a list of strings.** `HashSet` in Java
//! (`:23`), so the order of the saved list is whatever iteration gave; this port
//! uses `BTreeSet`, which saves the same set in name order. The difference is
//! invisible to every reader — the set is compared, never indexed — and it makes
//! two saves of the same dead comparable in a test.
//!
//! **Nothing adds a name but the caller.** No death hook writes here; the
//! colony's death path does, for every citizen that knew the dead one. This file
//! therefore holds no rule about *who* counts as related — only the bookkeeping,
//! which is all Java's handler has.
//!
//! **Saved under `mourning` and `deceased`** (`NbtTagConstants.java:79-80`). The
//! codec accepts an absent key — `getBoolean`/`getList` answer `false`/empty — but
//! refuses a tag of the wrong kind instead of reading it as one.

use std::collections::BTreeSet;

use mod_api::{Compound, Tag};

use crate::network::common::{boolean, texts};

/// `TAG_MOURNING` (`NbtTagConstants.java:79`).
pub const KEY_MOURNING: &str = "mourning";
/// `TAG_DECEASED` (`:80`).
pub const KEY_DECEASED: &str = "deceased";

/// Why a saved mourning record cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The key is there, and is not what Java's reader asks for: one byte for
    /// `mourning`, a list of strings for `deceased`.
    Field { key: &'static str },
}

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Field { .. } => "citizen_handlers.refusal.field",
        }
    }
}

/// `CitizenMournHandler`'s two fields, and the nine methods over them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Mourning {
    deceased: BTreeSet<String>,
    mourning: bool,
}

impl Mourning {
    /// A citizen that has lost nobody and is not mourning (`:23-24`).
    pub fn new() -> Mourning {
        Mourning::default()
    }

    /// `addDeceasedCitizen` (`:41-44`): a set, so the same name twice is one loss.
    pub fn add(&mut self, name: &str) {
        self.deceased.insert(name.to_owned());
    }

    /// `removeDeceasedCitizen` (`:52-55`).
    pub fn remove(&mut self, name: &str) {
        self.deceased.remove(name);
    }

    /// `clearDeceasedCitizen` (`:58-61`): the loss list only, **not** the flag.
    pub fn clear(&mut self) {
        self.deceased.clear();
    }

    /// `getDeceasedCitizens` (`:46-50`), in name order.
    pub fn deceased(&self) -> &BTreeSet<String> {
        &self.deceased
    }

    /// `shouldMourn` (`:64-67`): there is somebody to mourn.
    pub fn should_mourn(&self) -> bool {
        !self.deceased.is_empty()
    }

    /// `isMourning` (`:69-72`): the funeral is happening.
    pub fn is_mourning(&self) -> bool {
        self.mourning
    }

    /// `setMourning` (`:74-77`).
    pub fn set_mourning(&mut self, mourning: bool) {
        self.mourning = mourning;
    }

    /// `write` (`:45-56`): the flag, then the names.
    pub fn to_compound(&self) -> Compound {
        let names: Vec<String> = self.deceased.iter().cloned().collect();
        Compound::from([
            (KEY_MOURNING.into(), boolean(self.mourning)),
            (KEY_DECEASED.into(), texts(&names)),
        ])
    }

    /// `read` (`:42-44`). Absent keys are a fresh record; a wrong kind is named.
    pub fn from_compound(data: &Compound) -> Result<Mourning, Refusal> {
        let mut mourning = Mourning::new();
        if let Some(tag) = data.get(&KEY_MOURNING.into()) {
            let Tag::Byte(flag) = tag else {
                return Err(Refusal::Field {
                    key: KEY_MOURNING,
                });
            };
            mourning.mourning = *flag != 0;
        }
        if let Some(tag) = data.get(&KEY_DECEASED.into()) {
            let Tag::List(entries) = tag else {
                return Err(Refusal::Field {
                    key: KEY_DECEASED,
                });
            };
            for entry in entries {
                let Tag::String(text) = entry else {
                    return Err(Refusal::Field {
                        key: KEY_DECEASED,
                    });
                };
                mourning.deceased.insert(text.to_string_lossy());
            }
        }
        Ok(mourning)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loss_is_a_set_and_the_flag_is_its_own_field() {
        let mut mourning = Mourning::new();
        assert!(!mourning.should_mourn());
        mourning.add("Cato");
        mourning.add("Cato");
        assert_eq!(mourning.deceased().len(), 1, "a HashSet, so twice is once");
        assert!(mourning.should_mourn());

        mourning.remove("Cato");
        assert!(!mourning.should_mourn());
        mourning.add("Alma");
        mourning.add("Brutus");
        assert_eq!(
            mourning.deceased().iter().cloned().collect::<Vec<_>>(),
            ["Alma", "Brutus"],
            "BTreeSet saves the same set in name order"
        );
        mourning.clear();
        assert!(!mourning.should_mourn());
    }

    #[test]
    fn clearing_the_dead_does_not_end_the_funeral() {
        let mut mourning = Mourning::new();
        mourning.add("Cato");
        mourning.set_mourning(true);
        mourning.clear();
        assert!(!mourning.should_mourn(), "nobody left to mourn");
        assert!(
            mourning.is_mourning(),
            "the two fields are independent (:60, :90-94)"
        );
    }

    #[test]
    fn the_codec_round_trips_the_flag_and_the_names() {
        let mut mourning = Mourning::new();
        mourning.add("Cato");
        mourning.add("Alma");
        mourning.set_mourning(true);
        let saved = mourning.to_compound();
        assert_eq!(Mourning::from_compound(&saved), Ok(mourning));
    }

    #[test]
    fn absent_keys_are_a_fresh_record_and_a_wrong_kind_is_refused() {
        assert_eq!(
            Mourning::from_compound(&Compound::new()),
            Ok(Mourning::new()),
            "getBoolean / getList answer false / empty"
        );
        assert_eq!(
            Mourning::from_compound(&Compound::from([(KEY_MOURNING.into(), Tag::Int(1))])),
            Err(Refusal::Field {
                key: KEY_MOURNING
            })
        );
        assert_eq!(
            Mourning::from_compound(&Compound::from([(
                KEY_DECEASED.into(),
                Tag::List(vec![Tag::Int(1)])
            )])),
            Err(Refusal::Field {
                key: KEY_DECEASED
            })
        );
    }

    #[test]
    fn a_death_written_twice_reads_back_as_one_name() {
        let saved = Compound::from([(
            KEY_DECEASED.into(),
            Tag::List(vec![
                crate::network::common::text("Cato"),
                crate::network::common::text("Cato"),
            ]),
        )]);
        let mourning = Mourning::from_compound(&saved).expect("two strings are a list");
        assert_eq!(mourning.deceased().len(), 1);
    }
}
