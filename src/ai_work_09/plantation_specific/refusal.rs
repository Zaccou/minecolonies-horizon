//! Les refus nommés des modules de plantation spécifiques : ce que le module ne peut
//! pas faire à une position, et **pourquoi**.
//!
//! Java ne nomme rien de tout ça. `decideFieldWork` rend un
//! `PlantationModuleResult` — `NONE` quand il n'y a rien à faire, `CLEAR` quand un bloc
//! obstrue — et l'appelant ne sait pas distinguer « le bambou n'a pas six blocs » de
//! « cette position n'est pas du bambou ». [`Refusal`] est la seule chose que ce port
//! ajoute à la règle : **le nom de l'absence**, jamais un changement de décision.
//!
//! Trois familles de refus, et chacune dit son genre :
//!
//! | Famille | Quand | Ce que Java fait à la place |
//! | --- | --- | --- |
//! | sélection | aucun module ne répond à la clé demandée | `orElse(null)` (`TileEntityPlantationField.java:179`) |
//! | décision | le module n'a rien à faire ici | `PlantationModuleResult.NONE` |
//! | précondition | le module veut planter mais le monde l'interdit | rien : il pose et vanilla casse |
//!
//! **Le troisième est un écart assumé, et c'est le seul.** Java ne vérifie pas que le
//! cactus a du sable sous lui (`CactusPlantModule.java` ne surcharge pas
//! `isValidPlantingBlock`, `:35-45`) : il pose le bloc, et c'est `CactusBlock` qui le
//! casse à la mise à jour suivante. Le port refuse **avant** de poser, pour ne pas
//! perdre l'item. `PLANTATION_SPECIFIC.md` §4 le compte comme divergence, avec sa ligne.

use std::fmt;

use crate::ai::facts::Pos;

use super::world::BlockId;

