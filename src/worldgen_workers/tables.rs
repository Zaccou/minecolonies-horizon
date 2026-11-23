//! The thirteen job tables, verbatim, with the line of Java that states each one.
//!
//! Every entry of every table was read off the provider named in its `source`
//! field and checked against the file the 1.20.1 datagen run wrote
//! (`src/datagen/generated/minecolonies/data/minecolonies/crafterrecipes/`, 161
//! files). `the_135_files_are_the_shipped_ones` in the module's tests compares the two
//! value by value, so a transcription slip fails a test instead of shipping.
//!
//! # The four providers that write nothing
//!
//! `DefaultSawmillCraftingProvider`, `DefaultPlanterCraftingProvider`,
//! `DefaultGlassblowerCraftingProvider` and `DefaultStoneSmelteryCraftingProvider`
//! are 34 lines each and their `registerRecipes` body is empty (`:31-33` in all
//! four). **There is no table for the carpenter, the planter, the glassblower or
//! the brickmaker**, because they have no default recipe at all: measured on the
//! shipped pack, no file of `data/minecolonies/crafterrecipes/` names
//! `sawmill_crafting`, `planter_crafting`, `glassblower_crafting` or
//! `stonesmeltery_crafting`. A recipe for the carpenter would be content invented
//! here. Those four jobs are why this module has 13 tables and not 17.

use super::Table;
use super::recipe::{any_nbt, craft, custom, many, one, smelt};
use crate::jobs::{Job, ToolKind};

/// `DefaultRecipeLootProvider.LOOT_TABLE_LARGE_BOTTLE`
/// (`DefaultRecipeLootProvider.java:24`): what comes back when a recipe spends a
/// large bottle — the empty bottle itself.
pub const LOOT_LARGE_BOTTLE: &str = "minecolonies:recipes/large_bottle";

/// `LOOT_TABLE_GLASS_BOTTLE` (`:23`), the same for a vanilla glass bottle.
pub const LOOT_GLASS_BOTTLE: &str = "minecolonies:recipes/glass_bottle";

/// `LOOT_TABLE_GRAVEL` (`:25`): crushing gravel drops more than sand.
pub const LOOT_GRAVEL: &str = "minecolonies:recipes/gravel";

/// `ResearchConstants.CRUSHING_11` (`:146`).
pub const CRUSHING_11: &str = "minecolonies:effects/crushing11unlock";
/// `ResearchConstants.PLATE_ARMOR` (`:158`).
pub const PLATE_ARMOR: &str = "minecolonies:effects/platearmorunlock";
/// `ResearchConstants.DRUID_USE_POTIONS` (`:168`).
pub const DRUID_USE_POTIONS: &str = "minecolonies:effects/consumepotions";
/// `ResearchConstants.BUILDERS_ASSISTANT_HAMMER` (`:179`).
pub const BUILDERS_ASSISTANT_HAMMER: &str = "minecolonies:effects/assistanthammerunlock";
/// `ResearchConstants.THE_END` (`:184`).
pub const THE_END: &str = "minecolonies:effects/knowledgeoftheendunlock";
/// `ResearchConstants.THE_DEPTHS` (`:185`).
pub const THE_DEPTHS: &str = "minecolonies:effects/knowledgeofthedepthsunlock";
/// `ResearchConstants.MORE_SCROLLS` (`:186`).
pub const MORE_SCROLLS: &str = "minecolonies:effects/morescrollsunlock";

/// The alchemist's one recipe: mistletoe and a large water bottle make the magic
/// potion, once the druid research is known (`DefaultAlchemistCraftingProvider.java:40-46`).
pub const ALCHEMIST: Table = Table {
    job: Job::Alchemist,
    source: "DefaultAlchemistCraftingProvider.java:40-46",
    recipes: &[craft(
        "magicpotion",
        &[
            one("minecolonies:mistletoe"),
            one("minecolonies:large_water_bottle"),
        ],
    )
    .gives("minecolonies:magicpotion", 1)
    .gated_by(&[DRUID_USE_POTIONS])
    // A potion is not a thing the player recognises from its id, so the tab
    // shows the item rather than the name (`showTooltip`, `CustomRecipe.java:132-135`).
    .tooltip()],
};

