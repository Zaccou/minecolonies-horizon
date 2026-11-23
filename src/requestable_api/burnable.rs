//! Une demande de carburant : un compte, et « ça brûle ».
//!
//! Java : `Burnable.java` (185 lignes).
//!
//! # La règle tient en un appel
//!
//! `matches` est `FurnaceBlockEntity.isFuel(stack)` (`:113-117`) et rien d'autre :
//! cette demande ne nomme aucun objet, ne porte aucun drapeau de comparaison et ne
//! connaît ni NBT ni dégâts. Trois fourneaux qui demandent du carburant demandent
//! exactement la même chose, et le premier objet combustible venu répond — charbon,
//! bûche, seau de lave, canne à sucre.
//!
//! **Ce que `isFuel` n'est pas.** Ce n'est pas un tag : en 1.20.1 c'est une
//! **recette** (`minecraft:fuel`), donc une donnée du monde qui peut avoir été
//! modifiée par un pack. C'est pourquoi la question est dans
//! [`Facts::is_fuel`](super::Facts::is_fuel) et pas dans une table de ce module.
//!
//! # Le minimum est 1, en dur
//!
//! `getMinimumCount()` rend `1` (`:137-141`), jamais le compte : demander soixante-
//! quatre charbons pour un four qui tourne est une réserve, pas un besoin strict.
//!
//! # Une copie perd le résultat
//!
//! `copyWithCount` (`:125-129`) construit `new Burnable(newCount)` — le constructeur
//! à un argument, qui repart d'une pile vide. Le résultat choisi pour l'ancien
//! compte est donc abandonné, comme pour `Food` et contrairement à `Stack` et
//! `StackList`, qui le repassent. La source n'est pas homogène ; le port suit chaque
//! classe.

use super::{Amount, Facts, Kind, Refusal};
use crate::crafting::ItemId;

/// Une demande de combustible — `Burnable.java:20-43`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Burnable {
    amount: Amount,
    result: Option<ItemId>,
}

impl Burnable {
    /// `new Burnable(count)` (`:37`).
    ///
    /// Le minimum vaut `1` (`:137-141`), pas le compte : c'est la seule des deux
    /// piles qui ne peut pas demander « tout d'un coup ».
    pub fn new(count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            amount: Amount::new(Kind::Burnable, count, 1)?,
            result: None,
        })
    }

    pub fn amount(&self) -> Amount {
        self.amount
    }

    /// `getCount()` (`:131-135`).
    pub fn count(&self) -> u32 {
        self.amount.count()
    }

    /// `getMinimumCount()` (`:137-141`) : toujours `1`.
    pub fn min_count(&self) -> u32 {
        1
    }

    /// `getResult()` (`:143-148`) / `setResult` (`:119-123`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `matches()` (`:113-117`) : `FurnaceBlockEntity.isFuel(stack)`.
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        facts.is_fuel(item)
    }

    /// `copyWithCount` (`:125-129`) : `new Burnable(newCount)`, donc **sans le
    /// résultat**.
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        Self::new(count)
    }

    /// `equals` (`:150-170`) : le compte et le résultat. Il n'y a rien d'autre à
    /// comparer — pas de type, pas de plage, pas d'exclusions.
    pub fn same_request_as(&self, other: &Burnable) -> bool {
        self.count() == other.count() && self.result == other.result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::NoFacts;

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    /// Un four qui brûle le charbon et le bois, et rien d'autre.
    struct Hearth;

    impl crate::crafting::Facts for Hearth {
        fn in_tag(&self, _tag: &str, _item: &ItemId) -> bool {
            false
        }
        fn food(&self, _item: &ItemId) -> Option<crate::crafting::Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    impl Facts for Hearth {
        fn is_fuel(&self, item: &ItemId) -> bool {
            matches!(
                item.name().as_str(),
                "minecraft:coal" | "minecraft:oak_log" | "minecraft:lava_bucket"
            )
        }
        fn smelting_result(&self, _item: &ItemId) -> Option<ItemId> {
            None
        }
        fn equipment_level(
            &self,
            _kind: crate::requestable_api::EquipmentKind,
            _item: &ItemId,
        ) -> Option<i32> {
            None
        }
        fn shares_tag(&self, _a: &ItemId, _b: &ItemId) -> bool {
            false
        }
        fn max_enchantment_level(&self, _item: &ItemId) -> i32 {
            0
        }
    }

    #[test]
    fn anything_that_burns_answers() {
        let fuel = Burnable::new(16).expect("a request");
        assert!(fuel.matches(&id("minecraft:coal"), &Hearth));
        assert!(fuel.matches(&id("minecraft:oak_log"), &Hearth));
        assert!(fuel.matches(&id("minecraft:lava_bucket"), &Hearth));
        assert!(!fuel.matches(&id("minecraft:cobblestone"), &Hearth));
        // Sans monde, aucune recette de carburant n'existe.
        assert!(!fuel.matches(&id("minecraft:coal"), &NoFacts));
    }

    #[test]
    fn one_item_is_enough_however_many_were_asked_for() {
        // `Burnable.java:137-141` : `1` en dur.
        let fuel = Burnable::new(64).expect("a request");
        assert_eq!(fuel.count(), 64);
        assert_eq!(fuel.min_count(), 1);
        assert!(fuel.amount().suffices(1));
        assert!(!fuel.amount().complete(63));
    }

    #[test]
    fn a_copy_forgets_the_item_that_was_chosen() {
        // `:125-129` : `new Burnable(newCount)`, pas `new Burnable(newCount, result)`.
        let mut fuel = Burnable::new(16).expect("a request");
        fuel.set_result(id("minecraft:coal"));
        let copy = fuel.copy_with_count(8).expect("a copy");
        assert_eq!(copy.count(), 8);
        assert_eq!(copy.result(), None);
        assert_eq!(
            fuel.copy_with_count(0),
            Err(Refusal::EmptyQuantity { kind: Kind::Burnable })
        );
    }

    #[test]
    fn equality_is_the_count_and_the_chosen_item() {
        // `:150-170`.
        let sixteen = Burnable::new(16).expect("a request");
        assert!(!sixteen.same_request_as(&Burnable::new(8).expect("a request")));
        let mut chosen = sixteen.clone();
        chosen.set_result(id("minecraft:coal"));
        assert!(!sixteen.same_request_as(&chosen));
    }
}
