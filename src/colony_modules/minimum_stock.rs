//! `IMinimumStockModule` : la liste des objets qu'une hutte garde en stock minimal.
//!
//! Java : `api/colony/buildings/modules/IMinimumStockModule.java:17,25,32`
//! (`removeMinimumStock`, `addMinimumStock`, `isStocked`) et
//! `core/colony/buildings/modules/MinimumStockModule.java:44` (`STOCK_PER_LEVEL = 5`),
//! `:56-61` (la taille : `level * 5`, multipliée par la recherche dans Java).
//! Le plafond n'est pas recounté ici : [`MinimumStock::capacity`] lit
//! `Capacity::StockPerLevel` (`src/colony_buildings/capacity.rs:51,149`), sans
//! strength de recherche — cinq entrées par niveau, comme le ticket le fixe.
//!
//! **Ce que ce module ne porte toujours pas.** La sauvegarde — voir
//! `MANQUANT.md` §10 : aucun contrat de persistance de module n'existe encore
//! dans ce dossier. La quantité rangée par entrée et le tick qui décide des
//! demandes (`MinimumStockModule.java:49`, `:64-71`, `:108-140`) y sont :
//! [`MinimumStock::add`] prend la quantité en piles, [`MinimumStock::tick`]
//! rend les décisions [`Tick::Open`] / [`Tick::Cancel`] sans appeler l'hôte —
//! l'appelant crée ou annule la demande, et tient le jeton de la sienne.
//!
//! **La forme est celle des modules typés du crate** : comme
//! `impl ModuleRef for Slot` (`building_container.rs:58`) et
//! `impl ModuleRef for EntityList` (`container.rs:83`), celui-ci déclare sa clé
//! (`min_stock`, `ModuleKey::MinStock`) et sa famille
//! (`Family::MinimumStock`), et se range dans un `Container` sans méthode
//! nouvelle.

use crate::colony_buildings::{Capacity, ModuleKey, Refusal};
use crate::inventory::ItemName;

use super::container::{Family, ModuleRef};

/// Un module `min_stock` : les objets gardés en stock minimal, dans l'ordre où
/// ils ont été rangés, chacun avec sa quantité en piles, et le niveau qui fixe
/// combien il en tient.
///
/// L'identité d'un objet gardé est son nom (`ItemName`) : c'est ce que
/// `isStocked` compare dans Java (`MinimumStockModule.java:146-150`, la clé
/// `ItemStorage` de la map `:49`). La valeur rangée à côté est une quantité en
/// piles (`MinimumStockModule.java:49`, `:64-71`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumStock {
    level: i32,
    stocked: Vec<(ItemName, i32)>,
}

impl MinimumStock {
    /// Un module vide pour une hutte au `level` donné : aucun objet rangé.
    pub fn new(level: i32) -> MinimumStock {
        MinimumStock { level, stocked: Vec::new() }
    }

    /// Le niveau de la hutte, tel qu'il a été donné à la construction.
    pub fn level(&self) -> i32 {
        self.level
    }

    /// Combien d'objets ce module tient à ce niveau : `level * 5`, lu par
    /// `Capacity::StockPerLevel` (`capacity.rs:149`) plutôt que recounté, et
    /// sans la recherche `minimumstockmultiplier` que Java multiplie à
    /// `:60`. Un niveau négatif vaut 0, comme `Capacity::at`.
    pub fn capacity(&self) -> i32 {
        Capacity::StockPerLevel.at(self.level)
    }

    /// Les objets rangés et leur quantité en piles, dans l'ordre de rangement.
    pub fn stocked(&self) -> &[(ItemName, i32)] {
        &self.stocked
    }

    /// La quantité en piles rangée pour `item`, ou `None` s'il n'est pas gardé.
    pub fn quantity_of(&self, item: &ItemName) -> Option<i32> {
        self.stocked
            .iter()
            .find(|(held, _)| held == item)
            .map(|(_, quantity)| *quantity)
    }

    pub fn len(&self) -> usize {
        self.stocked.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stocked.is_empty()
    }