/// The baker: **25 recipes**, the longest table of the fifteen, and the only one
/// that uses the oven tab (`DefaultBakerCraftingProvider.java:44-262`).
///
/// Two shapes recur and neither is a mistake:
///
/// - **the dough recipes are gated by level, not by research.** `bread_dough` is
///   the level 1–2 dough (three wheat, `max-building-level: 2`) and `bread_dough3`
///   is the level 3+ one (one wheat and one large water bottle, two loaves); both
///   stay in the table, and the oven recipe `bread` is what turns either into
///   bread.
/// - **`scake_batter` and `cake_batter` are two recipes with one result.** The soy
///   variant is the same batter for a colony with no cow, so both write
///   `minecolonies:cake_batter` and Java keeps both (`:149-170`).
pub const BAKER: Table = Table {
    job: Job::Baker,
    source: "DefaultBakerCraftingProvider.java:44-262",
    recipes: &[
        craft("water_bottle", &[one("minecraft:glass_bottle")])
            // `PotionUtils.setPotion(new ItemStack(Items.POTION), Potions.WATER)`
            // (`:47`), and `stackAsJson` appends the tag's string to the id for a
            // non-damageable item (`CustomRecipeProvider.java:229-236`).
            .gives("minecraft:potion{Potion:\"minecraft:water\"}", 1)
            .from_level(3),
        craft("bread_dough", &[many("minecraft:wheat", 3)])
            .gives("minecolonies:bread_dough", 1)
            .until_level(2)
            .tooltip(),
        craft(
            "bread_dough3",
            &[
                one("minecraft:wheat"),
                one("minecolonies:large_water_bottle"),
            ],
        )
        .gives("minecolonies:bread_dough", 2)
        .from_level(3)
        .loots(LOOT_LARGE_BOTTLE)
        .tooltip(),
        smelt("bread", &[one("minecolonies:bread_dough")]).gives("minecraft:bread", 1),
        craft(
            "sugary_bread",
            &[many("minecolonies:durum", 8), one("minecraft:honey_bottle")],
        )
        .gives("minecolonies:sugary_bread", 4)
        .loots(LOOT_GLASS_BOTTLE)
        .from_level(3)
        .tooltip(),
        craft(
            "milky_bread",
            &[
                many("minecolonies:durum", 8),
                one("minecolonies:large_milk_bottle"),
            ],
        )
        .gives("minecolonies:milky_bread", 4)
        .loots(LOOT_LARGE_BOTTLE)
        .from_level(4)
        .tooltip(),
        craft(
            "smilky_bread",
            &[
                many("minecolonies:durum", 8),
                one("minecolonies:large_soy_milk_bottle"),
            ],
        )
        .gives("minecolonies:milky_bread", 4)
        .loots(LOOT_LARGE_BOTTLE)
        .from_level(4)
        .tooltip(),
        craft(
            "golden_bread",
            &[many("minecolonies:durum", 8), one("minecraft:gold_ingot")],
        )
        .gives("minecolonies:golden_bread", 4)
        .from_level(5)
        .tooltip(),
        craft(
            "chorus_bread",
            &[many("minecolonies:durum", 8), one("minecraft:chorus_fruit")],
        )
        .gives("minecolonies:chorus_bread", 4)
        .gated_by(&[THE_END])
        .tooltip(),
        craft(
            "cookie_dough",
            &[many("minecraft:wheat", 2), many("minecraft:cocoa_beans", 2)],
        )
        .gives("minecolonies:cookie_dough", 8)
        .from_level(2)
        .tooltip(),
        smelt("cookie", &[one("minecolonies:cookie_dough")])
            .gives("minecraft:cookie", 1)
            .from_level(2),
        craft(
            "raw_pumpkin_pie",
            &[
                one("minecraft:pumpkin"),
                one("minecraft:sugar"),
                one("minecraft:egg"),
            ],
        )
        .gives("minecolonies:raw_pumpkin_pie", 1)
        .from_level(3)
        .tooltip(),
        smelt("pumpkin_pie", &[one("minecolonies:raw_pumpkin_pie")])
            .gives("minecraft:pumpkin_pie", 1)
            .from_level(3),
        craft(
            "cake_batter",
            &[
                many("minecraft:wheat", 3),
                many("minecolonies:large_milk_bottle", 3),
                many("minecraft:sugar", 2),
                one("minecraft:egg"),
            ],
        )
        .gives("minecolonies:cake_batter", 1)
        .loots(LOOT_LARGE_BOTTLE)
        .from_level(4)
        .tooltip(),
        craft(
            "scake_batter",
            &[
                many("minecraft:wheat", 3),
                many("minecolonies:large_soy_milk_bottle", 3),
                many("minecraft:sugar", 2),
                one("minecraft:egg"),
            ],
        )
        .gives("minecolonies:cake_batter", 1)
        .loots(LOOT_LARGE_BOTTLE)
        .from_level(4)
        .tooltip(),
        smelt("cake", &[one("minecolonies:cake_batter")])
            .gives("minecraft:cake", 1)
            .from_level(4),
        craft(
            "lembas_scone",
            &[
                one("minecolonies:durum"),
                one("minecolonies:butter"),
                one("minecraft:honey_bottle"),
            ],
        )
        .gives("minecolonies:lembas_scone", 1)
        .loots(LOOT_GLASS_BOTTLE)
        .tooltip(),
        craft(
            "manchet_dough",
            // Two durum entries, not one entry of two: `List.of(new ItemStorage(...),
            // new ItemStorage(...))` (`:189-191`) and `storageAsJson` writes one
            // object per storage.
            &[
                one("minecolonies:durum"),
                one("minecolonies:durum"),
                one("minecolonies:butter"),
            ],
        )
        .gives("minecolonies:manchet_dough", 2)
        .tooltip(),
        craft(
            "muffin_dough",
            &[
                one("minecolonies:durum"),
                one("minecolonies:butter"),
                one("minecraft:sugar"),
                one("minecraft:egg"),
                one("minecraft:sweet_berries"),
            ],
        )
        .gives("minecolonies:muffin_dough", 1)
        .tooltip(),
        craft(
            "flatbread",
            &[
                one("minecolonies:durum"),
                one("minecolonies:durum"),
                one("minecolonies:large_water_bottle"),
            ],
        )
        .gives("minecolonies:flatbread", 2)
        .loots(LOOT_LARGE_BOTTLE)
        .tooltip(),
        smelt("muffin", &[one("minecolonies:muffin_dough")])
            .gives("minecolonies:muffin", 1)
            .tooltip(),
        smelt("manchet", &[one("minecolonies:manchet_dough")])
            .gives("minecolonies:manchet_bread", 1)
            .tooltip(),
        craft("water_jug", &[one("minecolonies:large_empty_bottle")])
            .gives("minecolonies:large_water_bottle", 1),
        craft(
            "mintchoco_cheesecake",
            &[
                one("minecolonies:plain_cheesecake"),
                // `ModBlocks.blockMint`, a block used as an item (`:239`); its id is
                // the block's.
                one("minecolonies:mint"),
                one("minecraft:cocoa_beans"),
                one("minecraft:cocoa_beans"),
            ],
        )
        .gives("minecolonies:mintchoco_cheesecake", 1)
        .from_level(4),
        craft(
            "mushroom_pizza",
            &[
                one("minecolonies:durum"),
                one("minecolonies:durum"),
                one("minecolonies:tomato"),
                one("minecolonies:tomato"),
                one("minecolonies:garlic"),
                one("minecolonies:cheddar_cheese"),
                one("minecraft:brown_mushroom"),
                one("minecraft:brown_mushroom"),
            ],
        )
        .gives("minecolonies:mushroom_pizza", 1)
        .from_level(4),
    ],
};

