//! Un outil : un type d'équipement, une plage de niveaux, et rien d'autre.
//!
//! Java : `Tool.java` (278 lignes), `EquipmentTypeEntry.java` (le registre et sa
//! migration d'identifiants), `ModEquipmentTypes.java` (les dix-huit entrées).
//!
//! # Ce qu'une demande d'outil ne dit pas
//!
//! Elle ne nomme **aucun objet** : « une pioche, au moins en fer, au plus en
//! diamant » se résout en n'importe quelle pioche de la colonie qui satisfait la
//! plage (`ItemStackUtils.hasEquipmentLevel`, `:229-237`). C'est pourquoi `Tool`
//! n'est pas `IConcreteDeliverable` : un entrepôt ne peut pas la chercher par objet
//! (`Tool.java:22` n'implémente que `IDeliverable`) et `getRequestedItems` n'existe
//! pas.
//!
//! # Le niveau n'est pas le niveau de l'objet
//!
//! `verifyEquipmentLevel` (`ItemStackUtils.java:264-271`) ajoute une prime
//! d'enchantement avant de comparer :
//!
//! ```text
//! reached = level + max(meilleur_enchantement - 1, 0)
//! admis   = reached >= minLevel && reached <= maxLevel
//! ```
//!
//! Le `- 1` est dans `getMaxEnchantmentLevel` (`:279-300` : `Math.max(maxLevel - 1, 0)`),
//! donc un objet Efficiency II compte comme un cran de plus, et Efficiency I comme
//! rien du tout. Les deux bornes sont **inclusives** ; c'est le `<=` de `:270`
//! contre le `<` de `:266`, et l'asymétrie est dans la source, pas ici.
//!
//! # Un niveau qu'on ne peut pas lire
//!
//! `getMiningLevel` d'un type d'équipement rend un entier, et `-1` veut dire « pas
//! un outil » : c'est la valeur de `minecolonies:none` (`ModEquipmentTypes.java:56`)
//! et de `lead` (`:163`). `-1 + 0 >= -1` est vrai, donc une demande d'outil à
//! `minLevel = TOOL_LEVEL_HAND` est satisfaite par **n'importe quel objet** — y
//! compris une brique. C'est le comportement de la source (`:181`), pas une
//! coquille du port, et le test le fige.

use super::{Facts, Kind, Refusal};
use crate::crafting::ItemId;

/// La borne basse du registre d'équipement — `EquipmentLevelConstants.java:14`.
///
/// Le champ `source` est là parce que c'est une constante : dans dix mois, `-1`
/// tout seul ne dit plus si c'est « main nue » ou « pas d'outil ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    pub level: i32,
    pub source: &'static str,
}

/// `TOOL_LEVEL_HAND` : la main nue.
pub const TOOL_LEVEL_HAND: Bound = Bound { level: -1, source: "EquipmentLevelConstants.java:14" };

/// `TOOL_LEVEL_MAXIMUM` : `Integer.MAX_VALUE`, donc « pas de plafond ».
pub const TOOL_LEVEL_MAXIMUM: Bound =
    Bound { level: i32::MAX, source: "EquipmentLevelConstants.java:68" };

/// Une ligne du registre d'équipement : son identifiant, son type, la clé `lang`
/// de son nom d'affichage (`ToolTranslationConstants.java`), et la ligne qui la
/// déclare.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub id: &'static str,
    pub kind: EquipmentKind,
    pub name_key: &'static str,
    pub source: &'static str,
}

