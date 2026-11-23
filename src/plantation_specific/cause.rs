//! Ce que chaque culture **refuse** : la seconde moitié de « ce que la plantation sait
//! faire d'une culture ».
//!
//! Les treize modules ne refusent pas grand-chose, et ce fichier ne leur prête pas de
//! règles : il **classe** les refus que `crate::ai_work_09::plantation_specific` rend
//! déjà, par culture. Deux usages, tous les deux concrets :
//!
//! - une fenêtre qui montre « ce champ ne fait rien » a besoin de dire *pourquoi* sans
//!   rejouer une décision ; [`possible`] est la liste fermée des raisons qu'une culture
//!   peut donner, et [`Cause::of`] traduit le refus rendu en cette liste ;
//! - un test peut exiger qu'aucun module ne rende une raison hors de sa liste — c'est
//!   ce que font les tests de ce fichier, en pilotant les vrais modules.
//!
//! ## Les six raisons, et d'où elles viennent
//!
//! | Raison | Décidée à | Cultures |
//! | --- | --- | --- |
//! | [`Cause::SpotTaken`] | `isValidClearingBlock` = `!isValidHarvestBlock` (`UpwardsGrowingPlantModule.java:93-96`, `DownwardsGrowingPlantModule.java:93-96`, `PercentageHarvestPlantModule.java:85-88`, `TreeSidePlantModule.java:85-88`) | toutes sauf les quatre bonemealées |
//! | [`Cause::MinimumLength`] | `canHarvest`, branche `enablePercentChance == false` (`UpwardsGrowingPlantModule.java:158-162`, `DownwardsGrowingPlantModule.java:158-162`) | les six cultures à colonne |
//! | [`Cause::NotRipe`] | `CocoaPlantModule.java:77-86`, et le fait que le cacao ne se dégage pas (`:71-75`) | le cacao seul |
//! | [`Cause::NothingToBonemeal`] | `BoneMealedPlantModule.java:86-91` | l'herbe marine seule (voir [`possible`]) |
//! | [`Cause::Soil`] | **vanilla** : `CactusBlock.canSurvive` exige le tag `minecraft:sand` ; `CactusPlantModule` ne regarde jamais le sol (`:35-45`) | le cactus seul |
//! | [`Cause::Support`] | **vanilla** : `CocoaBlock.canSurvive` exige un tronc ; `getPlantingBlockState` (`CocoaPlantModule.java:52-63`) rend un état sans face quand il n'en trouve pas | le cacao seul |
//!
//! Les deux dernières sont des refus **du port**, pas du mod : Java pose le bloc et laisse
//! vanilla le casser au tick suivant, ce qui perd l'item. C'est dit au-dessus de chaque
//! variante et `MANQUANT.md` §1 nomme ce qu'il faudrait pour les lire au lieu de les
//! approximer.
//!
//! **La canne à sucre n'a pas de [`Cause::Soil`]** alors que vanilla lui demande de l'eau
//! à côté de sa base : `SugarCanePlantModule.java` ne surcharge que
//! `isValidHarvestBlock` et `getRequiredTool`, et `EntityAIWorkPlanter.handlePlantingAction`
//! (`:301-327`) ne consulte pas `canSurvive`. Un champ de canne loin de l'eau est donc
//! planté, et Java ne le sait pas. `MANQUANT.md` §1.

use crate::ai::facts::Pos;
use crate::ai_work_09::plantation_specific::Refusal;

use super::Crop;

/// Les six raisons qu'une culture peut donner, nommées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: une raison de plus serait un refus de plus dans refusal.rs
pub enum Cause {
    /// La case de travail est occupée par autre chose que la culture : le module dégage.
    SpotTaken,
    /// La colonne n'a pas atteint `getMinimumPlantLength`.
    MinimumLength,
    /// Une cabosse est là, plus jeune que son dernier âge.
    NotRipe,
    /// Ni récolte ni bonemeal possible sur cette case d'un champ bonemealé.
    NothingToBonemeal,
    /// **Refus du port** : le cactus ne tiendrait pas sur ce sol (vanilla, hors sources).
    Soil,
    /// **Refus du port** : aucune face de tronc ne porterait le cacao (vanilla).
    Support,
}

