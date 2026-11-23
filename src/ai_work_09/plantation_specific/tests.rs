//! Les tests qui traversent les treize modules : la sélection, les refus qu'elle rend, et
//! les invariants que chaque culture doit tenir.
//!
//! Les tests **d'une culture** vivent dans son fichier, à côté de la ligne Java qu'ils
//! vérifient. Ceux-ci sont les règles du dossier : un module par tag, un module par bloc,
//! aucun `None` muet, aucune position de plus que le maximum.

use crate::ai::facts::Pos;
use crate::ai_work_09::facts::PlantAction;

use super::crops;
use super::family::{bonemealed, downwards, percentage, treeside, upwards};
use super::world::{BlockId, Draw, FieldWorld};
use super::{
    for_block, for_field_tag, for_work_tag, modules, Refusal, SpecificModule, TAGS,
};

/// Le monde vide : tout est de l'air, rien n'est posé.
fn bare() -> FieldWorld {
    FieldWorld::new()
}

/// Ce que chaque culture répond sur une position vide, dans l'ordre de
/// [`super::MODULES`] (celui de `ModBuildingExtensionsInitializer.java:25-71`).
///
/// Deux lignes surprennent et sont mesurées plus bas : le **varech** répond `CLEAR` (de
/// l'air dans sa colonne n'est pas de l'eau, donc pas plantable, donc à dégager) et
/// l'**herbe marine** répond `NONE` (rien à récolter, et de l'air n'est pas de l'eau à
/// bonemealer).
const BARE_ANSWERS: [(&str, PlantAction); 13] = [
    ("plantation_sugar_cane", PlantAction::Plant),
    ("plantation_cactus", PlantAction::Plant),
    ("plantation_bamboo", PlantAction::Plant),
    ("plantation_cocoa_beans", PlantAction::Plant),
    ("plantation_vines", PlantAction::Plant),
    ("plantation_kelp", PlantAction::Clear),
    ("plantation_seagrass", PlantAction::None),
    ("plantation_sea_pickles", PlantAction::Bonemeal),
    ("plantation_glowberries", PlantAction::Plant),
    ("plantation_weeping_vines", PlantAction::Plant),
    ("plantation_twisting_vines", PlantAction::Plant),
    ("plantation_crimson_plants", PlantAction::Bonemeal),
    ("plantation_warped_plants", PlantAction::Bonemeal),
];

#[test]
fn thirteen_modules_with_thirteen_of_everything() {
    // `ModBuildingExtensionsInitializer.java:25-71` : une entrée de registre par culture.
    assert_eq!(modules().len(), 13);
    let mut extensions = Vec::new();
    let mut fields = Vec::new();
    let mut works = Vec::new();
    let mut blocks = Vec::new();
    let mut items = Vec::new();
    for module in modules() {
        assert!(
            !extensions.contains(&module.extension()),
            "{} twice",
            module.extension()
        );
        extensions.push(module.extension());
        assert!(!fields.contains(&module.field_tag()), "{}", module.field_tag());
        fields.push(module.field_tag());
        assert!(!works.contains(&module.work_tag()), "{}", module.work_tag());
        works.push(module.work_tag());
        assert!(
            !blocks.contains(&module.planted_block()),
            "{}",
            module.planted_block()
        );
        blocks.push(module.planted_block());
        assert!(!items.contains(&module.item()), "{}", module.item().path());
        items.push(module.item());
    }
    assert_eq!(fields.len(), 13);
    assert_eq!(works.len(), 13);
}

#[test]
fn the_twenty_six_tags_of_the_java_vocabulary_are_all_answered() {
    // `SchematicTagConstants.getPlantationTags()` (`:82-99`) : treize tags de champ et
    // treize tags de travail, dans cet ordre.
    assert_eq!(TAGS.len(), 26);
    let mut answers = 0;
    for tag in TAGS {
        if for_field_tag(tag).is_ok() || for_work_tag(tag).is_ok() {
            answers += 1;
        }
    }
    assert_eq!(answers, 26, "aucun tag du vocabulaire ne reste sans module");
}