    /// Ranger `item` avec sa quantité `quantity` en piles, et rendre la place
    /// qu'il occupe : son index dans [`Self::stocked`].
    ///
    /// Un objet déjà rangé met à jour sa quantité, rend son index existant et
    /// ne prend pas de place — Java range par
    /// `containsKey(item) || size() < size()` et `put` la nouvelle quantité
    /// (`MinimumStockModule.java:66-69`), donc ce cas passe même la liste
    /// pleine. Un objet nouveau au-delà de [`Self::capacity`] est refusé par
    /// `Refusal::Full { key: ModuleKey::MinStock, capacity, held }` — la clé
    /// dont le nom est `min_stock` (`key.rs:83`).
    pub fn add(&mut self, item: ItemName, quantity: i32) -> Result<usize, Refusal> {
        if let Some(at) = self.stocked.iter().position(|(held, _)| held == &item) {
            self.stocked[at].1 = quantity;
            return Ok(at);
        }
        let capacity = self.capacity();
        let held = self.stocked.len() as i32;
        if held >= capacity {
            return Err(Refusal::Full { key: ModuleKey::MinStock, capacity, held });
        }
        self.stocked.push((item, quantity));
        Ok(self.stocked.len() - 1)
    }

    /// Retirer `item` de la liste, rendant sa place au plafond : à liste pleine,
    /// un objet de plus peut alors être rangé. Rend `true` si l'objet y était,
    /// `false` sinon — Java retire sans répondre
    /// (`MinimumStockModule.java:93`) ; le refus de requête qui suit, chez Java,
    /// n'est pas porté ici.
    pub fn remove(&mut self, item: &ItemName) -> bool {
        let Some(at) = self.stocked.iter().position(|(held, _)| held == item) else {
            return false;
        };
        self.stocked.remove(at);
        true
    }

    /// `isStocked` (`MinimumStockModule.java:146-150`) : cet objet est-il déjà
    /// rangé dans ce module ?
    pub fn is_stocked(&self, item: &ItemName) -> bool {
        self.stocked.iter().any(|(held, _)| held == item)
    }

    /// Le tick de la colonie (`MinimumStockModule.java:108-140`) : pour chaque
    /// objet rangé, comparer la cible (`quantité * taille de pile maximale`,
    /// `:120`) à ce que la hutte possède déjà (`facts`, voir [`TickFacts`]) et
    /// rendre les décisions à appliquer, dans l'ordre de rangement :
    ///
    /// - [`Tick::Open`] quand le manque (`target - possédé`) dépasse le seuil
    ///   — `target / 4` si l'effet `MIN_ORDER` est positif, `0` sinon (`:127`)
    ///   — et qu'aucune demande n'est déjà ouverte pour cet objet (`:128-134`) :
    ///   la quantité demandée est `min(taille de pile maximale, manque)` (`:130`) ;
    /// - [`Tick::Cancel`] quand le manque est nul ou négatif et qu'une demande
    ///   est ouverte pour cet objet (`:135-139`) : [`Tick::Cancel`] nomme
    ///   l'objet, pas le jeton — c'est l'appelant qui tient le jeton de sa
    ///   demande ouverte.
    ///
    /// Un objet rangé sans fait dans `facts` est ignoré : le module ne devine
    /// ni la quantité possédée ni la taille de pile. La garde Java « le bloc
    /// est-il chargé » (`:110`) reste à l'appelant, qui ne ticke que chargé.
    pub fn tick(&mut self, facts: &TickFacts) -> Vec<Tick> {
        let mut decisions = Vec::new();
        for (item, quantity) in &self.stocked {
            let Some(fact) = facts.items.iter().find(|fact| &fact.item == item) else {
                continue;
            };
            let target = quantity * fact.max_stack_size;
            let delta = target - fact.owned;
            let threshold = if facts.min_order_effect > 0.0 { target / 4 } else { 0 };
            let request_open = facts.open_requests.contains(item);
            if delta > threshold {
                if !request_open {
                    let qty = fact.max_stack_size.min(delta);
                    decisions.push(Tick::Open { item: item.clone(), qty });
                }
            } else if request_open && delta <= 0 {
                decisions.push(Tick::Cancel { item: item.clone() });
            }
        }
        decisions
    }
}

/// Ce que l'appelant sait, au tick, de chaque objet gardé — donnée pure, aucun
/// appel à l'hôte (`colony_modules/mod.rs:19-20`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemFacts {
    /// L'objet, par son nom — la clé que [`MinimumStock::tick`] rapproche.
    pub item: ItemName,
    /// La quantité que la hutte possède déjà de cet objet (`:121`).
    pub owned: i32,
    /// La taille de pile maximale de l'objet (`:120,130`).
    pub max_stack_size: i32,
}