/// Les dix-huit types d'équipement de `ModEquipmentTypes.java:54-171`, dans
/// l'ordre du registre.
///
/// **Les identifiants ne se déduisent pas des noms de champs** : `fishing_rod` est
/// enregistré `rod` (`:110`) et `flint_and_steel` `flintandsteel` (`:152`), et
/// `crossbow` et `spear` ne sont pas dans l'ordre alpha. C'est la table qui le dit,
/// une fois.
pub const EQUIPMENT: [Row; 18] = [
    Row {
        id: "minecolonies:none",
        kind: EquipmentKind::None,
        name_key: "com.minecolonies.coremod.tooltype.none",
        source: "ModEquipmentTypes.java:54",
    },
    Row {
        id: "minecolonies:pickaxe",
        kind: EquipmentKind::Pickaxe,
        name_key: "com.minecolonies.coremod.tooltype.pickaxe",
        source: "ModEquipmentTypes.java:60",
    },
    Row {
        id: "minecolonies:shovel",
        kind: EquipmentKind::Shovel,
        name_key: "com.minecolonies.coremod.tooltype.shovel",
        source: "ModEquipmentTypes.java:68",
    },
    Row {
        id: "minecolonies:axe",
        kind: EquipmentKind::Axe,
        name_key: "com.minecolonies.coremod.tooltype.axe",
        source: "ModEquipmentTypes.java:76",
    },
    Row {
        id: "minecolonies:hoe",
        kind: EquipmentKind::Hoe,
        name_key: "com.minecolonies.coremod.tooltype.hoe",
        source: "ModEquipmentTypes.java:83",
    },
    Row {
        id: "minecolonies:sword",
        kind: EquipmentKind::Sword,
        name_key: "com.minecolonies.coremod.tooltype.sword",
        source: "ModEquipmentTypes.java:90",
    },
    Row {
        id: "minecolonies:bow",
        kind: EquipmentKind::Bow,
        name_key: "com.minecolonies.coremod.tooltype.bow",
        source: "ModEquipmentTypes.java:98",
    },
    Row {
        id: "minecolonies:crossbow",
        kind: EquipmentKind::Crossbow,
        name_key: "com.minecolonies.coremod.tooltype.crossbow",
        source: "ModEquipmentTypes.java:104",
    },
    Row {
        id: "minecolonies:rod",
        kind: EquipmentKind::Rod,
        name_key: "com.minecolonies.coremod.tooltype.fishingrod",
        source: "ModEquipmentTypes.java:110",
    },
    Row {
        id: "minecolonies:shears",
        kind: EquipmentKind::Shears,
        name_key: "com.minecolonies.coremod.tooltype.shears",
        source: "ModEquipmentTypes.java:116",
    },
    Row {
        id: "minecolonies:shield",
        kind: EquipmentKind::Shield,
        name_key: "com.minecolonies.coremod.tooltype.shield",
        source: "ModEquipmentTypes.java:122",
    },
    Row {
        id: "minecolonies:helmet",
        kind: EquipmentKind::Helmet,
        name_key: "com.minecolonies.coremod.tooltype.helmet",
        source: "ModEquipmentTypes.java:128",
    },
    Row {
        id: "minecolonies:leggings",
        kind: EquipmentKind::Leggings,
        name_key: "com.minecolonies.coremod.tooltype.leggings",
        source: "ModEquipmentTypes.java:134",
    },
    Row {
        id: "minecolonies:chestplate",
        kind: EquipmentKind::Chestplate,
        name_key: "com.minecolonies.coremod.tooltype.chestplate",
        source: "ModEquipmentTypes.java:140",
    },
    Row {
        id: "minecolonies:boots",
        kind: EquipmentKind::Boots,
        name_key: "com.minecolonies.coremod.tooltype.boots",
        source: "ModEquipmentTypes.java:146",
    },
    Row {
        id: "minecolonies:flintandsteel",
        kind: EquipmentKind::FlintAndSteel,
        name_key: "com.minecolonies.coremod.tooltype.lighter",
        source: "ModEquipmentTypes.java:152",
    },
    Row {
        id: "minecolonies:lead",
        kind: EquipmentKind::Lead,
        name_key: "com.minecolonies.coremod.tooltype.lead",
        source: "ModEquipmentTypes.java:158",
    },
    Row {
        id: "minecolonies:spear",
        kind: EquipmentKind::Spear,
        name_key: "com.minecolonies.coremod.tooltype.spear",
        source: "ModEquipmentTypes.java:164",
    },
];

