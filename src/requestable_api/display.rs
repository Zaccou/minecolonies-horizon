//! Ce que la fenêtre de requêtes écrit sur une ligne — `IStackBasedTask` en
//! entier, et les sept `getShortDisplayString` qui le remplissent.
//!
//! Java : `IStackBasedTask.java` (28 lignes) pour l'interface, et
//! `StandardRequests.java` pour les sept implémentations (le dossier d'à côté : la
//! chaîne d'affichage appartient à la *requête*, pas au demandable, mais elle ne dit
//! rien d'autre que le demandable).
//!
//! | Demande | Ligne | Ce qu'elle dessine |
//! | --- | --- | --- |
//! | `ItemStackRequest` | `:73-92` | `8 minecraft:oak_planks`, ou `3-8 …` |
//! | `ItemStackListRequest` | `:145-152` | la clé `lang` de la description |
//! | `ItemTagRequest` | `:186-220` | `8 #…` avec trois replis |
//! | `ToolRequest` | `:579-616` | le type, puis les niveaux (version longue) |
//! | `FoodRequest` | `:645-650` | la clé `com.minecolonies.coremod.request.food` |
//! | `BurnableRequest` | `:751-757` | la clé `…request.burnable` |
//! | `MinStackRequest` | `:793-806` | la même chose que `ItemStackRequest` |
//!
//! # Ce module ne traduit pas
//!
//! Une clé `lang` n'est pas une phrase : celle du joueur vit dans
//! `assets/minecolonies/lang/`, que ce module ne possède ni ne lit. [`Short::text`]
//! rend donc le texte que le Java composerait **avant** la résolution des clés : le
//! nombre, le nom d'objet et les clés, dans l'ordre. Un appelant qui a un traducteur
//! remplace chaque clé par sa phrase et garde la composition telle quelle — c'est
//! pour ça que [`Key`] porte sa ligne de source, une clé par ligne de constante.
//!
//! # Les trois replis du tag, et pourquoi ils sont trois
//!
//! `ItemTagRequest.getShortDisplayString` (`:186-220`) essaie, dans l'ordre :
//! une traduction du tag (`com.minecolonies.coremod.tag.<ns>.<path>`, `:193-195`),
//! puis **le premier objet du tag** (`:200-204`, lu du registre à la construction,
//! `:170`), puis l'identifiant brut du tag (`:206-209`) — « pour aider au
//! débogage », dit le commentaire. Les deux premiers sont des choses que seule la
//! fenêtre sait (un traducteur, un registre) : [`Short::tag`] les reçoit, et
//! [`Short::of`] ne les a pas, donc il rend le troisième.

use super::list::DEFAULT_DESCRIPTION;
use super::{Deliverable, EquipmentKind, TOOL_LEVEL_HAND, TOOL_LEVEL_MAXIMUM};
use crate::crafting::ItemId;

/// Une clé `lang` et la ligne Java qui la nomme — le champ `source` demandé pour
/// les constantes : dans un an, la chaîne seule ne dit plus d'où elle vient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub key: &'static str,
    pub source: &'static str,
}

/// `REQUESTS_TYPE_FOOD` — « Menu » en anglais (`manual_en_us.json:879`).
pub const FOOD: Key = Key {
    key: "com.minecolonies.coremod.request.food",
    source: "RequestSystemTranslationConstants.java:12",
};

/// `REQUESTS_TYPE_BURNABLE` — « Fuel » (`manual_en_us.json:880`).
pub const BURNABLE: Key = Key {
    key: "com.minecolonies.coremod.request.burnable",
    source: "RequestSystemTranslationConstants.java:14",
};

/// `REQUESTS_TYPE_TOOL_MINIMUM_LEVEL_PREFIX` — « with minimal level: ».
pub const TOOL_MINIMUM_LEVEL: Key = Key {
    key: "com.minecolonies.coremod.request.tool.preminlevel",
    source: "RequestSystemTranslationConstants.java:24",
};

/// `REQUESTS_TYPE_TOOL_MAXIMUM_LEVEL_PREFIX` — « with maximal level: ».
pub const TOOL_MAXIMUM_LEVEL: Key = Key {
    key: "com.minecolonies.coremod.request.tool.premaxlevel",
    source: "RequestSystemTranslationConstants.java:26",
};

/// `COM_MINECOLONIES_GENERAL_AND` — le « and » de la version longue d'un outil.
pub const AND: Key = Key {
    key: "com.minecolonies.coremod.general.and",
    source: "TranslationConstants.java:79",
};