impl Cause {
    /// La raison d'un refus, ou `None` quand ce refus n'est pas une raison de culture —
    /// les trois refus de **recherche de module** (`NoModuleForFieldTag`,
    /// `NoModuleForWorkTag`, `NoModuleForBlock`) ne viennent pas d'une culture et n'ont
    /// donc pas de cause ici.
    pub fn of(why: &Refusal) -> Option<Cause> {
        match why {
            Refusal::SpotTaken { .. } => Some(Cause::SpotTaken),
            Refusal::MinimumLengthNotReached { .. } => Some(Cause::MinimumLength),
            Refusal::NotRipe { .. } => Some(Cause::NotRipe),
            Refusal::NothingToBonemeal { .. } => Some(Cause::NothingToBonemeal),
            Refusal::SoilNotSand { .. } => Some(Cause::Soil),
            Refusal::NoJungleLog { .. } => Some(Cause::Support),
            Refusal::NoModuleForFieldTag { .. }
            | Refusal::NoModuleForWorkTag { .. }
            | Refusal::NoModuleForBlock { .. } => None,
        }
    }

    /// La clé stable du message, **empruntée au refus** : aucune chaîne n'est recopiée
    /// ici, donc aucune ne peut diverger de `plantation_specific.refusal.*`.
    pub fn key(self) -> &'static str {
        let origin = Pos::new(0, 0, 0);
        match self {
            Cause::SpotTaken => Refusal::SpotTaken { at: origin }.key(),
            Cause::MinimumLength => Refusal::MinimumLengthNotReached { minimum: 0 }.key(),
            Cause::NotRipe => Refusal::NotRipe { at: origin }.key(),
            Cause::NothingToBonemeal => Refusal::NothingToBonemeal { at: origin }.key(),
            Cause::Soil => Refusal::SoilNotSand { at: origin }.key(),
            Cause::Support => Refusal::NoJungleLog { at: origin }.key(),
        }
    }

    /// La ligne qui décide ce refus, `fichier.java:ligne`.
    pub fn java(self) -> &'static str {
        match self {
            Cause::SpotTaken => "UpwardsGrowingPlantModule.java:93-96",
            Cause::MinimumLength => "UpwardsGrowingPlantModule.java:158-162",
            Cause::NotRipe => "CocoaPlantModule.java:77-86",
            Cause::NothingToBonemeal => "BoneMealedPlantModule.java:86-91",
            Cause::Soil => "vanilla: CactusBlock.canSurvive (hors sources)",
            Cause::Support => "CocoaPlantModule.java:55-62",
        }
    }
}

/// Une colonne qui monte ou qui descend : elle dégage, puis attend la hauteur.
const COLUMN: &[Cause] = &[Cause::SpotTaken, Cause::MinimumLength];
/// Le cactus, qui a en plus sa précondition de sol (la première testée).
const CACTUS: &[Cause] = &[Cause::Soil, Cause::SpotTaken, Cause::MinimumLength];
/// Un champ bonemealé : ni `CLEAR` ni longueur, une seule raison — **et seulement pour
/// l'herbe marine**. Voir [`possible`].
const BONEMEAL: &[Cause] = &[Cause::NothingToBonemeal];
/// Trois des quatre cultures bonemealées ne peuvent **rien** refuser : leurs deux
/// prédicats se partagent les états possibles (voir [`possible`]).
const NO_CAUSE: &[Cause] = &[];
/// La vigne : elle dégage, et n'a pas de seuil de longueur.
const SHARE: &[Cause] = &[Cause::SpotTaken];
/// Le cacao : sa précondition de tronc, le dégagement, puis la maturité.
const LOG_SIDE: &[Cause] = &[Cause::Support, Cause::SpotTaken, Cause::NotRipe];