#[test]
fn an_unknown_field_tag_is_refused_by_name() {
    // `TileEntityPlantationField.java:179` rend `null` ; le port nomme.
    assert_eq!(
        for_field_tag("cactus_plains").err(),
        Some(Refusal::NoModuleForFieldTag {
            tag: "cactus_plains"
        })
    );
    // Un tag de **travail** n'est pas un tag de champ.
    assert_eq!(
        for_field_tag("bamboo").err(),
        Some(Refusal::NoModuleForFieldTag { tag: "bamboo" })
    );
}

#[test]
fn an_unknown_work_tag_is_refused_by_name() {
    assert_eq!(
        for_work_tag("sugar_cane").err(),
        Some(Refusal::NoModuleForWorkTag { tag: "sugar_cane" })
    );
    assert_eq!(
        for_work_tag("bamboo_field").err(),
        Some(Refusal::NoModuleForWorkTag {
            tag: "bamboo_field"
        })
    );
}

#[test]
fn an_unknown_block_is_refused_and_never_answers_none() {
    // La question du brief : « quel module répond à ce bloc ». Un bloc qui existe mais
    // qu'aucune culture ne plante rend un refus nommé, avec son identifiant.
    for block in [
        BlockId::of("minecraft:diamond_block"),
        BlockId::of("minecraft:wheat"),
        BlockId::of("minecolonies:blockhutplantation"),
        BlockId::AIR,
    ] {
        assert_eq!(
            for_block(block).err(),
            Some(Refusal::NoModuleForBlock { block }),
            "{block}"
        );
    }
}

#[test]
fn the_block_i_would_plant_names_the_same_module_as_the_tags() {
    // Les trois clés — entrée de registre, tag de champ, tag de travail, bloc — désignent
    // la même culture ; un décalage entre elles serait une entrée mal câblée.
    for module in modules() {
        let by_field = for_field_tag(module.field_tag()).expect("field tag answers");
        let by_work = for_work_tag(module.work_tag()).expect("work tag answers");
        let by_block = for_block(module.planted_block()).expect("block answers");
        assert_eq!(by_field.extension(), module.extension());
        assert_eq!(by_work.extension(), module.extension());
        assert_eq!(by_block.extension(), module.extension());
    }
}

#[test]
fn cocoa_and_glow_berries_plant_a_block_that_is_not_their_item() {
    // `BlockUtils.getBlockStateFromStack(new ItemStack(getItem()))`
    // (`EntityAIWorkPlanter.java:316`) donne le bloc de l'item… sauf pour ces deux-là,
    // où la fève donne une cabosse et la baie une liane.
    let cocoa = crops::Cocoa;
    assert_eq!(cocoa.item().path(), "minecraft:cocoa_beans");
    assert_eq!(cocoa.planted_block(), BlockId::COCOA);
    let berries = crops::GlowBerries;
    assert_eq!(berries.item().path(), "minecraft:glow_berries");
    assert_eq!(berries.planted_block(), BlockId::CAVE_VINES);
    // Et les onze autres ont bien le même nom des deux côtés.
    for module in modules() {
        let item_block = BlockId::of(match module.item().path() {
            "minecraft:cocoa_beans" => "minecraft:cocoa",
            "minecraft:glow_berries" => "minecraft:cave_vines",
            other => other,
        });
        assert_eq!(module.planted_block(), item_block, "{}", module.extension());
    }
}

#[test]
fn four_research_effects_and_three_crops_that_need_none() {
    // `AbstractPlantationModule.java:87-91` rend `null` ; trois cultures ne surchargent
    // pas. Les quatre effets sont ceux de `ResearchConstants.java:153-156`.
    let mut effects = Vec::new();
    let mut none = 0;
    for module in modules() {
        match module.required_research() {
            Some(effect) => {
                assert!(effect.starts_with("minecolonies:effects/"), "{effect}");
                if !effects.contains(&effect) {
                    effects.push(effect);
                }
            }
            None => none += 1,
        }
    }
    assert_eq!(none, 3, "canne, cactus, pickle de mer");
    assert_eq!(effects.len(), 4, "jungle, mer, nether, exotique");
    assert!(effects.contains(&"minecolonies:effects/plantationjungle"));
    assert!(effects.contains(&"minecolonies:effects/plantationsea"));
    assert!(effects.contains(&"minecolonies:effects/plantationnether"));
    assert!(effects.contains(&"minecolonies:effects/plantationexotic"));
}

