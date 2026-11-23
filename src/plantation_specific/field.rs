//! Le champ comme **module du bâtiment** : combien de champs une plantation accepte,
//! lesquels elle peut affecter, et ce qu'elle garde pour eux.
//!
//! Java référence : `core/colony/buildings/workerbuildings/BuildingPlantation.java`
//! (441 lignes) et `core/colony/buildings/modules/BuildingExtensionsModule.java`
//! (le socle commun des modules à extensions). Le module de la plantation s'appelle
//! `plantation_fields` (`BuildingModules.java`, `ModuleKey::PlantationFields` déjà porté
//! par `crate::colony_buildings`), et sa capacité est `ceil(level / 2)`
//! (`BuildingPlantation.java:246-252`).
//!
//! ## Les trois règles, dans l'ordre où Java les teste
//!
//! `assignExtension` (`BuildingExtensionsModule.java:218-228`) appelle
//! `canAssignExtension` (`:236`), qui est **deux** conditions :
//!
//! ```text
//! owned.size() < getMaxExtensionCount()            (:236, le nombre de CHAMPS)
//!     && canAssignExtensionOverride(extension)     (:252, la règle de la plantation)
//! ```
//!
//! et l'override (`BuildingPlantation.java:267-270`) en ajoute deux :
//!
//! ```text
//! distinctCrops(owned ∪ {new}) <= getMaxConcurrentPlants()   (:269, le nombre de CULTURES)
//!     && hasRequiredResearchForField(new)                    (:269)
//! ```
//!
//! ## Le piège que ces quatre conditions cachent, et que les tests tiennent
//!
//! `getMaxConcurrentPlants` rend `ceil(level / 2)` **sans** la recherche
//! (`:240-244`), alors que `getMaxExtensionCount` rend la même chose **+1** avec
//! `plantationlarge` (`:246-252`). Autrement dit la recherche donne un **champ** de plus,
//! pas une **culture** de plus : au niveau 5, un joueur qui a `plantationlarge` possède
//! quatre champs mais ne peut pas affecter une quatrième culture — les quatre champs
//! doivent se partager trois cultures. Le port le porte tel quel, et
//! [`Refusal::TooManyCrops`] est le nom de ce refus.
//!
//! Ce que compte `getCurrentPlantsPlusField` (`:278-289`) est bien un ensemble de
//! **modules**, donc de cultures : deux champs de bambou valent **une** entrée. Un champ
//! en double ne coûte donc qu'un emplacement de champ.
//!
//! ## Ce qui n'est pas ici
//!
//! - **les positions de travail** d'un champ : elles viennent du blueprint
//!   (`BlockPlantationField.java:191`) et sont lues par `PlantationField`
//!   (`core/colony/buildingextensions/PlantationField.java:76-83`), déjà porté par
//!   `crate::manager_02`.
//! - **le cheminement du planteur** vers la position : `getPositionToWalkTo`, porté par
//!   le module de la culture.
//! - **le stock des items à planter** : [`required_item`] dit combien la hutte garde ;
//!   la requête qui l'obtient est `crate::requests`.
//! - **la migration des champs hérités** (`triggerFieldMigration`,
//!   `BuildingPlantation.java:58-64`, `:115-140`) : elle lit un tag NBT d'avant le
//!   système d'extensions et le port n'a pas cette histoire ; [`AUTO_FIELDS`] en garde la
//!   seule partie qui est une règle.

use crate::ai_work_09::plantation_specific::ItemId;
use crate::building::Kind;
use crate::colony_buildings::{FIRST_BUILT_LEVEL, ModuleKey, capacity_on};

use super::Crop;

/// Le module qui porte les champs : `BuildingPlantation.PlantationFieldsModule`
/// (`:226`), enregistré sous la clé `plantation_fields` que `crate::colony_buildings`
/// déclare déjà.
pub const FIELD_MODULE: ModuleKey = ModuleKey::PlantationFields;