/// Les raisons que cette culture peut donner, précondition d'abord.
///
/// **Trois cultures n'en donnent aucune, et c'est mesuré.** La famille bonemealée n'a
/// que trois issues — récolter, bonemealer, ou `NONE` —, et le `NONE` n'arrive que si
/// `isValidHarvestBlock` **et** `isValidBonemealLocation` sont faux tous les deux. Or
/// trois des quatre cultures posent ces deux prédicats en **complémentaires** :
///
/// | Culture | récolte | bonemeal | un état qui ne soit ni l'un ni l'autre ? |
/// | --- | --- | --- | --- |
/// | herbe marine | de l'eau **et** du seagrass | un bloc d'eau | **oui** : de la pierre au-dessus du sol |
/// | pickle de mer | une pickle mûre, ou tout non-air | une pickle jeune, ou de l'air | non |
/// | écarlate, biscornue | tout non-air | de l'air | non |
///
/// [`Crop::SeaPickle`], [`Crop::CrimsonPlants`] et [`Crop::WarpedPlants`] rendent donc
/// toujours une action, et un appelant qui affiche « ce champ ne fait rien » n'a rien à
/// leur faire dire. C'est une propriété du Java, pas du port : la branche `NONE`
/// (`BoneMealedPlantModule.java:86-91`) est écrite pour la famille et inatteignable pour
/// trois de ses quatre filles.
pub fn possible(crop: Crop) -> &'static [Cause] {
    match crop {
        Crop::SugarCane
        | Crop::Bamboo
        | Crop::Kelp
        | Crop::GlowBerries
        | Crop::WeepingVines
        | Crop::TwistingVines => COLUMN,
        Crop::Cactus => CACTUS,
        Crop::Seagrass => BONEMEAL,
        Crop::SeaPickle | Crop::CrimsonPlants | Crop::WarpedPlants => NO_CAUSE,
        Crop::Vine => SHARE,
        Crop::Cocoa => LOG_SIDE,
    }
}

/// La même question, à partir du refus rendu : `None` quand la culture ne pouvait pas
/// donner cette raison, `Some(raison)` quand elle le pouvait.
///
/// C'est la forme qui sert à une assertion : un module qui rend une raison hors de sa
/// liste est un port qui a dérivé.
pub fn allows(crop: Crop, why: &Refusal) -> Option<Cause> {
    let cause = Cause::of(why)?;
    possible(crop).contains(&cause).then_some(cause)
}