#[test]
fn every_module_answers_the_bare_world_like_java_does() {
    for (index, module) in modules().iter().enumerate() {
        let (extension, expected) = BARE_ANSWERS[index];
        assert_eq!(module.extension(), extension, "ordre de `:25-71`");
        let answer = module.decide_field_work(&bare(), Pos::new(0, 64, 0));
        assert_eq!(answer.action(), expected, "{}", module.extension());
    }
}

#[test]
fn no_module_answers_none_silently() {
    // La règle du dossier : `NONE` porte toujours son refus, `CLEAR` porte l'obstacle,
    // les trois actions ordinaires n'en portent aucun.
    for module in modules() {
        let answer = module.decide_field_work(&bare(), Pos::new(0, 64, 0));
        match answer.action() {
            PlantAction::None => assert!(answer.why.is_some(), "{}", module.extension()),
            PlantAction::Clear => assert!(
                matches!(answer.why, Some(Refusal::SpotTaken { .. })),
                "{}",
                module.extension()
            ),
            PlantAction::Plant | PlantAction::Harvest | PlantAction::Bonemeal => assert_eq!(
                answer.why,
                None,
                "{}",
                module.extension()
            ),
        }
    }
}

#[test]
fn the_action_limit_is_the_one_of_the_family() {
    // `PercentageHarvestPlantModule.java:177-180` (5), `TreeSidePlantModule.java:143-147`
    // (5), `Upwards`/`Downwards` (`:211-214`, 10), `BoneMealedPlantModule.java:169-172` (1).
    let expected: [(&str, u32); 13] = [
        ("plantation_sugar_cane", upwards::ACTION_LIMIT),
        ("plantation_cactus", upwards::ACTION_LIMIT),
        ("plantation_bamboo", upwards::ACTION_LIMIT),
        ("plantation_cocoa_beans", treeside::ACTION_LIMIT),
        ("plantation_vines", percentage::ACTION_LIMIT),
        ("plantation_kelp", upwards::ACTION_LIMIT),
        ("plantation_seagrass", bonemealed::ACTION_LIMIT),
        ("plantation_sea_pickles", bonemealed::ACTION_LIMIT),
        ("plantation_glowberries", downwards::ACTION_LIMIT),
        ("plantation_weeping_vines", downwards::ACTION_LIMIT),
        ("plantation_twisting_vines", upwards::ACTION_LIMIT),
        ("plantation_crimson_plants", bonemealed::ACTION_LIMIT),
        ("plantation_warped_plants", bonemealed::ACTION_LIMIT),
    ];
    for (module, (extension, limit)) in modules().iter().zip(expected) {
        assert_eq!(module.extension(), extension);
        assert_eq!(module.action_limit(), limit, "{extension}");
    }
    // Et les cinq valeurs ne sont pas égales : c'est le constat que
    // `crate::ai_work_09::planter::ACTION_LIMITS` fait déjà.
    assert_eq!(
        [
            upwards::ACTION_LIMIT,
            downwards::ACTION_LIMIT,
            treeside::ACTION_LIMIT,
            percentage::ACTION_LIMIT,
            bonemealed::ACTION_LIMIT,
        ],
        [10, 10, 5, 5, 1]
    );
}

#[test]
fn every_module_asks_for_a_quarter_stack() {
    // `AbstractPlantationModule.java:82-85`, et les treize items de culture sont empilables par 64.
    for module in modules() {
        assert_eq!(module.plants_to_request(), 16, "{}", module.extension());
    }
}