/// The chef: **15 meals, all at level 4, all with the tooltip**
/// (`DefaultChefCraftingProvider.java:42-238`). No research gates any of them and
/// none of them keeps a container back — a cooked dish is a dish.
pub const CHEF: Table = Table {
    job: Job::Chef,
    source: "DefaultChefCraftingProvider.java:42-238",
    recipes: &[
        craft(
            "stew_trencher",
            &[
                one("minecolonies:manchet_bread"),
                one("minecolonies:tomato"),
                one("minecolonies:cabbage"),
                many("minecolonies:onion", 2),
            ],
        )
        .gives("minecolonies:stew_trencher", 1)
        .tooltip()
        .from_level(4),
        craft(
            "stuffed_pepper",
            &[
                one("minecolonies:cooked_rice"),
                one("minecolonies:bell_pepper"),
                one("minecolonies:tomato"),
                one("minecraft:carrot"),
                one("minecolonies:garlic"),
                one("minecolonies:eggplant"),
            ],
        )
        .gives("minecolonies:stuffed_pepper", 1)
        .tooltip()
        .from_level(4),
        craft(
            "pita_hummus",
            &[
                one("minecolonies:flatbread"),
                one("minecolonies:chickpea"),
                one("minecolonies:chickpea"),
                one("minecolonies:eggplant"),
                one("minecolonies:onion"),
                one("minecolonies:garlic"),
            ],
        )
        .gives("minecolonies:pita_hummus", 1)
        .tooltip()
        .from_level(4),
        craft(
            "eggplant_dolma",
            &[
                one("minecolonies:eggplant"),
                one("minecolonies:feta_cheese"),
                one("minecolonies:garlic"),
                one("minecolonies:tomato"),
                one("minecolonies:durum"),
                one("minecolonies:onion"),
            ],
        )
        .gives("minecolonies:eggplant_dolma", 1)
        .tooltip()
        .from_level(4),
        craft(
            "stuffed_pita",
            &[
                one("minecolonies:flatbread"),
                one("minecolonies:tomato"),
                one("minecolonies:onion"),
                one("minecolonies:eggplant"),
                one("minecolonies:garlic"),
            ],
        )
        .gives("minecolonies:stuffed_pita", 1)
        .tooltip()
        .from_level(4),
        craft(
            "sushi_roll",
            &[
                one("minecolonies:cooked_rice"),
                one("minecraft:salmon"),
                one("minecolonies:garlic"),
                one("minecraft:dried_kelp"),
                one("minecolonies:onion"),
            ],
        )
        .gives("minecolonies:sushi_roll", 1)
        .tooltip()
        .from_level(4),
        craft(
            "hand_pie",
            &[
                many("minecolonies:durum", 2),
                one("minecolonies:garlic"),
                one("minecraft:brown_mushroom"),
                one("minecolonies:onion"),
                one("minecraft:mutton"),
            ],
        )
        .gives("minecolonies:hand_pie", 1)
        .tooltip()
        .from_level(4),
        craft(
            "lamb_stew",
            &[
                one("minecolonies:onion"),
                one("minecolonies:garlic"),
                one("minecraft:carrot"),
                one("minecraft:potato"),
                one("minecraft:carrot"),
                one("minecraft:potato"),
                one("minecraft:brown_mushroom"),
                one("minecolonies:cabbage"),
                many("minecraft:mutton", 2),
            ],
        )
        .gives("minecolonies:lamb_stew", 1)
        .tooltip()
        .from_level(4),
        craft(
            "borscht",
            &[
                one("minecolonies:garlic"),
                one("minecolonies:onion"),
                one("minecolonies:chicken_broth"),
                one("minecraft:potato"),
                one("minecraft:beetroot"),
                one("minecraft:beetroot"),
            ],
        )
        .gives("minecolonies:borscht", 1)
        .tooltip()
        .from_level(4),
        craft(
            "fish_dinner",
            &[
                many("minecolonies:garlic", 2),
                many("minecolonies:cabbage", 2),
                one("minecolonies:onion"),
                one("minecraft:cod"),
                one("minecraft:brown_mushroom"),
            ],
        )
        .gives("minecolonies:fish_dinner", 1)
        .tooltip()
        .from_level(4),
        craft(
            "ramen",
            &[
                one("minecraft:kelp"),
                one("minecolonies:garlic"),
                one("minecolonies:onion"),
                one("minecolonies:raw_noodle"),
                many("minecolonies:soysauce", 2),
            ],
        )
        .gives("minecolonies:ramen", 1)
        .tooltip()
        .from_level(4),
        craft(
            "schnitzel",
            &[
                one("minecolonies:durum"),
                one("minecolonies:durum"),
                one("minecolonies:manchet_bread"),
                one("minecraft:porkchop"),
                one("minecraft:egg"),
                one("minecraft:potato"),
            ],
        )
        .gives("minecolonies:schnitzel", 1)
        .tooltip()
        .from_level(4),
        craft(
            "steak_dinner",
            &[
                one("minecolonies:garlic"),
                one("minecolonies:garlic"),
                one("minecolonies:onion"),
                one("minecolonies:manchet_bread"),
                one("minecraft:beef"),
                one("minecraft:potato"),
                one("minecraft:potato"),
            ],
        )
        .gives("minecolonies:steak_dinner", 1)
        .tooltip()
        .from_level(4),
        craft(
            "tacos",
            &[
                one("minecolonies:nether_pepper"),
                one("minecolonies:garlic"),
                one("minecolonies:tortillas"),
                one("minecraft:beef"),
                one("minecolonies:tomato"),
            ],
        )
        .gives("minecolonies:tacos", 1)
        .tooltip()
        .from_level(4),
        craft(
            "spicy_eggplant",
            &[
                one("minecolonies:nether_pepper"),
                one("minecolonies:nether_pepper"),
                one("minecolonies:eggplant"),
                one("minecolonies:eggplant"),
                one("minecolonies:garlic"),
                one("minecolonies:onion"),
                one("minecraft:bowl"),
            ],
        )
        .gives("minecolonies:spicy_eggplant", 1)
        .tooltip()
        .from_level(4),
    ],
};