/// Une case au-dessus de la position de travail, ou en dessous : le seul monde dont ces
/// tests ont besoin.
const TEST_POS: Pos = Pos::new(0, 64, 0);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_work_09::plantation_specific::{BlockId, BlockState, FieldWorld, above, below};
    use crate::plantation_specific::Growth;

    fn why(crop: Crop, world: &FieldWorld) -> Option<Refusal> {
        crop.module().decide_field_work(world, TEST_POS).why
    }

    /// Une colonne de `height` blocs de `block`, du bon côté pour cette culture.
    fn column_world(crop: Crop, height: u32, block: BlockId) -> FieldWorld {
        let mut world = FieldWorld::new();
        let down = matches!(crop.growth(), Growth::Down { .. });
        for step in 1..=height {
            let at = if down {
                below(TEST_POS, step as i32)
            } else {
                above(TEST_POS, step as i32)
            };
            world.set(at, BlockState::of(block));
        }
        world
    }

    #[test]
    fn every_cause_comes_back_from_the_refusal_it_names() {
        let origin = TEST_POS;
        let pairs = [
            (Cause::SpotTaken, Refusal::SpotTaken { at: origin }),
            (
                Cause::MinimumLength,
                Refusal::MinimumLengthNotReached { minimum: 6 },
            ),
            (Cause::NotRipe, Refusal::NotRipe { at: origin }),
            (
                Cause::NothingToBonemeal,
                Refusal::NothingToBonemeal { at: origin },
            ),
            (Cause::Soil, Refusal::SoilNotSand { at: origin }),
            (Cause::Support, Refusal::NoJungleLog { at: origin }),
        ];
        let mut keys = Vec::new();
        for (cause, refusal) in pairs {
            assert_eq!(Cause::of(&refusal), Some(cause), "{cause:?}");
            let key = cause.key();
            assert_eq!(key, refusal.key(), "{cause:?} invents its own key");
            assert!(key.starts_with("plantation_specific.refusal."), "{key}");
            assert!(!keys.contains(&key), "{key} twice");
            keys.push(key);
            assert!(
                !cause.java().is_empty(),
                "{cause:?} names no Java line for its refusal"
            );
        }
    }

    #[test]
    fn a_module_search_refusal_is_not_a_crop_cause() {
        for refusal in [
            Refusal::NoModuleForFieldTag { tag: "sugar_field" },
            Refusal::NoModuleForWorkTag { tag: "sugar" },
            Refusal::NoModuleForBlock {
                block: BlockId::of("minecraft:diamond_block"),
            },
        ] {
            assert_eq!(
                Cause::of(&refusal),
                None,
                "{refusal:?} is a lookup, not a crop"
            );
        }
    }

    #[test]
    fn a_short_column_refuses_on_length_and_only_the_column_crops_can_say_so() {
        for crop in [Crop::SugarCane, Crop::Bamboo, Crop::Kelp, Crop::GlowBerries] {
            let min = crop.min_length().expect("a column crop has a minimum");
            let block = match crop.harvest() {
                super::super::Harvest::Blocks(blocks) => blocks[0],
                other => panic!("{crop:?} is not a listed-block crop: {other:?}"),
            };
            let world = column_world(crop, min - 1, block);
            let refusal = why(crop, &world).expect("a short column has nothing to do");
            assert_eq!(
                allows(crop, &refusal),
                Some(Cause::MinimumLength),
                "{crop:?}"
            );
        }
        // ... et les quatre bonemealées ne peuvent pas donner cette raison.
        for crop in [
            Crop::Seagrass,
            Crop::SeaPickle,
            Crop::CrimsonPlants,
            Crop::WarpedPlants,
        ] {
            assert!(
                !possible(crop).contains(&Cause::MinimumLength),
                "{crop:?} has no length at all"
            );
        }
    }

    #[test]
    fn the_bonemealed_family_only_refuses_where_its_two_predicates_leave_a_hole() {
        // De l'herbe marine sous un bloc de pierre : ni récoltable (le fluide n'est pas
        // de l'eau), ni bonemealable (ce n'est pas un bloc d'eau) — le seul trou de la
        // famille (`SeagrassPlantModule.java:71-78`).
        let stone = FieldWorld::new().with(
            above(TEST_POS, 1),
            BlockState::of(BlockId::of("minecraft:stone")),
        );
        let refusal = why(Crop::Seagrass, &stone).expect("stone above a seagrass has no action");
        assert_eq!(
            allows(Crop::Seagrass, &refusal),
            Some(Cause::NothingToBonemeal)
        );
        assert_eq!(possible(Crop::Seagrass), BONEMEAL);

        // Les trois autres n'ont pas ce trou : leurs deux prédicats se partagent les
        // états, donc elles rendent toujours une action.
        for crop in [Crop::SeaPickle, Crop::CrimsonPlants, Crop::WarpedPlants] {
            assert!(
                possible(crop).is_empty(),
                "{crop:?} cannot refuse anything, its predicates are complementary"
            );
            for state in [
                BlockState::of(BlockId::AIR),
                BlockState::of(BlockId::of("minecraft:stone")),
                BlockState::of(BlockId::SEA_PICKLE),
                BlockState::of(BlockId::SEA_PICKLE).with_pickles(4),
            ] {
                let world = FieldWorld::new().with(above(TEST_POS, 1), state);
                assert_eq!(
                    why(crop, &world),
                    None,
                    "{crop:?} refuses on {state:?}, which contradicts its empty list"
                );
            }
        }
    }

    #[test]
    fn only_cocoa_can_refuse_a_fruit_that_is_not_ripe() {
        let young = FieldWorld::new().with(TEST_POS, BlockState::of(BlockId::COCOA).with_age(1));
        let refusal = why(Crop::Cocoa, &young).expect("a young cocoa has nothing to do");
        assert_eq!(allows(Crop::Cocoa, &refusal), Some(Cause::NotRipe));
        for crop in Crop::ALL {
            if crop != Crop::Cocoa {
                assert!(
                    !possible(crop).contains(&Cause::NotRipe),
                    "{crop:?} has no ripeness rule"
                );
            }
        }
    }

    #[test]
    fn only_the_cactus_refuses_for_its_soil_and_only_when_the_port_asks() {
        assert!(possible(Crop::Cactus).contains(&Cause::Soil));
        for crop in Crop::ALL {
            if crop != Crop::Cactus {
                assert!(!possible(crop).contains(&Cause::Soil), "{crop:?}");
            }
        }
        // Java ne produit jamais ce refus : c'est la précondition du port, et elle n'est
        // donc pas dans `decide_field_work`.
        let sand = FieldWorld::new().with(TEST_POS, BlockState::of(BlockId::SAND));
        assert_eq!(
            Crop::Cactus
                .module()
                .precondition(&sand, TEST_POS, above(TEST_POS, 1)),
            Ok(())
        );
        let dirt = FieldWorld::new().with(TEST_POS, BlockState::of(BlockId::of("minecraft:dirt")));
        assert_eq!(
            Crop::Cactus
                .module()
                .precondition(&dirt, TEST_POS, above(TEST_POS, 1)),
            Err(Refusal::SoilNotSand { at: TEST_POS })
        );
    }

    #[test]
    fn only_cocoa_refuses_without_a_log_and_the_port_is_the_one_asking() {
        let bare = FieldWorld::new();
        assert_eq!(
            Crop::Cocoa.module().precondition(&bare, TEST_POS, TEST_POS),
            Err(Refusal::NoJungleLog { at: TEST_POS })
        );
        let trunk = FieldWorld::new().with(
            crate::ai_work_09::plantation_specific::north(TEST_POS),
            BlockState::of(BlockId::JUNGLE_LOG),
        );
        assert_eq!(
            Crop::Cocoa
                .module()
                .precondition(&trunk, TEST_POS, TEST_POS),
            Ok(())
        );
        for crop in Crop::ALL {
            if crop != Crop::Cocoa {
                assert!(!possible(crop).contains(&Cause::Support), "{crop:?}");
            }
        }
    }

    #[test]
    fn only_the_vine_and_cocoa_clear_in_place_and_the_bonemealed_never_clear() {
        let stone =
            FieldWorld::new().with(TEST_POS, BlockState::of(BlockId::of("minecraft:stone")));
        for crop in [Crop::Vine, Crop::Cocoa] {
            let refusal = why(crop, &stone).expect("an occupied spot is named");
            assert_eq!(allows(crop, &refusal), Some(Cause::SpotTaken), "{crop:?}");
        }
        // Un champ bonemealé ne dégage pas : une pickle jeune se bonemeale, et une case
        // qui ne donne ni récolte ni bonemeal rend `NONE` sans `CLEAR`
        // (`BoneMealedPlantModule.java:78-92`).
        let pickled = FieldWorld::new().with(
            above(TEST_POS, 1),
            BlockState::of(BlockId::SEA_PICKLE).with_pickles(1),
        );
        assert_eq!(
            why(Crop::SeaPickle, &pickled),
            None,
            "a young pickle is bone-mealed, never cleared"
        );
        for crop in [
            Crop::Seagrass,
            Crop::SeaPickle,
            Crop::CrimsonPlants,
            Crop::WarpedPlants,
        ] {
            assert!(!possible(crop).contains(&Cause::SpotTaken), "{crop:?}");
        }
    }

    #[test]
    fn every_reason_a_module_renders_is_in_its_own_list() {
        // Un balayage : pour chaque culture, quatre états canoniques, et la raison rendue
        // doit appartenir à la liste de la culture — ou ne pas exister.
        let states = [
            BlockState::of(BlockId::AIR),
            BlockState::of(BlockId::of("minecraft:stone")),
            BlockState::of(BlockId::BAMBOO),
            BlockState::of(BlockId::COCOA).with_age(1),
        ];
        for crop in Crop::ALL {
            for state in states {
                for at in [TEST_POS, above(TEST_POS, 1), below(TEST_POS, 1)] {
                    let world = FieldWorld::new().with(at, state);
                    if let Some(refusal) = why(crop, &world) {
                        let cause = Cause::of(&refusal).unwrap_or_else(|| {
                            panic!(
                                "{crop:?} renders a reason that is not a crop cause: {refusal:?}"
                            )
                        });
                        assert!(
                            possible(crop).contains(&cause),
                            "{crop:?} renders {cause:?}, which its list does not hold"
                        );
                    }
                }
            }
        }
    }
}