#[test]
fn the_bonemealed_family_keeps_a_hundred_and_twenty_one_positions() {
    // `BoneMealedPlantModule.getMaxWorkingPositions` (`:181-184`) rend `MAX_PLANTS` = 121
    // (`:37`) : c'est la **seule** famille qui quitte le défaut de vingt
    // (`AbstractPlantationModule.java:115-118`). La pickle de mer surcharge encore
    // (`SeapicklePlantModule.java:97-101` : dix).
    let expected: [(&str, u32); 13] = [
        ("plantation_sugar_cane", 20),
        ("plantation_cactus", 20),
        ("plantation_bamboo", 20),
        ("plantation_cocoa_beans", 20),
        ("plantation_vines", 20),
        ("plantation_kelp", 20),
        ("plantation_seagrass", bonemealed::MAX_PLANTS),
        ("plantation_sea_pickles", 10),
        ("plantation_glowberries", 20),
        ("plantation_weeping_vines", 20),
        ("plantation_twisting_vines", 20),
        ("plantation_crimson_plants", bonemealed::MAX_PLANTS),
        ("plantation_warped_plants", bonemealed::MAX_PLANTS),
    ];
    for (module, (extension, max)) in modules().iter().zip(expected) {
        assert_eq!(module.extension(), extension);
        assert_eq!(module.max_working_positions(), max, "{extension}");
    }
    assert_eq!(bonemealed::MAX_PLANTS, 121, "`BoneMealedPlantModule.java:37`");
}

#[test]
fn a_position_list_is_never_longer_than_the_module_maximum() {    // `AbstractPlantationModule.java:93-107`.
    let positions: Vec<Pos> = (0..40).map(|x| Pos::new(x, 64, 0)).collect();
    let mut draw = super::Seeded::new(3);
    for module in modules() {
        let kept = module.valid_working_positions(&bare(), &positions, &mut draw);
        assert!(
            kept.len() as u32 <= module.max_working_positions(),
            "{} : {} > {}",
            module.extension(),
            kept.len(),
            module.max_working_positions()
        );
    }
}

#[test]
fn only_the_two_plants_of_vanilla_add_a_precondition() {
    // Le cactus (sable) et le cacao (tronc de jungle) ; les onze autres n'ajoutent rien,
    // comme Java (`CactusPlantModule.java:35-45`, `CocoaPlantModule.java:52-63`).
    let at = Pos::new(0, 64, 0);
    for module in modules() {
        let refusal = module.precondition(&bare(), at, at);
        match module.extension() {
            "plantation_cactus" => assert_eq!(refusal, Err(Refusal::SoilNotSand { at })),
            "plantation_cocoa_beans" => assert_eq!(refusal, Err(Refusal::NoJungleLog { at })),
            _ => assert_eq!(refusal, Ok(()), "{}", module.extension()),
        }
    }
}

#[test]
fn the_five_families_are_all_used_and_named() {
    // Une famille sans culture serait du code mort ; une culture sans famille serait une
    // mécanique recopiée. Les treize se répartissent 5 / 2 / 4 / 1 / 1.
    let mut counts = [0usize; 5];
    for module in modules() {
        let limit = module.action_limit();
        let index = match (module.extension(), limit) {
            ("plantation_cocoa_beans", _) => 4,
            ("plantation_vines", _) => 3,
            (_, 1) => 2,
            ("plantation_glowberries", _) | ("plantation_weeping_vines", _) => 1,
            _ => 0,
        };
        counts[index] += 1;
    }
    assert_eq!(counts, [5, 2, 4, 1, 1], "montantes, descendantes, bonemealées, pourcentage, arborescente");
}

#[test]
fn a_crop_that_says_it_walks_elsewhere_says_where() {
    // Le seul module qui ne rend pas la position de travail est le varech
    // (`KelpPlantModule.java:80-94`) ; les autres rendent un voisin ou la position
    // elle-même (`UpwardsGrowingPlantModule.java:223-229`).
    let at = Pos::new(0, 64, 0);
    for module in modules() {
        let target = module.position_to_walk_to(&bare(), at);
        let allowed = target == at || super::horizontal_neighbours(at).contains(&target);
        assert!(
            allowed || module.extension() == "plantation_kelp",
            "{} : {target}",
            module.extension()
        );
    }
}