/// L'effet qui donne un champ de plus : `ResearchConstants.PLANTATION_LARGE`
/// (`:152`), lu à `BuildingPlantation.java:249`.
pub const LARGE_EFFECT: &str = "plantationlarge";

/// Les trois champs que Java crée **tout seul** au placement et à chaque montée de
/// niveau : `updateFields` (`BuildingPlantation.java:86-91`) appelle `updateField` pour
/// la canne à sucre, le cactus et le bambou.
///
/// Ce n'est pas une règle de capacité : `updateField` (`:98-115`) ajoute l'extension par
/// le gestionnaire de la colonie, **sans** passer par `canAssignExtension` — donc sans
/// test de recherche. Les trois cultures sont justement celles qui n'en demandent
/// aucune… sauf le bambou, qui demande `plantationjungle` : un champ de bambou hérité
/// peut donc exister sans la recherche, et la fenêtre le signalera
/// (`FIELD_LIST_PLANTATION_RESEARCH_REQUIRED`, `:351`). C'est fidèle, et c'est pour ça
/// que la liste est ici et pas dans [`may_assign`].
pub const AUTO_FIELDS: [Crop; 3] = [Crop::SugarCane, Crop::Cactus, Crop::Bamboo];

/// Combien de **cultures** une plantation peut travailler en même temps au niveau donné :
/// `getMaxConcurrentPlants` = `ceil(level / 2)` (`BuildingPlantation.java:240-244`).
///
/// Zéro pour une hutte non construite, comme Java : `Math.ceil(0 / 2D)`.
pub fn concurrent_crops(level: i32) -> i32 {
    capacity_on(Kind::Plantation, FIELD_MODULE).at(level)
}

/// Combien de **champs** une plantation peut posséder : `getMaxExtensionCount`
/// (`BuildingPlantation.java:246-252`), `ceil(level / 2)`, plus un quand
/// `plantationlarge` est connu.
///
/// `plantation_large` est la force de l'effet, et Java ne teste que `> 0`
/// (`:249`) : l'appelant passe donc le booléen, pas la force.
pub fn max_fields(level: i32, plantation_large: bool) -> i32 {
    let strength = if plantation_large { 1.0 } else { 0.0 };
    capacity_on(Kind::Plantation, FIELD_MODULE).with_research(level, strength)
}

