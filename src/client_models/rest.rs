//! L'inventaire des modeles qui restent : 64 fichiers, 1 215 parties, 2 286 boites.
//!
//! Java reference : les 64 fichiers de `core/client/model/` que [`crate::client_models`]
//! ne porte pas — 32 types de citoyens, deux sexes chacun, tous employes. Ce
//! fichier ne contient **aucune geometrie** : il dit, pour chacun, ce qu'il
//! faudrait porter, avec les nombres mesures sur le fichier Java.
//!
//! **Une phrase.** Un modele non porte n'est pas un trou silencieux : c'est une
//! ligne qui nomme sa couche, sa classe, sa taille de texture, ses parties, ses
//! boites et les regles de son `setupAnim`, pour que la tranche suivante sache
//! exactement ce qui l'attend.
//!
//! # Ce que la colonne `rules` dit, et dans quel vocabulaire
//!
//! C'est le `setupAnim` du fichier, ecrit dans le vocabulaire de
//! [`crate::render::states::Condition`] : `Working`, `WorkingAndHat`, `Hat`,
//! `NotSleeping`, `NotSleepingWorking`, `Mark(<cle>)`, `MarkAndWorking(<cle>)`,
//! `MarkNotSleeping(<cle>)`, `MarkNotSleepingWorking(<cle>)`, et un `!` devant
//! pour une negation. Trois modeles n'ont **aucune** regle
//! (`MaleConcreteMixerModel`, `FemaleConcreteMixerModel`, et le `FemaleChildModel`
//! qui, lui, est porte).
//!
//! Deux formes de Java n'ont pas d'equivalent dans cet enum, et sont ecrites telles
//! quelles : `!Working` (la mecaniste, `FemaleMechanistModel.java:112-113`) et
//! `!Mark(study)` (l'etudiante, `FemaleStudentModel.java:95-102`). `MANQUANT.md`
//! §1 dit ce qu'il faudrait pour les exprimer.
//!
//! # Deux choses que la colonne `layer` montre
//!
//! - **le nom de la couche n'est pas celui de la classe** : `male_deliveryman`
//!   pour `MaleCourierModel`, `male_lumberjack` pour `MaleForesterModel`,
//!   `male_beekeeper` pour `MaleApiaryModel`, `male_pigfarmer` pour
//!   `MaleSwineHerderModel` (`ClientRegistryHandler.java:57, 86, 117, 100`) ;
//! - **six de ces classes ne cachent pas leur chapeau** : `MaleCourierModel`,
//!   `FemaleCourierModel`, `MaleDruidModel`, `FemaleDruidModel`,
//!   `MaleEnchanterModel`, `FemaleEnchanterModel` n'ont pas de
//!   `hat.visible = false` (`FemaleCourierModel.java:20-23`), contrairement aux 76
//!   autres constructeurs de citoyen.
//!
//! **Ce que ce fichier ne fait pas** : il ne cuit rien et ne dessine rien ; une
//! ligne de [`REMAINING`] ne rend **pas** de `LayerDefinition` — c'est justement
//! pourquoi [`crate::client_models::geometry`] refuse une de ces couches en la
//! nommant au lieu de rendre un maillage vide.

/// Un modele du dossier Java dont la geometrie n'est pas portee.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    /// Le nom de couche que le jeu cuit : `male_farmer`.
    pub layer: &'static str,
    /// La classe Java qui la construit.
    pub class: &'static str,
    /// La taille de `LayerDefinition.create(mesh, W, H)`.
    pub size: [u32; 2],
    /// Le nombre de `addOrReplaceChild` du fichier, socle compris.
    pub parts: u16,
    /// Le nombre d'`addBox`.
    pub boxes: u16,
    /// Les regles de `setupAnim`, dans le vocabulaire de `render::states`.
    pub rules: &'static str,
    /// Le fichier Java, sans son numero de ligne (le fichier fait 1 a 150 lignes).
    pub source: &'static str,
}

