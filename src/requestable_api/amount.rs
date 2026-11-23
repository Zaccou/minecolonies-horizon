//! Le couple de comptes de tout demandable : ce qu'on demande, et ce qui suffit.
//!
//! Java : `getCount`/`getMinimumCount` (`IDeliverable.java:24`, `:31`), et les
//! deux champs `count`/`minCount` de `Stack.java:57-62`, `StackList.java:91-96`,
//! `RequestTag.java:52-57`, `Food.java:39-40`, `Burnable.java:32`. `Tool` n'en a
//! aucun : ses deux méthodes rendent `1` en dur (`Tool.java:190-200`).
//!
//! # Pourquoi un seul type pour les cinq
//!
//! Parce que la source les traite de trois façons différentes, et que deux des
//! trois sont fausses :
//!
//! | Classe | Ce qu'elle fait du minimum | Ligne |
//! | --- | --- | --- |
//! | `Stack` | `Math.min(minCount, count)` — ramène en silence | `:177` |
//! | `StackList` | recopie tel quel, sans borne | `:180` |
//! | `RequestTag` | recopie tel quel, sans borne | `:95` |
//! | `Food`, `Burnable` | `1` en dur | `Food.java:208-211`, `Burnable.java:137-141` |
//!
//! Les deux dernières lignes du tableau disent pourquoi un minimum au-dessus du
//! total est un vrai défaut et pas une coquetterie : la complétion d'une requête
//! se juge sur le **minimum** (`BuildingRequestResolver.java:93`, `:125`,
//! `AbstractWarehouseRequestResolver.java:122`, `:216`), donc un `StackList` qui
//! demande `minCount = 9` pour `count = 8` attend un neuvième objet que personne
//! ne demandera jamais. Ailleurs, le code se protège à la main :
//! `AbstractEntityAIBasic.java:1735` ramène le minimum à ce qui est là.
//!
//! # Ce qui n'est pas ici
//!
//! La taille de pile maximale. `Stack.java:90` et `StackList.java:170` bornent le
//! compte à `stack.getMaxStackSize()`, qui est une propriété du registre d'objets :
//! c'est une question d'hôte, elle est dans `MANQUANT.md` §2, et le compte vient
//! de l'appelant qui a lu la pile.

use super::{Kind, Refusal};

/// Un total et un plancher, `1 ≤ min_count ≤ count`.
///
/// La forme même de la structure interdit les trois valeurs que Java laisse
/// passer : pas de compte nul, pas de minimum nul, pas de minimum au-dessus du
/// total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amount {
    count: u32,
    min_count: u32,
}

impl Amount {
    /// Le couple explicite — `new Stack(stack, count, minCount)` (`:101-104`).
    ///
    /// Refuse plutôt que de borner : `Stack.java:177` ramène en silence, ce qui
    /// rend invisible un appelant qui s'est trompé de sens ; `StackList.java:180`
    /// ne borne pas du tout, ce qui donne une requête immortelle.
    pub fn new(kind: Kind, count: u32, min_count: u32) -> Result<Self, Refusal> {
        if count == 0 {
            return Err(Refusal::EmptyQuantity { kind });
        }
        if min_count == 0 {
            // « Rien qui arrive suffit » : la complétion se juge sur le minimum
            // (`AbstractWarehouseRequestResolver.java:216`), donc la requête se
            // résoudrait vide.
            return Err(Refusal::EmptyMinimum { kind });
        }
        if min_count > count {
            return Err(Refusal::MinimumAboveTotal { count, min_count });
        }
        Ok(Self { count, min_count })
    }