/// Un type d'équipement du registre — `EquipmentTypeEntry`, réduit à son identité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: les dix-huit entrées du registre, fermé sur la source
pub enum EquipmentKind {
    None,
    Pickaxe,
    Shovel,
    Axe,
    Hoe,
    Sword,
    Bow,
    Crossbow,
    Rod,
    Shears,
    Shield,
    Helmet,
    Leggings,
    Chestplate,
    Boots,
    FlintAndSteel,
    Lead,
    Spear,
}

impl EquipmentKind {
    /// La ligne du registre, ou `None` pour un type qui n'y est pas — ce qui ne
    /// peut pas arriver par [`Self::parse`], mais rend la table totale.
    pub fn row(self) -> Option<&'static Row> {
        EQUIPMENT.iter().find(|row| row.kind == self)
    }

    /// L'identifiant du registre, `minecolonies:pickaxe` (`getRegistryName`,
    /// `EquipmentTypeEntry.java:88-92`).
    pub fn id(self) -> &'static str {
        self.row().map(|row| row.id).unwrap_or("minecolonies:none")
    }

    /// La clé `lang` du nom affiché (`:95-99`), que la fenêtre de requêtes
    /// dessine dans `ToolRequest.getLongDisplayString` (`:581`).
    pub fn name_key(self) -> &'static str {
        self.row()
            .map(|row| row.name_key)
            .unwrap_or("com.minecolonies.coremod.tooltype.none")
    }

    /// `Tool.isArmor()` (`:230-234`) : les quatre pièces d'armure, comparées par
    /// identité de type d'équipement.
    pub fn is_armor(self) -> bool {
        matches!(
            self,
            Self::Helmet | Self::Leggings | Self::Chestplate | Self::Boots
        )
    }

    /// `EquipmentTypeEntry.parseResourceLocation` (`:71-78`), règle pour règle.
    ///
    /// Deux migrations y sont écrites, et elles comptent toutes les deux :
    ///
    /// 1. un identifiant **vanilla** est celui de ce mod (`:73-75`) : l'ancien
    ///    format écrivait `minecraft:pickaxe`, et `minecraft` est réécrit en
    ///    `minecolonies` ;
    /// 2. un **chemin vide** vaut `none` (`:76-77`), donc `""` et `"minecolonies:"`
    ///    désignent « pas un outil ».
    ///
    /// Un chemin inconnu est refusé ici alors que Java rend `null` et laisse
    /// `matches` attraper l'exception (`Tool.java:183-187`) : une demande d'outil
    /// qui ne peut jamais être satisfaite sans le dire.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        let raw = text.trim();
        let (namespace, path) = match raw.split_once(':') {
            Some((namespace, path)) => (namespace, path),
            None => ("minecraft", raw),
        };
        let namespace = if namespace.is_empty() { "minecraft" } else { namespace };
        // `:73-75`
        let namespace = if namespace == "minecraft" { "minecolonies" } else { namespace };
        // `:76-77`
        let path = if path.is_empty() { "none" } else { path };
        let full = format!("{namespace}:{path}");
        EQUIPMENT
            .iter()
            .find(|row| row.id == full.as_str())
            .map(|row| row.kind)
            .ok_or(Refusal::UnknownEquipment { text: raw.to_owned() })
    }
}

/// `getMaxEnchantmentLevel` (`ItemStackUtils.java:279-300`) : la prime, c'est-à-dire
/// le meilleur niveau d'enchantement **moins un**, jamais négatif.
///
/// La fonction Java lit la liste `Enchantments` du NBT de la pile ; ici le niveau
/// vient de [`Facts::max_enchantment_level`] et la règle `- 1` reste ici, où elle
/// se teste sans monde.
pub fn enchantment_bonus(max_level: i32) -> i32 {
    (max_level - 1).max(0)
}

/// Une demande d'outil — `Tool.java:22-60`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    kind: EquipmentKind,
    min_level: i32,
    max_level: i32,
    result: Option<ItemId>,
}