/// The blacksmith: **15 recipes in three families** — plate armour (four, level 4,
/// plate-armour research), the netherite upgrade (nine, level 4, the smithing
/// template comes back), and the two builder's assistant hammers
/// (`DefaultBlacksmithCraftingProvider.java:44-75`).
///
/// The plate family is the one place where the input counts are the item's own:
/// helmet 4 iron and 1 coal, chest 7/3, legs 6/4, boots 3/1 (`:44-47`), and every
/// one of them also costs a leather (`:85`).
pub const BLACKSMITH: Table = Table {
    job: Job::Blacksmith,
    source: "DefaultBlacksmithCraftingProvider.java:44-108",
    recipes: &[
        craft(
            "plate_armor_helmet",
            &[
                many("minecraft:iron_ingot", 4),
                one("minecraft:leather"),
                many("minecraft:coal", 1),
            ],
        )
        .gives("minecolonies:plate_armor_helmet", 1)
        .from_level(4)
        .gated_by(&[PLATE_ARMOR])
        .tooltip(),
        craft(
            "plate_armor_chest",
            &[
                many("minecraft:iron_ingot", 7),
                one("minecraft:leather"),
                many("minecraft:coal", 3),
            ],
        )
        .gives("minecolonies:plate_armor_chest", 1)
        .from_level(4)
        .gated_by(&[PLATE_ARMOR])
        .tooltip(),
        craft(
            "plate_armor_legs",
            &[
                many("minecraft:iron_ingot", 6),
                one("minecraft:leather"),
                many("minecraft:coal", 4),
            ],
        )
        .gives("minecolonies:plate_armor_legs", 1)
        .from_level(4)
        .gated_by(&[PLATE_ARMOR])
        .tooltip(),
        craft(
            "plate_armor_boots",
            &[
                many("minecraft:iron_ingot", 3),
                one("minecraft:leather"),
                many("minecraft:coal", 1),
            ],
        )
        .gives("minecolonies:plate_armor_boots", 1)
        .from_level(4)
        .gated_by(&[PLATE_ARMOR])
        .tooltip(),
        craft(
            "netherite_sword",
            &[
                one("minecraft:diamond_sword"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_sword", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_pickaxe",
            &[
                one("minecraft:diamond_pickaxe"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_pickaxe", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_axe",
            &[
                one("minecraft:diamond_axe"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_axe", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_shovel",
            &[
                one("minecraft:diamond_shovel"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_shovel", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_hoe",
            &[
                one("minecraft:diamond_hoe"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_hoe", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_helmet",
            &[
                one("minecraft:diamond_helmet"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_helmet", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_chestplate",
            &[
                one("minecraft:diamond_chestplate"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_chestplate", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_leggings",
            &[
                one("minecraft:diamond_leggings"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_leggings", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "netherite_boots",
            &[
                one("minecraft:diamond_boots"),
                one("minecraft:netherite_upgrade_smithing_template"),
                one("minecraft:netherite_ingot"),
                many("minecraft:diamond", 7),
                one("minecraft:netherrack"),
            ],
        )
        .gives("minecraft:netherite_boots", 1)
        .gives_back(&["minecraft:netherite_upgrade_smithing_template"])
        .from_level(4),
        craft(
            "assistanthammer_iron",
            &[many("minecraft:iron_ingot", 5), one("minecraft:stick")],
        )
        .gives("minecolonies:assistanthammer_iron", 1)
        .gated_by(&[BUILDERS_ASSISTANT_HAMMER])
        .tooltip(),
        craft(
            "assistanthammer_diamond",
            &[many("minecraft:diamond", 5), one("minecraft:stick")],
        )
        .gives("minecolonies:assistanthammer_diamond", 1)
        .gated_by(&[BUILDERS_ASSISTANT_HAMMER])
        .tooltip(),
    ],
};

/// The mechanic: **11 recipes** — the two gates, the rails and the two lanterns by
/// hand, then six deoxidising recipes (`DefaultMechanicCraftingProvider.java:43-83`).
///
/// The six deoxidising recipes are two chains of three steps — `oxidized_copper`,
/// `weathered_copper`, `exposed_copper`, then plain copper — one for the block and
/// one for the cut variant (`:78-83`). Each is one step back, each needs an **axe**
/// and none states a building level (`:86-95`), like the farmer's carved pumpkin and
/// the forester's bamboo.
pub const MECHANIC: Table = Table {
    job: Job::Mechanic,
    source: "DefaultMechanicCraftingProvider.java:43-94",
    recipes: &[
        craft("gate_wood", &[many("minecraft:oak_log", 5)])
            .gives("minecolonies:gate_wood", 1)
            .tooltip(),
        craft("gate_iron", &[many("minecraft:iron_nugget", 5)])
            .gives("minecolonies:gate_iron", 1)
            .tooltip(),
        craft(
            "rails",
            &[
                many("minecraft:stick", 5),
                many("minecraft:iron_ingot", 2),
            ],
        )
        .gives("minecraft:rail", 16)
        .from_level(3),
        craft(
            "lantern",
            &[
                many("minecraft:iron_nugget", 3),
                one("minecraft:glass_bottle"),
                one("minecraft:torch"),
            ],
        )
        .gives("minecraft:lantern", 1)
        .from_level(3),
        craft(
            "soul_lantern",
            &[
                many("minecraft:iron_nugget", 3),
                one("minecraft:glass_bottle"),
                one("minecraft:soul_torch"),
            ],
        )
        .gives("minecraft:soul_lantern", 1)
        .from_level(3),
        craft(
            "deoxidize_oxidized_copper",
            &[one("minecraft:oxidized_copper")],
        )
        .gives("minecraft:weathered_copper", 1)
        .needs(ToolKind::Axe),
        craft(
            "deoxidize_oxidized_cut_copper",
            &[one("minecraft:oxidized_cut_copper")],
        )
        .gives("minecraft:weathered_cut_copper", 1)
        .needs(ToolKind::Axe),
        craft(
            "deoxidize_weathered_copper",
            &[one("minecraft:weathered_copper")],
        )
        .gives("minecraft:exposed_copper", 1)
        .needs(ToolKind::Axe),
        craft(
            "deoxidize_weathered_cut_copper",
            &[one("minecraft:weathered_cut_copper")],
        )
        .gives("minecraft:exposed_cut_copper", 1)
        .needs(ToolKind::Axe),
        craft("deoxidize_exposed_copper", &[one("minecraft:exposed_copper")])
            .gives("minecraft:copper_block", 1)
            .needs(ToolKind::Axe),
        craft(
            "deoxidize_exposed_cut_copper",
            &[one("minecraft:exposed_cut_copper")],
        )
        .gives("minecraft:cut_copper", 1)
        .needs(ToolKind::Axe),
    ],
};

/// The stonemason: **five recipes**, four of them one `convert` helper called four
/// times (`DefaultStonemasonCraftingProvider.java:42-45`, `:55-65`) and the fifth
/// the end-stone trade that the End research unlocks (`:47-52`).
pub const STONEMASON: Table = Table {
    job: Job::StoneMason,
    source: "DefaultStonemasonCraftingProvider.java:42-65",
    recipes: &[
        craft(
            "sandstone",
            &[one("minecraft:cobblestone"), one("minecraft:sand")],
        )
        .gives("minecraft:sandstone", 1),
        craft(
            "red_sandstone",
            &[one("minecraft:cobblestone"), one("minecraft:red_sand")],
        )
        .gives("minecraft:red_sandstone", 1),
        craft(
            "prismarine",
            &[
                one("minecraft:cobblestone"),
                one("minecraft:prismarine_shard"),
            ],
        )
        .gives("minecraft:prismarine", 1),
        craft(
            "prismarine_bricks",
            &[
                one("minecraft:stone_bricks"),
                one("minecraft:prismarine_shard"),
            ],
        )
        .gives("minecraft:prismarine_bricks", 1),
        craft(
            "end_stone",
            &[
                many("minecraft:sandstone", 8),
                one("minecraft:ender_pearl"),
            ],
        )
        .gives("minecraft:end_stone", 8)
        .gated_by(&[THE_END]),
    ],
};

/// The dyer: **three recipes** — red sand and dark prismarine (level 3), and the
/// charcoal-to-black-dye trade at level 2 (`DefaultDyerCraftingProvider.java:39-56`).
pub const DYER: Table = Table {
    job: Job::Dyer,
    source: "DefaultDyerCraftingProvider.java:39-56",
    recipes: &[
        craft(
            "red_sand",
            &[many("minecraft:sand", 4), one("minecraft:red_dye")],
        )
        .gives("minecraft:red_sand", 4),
        craft("black_dye", &[one("minecraft:charcoal")])
            .gives("minecraft:black_dye", 1)
            .from_level(2),
        craft(
            "dark_prismarine",
            &[
                many("minecraft:prismarine", 4),
                one("minecraft:black_dye"),
            ],
        )
        .gives("minecraft:dark_prismarine", 4)
        .from_level(3),
    ],
};

/// The fletcher: **two recipes** — flint out of three gravel, four string out of
/// one wool (`DefaultFletcherCraftingProvider.java:39-49`). The third fletcher file
/// is the string sifter mesh, which `generation::workers` writes.
pub const FLETCHER: Table = Table {
    job: Job::Fletcher,
    source: "DefaultFletcherCraftingProvider.java:39-49",
    recipes: &[
        craft("flint", &[many("minecraft:gravel", 3)]).gives("minecraft:flint", 1),
        craft("string", &[one("minecraft:white_wool")]).gives("minecraft:string", 4),
    ],
};

/// The forester's one recipe: a bamboo block stripped, which needs an axe
/// (`DefaultLumberjackCraftingProvider.java:40-46`).
///
/// Bamboo blocks are not in the `logs` tag, so the hand-written
/// `crafterrecipes/custom/strip_logs.json` does not cover them and this recipe
/// exists (`:40`). It is also the only custom-tab recipe of the nine jobs here
/// except the crusher's.
pub const LUMBERJACK: Table = Table {
    job: Job::Lumberjack,
    source: "DefaultLumberjackCraftingProvider.java:40-46",
    recipes: &[custom("strip_bamboo_block", &[one("minecraft:bamboo_block")])
        .gives("minecraft:stripped_bamboo_block", 1)
        .needs(ToolKind::Axe)],
};

/// The farmer: **two recipes** — a carved pumpkin (shears, `:43`) and mud out of a
/// dirt and a large water bottle, which gives the bottle back (`:48-53`).
pub const FARMER: Table = Table {
    job: Job::Farmer,
    source: "DefaultFarmerCraftingProvider.java:42-53",
    recipes: &[
        craft("carved_pumpkin", &[one("minecraft:pumpkin")])
            .gives("minecraft:carved_pumpkin", 1)
            .needs(ToolKind::Shears),
        craft(
            "mud",
            &[
                one("minecraft:dirt"),
                one("minecolonies:large_water_bottle"),
            ],
        )
        .gives("minecraft:mud", 1)
        .loots(LOOT_LARGE_BOTTLE),
    ],
};

/// The concrete mixer: **32 recipes, two per dye colour** — the powder, out of four
/// sand, four gravel and one dye, and the block the powder hardens into
/// (`DefaultConcreteMixerCraftingProvider.java:44-75`).
///
/// The sixteen colours are the `DyeColor` enum's own order (`:59`), which is why
/// this table reads white, orange, magenta… and not alphabetically: the folder on
/// disk is alphabetical, the run order is not.
///
/// Two things the datagen does **not** write, and both are TODO comments in Java:
/// the input is `new ItemStorage(new ItemStack(Items.SAND), 4)`, not four separate
/// ones (`:47-48`), and the intermediate is air even though the powder needs water
/// (`:69-73`: "it makes sense for this to have WATER as an intermediate, but the RS
/// logic and JEI rendering don't currently support that").
pub const CONCRETE_MIXER: Table = Table {
    job: Job::ConcreteMixer,
    source: "DefaultConcreteMixerCraftingProvider.java:44-75",
    recipes: &[
        custom(
            "white_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:white_dye"),
            ],
        )
        .gives("minecraft:white_concrete_powder", 8),
        custom("white_concrete", &[one("minecraft:white_concrete_powder")])
            .gives("minecraft:white_concrete", 1),
        custom(
            "orange_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:orange_dye"),
            ],
        )
        .gives("minecraft:orange_concrete_powder", 8),
        custom("orange_concrete", &[one("minecraft:orange_concrete_powder")])
            .gives("minecraft:orange_concrete", 1),
        custom(
            "magenta_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:magenta_dye"),
            ],
        )
        .gives("minecraft:magenta_concrete_powder", 8),
        custom("magenta_concrete", &[one("minecraft:magenta_concrete_powder")])
            .gives("minecraft:magenta_concrete", 1),
        custom(
            "light_blue_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:light_blue_dye"),
            ],
        )
        .gives("minecraft:light_blue_concrete_powder", 8),
        custom(
            "light_blue_concrete",
            &[one("minecraft:light_blue_concrete_powder")],
        )
        .gives("minecraft:light_blue_concrete", 1),
        custom(
            "yellow_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:yellow_dye"),
            ],
        )
        .gives("minecraft:yellow_concrete_powder", 8),
        custom("yellow_concrete", &[one("minecraft:yellow_concrete_powder")])
            .gives("minecraft:yellow_concrete", 1),
        custom(
            "lime_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:lime_dye"),
            ],
        )
        .gives("minecraft:lime_concrete_powder", 8),
        custom("lime_concrete", &[one("minecraft:lime_concrete_powder")])
            .gives("minecraft:lime_concrete", 1),
        custom(
            "pink_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:pink_dye"),
            ],
        )
        .gives("minecraft:pink_concrete_powder", 8),
        custom("pink_concrete", &[one("minecraft:pink_concrete_powder")])
            .gives("minecraft:pink_concrete", 1),
        custom(
            "gray_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:gray_dye"),
            ],
        )
        .gives("minecraft:gray_concrete_powder", 8),
        custom("gray_concrete", &[one("minecraft:gray_concrete_powder")])
            .gives("minecraft:gray_concrete", 1),
        custom(
            "light_gray_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:light_gray_dye"),
            ],
        )
        .gives("minecraft:light_gray_concrete_powder", 8),
        custom(
            "light_gray_concrete",
            &[one("minecraft:light_gray_concrete_powder")],
        )
        .gives("minecraft:light_gray_concrete", 1),
        custom(
            "cyan_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:cyan_dye"),
            ],
        )
        .gives("minecraft:cyan_concrete_powder", 8),
        custom("cyan_concrete", &[one("minecraft:cyan_concrete_powder")])
            .gives("minecraft:cyan_concrete", 1),
        custom(
            "purple_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:purple_dye"),
            ],
        )
        .gives("minecraft:purple_concrete_powder", 8),
        custom("purple_concrete", &[one("minecraft:purple_concrete_powder")])
            .gives("minecraft:purple_concrete", 1),
        custom(
            "blue_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:blue_dye"),
            ],
        )
        .gives("minecraft:blue_concrete_powder", 8),
        custom("blue_concrete", &[one("minecraft:blue_concrete_powder")])
            .gives("minecraft:blue_concrete", 1),
        custom(
            "brown_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:brown_dye"),
            ],
        )
        .gives("minecraft:brown_concrete_powder", 8),
        custom("brown_concrete", &[one("minecraft:brown_concrete_powder")])
            .gives("minecraft:brown_concrete", 1),
        custom(
            "green_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:green_dye"),
            ],
        )
        .gives("minecraft:green_concrete_powder", 8),
        custom("green_concrete", &[one("minecraft:green_concrete_powder")])
            .gives("minecraft:green_concrete", 1),
        custom(
            "red_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:red_dye"),
            ],
        )
        .gives("minecraft:red_concrete_powder", 8),
        custom("red_concrete", &[one("minecraft:red_concrete_powder")])
            .gives("minecraft:red_concrete", 1),
        custom(
            "black_concrete_powder",
            &[
                many("minecraft:sand", 4),
                many("minecraft:gravel", 4),
                one("minecraft:black_dye"),
            ],
        )
        .gives("minecraft:black_concrete_powder", 8),
        custom("black_concrete", &[one("minecraft:black_concrete_powder")])
            .gives("minecraft:black_concrete", 1),
    ],
};

