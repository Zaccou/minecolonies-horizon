//! Les modules **spécifiques** de la plantation : les treize cultures, leur table, et le
//! contrat de champ du bâtiment `plantation`.
//!
//! Java référence : `core/colony/buildings/workerbuildings/plantation/modules/specific/`
//! — treize classes, **977 lignes** —, `BuildingPlantation.java` (441 lignes) et
//! `BuildingExtensionsModule.java` (le socle des modules à extensions).
//!
//! | Fichier | Question | Java |
//! | --- | --- | --- |
//! | `crop` | ce que chaque culture plante, à quelle hauteur elle se récolte, avec quel outil, sous quelle recherche | les treize fichiers de `modules/specific/` |
//! | `cause` | ce que chaque culture refuse, et d'où vient le refus | `isValidHarvestBlock`, `canHarvest`, les préconditions |
//! | `field` | combien de champs et de cultures une hutte accepte, ce qu'elle garde, ce qu'elle ne mange pas | `BuildingPlantation.java:75-186`, `:240-305` |
//! | `tool` | la jointure entre les trois outils du module et les quatorze du registre | `ModEquipmentTypes`, `BuildingPlantation.java:75-76` |
//!
//! ## L'étage qui manquait, et pourquoi ce n'est pas une seconde copie
//!
//! La **règle exécutable** des treize cultures est déjà portée :
//! `crate::ai_work_09::plantation_specific` porte les treize `crops/` et les cinq
//! `family/`, et rend déjà un `decideFieldWork` complet. Ce module-ci ne la rejoue pas.
//! Il ajoute les trois choses qu'un port de règles ne donne pas :
//!
//! 1. **la table** — les valeurs qu'aucune méthode publique ne rend : le seuil de récolte
//!    (`getMinimumPlantLength` est protégée), le plafond de colonne
//!    (`getMaximumPlantLength`), la chance d'un champ bonemealé (`getPercentageChance`),
//!    et le prédicat de récolte sous sa forme close ([`Harvest`]) ;
//! 2. **le contrat de hutte** — les quatre conditions d'affectation d'un champ
//!    (`BuildingExtensionsModule.java:236` puis `BuildingPlantation.java:267-270`), le
//!    plafond `ceil(level / 2)`, les trois champs hérités, l'item que le coffre garde,
//!    l'item que le planteur ne mange pas ;
//! 3. **les deux jointures** — [`tool`] vers `crate::jobs`, [`field`] vers
//!    `crate::building` et `crate::colony_buildings`.
//!
//! Ce qui est recopié (les seuils, la chance, le prédicat) n'est pas une seconde vérité :
//! les tests de `crop` et de `cause` pilotent les **vrais modules** — une colonne d'un
//! bloc de moins n'est pas récoltée, chaque bloc de la table l'est, chaque refus rendu
//! appartient à la liste de sa culture. Une divergence casse un test.
//!
//! ## Les nombres, parce que trois d'entre eux se ressemblent
//!
//! | Quoi | Combien | Où |
//! | --- | ---: | --- |
//! | cultures | **13** | `ModBuildingExtensionsInitializer.java:25-71` |
//! | lignes de Java portées | **977** | les treize fichiers |
//! | familles de croissance | **5** | `modules/generic/` |
//! | cultures sans recherche | **3** (canne, cactus, pickle) | le `null` d'`AbstractPlantationModule.java:87-91` |
//! | effets de recherche utilisés | **4** sur les 106 | `ResearchConstants.java:152-156` |
//! | outils | **3** (`none`, `axe`, `shears`) sur les 14 du registre | `ModEquipmentTypes` |
//! | positions de travail | **20**, **121**, **10** | `AbstractPlantationModule.java:115-118`, `BoneMealedPlantModule.java:181-184`, `SeapicklePlantModule.java:97-101` |
//! | actions par champ | **10**, **1**, **5** selon la famille | `getActionLimit` |
//! | champs par hutte | `ceil(level / 2)`, `+1` avec `plantationlarge` | `BuildingPlantation.java:240-252` |
//!
//! ## Trois prémisses du brief qui ne tiennent pas
//!
//! 1. **« douze fichiers »** : il y en a treize. `WeepingVinesPlantModule.java` manque à
//!    la liste, et c'est lui qui fait tomber le total sur 977.
//! 2. **« temps de pousse » et « rendement »** : ces treize fichiers n'en portent aucun.
//!    La pousse est celle de vanilla (`randomTick`, `BoneMealItem`), le butin est la table
//!    de butin du bloc cassé (`EntityAIWorkPlanter.java:371`). Le seul nombre de
//!    croissance écrit est le **seuil de récolte**, et MineColonies ne connaît que le
//!    compte qu'il **demande** (`getPlantsToRequest`) et le nombre de blocs par action.
//!    `MANQUANT.md` §2.
//! 3. **« biome »** : aucun des treize modules ne lit un biome, et la hutte n'en filtre
//!    aucun. Ce que les cultures exigent est un **support** vanilla — de l'eau, un tronc,
//!    de l'air au-dessus du sol — que MineColonies ne teste pas et que le port nomme
//!    comme précondition de vanilla. `MANQUANT.md` §1.
//!
//! ## Ce que ce module ne fait pas
//!
//! - **aucune décision** : `PLANT`, `HARVEST`, `CLEAR`, `BONEMEAL`, `NONE` sont rendus par
//!   `SpecificModule::decide_field_work` (`ai_work_09`), avec la position d'action et
//!   l'état de remise à zéro.
//! - **aucune écriture au monde** : `setBlockAndUpdate`
//!   (`EntityAIWorkPlanter.java:317`), `mineBlock` (`:371`) et `applyBonemeal` (`:352`)
//!   restent à l'appelant.
//! - **aucune position de travail lue** : elles viennent du blueprint et sont du ressort
//!   de `crate::manager_02` (`PlantationField`).
//! - **aucun chemin** : la position de marche est celle du module ; le chemin est
//!   `crate::entity_pathfinding`.
//! - **aucune requête** : [`field::required_item`] dit ce qu'il faut garder ; la demande
//!   est `crate::requests`.