/// Ce que le module ne peut pas faire, nommé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// Aucun des treize modules ne déclare ce tag de champ.
    ///
    /// Java référence : `TileEntityPlantationField.getPlantationFieldEntryFromFieldTag`
    /// (`:167-180`) cherche l'entrée dont un module a ce `getFieldTag()`, et rend
    /// **`null`** quand il n'en trouve aucune (`:179`) — sans dire lequel manquait.
    NoModuleForFieldTag { tag: &'static str },
    /// Aucun module ne déclare ce tag de position de travail.
    ///
    /// Java référence : le tag de travail est une clé de lecture de blueprint, jamais
    /// une clé de recherche de module (`BuildingPlantation.java:102`,
    /// `BlockPlantationField.java:191`) : un tag sans position ne produit qu'un
    /// avertissement (`BlockPlantationField.java:192-197`). Le port, qui cherche le
    /// module par ce tag aussi, nomme le cas.
    NoModuleForWorkTag { tag: &'static str },
    /// Aucun module ne plante ce bloc.
    ///
    /// Ce refus est **propre au port** : Java ne choisit jamais un module par bloc, il
    /// le choisit par tag de champ (`TileEntityPlantationField.java:170`). Le brief
    /// demande la question « quel module répond à ce bloc », d'où ce nom ; un bloc
    /// inconnu y rend ce refus au lieu d'un `None` muet.
    NoModuleForBlock { block: BlockId },
    /// La position de travail est occupée par autre chose que la culture.
    ///
    /// Java référence : `isValidClearingBlock` = `!isValidHarvestBlock`
    /// (`UpwardsGrowingPlantModule.java:124-127`, `DownwardsGrowingPlantModule.java:
    /// 124-127`, `PercentageHarvestPlantModule.java:116-119`,
    /// `TreeSidePlantModule.java:116-119`) : le module répond `CLEAR` et dégage la
    /// place. Le port répond la même chose **et** nomme l'obstacle.
    SpotTaken { at: Pos },
    /// La plante est là mais n'a pas atteint la longueur minimale.
    ///
    /// Java référence : `canHarvest` teste le bloc à `minimumPlantLength`
    /// (`UpwardsGrowingPlantModule.java:158-162`, `DownwardsGrowingPlantModule.java:
    /// 158-162`) ; s'il n'est pas de la culture, `decideWorkAction` rend `NONE`
    /// (`:103`). C'est le « pas encore assez haut » que rien ne nommait.
    MinimumLengthNotReached { minimum: u32 },
    /// Le fruit est là mais n'est pas mûr.
    ///
    /// Java référence : `CocoaPlantModule.isValidHarvestBlock` rend
    /// `!cocoa.isRandomlyTicking(blockState)` (`:77-86`), c'est-à-dire l'âge 2 ; un
    /// cacao plus jeune n'est ni récoltable ni dégageable (le module ne dégage que ce
    /// qui n'est pas du cacao, `:71-75`) donc `decideWorkAction` rend `NONE`
    /// (`TreeSidePlantModule.java:95`).
    NotRipe { at: Pos },
    /// Rien à récolter et rien à bonemealer à cette position.
    ///
    /// Java référence : `BoneMealedPlantModule.decideWorkAction` rend `NONE` quand le
    /// bloc au-dessus n'est ni récoltable (`:81-84`) ni un emplacement de bonemeal
    /// (`:86-89`), et `decideFieldWork` traduit ce `NONE` en
    /// `PlantationModuleResult.NONE` (`:67`).
    NothingToBonemeal { at: Pos },
    /// Le cactus ne peut pas être posé : le bloc de travail n'est pas du sable.
    ///
    /// **Vanilla, pas MineColonies.** `CactusPlantModule.java` ne surcharge que
    /// `isValidHarvestBlock` (`:35-39`) et `getRequiredTool` (`:41-45`) : il ne regarde
    /// jamais le sol. C'est `CactusBlock.canSurvive` qui exige le tag `minecraft:sand`
    /// sous le cactus — règle vanilla, absente des sources fournies, voir
    /// `MANQUANT.md` §3.
    SoilNotSand { at: Pos },
    /// Le cacao ne peut pas être posé : aucun tronc de jungle ne le porte.
    ///
    /// Java référence : `CocoaPlantModule.getPlantingBlockState` (`:52-63`) cherche un
    /// `Blocks.JUNGLE_LOG` au nord, au sud, à l'ouest puis à l'est, et rend l'état
    /// **inchangé** quand il n'en trouve aucun (`orElse(blockState)`, `:62`). L'état
    /// inchangé n'a pas de face : vanilla le casse. Le port refuse de le poser.
    NoJungleLog { at: Pos },
}

impl Refusal {
    /// La clé stable d'un message, à côté de `crate::ai_work_09::WorkRefusal::key`.
    pub fn key(self) -> &'static str {
        match self {
            Refusal::NoModuleForFieldTag { .. } => "plantation_specific.refusal.no_module_for_field_tag",
            Refusal::NoModuleForWorkTag { .. } => "plantation_specific.refusal.no_module_for_work_tag",
            Refusal::NoModuleForBlock { .. } => "plantation_specific.refusal.no_module_for_block",
            Refusal::SpotTaken { .. } => "plantation_specific.refusal.spot_taken",
            Refusal::MinimumLengthNotReached { .. } => {
                "plantation_specific.refusal.minimum_length_not_reached"
            }
            Refusal::NotRipe { .. } => "plantation_specific.refusal.not_ripe",
            Refusal::NothingToBonemeal { .. } => "plantation_specific.refusal.nothing_to_bonemeal",
            Refusal::SoilNotSand { .. } => "plantation_specific.refusal.soil_not_sand",
            Refusal::NoJungleLog { .. } => "plantation_specific.refusal.no_jungle_log",
        }
    }

    /// La ligne Java qui décide ce refus, `fichier.java:ligne`.
    pub fn java(self) -> &'static str {
        match self {
            Refusal::NoModuleForFieldTag { .. } => "TileEntityPlantationField.java:167-180",
            Refusal::NoModuleForWorkTag { .. } => "SchematicTagConstants.java:82-99",
            Refusal::NoModuleForBlock { .. } => "port: pas de branche Java (voir :170)",
            Refusal::SpotTaken { .. } => "UpwardsGrowingPlantModule.java:93-96",
            Refusal::MinimumLengthNotReached { .. } => "UpwardsGrowingPlantModule.java:158-162",
            Refusal::NotRipe { .. } => "CocoaPlantModule.java:77-86",
            Refusal::NothingToBonemeal { .. } => "BoneMealedPlantModule.java:86-91",
            Refusal::SoilNotSand { .. } => "vanilla: CactusBlock.canSurvive (hors sources)",
            Refusal::NoJungleLog { .. } => "CocoaPlantModule.java:55-62",
        }
    }
}