impl Tool {
    /// `new Tool(equipmentType, minLevel, maxLevel)` (`:49-52`).
    ///
    /// Refuse une plage vide : `verifyEquipmentLevel` (`:264-271`) exige
    /// `niveau ≥ min` **et** `niveau ≤ max`, donc `min > max` ne rend jamais vrai —
    /// une requête d'outil immortelle, que Java accepte sans un mot.
    pub fn new(kind: EquipmentKind, min_level: i32, max_level: i32) -> Result<Self, Refusal> {
        if min_level > max_level {
            return Err(Refusal::LevelRange { min_level, max_level });
        }
        Ok(Self {
            kind,
            min_level,
            max_level,
            result: None,
        })
    }

    /// La demande de tout objet de ce type, sans plage — `min = TOOL_LEVEL_HAND`,
    /// `max = TOOL_LEVEL_MAXIMUM`.
    pub fn any_level(kind: EquipmentKind) -> Result<Self, Refusal> {
        Self::new(kind, TOOL_LEVEL_HAND.level, TOOL_LEVEL_MAXIMUM.level)
    }

    /// `getEquipmentType()` (`:87-91`).
    pub fn kind(&self) -> EquipmentKind {
        self.kind
    }

    /// `getMinLevel()` (`:98-102`).
    pub fn min_level(&self) -> i32 {
        self.min_level
    }

    /// `getMaxLevel()` (`:109-113`).
    pub fn max_level(&self) -> i32 {
        self.max_level
    }

    /// `isArmor()` (`:230-234`).
    pub fn is_armor(&self) -> bool {
        self.kind.is_armor()
    }

    /// `getResult()` (`:207-211`) / `setResult` (`:213-217`).
    pub fn result(&self) -> Option<&ItemId> {
        self.result.as_ref()
    }

    pub fn set_result(&mut self, item: ItemId) {
        self.result = Some(item);
    }

    /// `getCount()` et `getMinimumCount()`, qui valent toujours `1`
    /// (`:190-200`) : un outil ne se livre pas en lot.
    pub fn count(&self) -> u32 {
        1
    }

    pub fn min_count(&self) -> u32 {
        1
    }

    /// `verifyEquipmentLevel` (`ItemStackUtils.java:264-271`), les deux bornes
    /// incluses, la prime d'enchantement déjà calculée.
    pub fn admits(&self, level: i32, bonus: i32) -> bool {
        let reached = level + bonus;
        reached >= self.min_level && reached <= self.max_level
    }

    /// `matches()` (`:171-188`) : l'objet doit être de ce type d'équipement
    /// (`checkIsEquipment`, `:236`) **puis** passer le niveau.
    ///
    /// Java attrape l'exception et rend `false` (`:183-187`) ; ici `None` de la part
    /// de [`Facts::equipment_level`] veut dire la même chose — et le type inconnu,
    /// lui, a été refusé à la construction.
    pub fn matches<F: Facts + ?Sized>(&self, item: &ItemId, facts: &F) -> bool {
        let Some(level) = facts.equipment_level(self.kind, item) else {
            return false;
        };
        self.admits(level, enchantment_bonus(facts.max_enchantment_level(item)))
    }

    /// `copyWithCount` (`:220-223`), qui **ignore son argument** : un appelant qui
    /// demande la moitié d'un outil reçoit le même outil en silence.
    ///
    /// Le port rend la copie pour `1` et refuse le reste
    /// ([`Refusal::FixedQuantity`]) — `count` vaut `1` par construction (`:191-194`),
    /// donc tout autre argument est une erreur d'appelant.
    pub fn copy_with_count(&self, count: u32) -> Result<Self, Refusal> {
        if count != 1 {
            return Err(Refusal::FixedQuantity { kind: Kind::Tool, asked: count });
        }
        Ok(self.clone())
    }