pub mod cause;
pub mod crop;
pub mod field;
pub mod tool;

pub use cause::{Cause, allows, possible};
pub use crop::{
    COCOA_RIPE_AGE, Crop, CropSpec, DEFAULT_CHANCE, DEFAULT_MAX_WORKING_POSITIONS,
    DEFAULT_MIN_LENGTH, Growth, Harvest, MAX_PICKLES, RESEARCH_PREFIX, SPECS, spec, specs,
};
pub use field::{
    AUTO_FIELDS, FIELD_MODULE, LARGE_EFFECT, Refusal, Request, concurrent_crops, distinct,
    distinct_with, max_fields, may_assign, may_eat, required_item,
};
pub use tool::{
    KEPT_TOOL_FLOOR, KEPT_TOOLS, accepts_tool, keeps_tool, kind as tool_kind, request_for,
};

/// Le nombre de cultures de ce dossier — `ModBuildingExtensionsInitializer.java:25-71`.
pub const CROP_COUNT: usize = Crop::ALL.len();

/// Le nombre de lignes de Java que ces treize cultures portent : 977.
pub const JAVA_LINES: u32 = 977;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{Kind, MAX_BUILDING_LEVEL};
    use crate::colony_buildings::{Gate, ModuleKey, gate};

    fn all_research(_: &str) -> bool {
        true
    }

    #[test]
    fn the_briefs_counts_and_the_measures_disagree_twice_and_the_port_says_which() {
        assert_eq!(
            CROP_COUNT, 13,
            "the brief says twelve; the folder holds thirteen"
        );
        assert_eq!(
            SPECS.iter().map(|spec| spec.java_lines).sum::<u32>(),
            JAVA_LINES
        );
        assert_eq!(Crop::ALL.len(), SPECS.len());
        // The one file the brief omits is a real module with a real entry.
        assert!(Crop::ALL.contains(&Crop::WeepingVines));
        assert_eq!(Crop::WeepingVines.extension(), "plantation_weeping_vines");
    }

    #[test]
    fn the_plantation_is_the_hut_of_the_field_module_and_it_hires_one_planter() {
        assert!(crate::colony_buildings::accepts(
            Kind::Plantation,
            ModuleKey::PlantationFields
        ));
        assert_eq!(FIELD_MODULE, ModuleKey::PlantationFields);
        // The field count is a formula of the level, so the module holds nothing before
        // the first build — the same `OnceBuilt` gate as every per-level module.
        assert_eq!(
            gate(Kind::Plantation, ModuleKey::PlantationFields),
            Gate::OnceBuilt
        );
        let planter = crate::jobs::employ(Kind::Plantation, crate::jobs::Job::Planter);
        assert!(
            planter.is_ok(),
            "the plantation hires a planter in BuildingModules"
        );
    }

    #[test]
    fn every_crop_is_reachable_by_the_two_tags_it_declares() {
        for crop in Crop::ALL {
            let by_field = crate::ai_work_09::plantation_specific::for_field_tag(crop.field_tag())
                .unwrap_or_else(|why| panic!("{crop:?}: {why}"));
            assert_eq!(by_field.extension(), crop.extension(), "{crop:?}");
            let by_work = crate::ai_work_09::plantation_specific::for_work_tag(crop.work_tag())
                .unwrap_or_else(|why| panic!("{crop:?}: {why}"));
            assert_eq!(by_work.extension(), crop.extension(), "{crop:?}");
            // ... and the tag pair is the one of `SchematicTagConstants.getPlantationTags()`.
            assert_ne!(crop.field_tag(), crop.work_tag(), "{crop:?}");
        }
    }

    #[test]
    fn a_hut_accepts_one_field_per_half_level_and_refuses_the_next() {
        for level in 1..=MAX_BUILDING_LEVEL {
            let slots = concurrent_crops(level);
            assert_eq!(slots, (level + 1) / 2, "level {level}");
            let mut owned: Vec<Crop> = Vec::new();
            for crop in [Crop::SugarCane, Crop::Cactus, Crop::SeaPickle, Crop::Kelp]
                .iter()
                .copied()
                .take(slots as usize)
            {
                assert_eq!(
                    may_assign(Kind::Plantation, level, &owned, crop, false, &all_research),
                    Ok(()),
                    "level {level} refuses field {} of {slots}",
                    owned.len() + 1
                );
                owned.push(crop);
            }
            // The field list is full, so the next one is refused on the field count —
            // a level 5 hut with three fields refuses the fourth (`:246-252`).
            let next = Crop::Bamboo;
            assert_eq!(
                may_assign(Kind::Plantation, level, &owned, next, false, &all_research),
                Err(field::Refusal::NoFieldSlot {
                    used: owned.len(),
                    allowed: slots
                }),
                "level {level}"
            );
        }
    }

    #[test]
    fn the_large_effect_is_the_one_the_capacity_reads_and_it_is_declared() {
        assert_eq!(
            crate::colony_buildings::capacity_on(Kind::Plantation, FIELD_MODULE).effect(),
            Some(LARGE_EFFECT)
        );
        assert!(
            crate::research::effect::category(LARGE_EFFECT).is_some(),
            "the capacity reads an effect the research data does not declare"
        );
        // `:249` only tests `> 0`, so the count moves by exactly one.
        assert_eq!(max_fields(5, true), max_fields(5, false) + 1);
    }

    #[test]
    fn every_reason_is_used_and_exactly_three_crops_refuse_nothing_at_all() {
        let mut seen = Vec::new();
        let mut silent = Vec::new();
        for crop in Crop::ALL {
            let causes = possible(crop);
            if causes.is_empty() {
                silent.push(crop);
            }
            assert!(causes.len() <= 3, "{crop:?} lists {} reasons", causes.len());
            for cause in causes {
                seen.push(*cause);
                assert!(
                    !cause.key().is_empty() && !cause.java().is_empty(),
                    "{cause:?} has no key or no Java line"
                );
            }
        }
        // La famille bonemealée n'a pas d'action `CLEAR` et trois de ses quatre filles ont
        // des prédicats complémentaires : elles ne peuvent rien refuser (cause.rs).
        assert_eq!(
            silent,
            vec![Crop::SeaPickle, Crop::CrimsonPlants, Crop::WarpedPlants]
        );
        // The six reasons are all used by at least one crop.
        for cause in [
            Cause::SpotTaken,
            Cause::MinimumLength,
            Cause::NotRipe,
            Cause::NothingToBonemeal,
            Cause::Soil,
            Cause::Support,
        ] {
            assert!(seen.contains(&cause), "{cause:?} is listed by no crop");
        }
    }

    #[test]
    fn the_three_tool_kinds_of_the_thirteen_modules_are_a_third_of_the_registry() {
        let mut kinds = Vec::new();
        for crop in Crop::ALL {
            let kind = tool_kind(crop.tool());
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        assert_eq!(
            kinds,
            vec![
                crate::jobs::ToolKind::None,
                crate::jobs::ToolKind::Axe,
                crate::jobs::ToolKind::Shears
            ]
        );
        assert_eq!(crate::jobs::ToolKind::ALL.len(), 14);
    }
}