/// Le préfixe de la clé de traduction d'un tag (`ItemTagRequest.java:193`).
pub const TAG_KEY_PREFIX: &str = "com.minecolonies.coremod.tag.";

/// La racine des clés de grade d'un outil — `ItemStackUtils.java:440`.
pub const TOOL_GRADE_PREFIX: &str = "com.minecolonies.coremod.toollevel.";

/// La racine des clés de grade d'une armure — `ItemStackUtils.java:423`.
pub const ARMOR_GRADE_PREFIX: &str = "com.minecolonies.coremod.armorlevel.";

/// Le grade d'un niveau, `0` à `4`, et `.etc` au-delà —
/// `swapToolGrade` (`ItemStackUtils.java:436-444`) et `swapArmorGrade` (`:419-428`),
/// qui n'acceptent tous les deux que `0..=4`.
pub fn grade(level: i32, armor: bool) -> String {
    let root = if armor { ARMOR_GRADE_PREFIX } else { TOOL_GRADE_PREFIX };
    if (0..=4).contains(&level) {
        format!("{root}{level}")
    } else {
        format!("{root}etc")
    }
}

/// Une ligne de demande, non traduite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Short {
    /// `8 minecraft:oak_planks` — `:78-81`.
    Counted { count: u32, item: ItemId },
    /// `3-8 minecraft:oak_planks` — `:84-87`.
    Ranged { min: u32, count: u32, item: ItemId },
    /// Une clé seule — `Food` (`:648`), `Burnable` (`:754`).
    Key(Key),
    /// La clé `lang` que la liste porte — `:147-150`.
    Described { key: String },
    /// `8 #…`, avec le repli que la fenêtre choisit — `:186-220`.
    Tag {
        count: u32,
        key: Option<String>,
        example: Option<ItemId>,
        tag: String,
    },
    /// Le type d'équipement, et les deux niveaux pour la version longue —
    /// `:611-616` et `:579-608`.
    Tool { kind: EquipmentKind, min_level: i32, max_level: i32 },
}

impl Short {
    /// L'affichage court d'un demandable — `getShortDisplayString`.
    pub fn of(deliverable: &Deliverable) -> Short {
        match deliverable {
            Deliverable::Stack(stack) => {
                if stack.min_count() == stack.count() {
                    Short::Counted { count: stack.count(), item: stack.item().clone() }
                } else {
                    Short::Ranged {
                        min: stack.min_count(),
                        count: stack.count(),
                        item: stack.item().clone(),
                    }
                }
            }
            Deliverable::List(list) => Short::Described { key: list.description().to_owned() },
            Deliverable::Tag(tag) => Short::tag(tag.tag(), tag.count(), None, None),
            Deliverable::Tool(tool) => Short::Tool {
                kind: tool.kind(),
                min_level: tool.min_level(),
                max_level: tool.max_level(),
            },
            Deliverable::Food(_) => Short::Key(FOOD),
            Deliverable::Burnable(_) => Short::Key(BURNABLE),
        }
    }

    /// L'affichage d'un tag, avec les deux choses que seule la fenêtre sait : la
    /// clé de traduction quand elle existe (`ItemTagRequest.java:193-199`) et le
    /// premier objet du tag (`:170`, `:200-204`).
    pub fn tag(
        tag: &super::ItemTag,
        count: u32,
        key: Option<&str>,
        example: Option<ItemId>,
    ) -> Short {
        Short::Tag {
            count,
            key: key.map(str::to_owned),
            example,
            tag: tag.as_str().to_owned(),
        }
    }

    /// Le texte de la ligne courte, clés non résolues.
    pub fn text(&self) -> String {
        match self {
            Short::Counted { count, item } => format!("{count} {item}"),
            Short::Ranged { min, count, item } => format!("{min}-{count} {item}"),
            Short::Key(key) => key.key.to_owned(),
            Short::Described { key } => key.clone(),
            Short::Tag { count, key, example, tag } => {
                // `:196-197` : une traduction si elle existe, sinon le premier
                // objet du tag (`:200-204`), sinon l'identifiant du tag (`:206-209`).
                let body = match (key.as_ref(), example.as_ref()) {
                    (Some(key), _) => key.clone(),
                    (None, Some(item)) => item.to_string(),
                    (None, None) => tag.clone(),
                };
                format!("{count} #{body}")
            }
            Short::Tool { kind, .. } => kind.name_key().to_owned(),
        }
    }