    /// `equals` (`:246-271`) : type, plage et résultat. Ici, contrairement aux
    /// piles, **tout** est comparé.
    pub fn same_request_as(&self, other: &Tool) -> bool {
        self.kind == other.kind
            && self.min_level == other.min_level
            && self.max_level == other.max_level
            && self.result == other.result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::{ItemId, NoFacts};

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    /// Un monde où **un** objet est de l'équipement, à un niveau donné et avec un
    /// meilleur enchantement donné. `item: None` veut dire « tout objet, à ce
    /// niveau » — le cas de `minecolonies:none` (`ModEquipmentTypes.java:56-57`).
    struct World {
        item: Option<ItemId>,
        level: i32,
        best_enchantment: i32,
    }

    impl crate::crafting::Facts for World {
        fn in_tag(&self, _tag: &str, _item: &ItemId) -> bool {
            false
        }
        fn food(&self, _item: &ItemId) -> Option<crate::crafting::Food> {
            None
        }
        fn crop(&self, _item: &ItemId) -> bool {
            false
        }
    }

    impl Facts for World {
        fn is_fuel(&self, _item: &ItemId) -> bool {
            false
        }
        fn smelting_result(&self, _item: &ItemId) -> Option<ItemId> {
            None
        }
        fn equipment_level(&self, _kind: EquipmentKind, item: &ItemId) -> Option<i32> {
            match &self.item {
                Some(only) if only == item => Some(self.level),
                Some(_) => None,
                None => Some(self.level),
            }
        }
        fn shares_tag(&self, _a: &ItemId, _b: &ItemId) -> bool {
            false
        }
        fn max_enchantment_level(&self, _item: &ItemId) -> i32 {
            self.best_enchantment
        }
    }

    #[test]
    fn the_registry_has_eighteen_rows_with_distinct_ids_and_kinds() {
        assert_eq!(EQUIPMENT.len(), 18);
        for (index, row) in EQUIPMENT.iter().enumerate() {
            assert!(row.id.starts_with("minecolonies:"), "{}", row.id);
            assert!(row.source.starts_with("ModEquipmentTypes.java:"));
            for other in &EQUIPMENT[index + 1..] {
                assert_ne!(row.id, other.id);
                assert_ne!(row.kind, other.kind);
            }
        }
    }

    #[test]
    fn parsing_rewrites_a_vanilla_namespace_into_this_mod() {
        // `EquipmentTypeEntry.java:73-75`.
        assert_eq!(EquipmentKind::parse("minecraft:pickaxe"), Ok(EquipmentKind::Pickaxe));
        assert_eq!(EquipmentKind::parse("pickaxe"), Ok(EquipmentKind::Pickaxe));
        assert_eq!(
            EquipmentKind::parse("minecolonies:pickaxe"),
            Ok(EquipmentKind::Pickaxe)
        );
        // Le chemin du registre n'est pas celui du champ : `rod`, pas `fishing_rod`.
        assert_eq!(EquipmentKind::parse("minecolonies:rod"), Ok(EquipmentKind::Rod));
        assert_eq!(
            EquipmentKind::parse("rod").expect("rod").name_key(),
            "com.minecolonies.coremod.tooltype.fishingrod",
            "the registry id and the display key differ (ModEquipmentTypes.java:110)"
        );
    }

    #[test]
    fn an_empty_path_is_the_none_type() {
        // `:76-77`.
        assert_eq!(EquipmentKind::parse(""), Ok(EquipmentKind::None));
        assert_eq!(EquipmentKind::parse("minecolonies:"), Ok(EquipmentKind::None));
    }

    #[test]
    fn an_unknown_equipment_id_is_refused_instead_of_becoming_null() {
        // `Tool.java:127` rend `null`, `:183-187` avale l'exception.
        assert_eq!(
            EquipmentKind::parse("minecolonies:hammer"),
            Err(Refusal::UnknownEquipment { text: "minecolonies:hammer".to_owned() })
        );
        assert_eq!(
            EquipmentKind::parse("other_ns:pickaxe"),
            Err(Refusal::UnknownEquipment { text: "other_ns:pickaxe".to_owned() })
        );
    }

    #[test]
    fn the_four_armour_pieces_are_armour_and_nothing_else_is() {
        assert!(EquipmentKind::Helmet.is_armor());
        assert!(EquipmentKind::Leggings.is_armor());
        assert!(EquipmentKind::Chestplate.is_armor());
        assert!(EquipmentKind::Boots.is_armor());
        assert!(!EquipmentKind::Pickaxe.is_armor());
        assert!(!EquipmentKind::Shield.is_armor());
    }

    #[test]
    fn both_bounds_of_the_level_range_are_inclusive() {
        // `ItemStackUtils.java:266` (`<`) et `:270` (`<=`).
        let tool = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        assert!(!tool.admits(1, 0));
        assert!(tool.admits(2, 0), "the minimum is admitted");
        assert!(tool.admits(4, 0), "the maximum is admitted");
        assert!(!tool.admits(5, 0));
    }

    #[test]
    fn the_enchantment_bonus_is_the_best_level_minus_one() {
        // `ItemStackUtils.java:300` : `Math.max(maxLevel - 1, 0)`.
        assert_eq!(enchantment_bonus(0), 0);
        assert_eq!(enchantment_bonus(1), 0, "level I counts for nothing");
        assert_eq!(enchantment_bonus(2), 1);
        assert_eq!(enchantment_bonus(5), 4);
        // Donc Efficiency II sur une pioche en pierre (1) atteint le fer (2).
        let tool = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        assert!(tool.admits(1, enchantment_bonus(2)));
    }

    #[test]
    fn a_reversed_range_is_refused() {
        // `verifyEquipmentLevel` ne peut jamais rendre vrai pour min > max.
        assert_eq!(
            Tool::new(EquipmentKind::Sword, 4, 2),
            Err(Refusal::LevelRange { min_level: 4, max_level: 2 })
        );
    }

    #[test]
    fn matching_needs_an_item_of_that_equipment_type() {
        let facts = World {
            item: Some(id("minecraft:iron_pickaxe")),
            level: 3,
            best_enchantment: 0,
        };
        let pickaxe = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        assert!(pickaxe.matches(&id("minecraft:iron_pickaxe"), &facts));
        // Bon niveau, mauvais type : `checkIsEquipment` d'abord (`:236`).
        assert!(!pickaxe.matches(&id("minecraft:iron_axe"), &facts));
        // Sans monde, rien n'est un outil (`NoFacts`).
        assert!(!pickaxe.matches(&id("minecraft:iron_pickaxe"), &NoFacts));
    }

    #[test]
    fn asking_for_an_arbitrary_count_of_tools_is_refused() {
        // `Tool.java:220-223` ignore l'argument ; le port le nomme.
        let tool = Tool::any_level(EquipmentKind::Shears).expect("a tool");
        assert_eq!(tool.copy_with_count(1).map(|copy| copy.count()), Ok(1));
        assert_eq!(
            tool.copy_with_count(64),
            Err(Refusal::FixedQuantity { kind: Kind::Tool, asked: 64 })
        );
        assert_eq!(tool.count(), 1);
        assert_eq!(tool.min_count(), 1);
    }

    #[test]
    fn a_request_for_no_tool_in_particular_admits_any_item() {
        // `ModEquipmentTypes.java:56-57` : `isEquipment` toujours vrai, niveau -1.
        // Le port le fige parce que c'est dans la source, pas parce que c'est joli :
        // `minLevel = TOOL_LEVEL_HAND` accepte une brique.
        let anything = World {
            item: None,
            level: TOOL_LEVEL_HAND.level,
            best_enchantment: 0,
        };
        let bare = Tool::any_level(EquipmentKind::None).expect("a tool");
        assert!(bare.matches(&id("minecraft:brick"), &anything));
        // Mais une plage qui exclut -1 le refuse.
        let real = Tool::new(EquipmentKind::None, 0, 4).expect("a range");
        assert!(!real.matches(&id("minecraft:brick"), &anything));
    }

    #[test]
    fn equality_compares_the_type_the_range_and_the_result() {
        let base = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        let same = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        assert!(base.same_request_as(&same));
        assert!(!base.same_request_as(&Tool::new(EquipmentKind::Pickaxe, 1, 4).expect("a range")));
        assert!(!base.same_request_as(&Tool::new(EquipmentKind::Axe, 2, 4).expect("a range")));
        let mut delivered = base.clone();
        delivered.set_result(id("minecraft:diamond_pickaxe"));
        assert!(!base.same_request_as(&delivered), "Tool.java:270 compares the result");
        assert_eq!(
            base.result(),
            None,
            "a fresh tool has no chosen object (Tool.java:47)"
        );
    }
}