    /// « Tout d'un coup » — le constructeur court (`Stack.java:88-91`,
    /// `RequestTag.java:65-68`, `StackList.java:110-113`) : le minimum vaut le
    /// total.
    pub fn all(kind: Kind, count: u32) -> Result<Self, Refusal> {
        Self::new(kind, count, count)
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn min_count(&self) -> u32 {
        self.min_count
    }

    /// La même paire pour un autre total, le plancher ramené à ce qu'il peut être
    /// — `copyWithCount` (`Stack.java:337-340` repasse `this.minCount`, que le
    /// constructeur ramène). Le refus est celui de [`Self::new`]: une copie plus
    /// petite que le plancher est une demande impossible, pas une demande à
    /// borner.
    pub fn with_count(&self, kind: Kind, count: u32) -> Result<Self, Refusal> {
        Self::new(kind, count, self.min_count.min(count))
    }

    /// La règle de complétion : `totalAvailable >= getMinimumCount()`
    /// (`BuildingRequestResolver.java:125`, `AbstractWarehouseRequestResolver.java:216`).
    /// Rendue une fois, ici, plutôt que dans chaque résolveur.
    pub fn suffices(&self, delivered: u32) -> bool {
        delivered >= self.min_count
    }

    /// Si le total est atteint : ce qu'un résolveur vise, pas ce qui suffit.
    pub fn complete(&self, delivered: u32) -> bool {
        delivered >= self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_total_of_zero_is_refused_for_every_kind() {
        // `new Food(0, …)` (`Food.java:47`) construit sans broncher un demandable
        // de zéro objet ; `Stack.java:222-228` y arrive aussi par la clé `size`
        // absente.
        for kind in [Kind::Stack, Kind::StackList, Kind::RequestTag, Kind::Food, Kind::Burnable] {
            assert_eq!(
                Amount::all(kind, 0),
                Err(Refusal::EmptyQuantity { kind }),
                "{}",
                kind.class_name()
            );
        }
    }

    #[test]
    fn a_minimum_above_the_total_is_refused_instead_of_clamped() {
        assert_eq!(
            Amount::new(Kind::StackList, 8, 9),
            Err(Refusal::MinimumAboveTotal { count: 8, min_count: 9 })
        );
        // `Stack.java:177` ramènerait à 8 en silence : le port dit non.
        assert!(Amount::new(Kind::Stack, 8, 9).is_err());
    }

    #[test]
    fn a_minimum_of_zero_is_refused_too() {
        // Aucun Java de ce dossier ne construit un minimum nul à la main, mais
        // `RequestTag.deserialize` (`:254-260`) le fait depuis un `Count` NBT
        // absent : `getInt` rend 0.
        assert_eq!(
            Amount::new(Kind::RequestTag, 8, 0),
            Err(Refusal::EmptyMinimum { kind: Kind::RequestTag })
        );
    }

    #[test]
    fn the_short_constructor_makes_the_minimum_the_total() {
        let amount = Amount::all(Kind::Stack, 5).expect("a count");
        assert_eq!(amount.count(), 5);
        assert_eq!(amount.min_count(), 5);
    }

    #[test]
    fn suffices_is_the_minimum_and_complete_is_the_total() {
        // `8 ladders, minimum 3` : trois suffisent, huit terminent.
        let amount = Amount::new(Kind::Stack, 8, 3).expect("a count");
        assert!(!amount.suffices(2));
        assert!(amount.suffices(3));
        assert!(amount.suffices(8));
        assert!(!amount.complete(7));
        assert!(amount.complete(8));
        assert!(amount.complete(9), "over-delivery still completes");
    }

    #[test]
    fn a_smaller_copy_brings_the_minimum_down_with_it() {
        let amount = Amount::new(Kind::Stack, 8, 3).expect("a count");
        let smaller = amount.with_count(Kind::Stack, 2).expect("a count");
        assert_eq!(smaller.count(), 2);
        assert_eq!(smaller.min_count(), 2, "Stack.java:177 again, but named");
        let bigger = amount.with_count(Kind::Stack, 9).expect("a count");
        assert_eq!(bigger.min_count(), 3, "a bigger copy keeps the floor");
    }

    #[test]
    fn a_copy_to_zero_is_the_same_refusal_as_a_fresh_zero() {
        let amount = Amount::all(Kind::Stack, 4).expect("a count");
        assert_eq!(
            amount.with_count(Kind::Stack, 0),
            Err(Refusal::EmptyQuantity { kind: Kind::Stack })
        );
    }
}