/// Les faits d'un tick de colonie : par objet, la quantité possédée et la
/// taille de pile maximale ([`ItemFacts`]) ; les forces des effets de
/// recherche `MIN_ORDER` et `MINIMUM_STOCK` ; et les objets pour lesquels une
/// demande `MinimumStack` est déjà ouverte (`:115,128`).
///
/// `minimum_stock_effect` est porté parce que l'appelant lit les deux effets
/// au même endroit ; le tick ne le lit pas — son multiplicateur sur la
/// capacité est tranché ailleurs (`:56-60` du port, hors périmètre ici).
/// `open_requests` nomme les objets, pas les jetons : l'appelant tient le
/// jeton de sa demande ouverte et annule la sienne sur [`Tick::Cancel`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TickFacts {
    /// Un fait par objet gardé — un objet rangé sans fait est ignoré du tick.
    pub items: Vec<ItemFacts>,
    /// La force de l'effet `MIN_ORDER` (`:127` : positif → seuil `target / 4`).
    pub min_order_effect: f64,
    /// La force de l'effet `MINIMUM_STOCK` — portée, non lue par le tick.
    pub minimum_stock_effect: f64,
    /// Les objets ayant déjà une demande ouverte (`:115`).
    pub open_requests: Vec<ItemName>,
}

/// Une décision du tick (`MinimumStockModule.java:108-140`) : l'appelant
/// l'applique — ouvrir une demande `MinimumStack` ([`Tick::Open`], créée avec
/// `canBeResolvedByBuilding = false`, `:134`) ou annuler la sienne
/// ([`Tick::Cancel`], `:138`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Ouvrir une demande pour `item` de `qty` objets (`:130-134`).
    Open { item: ItemName, qty: i32 },
    /// Annuler la demande ouverte pour `item` (`:136-139`) — l'objet, pas le
    /// jeton : c'est l'appelant qui tient le jeton.
    Cancel { item: ItemName },
}

