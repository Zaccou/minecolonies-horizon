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
//! **Ce que ce module ne porte pas.** La quantité rangée par entrée et le tick
//! qui lève des requêtes pour la remplir (`MinimumStockModule.java:49`,
//! `:64-69`, `:70-140`) restent dehors : ce module tient la liste des objets
//! gardés, pas leur cible. La sauvegarde non plus — voir `MANQUANT.md` §10 :
//! aucun contrat de persistance de module n'existe encore dans ce dossier.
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
/// ils ont été rangés, et le niveau qui fixe combien il en tient.
///
/// L'identité d'un objet gardé est son nom (`ItemName`) : c'est ce que
/// `isStocked` compare dans Java (`MinimumStockModule.java:146-150`, la clé
/// `ItemStorage` de la map `:49`), sans la quantité que Java range à côté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumStock {
    level: i32,
    stocked: Vec<ItemName>,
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

    /// Les objets rangés, dans l'ordre de rangement.
    pub fn stocked(&self) -> &[ItemName] {
        &self.stocked
    }

    pub fn len(&self) -> usize {
        self.stocked.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stocked.is_empty()
    }

    /// Ranger `item`, et rendre la place qu'il occupe : son index dans
    /// [`Self::stocked`].
    ///
    /// Un objet déjà rangé rend son index existant et ne prend pas de place —
    /// Java range par `containsKey(item) || size() < size()`
    /// (`MinimumStockModule.java:66`), donc ce cas passe même la liste pleine.
    /// Un objet nouveau au-delà de [`Self::capacity`] est refusé par
    /// `Refusal::Full { key: ModuleKey::MinStock, capacity, held }` — la clé
    /// dont le nom est `min_stock` (`key.rs:83`).
    pub fn add(&mut self, item: ItemName) -> Result<usize, Refusal> {
        if let Some(at) = self.stocked.iter().position(|held| held == &item) {
            return Ok(at);
        }
        let capacity = self.capacity();
        let held = self.stocked.len() as i32;
        if held >= capacity {
            return Err(Refusal::Full { key: ModuleKey::MinStock, capacity, held });
        }
        self.stocked.push(item);
        Ok(self.stocked.len() - 1)
    }

    /// Retirer `item` de la liste, rendant sa place au plafond : à liste pleine,
    /// un objet de plus peut alors être rangé. Rend `true` si l'objet y était,
    /// `false` sinon — Java retire sans répondre
    /// (`MinimumStockModule.java:93`) ; le refus de requête qui suit, chez Java,
    /// n'est pas porté ici.
    pub fn remove(&mut self, item: &ItemName) -> bool {
        let Some(at) = self.stocked.iter().position(|held| held == item) else {
            return false;
        };
        self.stocked.remove(at);
        true
    }

    /// `isStocked` (`MinimumStockModule.java:146-150`) : cet objet est-il déjà
    /// rangé dans ce module ?
    pub fn is_stocked(&self, item: &ItemName) -> bool {
        self.stocked.contains(item)
    }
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
            assert_eq!(module.add(item(name)), Ok(at), "{name}");
        }
        assert_eq!(
            module.add(item(names[5])),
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
            module.add(item("stone")),
            Err(Refusal::Full { key: ModuleKey::MinStock, capacity: 0, held: 0 })
        );
    }

    #[test]
    fn is_stocked_recognises_what_it_keeps_and_nothing_else() {
        let mut module = MinimumStock::new(1);
        assert!(!module.is_stocked(&item("stone")));
        module.add(item("stone")).expect("la première place est libre");
        assert!(module.is_stocked(&item("stone")));
        assert!(module.is_stocked(&item("minecraft:stone")), "même nom, autre orthographe");
        assert!(!module.is_stocked(&item("dirt")));
    }

    #[test]
    fn remove_frees_its_place_so_one_more_object_fits() {
        let mut module = MinimumStock::new(1);
        for name in ["stone", "dirt", "sand", "gravel", "clay"] {
            module.add(item(name)).expect("cinq places au niveau 1");
        }
        assert_eq!(
            module.add(item("flint")),
            Err(Refusal::Full { key: ModuleKey::MinStock, capacity: 5, held: 5 })
        );
        assert!(module.remove(&item("sand")));
        assert!(!module.is_stocked(&item("sand")));
        assert_eq!(module.add(item("flint")), Ok(4), "la place libérée accueille un autre objet");
        assert!(!module.remove(&item("sand")), "déjà retiré");
        assert_eq!(module.len(), 5);
    }

    #[test]
    fn an_object_already_stocked_keeps_its_place_even_when_full() {
        // `MinimumStockModule.java:66` : `containsKey(item) || size() < size()`.
        let mut module = MinimumStock::new(1);
        for name in ["stone", "dirt", "sand", "gravel", "clay"] {
            module.add(item(name)).expect("cinq places au niveau 1");
        }
        assert_eq!(module.add(item("dirt")), Ok(1));
        assert_eq!(module.len(), 5, "pas de doublon rangé");
    }

    #[test]
    fn two_buildings_min_stock_modules_do_not_share_their_list() {
        let mut first = MinimumStock::new(1);
        let second = MinimumStock::new(1);
        first.add(item("stone")).expect("la première place est libre");
        assert!(first.is_stocked(&item("stone")));
        assert!(second.is_empty());
        assert!(!second.is_stocked(&item("stone")));
    }

    #[test]
    fn it_registers_in_a_container_by_its_key_and_its_family() {
        let mut module = MinimumStock::new(1);
        module.add(item("stone")).expect("la première place est libre");
        let mut modules = Container::new(Family::Any);
        assert_eq!(modules.register(module), Ok(()));
        assert_eq!(modules.get("min_stock").map(|m| m.key()), Some("min_stock"));
        assert_eq!(
            modules.first(Family::MinimumStock).map(|m| m.stocked()),
            Some([item("stone")].as_slice())
        );
        assert_eq!(MinimumStock::new(1).family(), Family::MinimumStock);
    }
}