impl fmt::Display for Refusal {
    /// Ce qu'un journal peut écrire : le refus, et la donnée qui l'a déclenché.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NoModuleForFieldTag { tag } => {
                write!(f, "no plantation module declares the field tag '{tag}'")
            }
            Refusal::NoModuleForWorkTag { tag } => {
                write!(f, "no plantation module declares the work tag '{tag}'")
            }
            Refusal::NoModuleForBlock { block } => {
                write!(f, "no plantation module plants '{block}'")
            }
            Refusal::SpotTaken { at } => write!(f, "the working position {at} is occupied"),
            Refusal::MinimumLengthNotReached { minimum } => {
                write!(f, "the plant is shorter than {minimum} blocks")
            }
            Refusal::NotRipe { at } => write!(f, "the fruit at {at} is not ripe"),
            Refusal::NothingToBonemeal { at } => {
                write!(f, "nothing to harvest and nothing to bone-meal at {at}")
            }
            Refusal::SoilNotSand { at } => {
                write!(f, "the cactus soil at {at} is not sand")
            }
            Refusal::NoJungleLog { at } => {
                write!(f, "no jungle log holds the cocoa at {at}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_a_stable_key() {
        let refusals = [
            Refusal::NoModuleForFieldTag { tag: "sugar_field" },
            Refusal::NoModuleForWorkTag { tag: "sugar" },
            Refusal::NoModuleForBlock {
                block: BlockId::of("minecraft:diamond_block"),
            },
            Refusal::SpotTaken {
                at: Pos::new(1, 64, 1),
            },
            Refusal::MinimumLengthNotReached { minimum: 6 },
            Refusal::NotRipe {
                at: Pos::new(2, 65, 2),
            },
            Refusal::NothingToBonemeal {
                at: Pos::new(3, 64, 3),
            },
            Refusal::SoilNotSand {
                at: Pos::new(4, 63, 4),
            },
            Refusal::NoJungleLog {
                at: Pos::new(5, 65, 5),
            },
        ];
        let mut keys = Vec::new();
        for refusal in refusals {
            let key = refusal.key();
            assert!(key.starts_with("plantation_specific.refusal."), "{key}");
            assert!(!keys.contains(&key), "{key} twice");
            keys.push(key);
        }
        assert_eq!(keys.len(), 9);
    }

    #[test]
    fn every_refusal_names_a_source() {
        // Le refus de sélection par bloc est le seul qui n'a pas de branche Java ; tous
        // les autres citent un fichier et une ligne.
        assert_eq!(
            Refusal::SpotTaken {
                at: Pos::new(0, 0, 0)
            }
            .java(),
            "UpwardsGrowingPlantModule.java:93-96"
        );
        assert!(Refusal::NoModuleForBlock {
            block: BlockId::AIR
        }
        .java()
        .starts_with("port:"));
        assert!(
            Refusal::SoilNotSand {
                at: Pos::new(0, 0, 0)
            }
            .java()
            .starts_with("vanilla:")
        );
    }

    #[test]
    fn a_refusal_prints_what_it_carries() {
        assert_eq!(
            format!(
                "{}",
                Refusal::NoModuleForBlock {
                    block: BlockId::of("minecraft:diamond_block")
                }
            ),
            "no plantation module plants 'minecraft:diamond_block'"
        );
        assert_eq!(
            format!("{}", Refusal::MinimumLengthNotReached { minimum: 6 }),
            "the plant is shorter than 6 blocks"
        );
        assert_eq!(
            format!(
                "{}",
                Refusal::SpotTaken {
                    at: Pos::new(3, 64, 8)
                }
            ),
            "the working position 3,64,8 is occupied"
        );
    }
}