impl ModuleRef for MinimumStock {
    fn key(&self) -> &'static str {
        ModuleKey::MinStock.key()
    }
    fn family(&self) -> Family {
        Family::MinimumStock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony_modules::container::{Container, ModuleRef};

    fn item(name: &str) -> ItemName {
        ItemName::new(name).expect("un nom d'objet du test")
    }

    #[test]
    fn five_entries_at_level_one_and_the_sixth_is_refused_full() {
        let names = ["stone", "dirt", "sand", "gravel", "clay", "flint"];
        let mut module = MinimumStock::new(1);
        assert_eq!(module.capacity(), 5);
        for (at, &name) in names[..5].iter().enumerate() {
            assert_eq!(module.add(item(name), 1), Ok(at), "{name}");
        }
        assert_eq!(
            module.add(item(names[5]), 1),
            Err(Refusal::Full { key: ModuleKey::MinStock, capacity: 5, held: 5 })
        );
        assert_eq!(ModuleKey::MinStock.key(), "min_stock");
        assert_eq!(module.len(), 5, "le refus ne range rien");
    }

    #[test]
    fn capacity_is_five_per_level_and_zero_before_the_first_level() {
        assert_eq!(MinimumStock::new(2).capacity(), 10);
        let mut module = MinimumStock::new(0);
        assert_eq!(
            module.add(item("stone"), 1),
            Err(Refusal::Full { key: ModuleKey::MinStock, capacity: 0, held: 0 })
        );
    }

    #[test]
    fn is_stocked_recognises_what_it_keeps_and_nothing_else() {
        let mut module = MinimumStock::new(1);
        assert!(!module.is_stocked(&item("stone")));
        module.add(item("stone"), 1).expect("la première place est libre");
        assert!(module.is_stocked(&item("stone")));
        assert!(module.is_stocked(&item("minecraft:stone")), "même nom, autre orthographe");
        assert!(!module.is_stocked(&item("dirt")));
    }

    #[test]
    fn remove_frees_its_place_so_one_more_object_fits() {
        let mut module = MinimumStock::new(1);
        for name in ["stone", "dirt", "sand", "gravel", "clay"] {
            module.add(item(name), 1).expect("cinq places au niveau 1");
        }
        assert_eq!(
            module.add(item("flint"), 1),
            Err(Refusal::Full { key: ModuleKey::MinStock, capacity: 5, held: 5 })
        );
        assert!(module.remove(&item("sand")));
        assert!(!module.is_stocked(&item("sand")));
        assert_eq!(module.add(item("flint"), 1), Ok(4), "la place libérée accueille un autre objet");
        assert!(!module.remove(&item("sand")), "déjà retiré");
        assert_eq!(module.len(), 5);
    }

    #[test]
    fn an_object_already_stocked_updates_its_quantity_and_keeps_its_place_even_when_full() {
        // `MinimumStockModule.java:66-69` : `containsKey(item) || size() < size()`,
        // puis `put` range la nouvelle quantité.
        let mut module = MinimumStock::new(1);
        for name in ["stone", "dirt", "sand", "gravel", "clay"] {
            module.add(item(name), 1).expect("cinq places au niveau 1");
        }
        assert_eq!(module.add(item("dirt"), 3), Ok(1));
        assert_eq!(module.len(), 5, "pas de doublon rangé");
        assert_eq!(module.quantity_of(&item("dirt")), Some(3), "la quantité est mise à jour");
        assert_eq!(module.quantity_of(&item("stone")), Some(1), "les autres ne bougent pas");
    }

    #[test]
    fn two_buildings_min_stock_modules_do_not_share_their_list() {
        let mut first = MinimumStock::new(1);
        let second = MinimumStock::new(1);
        first.add(item("stone"), 1).expect("la première place est libre");
        assert!(first.is_stocked(&item("stone")));
        assert!(second.is_empty());
        assert!(!second.is_stocked(&item("stone")));
    }

    #[test]
    fn it_registers_in_a_container_by_its_key_and_its_family() {
        let mut module = MinimumStock::new(1);
        module.add(item("stone"), 1).expect("la première place est libre");
        let mut modules = Container::new(Family::Any);
        assert_eq!(modules.register(module), Ok(()));
        assert_eq!(modules.get("min_stock").map(|m| m.key()), Some("min_stock"));
        assert_eq!(
            modules.first(Family::MinimumStock).map(|m| m.stocked()),
            Some([(item("stone"), 1)].as_slice())
        );
        assert_eq!(MinimumStock::new(1).family(), Family::MinimumStock);
    }

    fn stone_module(quantity: i32) -> MinimumStock {
        let mut module = MinimumStock::new(1);
        module.add(item("stone"), quantity).expect("la première place est libre");
        module
    }

    fn stone_facts(owned: i32, max_stack_size: i32, min_order_effect: f64, open: bool) -> TickFacts {
        TickFacts {
            items: vec![ItemFacts {
                item: item("stone"),
                owned,
                max_stack_size,
            }],
            min_order_effect,
            minimum_stock_effect: 0.0,
            open_requests: if open {
                vec![item("stone")]
            } else {
                Vec::new()
            },
        }
    }

    #[test]
    fn tick_opens_one_stack_when_delta_is_above_the_min_order_threshold() {
        // Cible 2 piles × 64 = 128, seuil MIN_ORDER = 128/4 = 32, delta 128.
        let mut module = stone_module(2);
        let facts = stone_facts(0, 64, 1.0, false);
        assert_eq!(module.tick(&facts), [Tick::Open { item: item("stone"), qty: 64 }]);
    }

    #[test]
    fn tick_does_not_open_when_delta_is_below_the_min_order_threshold() {
        // Cible 128, seuil 32, delta 28 : positif mais sous le seuil.
        let mut module = stone_module(2);
        let facts = stone_facts(100, 64, 1.0, false);
        assert_eq!(module.tick(&facts), Vec::<Tick>::new());
    }

    #[test]
    fn tick_opens_only_the_missing_delta_without_min_order() {
        // Pas de MIN_ORDER : seuil 0, delta 14 ouvre de 14, pas d'une pile.
        let mut module = stone_module(1);
        let facts = stone_facts(50, 64, 0.0, false);
        assert_eq!(module.tick(&facts), [Tick::Open { item: item("stone"), qty: 14 }]);
    }

    #[test]
    fn tick_cancels_the_open_request_when_delta_is_zero_or_negative() {
        // Cible 128 : possédé 128 (delta 0) puis 200 (delta négatif).
        for owned in [128, 200] {
            let mut module = stone_module(2);
            let facts = stone_facts(owned, 64, 1.0, true);
            assert_eq!(module.tick(&facts), [Tick::Cancel { item: item("stone") }], "possédé {owned}");
        }
    }

    #[test]
    fn tick_does_not_open_twice_when_a_request_is_already_open() {
        let mut module = stone_module(2);
        let facts = stone_facts(0, 64, 1.0, true);
        assert_eq!(module.tick(&facts), Vec::<Tick>::new());
    }
}