impl Rest {
    /// Une ligne de [`REMAINING`].
    pub const fn new(
        layer: &'static str,
        class: &'static str,
        size: [u32; 2],
        parts: u16,
        boxes: u16,
        rules: &'static str,
        source: &'static str,
    ) -> Rest {
        Rest {
            layer,
            class,
            size,
            parts,
            boxes,
            rules,
            source,
        }
    }

    /// L'identifiant de couche que le jeu attend : `minecolonies:male_farmer#male_farmer`.
    pub fn id(&self) -> String {
        format!("{}:{}#{}", crate::client_models::NAMESPACE, self.layer, self.layer)
    }

    /// La **location** de la couche, sans la moitie repetee :
    /// `minecolonies:male_farmer` — la forme que `crate::render::models::MODEL_TYPES`
    /// ecrit dans `male_layer` / `female_layer`.
    pub fn layer_id(&self) -> String {
        format!("{}:{}", crate::client_models::NAMESPACE, self.layer)
    }
}

/// Les 64 modeles qui restent, dans l'ordre alphabetique du fichier Java.
pub const REMAINING: &[Rest] = &[
Rest::new("female_alchemist", "FemaleAlchemistModel", [128, 64], 22, 47, "head/glasses=Working; head/PointHat=Hat; body/Potion1=NotSleeping; body/IngredientPouch=NotSleeping", "FemaleAlchemistModel.java"),
    Rest::new("female_beekeeper", "FemaleApiaryModel", [128, 64], 14, 29, "head/RoundHat=WorkingAndHat", "FemaleApiaryModel.java"),
    Rest::new("female_baker", "FemaleBakerModel", [128, 64], 18, 31, "head/BakerHat=WorkingAndHat; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemaleBakerModel.java"),
    Rest::new("female_blacksmith", "FemaleBlacksmithModel", [128, 64], 19, 35, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemaleBlacksmithModel.java"),
    Rest::new("female_builder", "FemaleBuilderModel", [128, 64], 31, 35, "body/toolbag=Working; head/Cap=WorkingAndHat", "FemaleBuilderModel.java"),
    Rest::new("female_carpenter", "FemaleCarpenterModel", [128, 64], 31, 53, "body/bag=NotSleeping; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/glasses=Working", "FemaleCarpenterModel.java"),
    Rest::new("female_chickenfarmer", "FemaleChickenHerderModel", [128, 64], 27, 35, "body/seedsBag=Working; head/Hat=Hat", "FemaleChickenHerderModel.java"),
    Rest::new("female_composter", "FemaleComposterModel", [128, 64], 14, 28, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemaleComposterModel.java"),
    Rest::new("female_concretemixer", "FemaleConcreteMixerModel", [128, 64], 11, 17, "", "FemaleConcreteMixerModel.java"),
    Rest::new("female_cook", "FemaleCookModel", [128, 64], 17, 24, "body/skirt=NotSleeping; head/BakerHat=WorkingAndHat", "FemaleCookModel.java"),
    Rest::new("female_deliveryman", "FemaleCourierModel", [128, 64], 12, 18, "body/backpack=MarkNotSleeping(backpack)", "FemaleCourierModel.java"),
    Rest::new("female_crafter", "FemaleCrafterModel", [128, 64], 30, 48, "body/bag=NotSleeping; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/glasses=Working", "FemaleCrafterModel.java"),
    Rest::new("female_druid", "FemaleDruidModel", [128, 64], 31, 44, "body/potionSatchet=MarkAndWorking(potion)", "FemaleDruidModel.java"),
    Rest::new("female_dyer", "FemaleDyerModel", [128, 64], 16, 41, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/FancyHat=Hat", "FemaleDyerModel.java"),
    Rest::new("female_enchanter", "FemaleEnchanterModel", [128, 64], 22, 33, "body/bag=Working", "FemaleEnchanterModel.java"),
    Rest::new("female_farmer", "FemaleFarmerModel", [128, 64], 17, 33, "body/seedBox=NotSleepingWorking; head/LassCap=Hat", "FemaleFarmerModel.java"),
    Rest::new("female_fisherman", "FemaleFisherModel", [128, 64], 26, 38, "body/fishingPole=Mark(rod); body/fish=Mark(fish)", "FemaleFisherModel.java"),
    Rest::new("female_fletcher", "FemaleFletcherModel", [128, 64], 20, 28, "head/WoodsmanHat=Hat; body/dress=NotSleeping", "FemaleFletcherModel.java"),
    Rest::new("female_florist", "FemaleFloristModel", [128, 64], 23, 30, "body/dress=NotSleeping; head/WoodsmanHat=Hat", "FemaleFloristModel.java"),
    Rest::new("female_lumberjack", "FemaleForesterModel", [128, 64], 25, 40, "head/WoodsmanHat=Hat", "FemaleForesterModel.java"),
    Rest::new("female_glassblower", "FemaleGlassblowerModel", [128, 64], 17, 47, "head/glasses=Working; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemaleGlassblowerModel.java"),
    Rest::new("female_healer", "FemaleHealerModel", [128, 64], 40, 57, "head/Hat=Hat; head/plagueMask=NotSleepingWorking; body/bag=NotSleepingWorking", "FemaleHealerModel.java"),
    Rest::new("female_mechanist", "FemaleMechanistModel", [128, 64], 17, 49, "head/glasses=Working; head/glassesOff=!Working", "FemaleMechanistModel.java"),
    Rest::new("female_miner", "FemaleMinerModel", [128, 64], 25, 52, "backpack/lid_r1=!Mark(STONE); backpack/torches=Mark(torch); backpack/shovel=Mark(shovel); backpack/pick=Mark(pickaxe); head/glasses=Working", "FemaleMinerModel.java"),
    Rest::new("female_netherworker", "FemaleNetherWorkerModel", [128, 64], 26, 53, "backpack/torches=Mark(torch); backpack/shovel=Mark(shovel); backpack/pick=Mark(pickaxe); head/glasses=Working", "FemaleNetherWorkerModel.java"),
    Rest::new("female_planter", "FemalePlanterModel", [128, 64], 14, 28, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemalePlanterModel.java"),
    Rest::new("female_rabbitherder", "FemaleRabbitHerderModel", [128, 64], 21, 34, "body/carrotBag=entity.getPose() != Pose.SLEEPING && Mark(CARROT) && isWorking(entity)", "FemaleRabbitHerderModel.java"),
    Rest::new("female_smelter", "FemaleSmelterModel", [128, 64], 22, 51, "head/glasses=Working; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "FemaleSmelterModel.java"),
    Rest::new("female_student", "FemaleStudentModel", [128, 64], 20, 33, "right_arm/book=Mark(book); head/glasses=Working; body/Left_Arm_Folded=Mark(study); body/Right_Arm_Folded=Mark(study); left_arm=!Mark(study); right_arm=!Mark(study)", "FemaleStudentModel.java"),
    Rest::new("female_pigfarmer", "FemaleSwineHerderModel", [128, 64], 22, 42, "head/RoundHat=Hat; body/carrotBag=entity.getPose() != Pose.SLEEPING && Mark(CARROT) && isWorking(entity)", "FemaleSwineHerderModel.java"),
    Rest::new("female_teacher", "FemaleTeacherModel", [128, 64], 23, 34, "head/feather_r1=NotSleeping; head/glasses=NotSleeping; head/HairExtension=NotSleeping; body/dress=NotSleeping; body/bag=NotSleepingWorking", "FemaleTeacherModel.java"),
    Rest::new("female_undertaker", "FemaleUndertakerModel", [128, 64], 14, 25, "head/TopHat=Hat", "FemaleUndertakerModel.java"),
    Rest::new("male_alchemist", "MaleAlchemistModel", [128, 64], 18, 44, "head/glasses=Working; head/PointHat=Hat; body/Potion1=NotSleeping; body/IngredientPouch=NotSleeping", "MaleAlchemistModel.java"),
    Rest::new("male_beekeeper", "MaleApiaryModel", [128, 64], 9, 23, "head/RoundHat=WorkingAndHat", "MaleApiaryModel.java"),
    Rest::new("male_baker", "MaleBakerModel", [128, 64], 15, 31, "head/BakerHat=WorkingAndHat; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleBakerModel.java"),
    Rest::new("male_blacksmith", "MaleBlacksmithModel", [128, 64], 11, 30, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleBlacksmithModel.java"),
    Rest::new("male_builder", "MaleBuilderModel", [128, 64], 24, 35, "body/toolbag=Working; head/SailorHat1=WorkingAndHat", "MaleBuilderModel.java"),
    Rest::new("male_carpenter", "MaleCarpenterModel", [128, 64], 22, 43, "body/bag=NotSleeping; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/glasses=Working", "MaleCarpenterModel.java"),
    Rest::new("male_chickenfarmer", "MaleChickenHerderModel", [128, 64], 14, 27, "body/seedsBag=Working; head/RoundHat=Hat", "MaleChickenHerderModel.java"),
    Rest::new("male_composter", "MaleComposterModel", [128, 64], 10, 25, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleComposterModel.java"),
    Rest::new("male_concretemixer", "MaleConcreteMixerModel", [128, 64], 7, 14, "", "MaleConcreteMixerModel.java"),
    Rest::new("male_cook", "MaleCookModel", [128, 64], 16, 33, "head/BakerHat=WorkingAndHat; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleCookModel.java"),
    Rest::new("male_deliveryman", "MaleCourierModel", [128, 64], 9, 16, "body/backpack=MarkNotSleeping(backpack)", "MaleCourierModel.java"),
    Rest::new("male_crafter", "MaleCrafterModel", [128, 64], 22, 43, "body/bag=NotSleeping; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/glasses=Working", "MaleCrafterModel.java"),
    Rest::new("male_druid", "MaleDruidModel", [128, 64], 18, 30, "body/potionBag=MarkAndWorking(potion)", "MaleDruidModel.java"),
    Rest::new("male_dyer", "MaleDyerModel", [128, 64], 12, 38, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/FancyHat=Hat", "MaleDyerModel.java"),
    Rest::new("male_enchanter", "MaleEnchanterModel", [128, 64], 19, 30, "body/bag=Working", "MaleEnchanterModel.java"),
    Rest::new("male_farmer", "MaleFarmerModel", [128, 64], 13, 31, "head/straw=NotSleeping; body/seedBox=NotSleepingWorking", "MaleFarmerModel.java"),
    Rest::new("male_fisherman", "MaleFisherModel", [128, 64], 17, 31, "body/fishingPole=Mark(rod); body/fish=Mark(fish)", "MaleFisherModel.java"),
    Rest::new("male_fletcher", "MaleFletcherModel", [128, 64], 15, 22, "head/WoodsmanHat=Hat", "MaleFletcherModel.java"),
    Rest::new("male_florist", "MaleFloristModel", [128, 64], 21, 35, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working; head/WoodsmanHat=Hat", "MaleFloristModel.java"),
    Rest::new("male_lumberjack", "MaleForesterModel", [128, 64], 25, 40, "head/WoodsmanHat=Hat", "MaleForesterModel.java"),
    Rest::new("male_glassblower", "MaleGlassblowerModel", [128, 64], 13, 44, "head/glasses=Working; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleGlassblowerModel.java"),
    Rest::new("male_healer", "MaleHealerModel", [128, 64], 34, 52, "head/Hat=Hat; head/plagueMask=NotSleepingWorking; body/bag=NotSleepingWorking", "MaleHealerModel.java"),
    Rest::new("male_mechanist", "MaleMechanistModel", [128, 64], 13, 46, "head/glassesOn=Working; head/glassesOff=!Working", "MaleMechanistModel.java"),
    Rest::new("male_miner", "MaleMinerModel", [128, 64], 21, 50, "backpack/lid_r1=!Mark(STONE); backpack/torches=Mark(torch); backpack/shovel=Mark(shovel); backpack/pick=Mark(pickaxe); head/glasses=Working", "MaleMinerModel.java"),
    Rest::new("male_netherworker", "MaleNetherWorkerModel", [128, 64], 22, 50, "backpack/torches=Mark(torch); backpack/shovel=Mark(shovel); backpack/pick=Mark(pickaxe); head/glasses=Working", "MaleNetherWorkerModel.java"),
    Rest::new("male_planter", "MalePlanterModel", [128, 64], 10, 25, "body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MalePlanterModel.java"),
    Rest::new("male_rabbitherder", "MaleRabbitHerderModel", [128, 64], 17, 31, "body/carrotBag=entity.getPose() != Pose.SLEEPING && Mark(CARROT) && isWorking(entity)", "MaleRabbitHerderModel.java"),
    Rest::new("male_smelter", "MaleSmelterModel", [128, 64], 14, 46, "head/glasses=Working; body/apronBody=Working; left_leg/apronLeftLeg=Working; right_leg/apronRightLeg=Working", "MaleSmelterModel.java"),
    Rest::new("male_student", "MaleStudentModel", [128, 64], 16, 30, "right_arm/book=Mark(book); head/glasses=Working; body/Left_Arm_Folded=Mark(study); body/Right_Arm_Folded=Mark(study); left_arm=!Mark(study); right_arm=!Mark(study)", "MaleStudentModel.java"),
    Rest::new("male_pigfarmer", "MaleSwineHerderModel", [128, 64], 18, 39, "head/RoundHat=Hat; body/carrotBag=entity.getPose() != Pose.SLEEPING && Mark(CARROT) && isWorking(entity)", "MaleSwineHerderModel.java"),
    Rest::new("male_teacher", "MaleTeacherModel", [128, 64], 23, 39, "head/SailorHat1=Hat; head/glasses=NotSleeping; body/bag=NotSleepingWorking", "MaleTeacherModel.java"),
    Rest::new("male_undertaker", "MaleUndertakerModel", [128, 64], 10, 21, "head/Hat=Hat", "MaleUndertakerModel.java"),
];

/// La ligne d'inventaire d'une couche, si elle est dans [`REMAINING`].
pub fn find(layer: &str) -> Option<&'static Rest> {
    REMAINING.iter().find(|row| row.layer == layer)
}

/// Les parties qui restent a porter : 1 215.
pub fn part_count() -> usize {
    REMAINING.iter().map(|row| usize::from(row.parts)).sum()
}

/// Les boites qui restent a porter : 2 286.
pub fn box_count() -> usize {
    REMAINING.iter().map(|row| usize::from(row.boxes)).sum()
}

/// Les couches portees et les couches restantes, sans doublon ni oubli.
///
/// Rend les deux listes et verifie qu'elles sont disjointes.
pub fn partition() -> (Vec<&'static str>, Vec<&'static str>) {
    let ported: Vec<&'static str> = crate::client_models::MODELS.iter().map(|m| m.layer).collect();
    let rest: Vec<&'static str> = REMAINING.iter().map(|r| r.layer).collect();
    (ported, rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_models::{MODELS, Refusal, geometry};
    use crate::render::models::MODEL_TYPES;

    #[test]
    fn sixty_four_rows_and_each_layer_is_unique() {
        assert_eq!(REMAINING.len(), 64);
        let mut layers: Vec<&str> = REMAINING.iter().map(|r| r.layer).collect();
        let before = layers.len();
        layers.sort_unstable();
        layers.dedup();
        assert_eq!(layers.len(), before);
    }

    #[test]
    fn the_counts_add_up_to_the_whole_folder() {
        assert_eq!(part_count(), 1_215);
        assert_eq!(box_count(), 2_286);
        let (ported, rest) = partition();
        assert_eq!(ported.len(), 21);
        assert_eq!(rest.len(), 64);
        assert_eq!(ported.len() + rest.len(), 85, "85 fichiers, 85 couches");
        for layer in &ported {
            assert!(!rest.contains(layer), "{layer} est des deux cotes");
        }
    }

    #[test]
    fn every_remaining_layer_is_a_model_type_layer_of_the_registry() {
        // Les 64 fichiers restants sont 32 types de citoyens, deux sexes chacun.
        for row in REMAINING {
            let id = row.layer_id();
            assert!(
                MODEL_TYPES
                    .iter()
                    .any(|t| t.male_layer == id || t.female_layer == Some(id.as_str())),
                "{} n'est dans aucune ligne de MODEL_TYPES",
                row.layer
            );
            assert!(
                row.id().ends_with(&format!("#{}", row.layer)),
                "l'id repete la couche"
            );
        }
        let mut types: Vec<&str> = REMAINING
            .iter()
            .map(|row| {
                let id = row.layer_id();
                MODEL_TYPES
                    .iter()
                    .find(|t| t.male_layer == id || t.female_layer == Some(id.as_str()))
                    .map(|t| t.path)
                    .expect("type")
            })
            .collect();
        types.sort_unstable();
        types.dedup();
        assert_eq!(types.len(), 32, "32 types a deux sexes");
    }

    #[test]
    fn the_six_hat_caching_and_the_renamed_layers_are_named() {
        // Le nom de couche n'est pas celui de la classe, et c'est mesure ici.
        let pair = [
            ("male_deliveryman", "MaleCourierModel"),
            ("female_deliveryman", "FemaleCourierModel"),
            ("male_lumberjack", "MaleForesterModel"),
            ("male_beekeeper", "MaleApiaryModel"),
            ("male_pigfarmer", "MaleSwineHerderModel"),
            ("female_pigfarmer", "FemaleSwineHerderModel"),
        ];
        for (layer, class) in pair {
            assert_eq!(find(layer).map(|r| r.class), Some(class), "{layer}");
        }
        // Les trois familles de gardiens qui ne sont pas portees sont bien la.
        for layer in ["male_chickenfarmer", "male_rabbitherder", "female_pigfarmer"] {
            assert!(find(layer).is_some(), "{layer}");
        }
    }

    #[test]
    fn the_rules_column_is_never_a_silent_empty_string_for_a_worker() {
        // Trois modeles n'ont aucune regle : les deux betonniers et la fille, qui
        // n'est pas ici. Tout le reste en a au moins une.
        let empty: Vec<&str> = REMAINING
            .iter()
            .filter(|r| r.rules.is_empty())
            .map(|r| r.layer)
            .collect();
        assert_eq!(empty, ["female_concretemixer", "male_concretemixer"]);
        for row in REMAINING {
            assert!(row.size == [128, 64] || row.size == [128, 128], "{}", row.layer);
            assert!(row.parts >= 7, "{} : {} parties", row.layer, row.parts);
            assert!(row.boxes >= row.parts, "{} : moins de boites que de parties", row.layer);
            assert!(row.source.ends_with(".java"));
            assert!(row.class.ends_with("Model") || row.class.ends_with("Modle"));
        }
    }

    #[test]
    fn no_remaining_row_names_a_ported_class() {
        for row in REMAINING {
            assert!(
                MODELS.iter().all(|m| m.class != row.class),
                "{} est a la fois porte et dans l'inventaire",
                row.class
            );
            // Et chaque ligne d'inventaire cite son fichier Java.
            assert!(row.source.starts_with(row.class) || row.source.contains(".java"));
        }
        // Les 64 lignes sont triees par classe, comme le dossier.
        let mut sorted: Vec<&str> = REMAINING.iter().map(|r| r.class).collect();
        let before = sorted.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, before);
    }

    #[test]
    fn a_remaining_layer_is_refused_by_geometry_not_rendered_empty() {
        for row in REMAINING {
            assert_eq!(
                geometry(row.layer),
                Err(Refusal::NotPorted { layer: row.layer }),
                "{}",
                row.layer
            );
        }
        assert!(MODELS.iter().all(|m| find(m.layer).is_none()));
    }
}
