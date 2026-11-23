//! Une demande de nourriture : un compte, un plancher de nutrition, et des
//! exclusions.
//!
//! Java : `Food.java` (265 lignes).
//!
//! # La règle, telle quelle, avec ses quatre clauses
//!
//! ```text
//! ISFOOD(pile)
//!   && !exclusions.contains(pile)
//!   && !(ISCOOKABLE(pile) && exclusions.contains(cuit(pile)))
//!   && (ISCOOKABLE(pile) || nutrition(pile) >= minNutrition)
//! ```
//!
//! `Food.java:181-187`, clause par clause. `ISFOOD` est
//! `ItemStackUtils.java:146-152` : nutrition **> 0**, saturation **> 0** et pas dans
//! le tag `minecolonies:excluded_food`. `ISCOOKABLE` est
//! `ItemStackUtils.java:162` : `ISFOOD.test(cuit(pile))`, donc « ce que ça donne au
//! four est un aliment ».
//!
//! # Trois conséquences que la source assume, et que le port fige
//!
//! 1. **Un objet cuisinable passe le plancher de nutrition sans le passer.** La
//!    quatrième clause est un `||` : du bœuf cru (3) satisfait une demande à
//!    `minNutrition = 20`, parce que le bœuf cuit est un aliment. C'est défendable
//!    — le cuisinier le cuira — mais ce n'est pas « nutrition ≥ 20 », et un test le
//!    dit.
//! 2. **Exclure le cuit exclut le cru.** Troisième clause : si `cooked_beef` est
//!    dans la liste, `beef` est refusé aussi.
//! 3. **Exclure le cru n'exclut pas le cuit.** Deuxième clause : elle teste la pile
//!    elle-même, pas ce qu'elle devient. Exclure `beef` laisse `cooked_beef`
//!    répondre. Les deux ensemble font une exclusion asymétrique, et c'est la seule
//!    chose que la source offre.
//!
//! # Le seul demandable que le bâtiment ne peut pas résoudre lui-même
//!
//! `canBeResolvedByBuilding()` rend **`false`** en dur (`:260-264`), alors que le
//! défaut de l'interface est `true` (`IDeliverable.java:60-63`). Une demande de
//! nourriture passe donc toujours par un résolveur d'entrepôt ou un joueur.
//!
//! # L'égalité ne compare ni les exclusions ni le plancher
//!
//! `equals` (`:226-244`) : `count` et le résultat, rien d'autre. Deux demandes de
//! six pains, l'une interdisant le pain et l'autre non, sont le même demandable —
//! [`Self::same_request_as`] le nomme, et le port ne prétend pas corriger une clé de
//! carte qu'il ne possède pas.

use super::{Amount, Facts, Kind, Refusal};
use crate::crafting::ingredient::EXCLUDED_FOOD;
use crate::crafting::{Food as Nutrition, ItemId};

/// `ISFOOD` (`ItemStackUtils.java:146-152`) : un aliment « standard », c'est-à-dire
/// qui nourrit **et** sature, et que le tag d'exclusion ne refuse pas.
///
/// Le trailer de `crafting::Facts::food` rend déjà les deux nombres ;
/// `Nutrition::is_standard` (`ingredient.rs:126-133`) est la moitié numérique de la
/// règle et le tag est la troisième clause. Rien n'est réécrit.
fn standard<F: Facts + ?Sized>(item: &ItemId, facts: &F) -> Option<Nutrition> {
    let food = facts.food(item)?;
    if !food.is_standard() || facts.in_tag(EXCLUDED_FOOD, item) {
        return None;
    }
    Some(food)
}

/// Une demande de nourriture — `Food.java:25-71`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Food {
    amount: Amount,
    min_nutrition: i32,
    excluded: Vec<ItemId>,
    result: Option<ItemId>,
}

impl Food {
    /// `new Food(count, minNutrition)` (`:47-51`).
    ///
    /// Le minimum de livraison est **`1`** en dur (`:207-211`) : une demande de
    /// douze pains se satisfait d'un seul, le reste est du rab.
    pub fn new(count: u32, min_nutrition: i32) -> Result<Self, Refusal> {
        Self::with_exclusions(count, min_nutrition, Vec::new())
    }

    /// `new Food(count, exclusionList, minNutrition)` (`:68-71`).
    pub fn with_exclusions(
        count: u32,
        min_nutrition: i32,
        excluded: Vec<ItemId>,
    ) -> Result<Self, Refusal> {
        Ok(Self {
            amount: Amount::new(Kind::Food, count, 1)?,
            min_nutrition,
            excluded,
            result: None,
        })
    }

    pub fn amount(&self) -> Amount {
        self.amount
    }