    /// La ligne longue — `getLongDisplayString` (`:424-427` de `AbstractRequest`,
    /// qui rend la courte) et sa seule surcharge, celle de l'outil (`:579-608`).
    pub fn long_text(&self) -> String {
        let Short::Tool { kind, min_level, max_level } = self else {
            return self.text();
        };
        let mut out = kind.name_key().to_owned();
        // `:583` : un minimum à `TOOL_LEVEL_HAND` ne s'écrit pas.
        let shows_min = *min_level > TOOL_LEVEL_HAND.level;
        let shows_max = *max_level < TOOL_LEVEL_MAXIMUM.level;
        if shows_min {
            out.push(' ');
            out.push_str(TOOL_MINIMUM_LEVEL.key);
            out.push(' ');
            out.push_str(&grade(*min_level, kind.is_armor()));
        }
        if shows_max {
            // `:595-599` : le « and » n'apparaît que si les deux bornes s'écrivent.
            if shows_min {
                out.push(' ');
                out.push_str(AND.key);
            }
            out.push(' ');
            out.push_str(TOOL_MAXIMUM_LEVEL.key);
            out.push(' ');
            out.push_str(&grade(*max_level, kind.is_armor()));
        }
        out
    }

    /// La clé `lang` d'une ligne qui n'en a qu'une, `None` pour les autres.
    pub fn lang_key(&self) -> Option<&'static str> {
        match self {
            Short::Key(key) => Some(key.key),
            Short::Described { .. } | Short::Tag { .. } => None,
            Short::Counted { .. } | Short::Ranged { .. } | Short::Tool { .. } => None,
        }
    }
}

impl std::fmt::Display for Short {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{Kind, Stack, StackList, Tool};
    use crate::crafting::ItemId;

    fn id(text: &str) -> ItemId {
        ItemId::parse("item", text).expect("a name")
    }

    #[test]
    fn a_stack_with_the_same_minimum_and_total_writes_one_number() {
        // `ItemStackRequest.getShortDisplayString:78-81`.
        let stack = Stack::new(id("minecraft:oak_planks"), 8).expect("a stack");
        let short = Short::of(&Deliverable::Stack(stack));
        assert_eq!(short.text(), "8 minecraft:oak_planks");
        assert_eq!(short.to_string(), short.text());
        assert_eq!(short.lang_key(), None);
    }

    #[test]
    fn a_stack_with_a_floor_writes_the_range() {
        // `:84-87`.
        let stack =
            Stack::with_count(Kind::Stack, id("minecraft:ladder"), 8, 3).expect("a stack");
        let short = Short::of(&Deliverable::Stack(stack));
        assert_eq!(short.text(), "3-8 minecraft:ladder");
    }

    #[test]
    fn a_minimum_stack_writes_exactly_like_a_stack() {
        // `MinStackRequest:793-806` est le même code, recopié.
        let stack = Stack::minimum(id("minecraft:cobblestone"), 4).expect("a stack");
        assert_eq!(Short::of(&Deliverable::Stack(stack)).text(), "4 minecraft:cobblestone");
    }

    #[test]
    fn food_and_burnable_are_a_key_and_nothing_else() {
        // `FoodRequest:645-650` et `BurnableRequest:751-757` : la source n'écrit
        // même pas le compte.
        let food = super::super::Food::new(6, 0).expect("a request");
        let burnable = super::super::Burnable::new(64).expect("a request");
        assert_eq!(Short::of(&Deliverable::Food(food)).text(), FOOD.key);
        assert_eq!(Short::of(&Deliverable::Burnable(burnable)).text(), BURNABLE.key);
        assert_eq!(Short::of(&Deliverable::Food(super::super::Food::new(1, 0).expect("r"))).lang_key(),
            Some("com.minecolonies.coremod.request.food"));
    }

    #[test]
    fn a_list_writes_the_key_it_carries() {
        // `ItemStackListRequest:147-150` : `translatable(stackList.getDescription())`.
        let list = StackList::new(vec![id("minecraft:oak_log")], "com.example.logs", 8)
            .expect("a list");
        assert_eq!(Short::of(&Deliverable::List(list)).text(), "com.example.logs");
        let anonymous = StackList::new(vec![id("minecraft:oak_log")], "", 8).expect("a list");
        assert_eq!(
            Short::of(&Deliverable::List(anonymous)).text(),
            DEFAULT_DESCRIPTION,
            "StackList.java:239 supplies it"
        );
    }

    #[test]
    fn a_tag_without_a_translation_and_without_a_registry_shows_its_id() {
        // Le troisième repli, `ItemTagRequest:206-209`.
        let tag = super::super::ItemTag::parse("minecraft:planks").expect("a tag");
        let request = super::super::RequestTag::new(tag, 8).expect("a request");
        assert_eq!(
            Short::of(&Deliverable::Tag(request)).text(),
            "8 #minecraft:planks"
        );
    }