/// The crusher: **14 recipes in seven pairs**, each pair one craft with and without
/// the gilded hammer (`DefaultCrusherCraftingProvider.java:40-63`).
///
/// The research is the interesting part. A gilded hammer *doubles the yield of one
/// stone* (`gravel2`: one cobblestone → one gravel), so once the research is known
/// the two-stone version is **withdrawn** (`maxResearchId`, `:40`) rather than left
/// to compete with it; and the two deepslate recipes need **two** researches at
/// once — the depths to know the recipe, and the hammer to keep the cheap version
/// away (`:59-62`).
pub const CRUSHER: Table = Table {
    job: Job::Crusher,
    source: "DefaultCrusherCraftingProvider.java:40-79",
    recipes: &[
        custom("bonemeal1", &[one("minecraft:bone")])
            .gives("minecraft:bone_meal", 3)
            .withdrawn_by(&[CRUSHING_11]),
        custom("bonemeal2", &[one("minecraft:bone")])
            .gives("minecraft:bone_meal", 5)
            .gated_by(&[CRUSHING_11]),
        custom("bonemeal3", &[one("minecraft:bone_block")]).gives("minecraft:bone_meal", 9),
        custom("gravel1", &[many("minecraft:cobblestone", 2)])
            .gives("minecraft:gravel", 1)
            .withdrawn_by(&[CRUSHING_11]),
        custom("gravel2", &[one("minecraft:cobblestone")])
            .gives("minecraft:gravel", 1)
            .gated_by(&[CRUSHING_11]),
        custom("sand1", &[many("minecraft:gravel", 2)])
            .gives("minecraft:sand", 1)
            .loots(LOOT_GRAVEL)
            .withdrawn_by(&[CRUSHING_11]),
        custom("sand2", &[one("minecraft:gravel")])
            .gives("minecraft:sand", 1)
            .loots(LOOT_GRAVEL)
            .gated_by(&[CRUSHING_11]),
        custom("clay1", &[many("minecraft:sand", 2)])
            .gives("minecraft:clay", 1)
            .withdrawn_by(&[CRUSHING_11]),
        custom("clay2", &[one("minecraft:sand")])
            .gives("minecraft:clay", 1)
            .gated_by(&[CRUSHING_11]),
        custom("clay_ball", &[one("minecraft:clay")]).gives("minecraft:clay_ball", 4),
        custom("cobble", &[many("minecraft:tuff", 2)])
            .gives("minecraft:cobblestone", 1)
            .gated_by(&[THE_DEPTHS])
            .withdrawn_by(&[CRUSHING_11]),
        custom("cobble2", &[one("minecraft:tuff")])
            .gives("minecraft:cobblestone", 1)
            .gated_by(&[THE_DEPTHS, CRUSHING_11]),
        custom("tuff", &[many("minecraft:cobbled_deepslate", 2)])
            .gives("minecraft:tuff", 1)
            .gated_by(&[THE_DEPTHS])
            .withdrawn_by(&[CRUSHING_11]),
        custom("tuff2", &[one("minecraft:cobbled_deepslate")])
            .gives("minecraft:tuff", 1)
            .gated_by(&[THE_DEPTHS, CRUSHING_11]),
    ],
};