/// Pourquoi une affectation de champ a été refusée, nommé.
///
/// Chaque variante porte la condition Java dont elle est le refus. Deux sont des refus
/// **du port** et le disent : Java rend `false` et `assignExtension` ne fait rien
/// (`BuildingExtensionsModule.java:220-227`), sans dire lequel des quatre tests a
/// échoué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: les quatre conditions de canAssignExtension, plus deux refus voisins
pub enum Refusal {
    /// La hutte n'est pas une plantation : ce module est le sien
    /// (`BuildingModules.java`, la ligne `Plantation: ... PlantationFields ...` du
    /// catalogue de `crate::colony_buildings`).
    NotAPlantation { kind: Kind },
    /// La hutte n'est pas construite : sa capacité est `ceil(0 / 2) = 0`
    /// (`BuildingPlantation.java:240-244`), donc aucun champ n'entre. **Refus du port** :
    /// Java dit seulement « plus de place ».
    NotBuilt,
    /// Le nombre de champs est atteint (`BuildingExtensionsModule.java:236`).
    NoFieldSlot { used: usize, allowed: i32 },
    /// Le nombre de cultures distinctes est atteint (`BuildingPlantation.java:269`,
    /// `:278-289`).
    TooManyCrops {
        crop: Crop,
        kinds: usize,
        allowed: i32,
    },
    /// La culture demande une recherche que la colonie n'a pas
    /// (`BuildingPlantation.java:293-305`).
    ResearchMissing { crop: Crop, effect: &'static str },
    /// Le planteur ne mange pas ce que ses champs produisent (`canEat`,
    /// `BuildingPlantation.java:175-186`).
    EatsOwnProduce { item: ItemId },
}

impl Refusal {
    /// La clé stable d'un message, namespacée comme les refus des cultures.
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotAPlantation { .. } => "plantation_specific.field.not_a_plantation",
            Refusal::NotBuilt => "plantation_specific.field.not_built",
            Refusal::NoFieldSlot { .. } => "plantation_specific.field.no_field_slot",
            Refusal::TooManyCrops { .. } => "plantation_specific.field.too_many_crops",
            Refusal::ResearchMissing { .. } => "plantation_specific.field.research_missing",
            Refusal::EatsOwnProduce { .. } => "plantation_specific.field.eats_own_produce",
        }
    }

    /// La ligne Java qui décide ce refus.
    pub fn java(self) -> &'static str {
        match self {
            Refusal::NotAPlantation { .. } => "catalog: Kind::Plantation + plantation_fields",
            Refusal::NotBuilt => "BuildingPlantation.java:240-244",
            Refusal::NoFieldSlot { .. } => "BuildingExtensionsModule.java:236",
            Refusal::TooManyCrops { .. } => "BuildingPlantation.java:269",
            Refusal::ResearchMissing { .. } => "BuildingPlantation.java:293-305",
            Refusal::EatsOwnProduce { .. } => "BuildingPlantation.java:175-186",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// Les cultures distinctes d'une liste de champs, dans l'ordre de première apparition —
/// ce que `getCurrentPlantsPlusField` compte comme un `Set<IPlantationModule>`
/// (`BuildingPlantation.java:278-289`).
pub fn distinct(owned: &[Crop]) -> Vec<Crop> {
    let mut kinds: Vec<Crop> = Vec::new();
    for crop in owned {
        if !kinds.contains(crop) {
            kinds.push(*crop);
        }
    }
    kinds
}

/// Les cultures distinctes que la hutte aurait si `new` entrait : `owned ∪ {new}`.
pub fn distinct_with(owned: &[Crop], new: Crop) -> Vec<Crop> {
    let mut kinds = distinct(owned);
    if !kinds.contains(&new) {
        kinds.push(new);
    }
    kinds
}

/// Peut-on affecter `new` à cette plantation ? Les quatre conditions de Java, dans son
/// ordre, plus la vérification du type de hutte.
///
/// `owned` est la liste des champs **possédés**, un par champ, doublons compris : c'est
/// ce que `getOwnedExtensions()` rend à Java (`BuildingExtensionsModule.java:236`).
/// `research` répond pour un identifiant d'effet sans namespace (`plantationjungle`),
/// comme `IResearchEffectManager.getEffectStrength(...) > 0`
/// (`BuildingPlantation.java:298-302`).
pub fn may_assign(
    kind: Kind,
    level: i32,
    owned: &[Crop],
    new: Crop,
    plantation_large: bool,
    research: &dyn Fn(&str) -> bool,
) -> Result<(), Refusal> {
    if kind != Kind::Plantation {
        return Err(Refusal::NotAPlantation { kind });
    }
    // Une hutte non construite n'a aucune capacité : `ceil(0 / 2) = 0`.
    if level < FIRST_BUILT_LEVEL {
        return Err(Refusal::NotBuilt);
    }
    // `getOwnedExtensions().size() < getMaxExtensionCount()`
    let allowed = max_fields(level, plantation_large);
    if owned.len() as i32 >= allowed {
        return Err(Refusal::NoFieldSlot {
            used: owned.len(),
            allowed,
        });
    }
    // `getCurrentPlantsPlusField(extension) <= getMaxConcurrentPlants()`
    let crops = concurrent_crops(level);
    let kinds = distinct_with(owned, new);
    if kinds.len() as i32 > crops {
        return Err(Refusal::TooManyCrops {
            crop: new,
            kinds: kinds.len(),
            allowed: crops,
        });
    }
    // `hasRequiredResearchForField(extension)`
    if let Some(effect) = new.research_effect() {
        if !research(effect) {
            return Err(Refusal::ResearchMissing { crop: new, effect });
        }
    }
    Ok(())
}

/// Ce qu'une hutte doit garder pour un champ : l'item de la culture, et le compte que
/// `getPlantsToRequest` demande.
///
/// Java (`getRequiredItemsAndAmount`, `BuildingPlantation.java:149-172`) ajoute une
/// entrée par champ possédé, avec `getPlantsToRequest()` en quantité et
/// `shouldKeep = true`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    /// `getItem()` : ce que le champ plante et récolte.
    pub item: ItemId,
    /// `getPlantsToRequest()` : un quart de pile (`AbstractPlantationModule.java:82-85`).
    pub count: u32,
}