    #[test]
    fn a_tag_prefers_its_translation_then_its_first_item() {
        // `:196-197` puis `:200-204`.
        let tag = super::super::ItemTag::parse("minecraft:planks").expect("a tag");
        let translated = Short::tag(&tag, 8, Some("com.minecolonies.coremod.tag.planks"), None);
        assert_eq!(translated.text(), "8 #com.minecolonies.coremod.tag.planks");
        let shown = Short::tag(&tag, 8, None, Some(id("minecraft:oak_planks")));
        assert_eq!(shown.text(), "8 #minecraft:oak_planks");
        assert_eq!(TAG_KEY_PREFIX, "com.minecolonies.coremod.tag.");
    }

    #[test]
    fn a_tool_short_line_is_the_equipment_type_alone() {
        // `:611-616`.
        let tool = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        let short = Short::of(&Deliverable::Tool(tool));
        assert_eq!(short.text(), "com.minecolonies.coremod.tooltype.pickaxe");
    }

    #[test]
    fn a_tool_long_line_writes_both_levels_and_their_grades() {
        // `:579-608` : type, « with minimal level: » grade, « and », « with maximal
        // level: » grade.
        let tool = Tool::new(EquipmentKind::Pickaxe, 2, 4).expect("a range");
        let short = Short::of(&Deliverable::Tool(tool));
        assert_eq!(
            short.long_text(),
            concat!(
                "com.minecolonies.coremod.tooltype.pickaxe",
                " com.minecolonies.coremod.request.tool.preminlevel",
                " com.minecolonies.coremod.toollevel.2",
                " com.minecolonies.coremod.general.and",
                " com.minecolonies.coremod.request.tool.premaxlevel",
                " com.minecolonies.coremod.toollevel.4"
            )
        );
    }

    #[test]
    fn a_tool_at_the_extremes_writes_no_level_at_all() {
        // `:583` (`> TOOL_LEVEL_HAND`) et `:592` (`< TOOL_LEVEL_MAXIMUM`).
        let tool = Tool::any_level(EquipmentKind::Axe).expect("a tool");
        let short = Short::of(&Deliverable::Tool(tool));
        assert_eq!(short.long_text(), "com.minecolonies.coremod.tooltype.axe");
    }

    #[test]
    fn only_the_maximum_shown_writes_no_and() {
        // `:595-599` : le « and » dépend du minimum, pas du maximum.
        let tool = Tool::new(EquipmentKind::Shears, TOOL_LEVEL_HAND.level, 3).expect("a range");
        let short = Short::of(&Deliverable::Tool(tool));
        let text = short.long_text();
        assert!(text.contains("premaxlevel"));
        assert!(!text.contains("preminlevel"));
        assert!(!text.contains("general.and"));
    }

    #[test]
    fn a_grade_outside_zero_to_four_falls_back_to_etc() {
        // `swapToolGrade` (`ItemStackUtils.java:436-444`) et son pendant armure.
        assert_eq!(grade(0, false), "com.minecolonies.coremod.toollevel.0");
        assert_eq!(grade(4, false), "com.minecolonies.coremod.toollevel.4");
        assert_eq!(grade(5, false), "com.minecolonies.coremod.toollevel.etc");
        assert_eq!(grade(-1, false), "com.minecolonies.coremod.toollevel.etc");
        assert_eq!(grade(2, true), "com.minecolonies.coremod.armorlevel.2");
        assert_eq!(
            grade(9, true),
            "com.minecolonies.coremod.armorlevel.etc",
            "armour has its own five names (ItemStackUtils.java:419-428)"
        );
    }

    #[test]
    fn an_armour_request_uses_the_armour_grade_names() {
        let tool = Tool::new(EquipmentKind::Helmet, 1, 3).expect("a range");
        let text = Short::of(&Deliverable::Tool(tool)).long_text();
        assert!(text.contains("com.minecolonies.coremod.armorlevel.1"));
        assert!(!text.contains("toollevel"));
    }

    #[test]
    fn every_key_constant_cites_its_java_line() {
        for key in [FOOD, BURNABLE, TOOL_MINIMUM_LEVEL, TOOL_MAXIMUM_LEVEL, AND] {
            assert!(key.source.contains(".java:"), "{}", key.key);
            assert!(key.key.starts_with("com.minecolonies."), "{}", key.key);
        }
    }
}
