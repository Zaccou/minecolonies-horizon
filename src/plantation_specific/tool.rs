//! L'outil : ce que chaque culture demande pour être récoltée, et ce que la hutte garde
//! dans son coffre.
//!
//! Java référence : `getRequiredTool()` des treize modules (`BambooPlantModule.java:74-78`,
//! `VinePlantModule.java:61-65`, et `ModEquipmentTypes.none` pour les dix autres), lu par
//! `EntityAIWorkPlanter.holdEfficientTool` (`:366-369`) ; et le constructeur de
//! `BuildingPlantation` (`:75-76`), qui déclare les deux outils que la hutte garde.
//!
//! ## Deux vocabulaires, une jointure
//!
//! `ModEquipmentTypes` a quatorze entrées et c'est `crate::jobs::tool::ToolKind` qui les
//! porte. Le module de culture, lui, nomme son outil avec trois valeurs seulement
//! (`none`, `axe`, `shears`). Ce fichier est la jointure — trois lignes de `match`, et
//! c'est tout : il ne rouvre pas la table des outils, il la nomme.
//!
//! ## Ce que la hutte garde, et pourquoi ce n'est pas la même liste
//!
//! Les treize cultures n'en demandent que trois outils, mais la hutte en garde **deux**
//! quel que soit son contenu : une hache et des cisailles
//! (`BuildingPlantation.java:75-76`), entre `TOOL_LEVEL_WOOD_OR_GOLD` et
//! `getMaxEquipmentLevel()`. La hache sert au bambou et au cacao, les cisailles à la
//! vigne ; ni l'une ni l'autre n'est demandée par un champ de canne à sucre, et la hutte
//! les garde quand même. C'est [`KEPT_TOOLS`].
//!
//! Un planteur qui n'a pas l'outil ne casse pas : `holdEfficientTool` le demande
//! (`EntityAIWorkPlanter.java:366-369`) et attend. C'est pour ça que
//! [`request_for`] rend une [`ToolRequest`] et non un booléen.

use crate::ai_work_09::plantation_specific::Tool;
use crate::jobs::{TOOL_LEVEL_WOOD_OR_GOLD, ToolKind, ToolRequest, max_equipment_level};

use super::Crop;

/// Les deux outils que la hutte garde dans son coffre, quel que soit le contenu de ses
/// champs : `keepX.put(... ModEquipmentTypes.axe ...)` et `... shears ...`
/// (`BuildingPlantation.java:75-76`), une unité chacun et renouvelée si besoin
/// (`new Tuple<>(1, true)`).
pub const KEPT_TOOLS: [ToolKind; 2] = [ToolKind::Axe, ToolKind::Shears];

/// Le niveau d'outil qu'un coffre de hutte accepte au minimum : `TOOL_LEVEL_WOOD_OR_GOLD`
/// (`:75-76`), c'est-à-dire 0 — le bois ou l'or, et tout ce qui vaut mieux.
pub const KEPT_TOOL_FLOOR: i32 = TOOL_LEVEL_WOOD_OR_GOLD;

/// L'entrée de `ModEquipmentTypes` que ce `Tool` nomme.
///
/// Trois valeurs pour quatorze entrées : c'est tout ce que les treize modules
/// demandent.
pub fn kind(tool: Tool) -> ToolKind {
    match tool {
        Tool::None => ToolKind::None,
        Tool::Axe => ToolKind::Axe,
        Tool::Shears => ToolKind::Shears,
    }
}

/// Ce que la culture de ce champ demande à la hutte, ou `None` quand elle ne demande
/// rien.
///
/// `ModEquipmentTypes.none` (`ModEquipmentTypes.java:54-58`) n'est pas un outil : c'est
/// « n'importe quelle pile sert », et Java ne lève aucune requête pour lui. Les dix
/// cultures qui le déclarent rendent donc `None`, et c'est pour ça que la réponse est un
/// `Option` et pas un `ToolRequest` à niveau de main.
///
/// Les bornes sont celles de `crate::jobs::request` — `AbstractEntityAIBasic.java:995-999`
/// — que la hutte passe par son propre niveau et son propre plafond.
pub fn request_for(
    crop: Crop,
    building_level: i32,
    max_building_level: i32,
) -> Option<ToolRequest> {
    let tool = kind(crop.tool());
    if tool == ToolKind::None {
        return None;
    }
    Some(crate::jobs::request(
        tool,
        building_level,
        max_building_level,
    ))
}

/// La hutte garde-t-elle ce genre d'outil ? `BuildingPlantation.java:75-76`.
pub fn keeps_tool(kind: ToolKind) -> bool {
    KEPT_TOOLS.contains(&kind)
}