    /// `getCount()` (`:201-205`).
    pub fn count(&self) -> u32 {
        self.amount.count()
    }

    /// `getMinimumCount()` (`:207-211`) : toujours `1`.
    pub fn min_count(&self) -> u32 {
        1
    }

    /// Le plancher de nutrition, `minNutrition`.
    pub fn min_nutrition(&self) -> i32 {
        self.min_nutrition
    }

    /// `getExclusionList()` (`:220-223`).
    pub fn exclusions(&self) -> &[ItemId] {
        &self.excluded
    }

    /// `getResult()` (`:213-218`) / `setResult` (`:189-193`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `new ItemStorage(stack)` dans `matches` : les deux drapeaux à faux, donc un
    /// objet **exact**, NBT compris (`ItemStorage.java:255-267`).
    fn excludes(&self, item: &ItemId) -> bool {
        self.excluded.iter().any(|excluded| excluded.same_item(item, false))
    }

    /// `matches()` (`:180-187`), les quatre clauses dans l'ordre de la source.
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        let Some(food) = standard(item, facts) else {
            return false;
        };
        if self.excludes(item) {
            return false;
        }
        // `ISCOOKABLE` : ce que la pile donne au four est un aliment standard.
        let cooked = facts
            .smelting_result(item)
            .filter(|output| standard(output, facts).is_some());
        if let Some(output) = &cooked {
            if self.excludes(output) {
                return false;
            }
        }
        cooked.is_some() || food.nutrition >= self.min_nutrition
    }

    /// `canBeResolvedByBuilding()` (`:260-264`) : `false`, toujours.
    pub fn can_be_resolved_by_building(&self) -> bool {
        false
    }

    /// `copyWithCount` (`:196-199`) : `new Food(newCount, exclusionList, minNutrition)`.
    ///
    /// Les exclusions et le plancher sont repassés, **le résultat non** — c'est le
    /// constructeur à trois arguments (`:68-71`) qui repart d'une pile vide. Le
    /// résultat appartient à la demande précédente, pas à la copie.
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        Ok(Self {
            amount: Amount::new(Kind::Food, count, 1)?,
            min_nutrition: self.min_nutrition,
            excluded: self.excluded.clone(),
            result: None,
        })
    }

    /// `equals` (`:226-244`) : le compte et le résultat. Ni les exclusions, ni le
    /// plancher, ni le minimum.
    pub fn same_request_as(&self, other: &Food) -> bool {
        self.count() == other.count() && self.result == other.result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    /// Une cuisine : quatre aliments, un exclu par tag, un qui ne sature pas.
    struct Kitchen;

    /// Les deux nombres d'un aliment, par nom — les valeurs de 1.20.1.
    fn nutrition(name: &str) -> Option<Nutrition> {
        Some(match name {
            "minecraft:beef" => Nutrition { nutrition: 3, saturation: 0.3 },
            "minecraft:cooked_beef" => Nutrition { nutrition: 8, saturation: 12.8 },
            "minecraft:bread" => Nutrition { nutrition: 5, saturation: 6.0 },
            "minecraft:golden_apple" => Nutrition { nutrition: 4, saturation: 1.2 },
            "minecraft:rotten_flesh" => Nutrition { nutrition: 4, saturation: 0.1 },
            // `saturation` nulle : `ISFOOD` la refuse (`ItemStackUtils.java:151`).
            "minecraft:sugar" => Nutrition { nutrition: 1, saturation: 0.0 },
            _ => return None,
        })
    }

    impl crate::crafting::Facts for Kitchen {
        fn in_tag(&self, tag: &str, item: &ItemId) -> bool {
            tag == EXCLUDED_FOOD && item.name().as_str() == "minecraft:rotten_flesh"
        }
        fn food(&self, item: &ItemId) -> Option<Nutrition> {
            nutrition(item.name().as_str())
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    impl Facts for Kitchen {
        fn is_fuel(&self, _item: &ItemId) -> bool {
            false
        }
        fn smelting_result(&self, item: &ItemId) -> Option<ItemId> {
            match item.name().as_str() {
                "minecraft:beef" => Some(id("minecraft:cooked_beef")),
                _ => None,
            }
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
    fn a_food_request_asks_for_its_count_but_one_is_enough() {
        let food = Food::new(12, 5).expect("a request");
        assert_eq!(food.count(), 12);
        assert_eq!(food.min_count(), 1, "Food.java:207-211");
        assert!(food.amount().suffices(1));
        assert!(!food.amount().complete(11));
    }

    #[test]
    fn the_building_can_never_fill_a_food_request_itself() {
        // `Food.java:260-264` contre le défaut de `IDeliverable.java:60-63`.
        assert!(!Food::new(4, 0).expect("a request").can_be_resolved_by_building());
    }

    #[test]
    fn only_a_standard_food_answers() {
        let food = Food::new(4, 0).expect("a request");
        assert!(food.matches(&id("minecraft:bread"), &Kitchen));
        // Nutrition sans saturation : `ISFOOD` refuse (`ItemStackUtils.java:151`).
        assert!(!food.matches(&id("minecraft:sugar"), &Kitchen));
        // Dans le tag d'exclusion du mod.
        assert!(!food.matches(&id("minecraft:rotten_flesh"), &Kitchen));
        // Pas un aliment du tout.
        assert!(!food.matches(&id("minecraft:stone"), &Kitchen));
    }

    #[test]
    fn the_nutrition_floor_refuses_a_weak_food_that_cannot_be_cooked() {
        let hungry = Food::new(2, 6).expect("a request");
        assert!(!hungry.matches(&id("minecraft:golden_apple"), &Kitchen), "nutrition 4 < 6");
        assert!(
            hungry.matches(&id("minecraft:cooked_beef"), &Kitchen),
            "nutrition 8 >= 6, and it is not cookable"
        );
    }

    #[test]
    fn a_cookable_item_walks_through_the_floor_it_does_not_meet() {
        // Quatrième clause, `Food.java:186` : `ISCOOKABLE || nutrition >= min`.
        // Du bœuf cru (3) satisfait un plancher de 6 parce que le bœuf cuit en est un.
        let hungry = Food::new(2, 6).expect("a request");
        assert!(hungry.matches(&id("minecraft:beef"), &Kitchen));
        // Le plancher n'est donc pas une garantie : le port le fige, et le rapport
        // le nomme au lieu de le corriger.
        let very_hungry = Food::new(2, 20).expect("a request");
        assert!(very_hungry.matches(&id("minecraft:beef"), &Kitchen));
    }

    #[test]
    fn excluding_the_cooked_form_excludes_the_raw_one() {
        // Troisième clause, `:185`.
        let no_steak = Food::with_exclusions(2, 0, vec![id("minecraft:cooked_beef")])
            .expect("a request");
        assert!(!no_steak.matches(&id("minecraft:beef"), &Kitchen));
        assert!(!no_steak.matches(&id("minecraft:cooked_beef"), &Kitchen));
        // Ce qui n'a rien à voir reste accepté.
        assert!(no_steak.matches(&id("minecraft:bread"), &Kitchen));
    }

    #[test]
    fn excluding_the_raw_form_leaves_the_cooked_one_free() {
        // Deuxième clause, `:184` : elle teste la pile, pas ce qu'elle devient.
        let no_beef = Food::with_exclusions(2, 0, vec![id("minecraft:beef")]).expect("a request");
        assert!(!no_beef.matches(&id("minecraft:beef"), &Kitchen));
        assert!(
            no_beef.matches(&id("minecraft:cooked_beef"), &Kitchen),
            "the exclusion is asymmetric, and that is the source"
        );
    }

    #[test]
    fn an_exclusion_is_exact_so_the_nbt_matters() {
        let no_raw = Food::with_exclusions(2, 0, vec![id("minecraft:beef")]).expect("a request");
        assert!(!no_raw.matches(&id("minecraft:beef"), &Kitchen));
        // Un objet qui n'a pas le même NBT n'est pas « le même ItemStorage »
        // (`ItemStorage.java:255-267`, les deux drapeaux à faux).
        assert!(no_raw.matches(&id("minecraft:beef{Custom:1}"), &Kitchen));
    }

    #[test]
    fn a_copy_keeps_the_exclusions_and_the_floor_and_drops_the_result() {
        let mut food =
            Food::with_exclusions(6, 4, vec![id("minecraft:cooked_beef")]).expect("a request");
        food.set_result(id("minecraft:bread"));
        let copy = food.copy_with_count(2).expect("a copy");
        assert_eq!(copy.count(), 2);
        assert_eq!(copy.min_nutrition(), 4);
        assert_eq!(copy.exclusions().len(), 1);
        assert_eq!(copy.result(), None, "Food.java:198 drops it");
    }

    #[test]
    fn equality_compares_the_count_and_the_result_only() {
        // `Food.java:226-244`.
        let six = Food::new(6, 0).expect("a request");
        let twelve = Food::new(12, 0).expect("a request");
        assert!(!six.same_request_as(&twelve));
        let picky = Food::with_exclusions(6, 20, vec![id("minecraft:beef")]).expect("a request");
        assert!(
            six.same_request_as(&picky),
            "neither the exclusions nor the floor are compared"
        );
    }
}