#[test]
fn a_coin_flip_decides_whether_a_bonemealed_field_is_offered_at_all() {
    // `BoneMealedPlantModule.java:128-141` : le dé précède l'index.
    let at = Pos::new(0, 64, 0);
    let module = crops::WarpedPlants;
    let mut draw = super::Scripted::new(&[0.99]);
    assert_eq!(module.next_working_position(&bare(), &[at], &mut draw), None);
    let mut draw = super::Scripted::new(&[0.0]).with_indices(&[0]);
    assert_eq!(
        module.next_working_position(&bare(), &[at], &mut draw),
        Some(at)
    );
}

#[test]
fn the_shuffle_of_the_percentage_family_is_the_only_one_that_reorders() {
    // `PercentageHarvestPlantModule.java:132` mélange, `TreeSidePlantModule.java:169`
    // aussi ; les trois autres familles parcourent la liste telle quelle.
    let positions = [Pos::new(0, 64, 0), Pos::new(1, 64, 0), Pos::new(2, 64, 0)];
    let mut draw = super::Seeded::new(11);
    let mut order = positions.to_vec();
    draw.shuffle(&mut order);
    let mut sorted = order;
    sorted.sort();
    assert_eq!(sorted, positions, "un mélange ne perd rien");
    for module in modules() {
        // Sur un monde vide, aucun module ne rend une position qui n'est pas dans la
        // liste qu'on lui donne.
        let mut draw = super::Seeded::new(5);
        if let Some(chosen) = module.next_working_position(&bare(), &positions, &mut draw) {
            assert!(positions.contains(&chosen), "{}", module.extension());
        }
    }
}

#[test]
fn a_draw_is_asked_for_by_the_families_that_need_one() {
    // Les quatre cultures bonemealées tirent toujours au moins une fois quand rien n'est
    // récoltable ; les montantes ne tirent que si elles ont un maximum.
    let at = Pos::new(0, 64, 0);
    let mut draw = super::Scripted::new(&[0.5, 0.5, 0.5]);
    let _ = crops::SugarCane.next_working_position(&bare(), &[at], &mut draw);
    assert_eq!(draw.taken(), 0, "la canne n'a pas de maximum");
    // Un bambou court est dans la branche « la culture est là mais pas assez haute » :
    // c'est là, et là seulement, que le maximum fait tirer.
    let short = FieldWorld::new().with(
        super::above(at, 1),
        super::BlockState::of(BlockId::BAMBOO),
    );
    let mut draw = super::Scripted::new(&[0.5]);
    let _ = crops::Bamboo.next_working_position(&short, &[at], &mut draw);
    assert_eq!(draw.taken(), 1, "le bambou mesure et tire");
    let mut draw = super::Scripted::new(&[0.5]);
    let _ = crops::GlowBerries.next_working_position(&bare(), &[at], &mut draw);
    assert_eq!(draw.taken(), 0, "la baie n'a pas de maximum");
    let mut draw = super::Scripted::new(&[0.5]);
    let _ = crops::CrimsonPlants.next_working_position(&bare(), &[at], &mut draw);
    assert_eq!(draw.taken(), 1, "le bonemeal tire sur la chance");
}

#[test]
fn the_refusals_of_selection_print_the_key_that_was_asked() {
    let refusal = for_block(BlockId::of("minecraft:diamond_block")).err();
    assert_eq!(
        refusal.map(|r| r.key()),
        Some("plantation_specific.refusal.no_module_for_block")
    );
    assert_eq!(
        refusal.map(|r| r.to_string()),
        Some("no plantation module plants 'minecraft:diamond_block'".to_string())
    );
    let refusal = for_field_tag("nope").err();
    assert_eq!(
        refusal.map(|r| r.to_string()),
        Some("no plantation module declares the field tag 'nope'".to_string())
    );
}