/// Une pile de niveau `stack_level` est-elle un outil que la hutte garde ?
///
/// C'est le prédicat de `keepX` (`:75-76`) : le niveau doit tomber entre
/// [`KEPT_TOOL_FLOOR`] et `getMaxEquipmentLevel()`, **bornes comprises**
/// (`ItemStackUtils.hasEquipmentLevel`, `api/colony/requestsystem/requestable/Tool.java:181`).
/// Un niveau de main (`-1`) ne passe donc jamais, ce qui est le but : une main n'est pas
/// un outil à garder.
///
/// `stack_level` doit être le niveau **effectif** — Java y ajoute le meilleur
/// enchantement avant de comparer (`ItemStackUtils.verifyEquipmentLevel`,
/// `:264-271`) ; le port n'a pas de pile et le prend du caller.
pub fn accepts_tool(
    kind: ToolKind,
    stack_level: i32,
    building_level: i32,
    max_building_level: i32,
) -> bool {
    kind.accepts(
        stack_level,
        KEPT_TOOL_FLOOR,
        max_equipment_level(building_level, max_building_level),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::MAX_BUILDING_LEVEL;
    use crate::jobs::{BASIC_TOOL_LEVEL, TOOL_LEVEL_HAND, TOOL_LEVEL_MAXIMUM};

    #[test]
    fn the_three_tools_of_the_thirteen_modules_are_three_registry_entries() {
        assert_eq!(kind(Tool::None).name(), "none");
        assert_eq!(kind(Tool::Axe).name(), "axe");
        assert_eq!(kind(Tool::Shears).name(), "shears");
        // Les trois chemins existent dans la table des quatorze du registre.
        for tool in [Tool::None, Tool::Axe, Tool::Shears] {
            let entry = kind(tool);
            assert_eq!(ToolKind::from_name(entry.name()), Some(entry), "{entry:?}");
        }
    }

    #[test]
    fn only_the_bamboo_and_the_cocoa_ask_for_an_axe_and_only_the_vine_for_shears() {
        for crop in Crop::ALL {
            let asked = request_for(crop, 3, MAX_BUILDING_LEVEL);
            let expected = match crop {
                Crop::Bamboo | Crop::Cocoa => Some(ToolKind::Axe),
                Crop::Vine => Some(ToolKind::Shears),
                _ => None,
            };
            assert_eq!(asked.map(|request| request.kind), expected, "{crop:?}");
        }
    }

    #[test]
    fn the_ten_crops_that_declare_none_ask_for_no_request_at_all() {
        let quiet = Crop::ALL
            .iter()
            .filter(|crop| request_for(**crop, 3, MAX_BUILDING_LEVEL).is_none())
            .count();
        assert_eq!(quiet, 10, "ten crops declare ModEquipmentTypes.none");
        assert_eq!(Crop::SugarCane.tool(), Tool::None);
    }

    #[test]
    fn the_floor_of_a_tool_request_is_a_wooden_or_golden_one() {
        let request =
            request_for(Crop::Bamboo, 3, MAX_BUILDING_LEVEL).expect("bamboo wants an axe");
        assert_eq!(request.min, TOOL_LEVEL_WOOD_OR_GOLD);
        assert_eq!(request.min, 0);
        assert_eq!(request.kind, ToolKind::Axe);
    }

    #[test]
    fn the_ceiling_of_the_request_is_the_huts_own_level() {
        for level in 1..MAX_BUILDING_LEVEL {
            let request =
                request_for(Crop::Vine, level, MAX_BUILDING_LEVEL).expect("the vine wants shears");
            assert_eq!(request.max, level, "at hut level {level}");
        }
        // ... and a hut at its own top level asks without a ceiling.
        let top = request_for(Crop::Vine, MAX_BUILDING_LEVEL, MAX_BUILDING_LEVEL)
            .expect("the vine wants shears");
        assert_eq!(top.max, TOOL_LEVEL_MAXIMUM);
    }

    #[test]
    fn a_level_zero_hut_still_asks_for_a_usable_tool() {
        let request = request_for(Crop::Cocoa, 0, MAX_BUILDING_LEVEL).expect("cocoa wants an axe");
        assert_eq!(request.min, TOOL_LEVEL_WOOD_OR_GOLD);
        assert_eq!(request.max, BASIC_TOOL_LEVEL);
        assert!(request.min <= request.max);
    }

    #[test]
    fn the_hut_keeps_an_axe_and_shears_and_nothing_else() {
        assert_eq!(KEPT_TOOLS, [ToolKind::Axe, ToolKind::Shears]);
        assert!(keeps_tool(ToolKind::Axe));
        assert!(keeps_tool(ToolKind::Shears));
        for other in ToolKind::ALL {
            if other != ToolKind::Axe && other != ToolKind::Shears {
                assert!(!keeps_tool(other), "{other:?} is not kept by a plantation");
            }
        }
    }

    #[test]
    fn a_kept_tool_is_accepted_from_the_wooden_tier_up_to_the_hut_ceiling() {
        // Keep predicate of `BuildingPlantation.java:75-76`: [0, maxEquipmentLevel].
        assert!(accepts_tool(
            ToolKind::Axe,
            TOOL_LEVEL_WOOD_OR_GOLD,
            2,
            MAX_BUILDING_LEVEL
        ));
        assert!(accepts_tool(ToolKind::Axe, 2, 2, MAX_BUILDING_LEVEL));
        assert!(!accepts_tool(ToolKind::Axe, 3, 2, MAX_BUILDING_LEVEL));
        // A bare hand is not a tool to keep.
        assert!(!accepts_tool(
            ToolKind::Axe,
            TOOL_LEVEL_HAND,
            5,
            MAX_BUILDING_LEVEL
        ));
        // ... and the top hut has no ceiling at all.
        assert!(accepts_tool(
            ToolKind::Shears,
            99,
            MAX_BUILDING_LEVEL,
            MAX_BUILDING_LEVEL
        ));
    }
}