/// The enchanter: **nine recipes** — five tomes, one per level and each existing at
/// exactly one level, and four scrolls (`DefaultEnchanterCraftingProvider.java:381-431`).
///
/// The tome is the only recipe in the thirteen tables whose input ignores its NBT
/// (`new ItemStorage(stack, true, true)`, `:383-384`): every ancient tome is the
/// same input however far it has been read, which is what `matchType: "ignore"`
/// says. The five `recipes/enchanter{1..5}` tables it rolls are the enchanter's own
/// loot, and the port refuses to generate them (`generation::loot::enchanter_refusal`)
/// — see `MANQUANT.md` §2.
pub const ENCHANTER: Table = Table {
    job: Job::Enchanter,
    source: "DefaultEnchanterCraftingProvider.java:381-431",
    recipes: &[
        custom("tome1", &[any_nbt("minecolonies:ancienttome")])
            .at_level(1)
            .gives_back(&["minecraft:enchanted_book"])
            .loots("minecolonies:recipes/enchanter1"),
        custom("tome2", &[any_nbt("minecolonies:ancienttome")])
            .at_level(2)
            .gives_back(&["minecraft:enchanted_book"])
            .loots("minecolonies:recipes/enchanter2"),
        custom("tome3", &[any_nbt("minecolonies:ancienttome")])
            .at_level(3)
            .gives_back(&["minecraft:enchanted_book"])
            .loots("minecolonies:recipes/enchanter3"),
        custom("tome4", &[any_nbt("minecolonies:ancienttome")])
            .at_level(4)
            .gives_back(&["minecraft:enchanted_book"])
            .loots("minecolonies:recipes/enchanter4"),
        custom("tome5", &[any_nbt("minecolonies:ancienttome")])
            .at_level(5)
            .gives_back(&["minecraft:enchanted_book"])
            .loots("minecolonies:recipes/enchanter5"),
        custom(
            "scroll_tp",
            &[
                many("minecraft:paper", 3),
                one("minecraft:compass"),
                // Structurize's build tool, not this mod's
                // (`com.ldtteam.structurize.items.ModItems.buildTool`, `:401`).
                one("structurize:sceptergold"),
            ],
        )
        .gives("minecolonies:scroll_tp", 3)
        .tooltip(),
        custom("scroll_area_tp", &[many("minecolonies:scroll_tp", 3)])
            .gives("minecolonies:scroll_area_tp", 1)
            .from_level(2)
            .tooltip(),
        custom(
            "scroll_guard_help",
            &[
                one("minecolonies:scroll_tp"),
                many("minecraft:lapis_lazuli", 5),
                one("minecraft:ender_pearl"),
                one("minecraft:paper"),
            ],
        )
        .gives("minecolonies:scroll_guard_help", 2)
        .from_level(3)
        .gated_by(&[MORE_SCROLLS])
        .tooltip(),
        custom(
            "scroll_highlight",
            &[
                many("minecolonies:scroll_tp", 3),
                many("minecraft:glowstone_dust", 6),
                many("minecraft:paper", 2),
            ],
        )
        .gives("minecolonies:scroll_highlight", 5)
        .from_level(3)
        .gated_by(&[MORE_SCROLLS])
        .tooltip(),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_names_the_provider_and_a_line_range() {
        for table in super::super::JOBS {
            let Some((file, range)) = table.source.split_once(".java:") else {
                panic!("{}: {} is not `file.java:lines`", table.job.path(), table.source)
            };
            assert!(file.starts_with("Default"), "{}: {file}", table.job.path());
            assert!(
                range.split('-').all(|end| end.parse::<u32>().is_ok()),
                "{}: {range} is not a pair of line numbers",
                table.job.path()
            );
        }
    }

    #[test]
    fn no_table_is_empty_and_no_id_is_empty() {
        for table in super::super::JOBS {
            assert!(!table.recipes.is_empty(), "{}", table.job.path());
            for recipe in table.recipes {
                assert!(!recipe.id.is_empty(), "{}", table.job.path());
                assert!(!recipe.inputs.is_empty(), "{}/{}", table.job.path(), recipe.id);
            }
        }
    }

    #[test]
    fn the_four_empty_providers_have_no_table() {
        // `registerRecipes` is empty in all four (`:31-33` each).
        let jobs: Vec<&str> = super::super::JOBS.iter().map(|t| t.job.path()).collect();
        for absent in ["sawmill", "planter", "glassblower", "stonesmeltery"] {
            assert!(!jobs.contains(&absent), "{absent} writes no recipe");
        }
    }
}