/// Ce qu'un champ de cette culture demande dans le coffre de la hutte.
pub fn required_item(crop: Crop) -> Request {
    Request {
        item: crop.item(),
        count: crop.plants_to_request(),
    }
}

/// Le planteur peut-il manger cet item ? `canEat`
/// (`BuildingPlantation.java:175-186`) refuse tout ce qu'un des champs produit : « le
/// planteur ne mange pas ses propres produits ».
///
/// `produced` est l'ensemble des cultures des champs possédés — [`distinct`] en donne la
/// forme. Java compare les stacks en ignorant la taille
/// (`ItemStackUtils.compareItemStacksIgnoreStackSize`), ce qui est ici l'égalité
/// d'identifiant d'item.
pub fn may_eat(produced: &[Crop], item: ItemId) -> Result<(), Refusal> {
    if produced.iter().any(|crop| crop.item() == item) {
        return Err(Refusal::EatsOwnProduce { item });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_research(_: &str) -> bool {
        false
    }

    fn all_research(_: &str) -> bool {
        true
    }

    #[test]
    fn a_plantation_works_half_a_crop_per_level_rounded_up() {
        assert_eq!(concurrent_crops(0), 0);
        assert_eq!(concurrent_crops(1), 1);
        assert_eq!(concurrent_crops(2), 1);
        assert_eq!(concurrent_crops(3), 2);
        assert_eq!(concurrent_crops(4), 2);
        assert_eq!(concurrent_crops(5), 3);
    }

    #[test]
    fn the_large_research_adds_one_field_and_not_one_crop() {
        assert_eq!(max_fields(5, false), 3);
        assert_eq!(max_fields(5, true), 4);
        // ... et la culture, elle, ne bouge pas : c'est le piège de `:240-252`.
        assert_eq!(concurrent_crops(5), 3);
        assert_eq!(max_fields(5, true) - 1, concurrent_crops(5));
    }

    #[test]
    fn a_hut_that_is_not_a_plantation_takes_no_field() {
        let refusal = may_assign(Kind::Builder, 3, &[], Crop::SugarCane, false, &all_research);
        assert_eq!(
            refusal,
            Err(Refusal::NotAPlantation {
                kind: Kind::Builder
            })
        );
    }

    #[test]
    fn an_unbuilt_plantation_has_no_capacity_at_all() {
        for level in [0, -1] {
            assert_eq!(
                may_assign(
                    Kind::Plantation,
                    level,
                    &[],
                    Crop::SugarCane,
                    false,
                    &all_research
                ),
                Err(Refusal::NotBuilt),
                "level {level}"
            );
        }
    }

    #[test]
    fn a_fresh_level_one_hut_takes_exactly_one_field() {
        assert_eq!(
            may_assign(
                Kind::Plantation,
                1,
                &[],
                Crop::SugarCane,
                false,
                &no_research
            ),
            Ok(())
        );
        assert_eq!(
            may_assign(
                Kind::Plantation,
                1,
                &[Crop::SugarCane],
                Crop::Cactus,
                false,
                &no_research
            ),
            Err(Refusal::NoFieldSlot {
                used: 1,
                allowed: 1
            })
        );
    }

    #[test]
    fn the_field_count_is_tested_before_the_crop_count_and_before_the_research() {
        // Java's `size < max && override(...)` short-circuits: a full field list never
        // reaches the crop test nor the research test (`BuildingExtensionsModule.java:236`).
        let refusal = may_assign(
            Kind::Plantation,
            1,
            &[Crop::SugarCane],
            Crop::Bamboo,
            false,
            &no_research,
        );
        assert_eq!(
            refusal,
            Err(Refusal::NoFieldSlot {
                used: 1,
                allowed: 1
            }),
            "a full hut must refuse on the field count, not on the jungle research"
        );
    }

    #[test]
    fn two_fields_of_one_culture_cost_one_crop_slot() {
        // Level 3: two fields, two crops. A second bamboo field fits, because the set
        // counts the CULTURE once (`BuildingPlantation.java:278-289`).
        assert_eq!(
            may_assign(
                Kind::Plantation,
                3,
                &[Crop::Bamboo],
                Crop::Bamboo,
                false,
                &all_research
            ),
            Ok(())
        );
        assert_eq!(
            distinct_with(&[Crop::Bamboo, Crop::Bamboo], Crop::Bamboo),
            vec![Crop::Bamboo]
        );
        // ... et deux cultures différentes tiennent aussi dans les deux emplacements.
        assert_eq!(
            may_assign(
                Kind::Plantation,
                3,
                &[Crop::Bamboo],
                Crop::Cactus,
                false,
                &all_research
            ),
            Ok(())
        );
    }

    #[test]
    fn a_four_field_hut_cannot_work_a_fourth_culture() {
        // Level 4 + `plantationlarge`: three fields, two crops. Two fields owned, a third
        // culture asked: the field slot is free, the crop slot is not.
        let refusal = may_assign(
            Kind::Plantation,
            4,
            &[Crop::SugarCane, Crop::Cactus],
            Crop::Bamboo,
            true,
            &all_research,
        );
        assert_eq!(
            refusal,
            Err(Refusal::TooManyCrops {
                crop: Crop::Bamboo,
                kinds: 3,
                allowed: 2
            })
        );
        // ... and a second field of an owned culture still fits.
        assert_eq!(
            may_assign(
                Kind::Plantation,
                4,
                &[Crop::SugarCane, Crop::Cactus],
                Crop::SugarCane,
                true,
                &all_research
            ),
            Ok(())
        );
    }

    #[test]
    fn a_culture_that_needs_a_research_is_refused_without_it() {
        // Level 3: two fields, so the field count is not what refuses.
        assert_eq!(
            may_assign(
                Kind::Plantation,
                3,
                &[Crop::SugarCane],
                Crop::Bamboo,
                false,
                &no_research
            ),
            Err(Refusal::ResearchMissing {
                crop: Crop::Bamboo,
                effect: "plantationjungle"
            })
        );
        assert_eq!(
            may_assign(
                Kind::Plantation,
                3,
                &[Crop::SugarCane],
                Crop::Bamboo,
                false,
                &all_research
            ),
            Ok(())
        );
    }

    #[test]
    fn the_three_cultures_that_need_no_research_enter_without_any() {
        for crop in [Crop::SugarCane, Crop::Cactus, Crop::SeaPickle] {
            assert_eq!(
                may_assign(Kind::Plantation, 1, &[], crop, false, &no_research),
                Ok(()),
                "{crop:?} claims to need a research"
            );
            assert!(crop.research_effect().is_none(), "{crop:?}");
        }
    }

    #[test]
    fn the_legacy_auto_fields_bypass_the_assignment_rule() {
        // `updateField` adds the extension through the colony manager, so the jungle
        // research of the bamboo is never asked (`BuildingPlantation.java:98-115`).
        assert_eq!(AUTO_FIELDS, [Crop::SugarCane, Crop::Cactus, Crop::Bamboo]);
        assert_eq!(AUTO_FIELDS[2].research_effect(), Some("plantationjungle"));
        assert_eq!(
            may_assign(
                Kind::Plantation,
                1,
                &[],
                AUTO_FIELDS[2],
                false,
                &no_research
            ),
            Err(Refusal::ResearchMissing {
                crop: Crop::Bamboo,
                effect: "plantationjungle"
            }),
            "the rule refuses what the legacy path adds, and both are Java"
        );
    }

    #[test]
    fn every_field_asks_for_sixteen_of_its_own_item() {
        for crop in Crop::ALL {
            let request = required_item(crop);
            assert_eq!(request.item, crop.item(), "{crop:?}");
            assert_eq!(request.count, 16, "{crop:?}");
        }
        // The cocoa is the one field whose item is not the block it plants.
        assert_eq!(required_item(Crop::Cocoa).item, ItemId::COCOA_BEANS);
        assert_eq!(Crop::Cocoa.planted_block().path(), "minecraft:cocoa");
    }

    #[test]
    fn the_planter_does_not_eat_what_its_fields_produce() {
        let produced = [Crop::Bamboo, Crop::SeaPickle];
        assert_eq!(
            may_eat(&produced, ItemId::BAMBOO),
            Err(Refusal::EatsOwnProduce {
                item: ItemId::BAMBOO
            })
        );
        assert_eq!(
            may_eat(&produced, ItemId::SEA_PICKLE),
            Err(Refusal::EatsOwnProduce {
                item: ItemId::SEA_PICKLE
            })
        );
        assert_eq!(may_eat(&produced, ItemId::of("minecraft:bread")), Ok(()));
        // An empty field list eats anything, which is Java's `super.canEat` path.
        assert_eq!(may_eat(&[], ItemId::BAMBOO), Ok(()));
    }

    #[test]
    fn every_field_refusal_has_its_own_name_and_its_java_line() {
        let refusals = [
            Refusal::NotAPlantation {
                kind: Kind::Builder,
            },
            Refusal::NotBuilt,
            Refusal::NoFieldSlot {
                used: 2,
                allowed: 2,
            },
            Refusal::TooManyCrops {
                crop: Crop::Vine,
                kinds: 3,
                allowed: 2,
            },
            Refusal::ResearchMissing {
                crop: Crop::Kelp,
                effect: "plantationsea",
            },
            Refusal::EatsOwnProduce { item: ItemId::KELP },
        ];
        let mut names = Vec::new();
        for refusal in refusals {
            let name = refusal.name();
            assert!(name.starts_with("plantation_specific.field."), "{name}");
            assert_eq!(refusal.to_string(), name, "Display is the name");
            assert!(!refusal.java().is_empty(), "{name} cites no Java");
            assert!(!names.contains(&name), "{name} twice");
            names.push(name);
        }
    }

    #[test]
    fn the_field_module_is_the_one_the_plantation_declares() {
        assert_eq!(FIELD_MODULE.key(), "plantation_fields");
        assert!(
            crate::colony_buildings::accepts(Kind::Plantation, FIELD_MODULE),
            "the plantation's entry does not carry its own field module"
        );
        assert_eq!(
            crate::colony_buildings::capacity_on(Kind::Plantation, FIELD_MODULE),
            crate::colony_buildings::Capacity::HalfLevel
        );
    }

    #[test]
    fn the_plantation_hires_one_planter_and_it_is_a_job_that_exists() {
        let employment = crate::jobs::employ(Kind::Plantation, crate::jobs::Job::Planter);
        let employment = employment.expect("the plantation hires a planter in BuildingModules");
        assert_eq!(employment.hut, Kind::Plantation);
        assert_eq!(employment.module, "plantation_work");
    }
}
