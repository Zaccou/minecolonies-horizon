//! One `crafterrecipes/` file: the fields `CustomRecipeBuilder` writes, and the
//! JSON `CustomRecipe.parse` reads back.
//!
//! Java reference: `CustomRecipeProvider.java` (345 lines) — the builder
//! (`:88-330`) and the two item spellings it uses, `stackAsJson` (`:228-246`) and
//! `storageAsJson` (`:271-292`). The property names are `CustomRecipe.java:47-137`.
//!
//! # Why this builder exists beside the one in [`crate::generation::workers`]
//!
//! `generation::workers::CrafterRecipe` writes 26 of the 161 files — the sifter's,
//! the nether trip's and the four mesh recipes. It cannot write the 135 below, for
//! two measured reasons:
//!
//! 1. **`tool` and `not-research-id` are missing.** Eight recipes of the 135 state
//!    the tool the worker must hold (`requiredTool`, `CustomRecipeProvider.java:108-116`)
//!    and six state a research that *withdraws* the recipe once it is known
//!    (`maxResearchId`, `:166-189`, written as `not-research-id`,
//!    `CustomRecipe.java:127`). `CrafterRecipe` has no setter for either, and this
//!    worker may not edit that file.
//! 2. **its `matchType` key is spelled `matchtype`** (`generation/workers.rs:113`,
//!    and its doc says the same at `:46` and `:105`), while Java's constant is
//!    `"matchType"` (`NbtTagConstants.java:727`) and the reader on the other side of
//!    the port looks for `matchType` (`crafting/crafter.rs:106`). Nothing caught it
//!    because no sifter input asks for it; the enchanter's five tomes do, and they
//!    would silently lose the match rule through that builder. The key written here
//!    is [`MATCH_KEY`].
//!
//! The two modules therefore own **disjoint sets of files** (26 and 135, no
//! overlap), and `every_file_this_module_writes_is_new` proves it. Merging the two
//! builders is a one-file change in `generation/workers.rs`, which is not this
//! worker's to make — see `MANQUANT.md` §1.
//!
//! # What a reader of the JSON sees
//!
//! | Field | Java | When it is written |
//! | --- | --- | --- |
//! | `type` | `RECIPE_TYPE_PROP` | always, `recipe` |
//! | `crafter` | `RECIPE_CRAFTER_PROP` | always, `<job>_<module>` |
//! | `additional-output` | `RECIPE_SECONDARY_PROP` | when the craft gives something back untouched |
//! | `inputs` | `RECIPE_INPUTS_PROP` | always; `count` omitted when 1, `matchType` only with NBT ignored |
//! | `intermediate` | `RECIPE_INTERMEDIATE_PROP` | **always**, `minecraft:air` unless the crafter needs a furnace |
//! | `loot-table` | `RECIPE_LOOTTABLE_PROP` | when the craft also rolls a table: alone for the enchanter's five tomes, **beside** `result` for the eleven container trades (`RecipeStorage.java:783` and `:804` spend both) |
//! | `max-building-level` | `RECIPE_BUILDING_MAX_LEVEL_PROP` | when the recipe stops existing |
//! | `min-building-level` | `RECIPE_BUILDING_MIN_LEVEL_PROP` | when the recipe starts existing |
//! | `not-research-id` | `RECIPE_EXCLUDED_RESEARCHID_PROP` | when a research withdraws the recipe |
//! | `research-id` | `RECIPE_RESEARCHID_PROP` | when a research unlocks it; one id as a string, several as an array (`:144-190`) |
//! | `result` / `count` | `RECIPE_RESULT_PROP` / `count` | when the craft makes an item; `count` only when not 1 |
//! | `show-tooltip` | `RECIPE_SHOW_TOOLTIP` | always when `true` — Java never writes `false` |
//! | `tool` | `RECIPE_TOOL_PROP` | when the worker must hold a tool; omitted for `ModEquipmentTypes.none` (`:108-116`) |
//!
//! Key **order** is not reproduced: `DataProvider.saveStable` does not hand back the
//! builder's insertion order, and the tests compare parsed values
//! (`generation/json.rs:18-23`).

use crate::generation::json::{arr, i, obj, s, set, Json};
use crate::generation::workers::{MODULE_CRAFTING, MODULE_CUSTOM};
use crate::generation::File;
use crate::jobs::{Job, ToolKind};

/// The third crafter module, `"smelting"` (`BuildingConstants.java:93`). The other
/// two live in [`crate::generation::workers`]; the baker is the only caller of this
/// one — its six oven recipes.
pub const MODULE_SMELTING: &str = "smelting";

/// `CustomRecipe.RECIPE_TYPE_RECIPE`, the only type this module writes
/// (`CustomRecipe.java:52`; the four other types are hand-written per building).
pub const TYPE_RECIPE: &str = "recipe";

/// `Blocks.AIR` spelled as the registry key `saveStable` receives
/// (`CustomRecipeProvider.java:318`, `:236`).
pub const INTERMEDIATE_AIR: &str = "minecraft:air";

/// `Blocks.FURNACE`, the intermediate of a recipe that smelts
/// (`CustomRecipeProvider.java:142-146`).
pub const INTERMEDIATE_FURNACE: &str = "minecraft:furnace";

/// `NbtTagConstants.MATCHTYPE_PROP` — **capital T** (`:727`), and the one value it
/// ever takes here, `MATCH_NBTIGNORE` (`:728`).
pub const MATCH_KEY: &str = "matchType";
pub const MATCH_IGNORE: &str = "ignore";

/// One input of a craft: an item, how many, and whether the NBT is ignored.
///
/// `ItemStorage` is what the builder takes (`CustomRecipeProvider.java:271-292`);
/// its three-argument constructor is `(stack, ignoreDamage, ignoreNbt)`
/// (`ItemStorage.java:90-96`), and only the third changes the JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub item: &'static str,
    pub count: u32,
    pub ignore_nbt: bool,
}

/// `new ItemStorage(new ItemStack(item))` — one, NBT compared.
pub const fn one(item: &'static str) -> Input {
    Input {
        item,
        count: 1,
        ignore_nbt: false,
    }
}

/// `new ItemStorage(new ItemStack(item, count))`.
pub const fn many(item: &'static str, count: u32) -> Input {
    Input {
        item,
        count,
        ignore_nbt: false,
    }
}

/// `new ItemStorage(stack, true, true)` — the enchanter's tome, whose damage and
/// NBT both vary (`DefaultEnchanterCraftingProvider.java:383-384`) and which is one
/// input to Java however enchanted it is.
pub const fn any_nbt(item: &'static str) -> Input {
    Input {
        item,
        count: 1,
        ignore_nbt: true,
    }
}

/// One `crafterrecipes/` file, before it is given a job and a path.
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    /// The file id *under the job folder*: `magicpotion`, `bread_dough3`, `tome1`.
    pub id: &'static str,
    /// Which of the crafter's tabs the recipe shows in: `crafting`, `custom` or
    /// `smelting`.
    pub module: &'static str,
    pub inputs: &'static [Input],
    pub result: Option<(&'static str, u32)>,
    pub loot_table: Option<&'static str>,
    pub secondary: &'static [&'static str],
    pub tool: Option<ToolKind>,
    pub min_level: Option<u32>,
    pub max_level: Option<u32>,
    pub research: &'static [&'static str],
    pub excluded_research: &'static [&'static str],
    pub tooltip: bool,
    pub furnace: bool,
}

/// `CustomRecipeBuilder.create(crafter, MODULE_CRAFTING, id)`.
pub const fn craft(id: &'static str, inputs: &'static [Input]) -> Recipe {
    Recipe {
        id,
        module: MODULE_CRAFTING,
        inputs,
        result: None,
        loot_table: None,
        secondary: &[],
        tool: None,
        min_level: None,
        max_level: None,
        research: &[],
        excluded_research: &[],
        tooltip: false,
        furnace: false,
    }
}

/// The same, in the building's own tab (`MODULE_CUSTOM`, `BuildingConstants.java:103`).
pub const fn custom(id: &'static str, inputs: &'static [Input]) -> Recipe {
    Recipe {
        id,
        module: MODULE_CUSTOM,
        inputs,
        result: None,
        loot_table: None,
        secondary: &[],
        tool: None,
        min_level: None,
        max_level: None,
        research: &[],
        excluded_research: &[],
        tooltip: false,
        furnace: false,
    }
}

/// The same, in the oven tab, with `intermediate` set to the furnace — Java's
/// `MODULE_SMELTING` always comes with `intermediate(Blocks.FURNACE)`, six times
/// out of six (`DefaultBakerCraftingProvider.java:72, 130, 146, 175, 222, 229`).
pub const fn smelt(id: &'static str, inputs: &'static [Input]) -> Recipe {
    Recipe {
        id,
        module: MODULE_SMELTING,
        inputs,
        result: None,
        loot_table: None,
        secondary: &[],
        tool: None,
        min_level: None,
        max_level: None,
        research: &[],
        excluded_research: &[],
        tooltip: false,
        furnace: true,
    }
}

impl Recipe {
    /// `result(ItemStack)` (`CustomRecipeProvider.java:118-131`): the id, and the
    /// count written only when it is not one (`:234-237`).
    pub const fn gives(mut self, item: &'static str, count: u32) -> Recipe {
        self.result = Some((item, count));
        self
    }

    /// `lootTable(...)`: the result is what this table rolls, and the recipe shows
    /// no fixed one.
    pub const fn loots(mut self, table: &'static str) -> Recipe {
        self.loot_table = Some(table);
        self
    }

    /// `secondaryOutputs(...)`: what comes back untouched — the netherite smithing
    /// template, the enchanted book of a tome.
    pub const fn gives_back(mut self, items: &'static [&'static str]) -> Recipe {
        self.secondary = items;
        self
    }

    /// `requiredTool(...)` (`:108-116`): omitted when the tool is `none`.
    pub const fn needs(mut self, tool: ToolKind) -> Recipe {
        self.tool = Some(tool);
        self
    }

    /// `minBuildingLevel(level)`.
    pub const fn from_level(mut self, level: u32) -> Recipe {
        self.min_level = Some(level);
        self
    }

    /// `maxBuildingLevel(level)`.
    pub const fn until_level(mut self, level: u32) -> Recipe {
        self.max_level = Some(level);
        self
    }

    /// Both at once, for the recipes that exist at one level and nowhere else: the
    /// five nether trips and the five tomes.
    pub const fn at_level(mut self, level: u32) -> Recipe {
        self.min_level = Some(level);
        self.max_level = Some(level);
        self
    }

    /// `minResearchId(...)`, once per required research — Java appends to an array
    /// when called twice (`:155-164`). The crusher's `cobble2` needs two.
    pub const fn gated_by(mut self, research: &'static [&'static str]) -> Recipe {
        self.research = research;
        self
    }

    /// `maxResearchId(...)`: once this research is known the recipe is withdrawn
    /// (`:166-189`). Six crusher recipes use it.
    pub const fn withdrawn_by(mut self, research: &'static [&'static str]) -> Recipe {
        self.excluded_research = research;
        self
    }

    /// `showTooltip(true)`. Java only ever passes `true` here, so the field is
    /// written or absent, never `false`.
    pub const fn tooltip(mut self) -> Recipe {
        self.tooltip = true;
        self
    }
}

/// One input, spelled the way `storageAsJson` spells it
/// (`CustomRecipeProvider.java:271-292`).
fn input_json(input: &Input) -> Json {
    let mut entry = obj(vec![("item", s(input.item))]);
    if input.count != 1 {
        set(&mut entry, "count", i(input.count as i64));
    }
    if input.ignore_nbt {
        set(&mut entry, MATCH_KEY, s(MATCH_IGNORE));
    }
    entry
}

/// A research gate: one id as a string, several as an array — exactly the shape
/// `minResearchId` builds as it is called (`CustomRecipeProvider.java:155-164`).
fn gates(ids: &[&'static str]) -> Option<Json> {
    match ids {
        [] => None,
        [only] => Some(s(only)),
        many => Some(arr(many.iter().map(|id| s(id)).collect())),
    }
}

/// The file, with the fields Java writes and none it does not.
///
/// The path is `minecolonies/crafterrecipes/<job>/<id>.json`, which is
/// `new ResourceLocation(MOD_ID, crafter + "/" + id)` (`CustomRecipeProvider.java:102`)
/// written by the `"crafterrecipes"` path provider (`:46`).
pub fn emit(job: Job, recipe: &Recipe) -> File {
    let mut pairs: Vec<(&str, Json)> = vec![
        ("type", s(TYPE_RECIPE)),
        ("crafter", s(&format!("{}_{}", job.path(), recipe.module))),
    ];
    if !recipe.secondary.is_empty() {
        pairs.push((
            "additional-output",
            arr(recipe
                .secondary
                .iter()
                .map(|item| obj(vec![("item", s(item))]))
                .collect()),
        ));
    }
    pairs.push((
        "inputs",
        arr(recipe.inputs.iter().map(input_json).collect()),
    ));
    pairs.push((
        "intermediate",
        s(if recipe.furnace {
            INTERMEDIATE_FURNACE
        } else {
            INTERMEDIATE_AIR
        }),
    ));
    if let Some(table) = recipe.loot_table {
        pairs.push(("loot-table", s(table)));
    }
    if let Some(max) = recipe.max_level {
        pairs.push(("max-building-level", i(max as i64)));
    }
    if let Some(min) = recipe.min_level {
        pairs.push(("min-building-level", i(min as i64)));
    }
    if let Some(gate) = gates(recipe.excluded_research) {
        pairs.push(("not-research-id", gate));
    }
    if let Some(gate) = gates(recipe.research) {
        pairs.push(("research-id", gate));
    }
    if let Some((item, count)) = recipe.result {
        pairs.push(("result", s(item)));
        if count != 1 {
            pairs.push(("count", i(count as i64)));
        }
    }
    if recipe.tooltip {
        pairs.push(("show-tooltip", Json::Bool(true)));
    }
    if let Some(tool) = recipe.tool {
        // `ModEquipmentTypes.getRegistryName()` is `minecolonies:<path>`
        // (`:112-115`), and the path is `ToolKind::name`.
        if tool != ToolKind::None {
            pairs.push(("tool", s(&format!("minecolonies:{}", tool.name()))));
        }
    }
    File {
        path: format!(
            "minecolonies/crafterrecipes/{}/{}.json",
            job.path(),
            recipe.id
        ),
        json: obj(pairs),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(job: Job, recipe: &Recipe) -> Json {
        emit(job, recipe).json
    }

    /// One input list, frozen into a `const` item — the shape `Recipe::inputs`
    /// (`&'static [Input]`, `CustomRecipeProvider.java:271-292`) needs in a test.
    ///
    /// **An array literal in a function body is not promoted to `'static` when one
    /// of its elements is a call**, even a `const fn` one; a `const` initialiser is
    /// promoted, and that is the only difference between `&[one(..)]` here and
    /// `&[one(..)]` in `tables.rs`. The build reports it here as `E0716`
    /// (`temporary value dropped while borrowed`), and the same defect is recorded
    /// for `&[Message::with(..)]` against `const fn Message::with`
    /// (`ui_window_07/supplies.rs:399-407`, `ui_window_02/pane.rs:193`):
    /// `Recipe::inputs` kept a reference to a temporary freed at the end of the
    /// statement.
    macro_rules! frozen {
        ($($item:expr),* $(,)?) => {{
            const LIST: &[Input] = &[$($item),*];
            LIST
        }};
    }

    #[test]
    fn the_crafter_is_the_job_and_the_module_joined() {
        // `crafter + "_" + module` (`CustomRecipeProvider.java:102`).
        let json = object(Job::Baker, &craft("x", frozen![one("minecraft:wheat")]));
        assert_eq!(json["crafter"], s("baker_crafting"));
        let json = object(Job::Baker, &smelt("y", frozen![one("minecraft:wheat")]));
        assert_eq!(json["crafter"], s("baker_smelting"));
        let json = object(Job::Crusher, &custom("z", frozen![one("minecraft:bone")]));
        assert_eq!(json["crafter"], s("crusher_custom"));
    }

    #[test]
    fn the_type_is_always_the_recipe_kind() {
        let json = object(Job::Chef, &craft("x", frozen![one("minecraft:beef")]));
        assert_eq!(json["type"], s("recipe"));
    }

    #[test]
    fn the_intermediate_is_air_unless_the_recipe_smelts() {
        // Written by `build()` whatever the provider asked for
        // (`CustomRecipeProvider.java:316-320`), and `air` for every crafting or
        // custom recipe.
        let json = object(Job::Dyer, &craft("x", frozen![one("minecraft:sand")]));
        assert_eq!(json["intermediate"], s("minecraft:air"));
        let json = object(Job::Baker, &smelt("x", frozen![one("minecolonies:bread_dough")]));
        assert_eq!(json["intermediate"], s("minecraft:furnace"));
    }

    #[test]
    fn a_count_of_one_is_never_written() {
        // `storageAsJson` removes it (`:279-284`) and `stackAsJson` never adds it
        // (`:234-237`), so neither an input nor a result of one carries `count`.
        let json = object(
            Job::Fletcher,
            &craft("flint", frozen![one("minecraft:gravel")]).gives("minecraft:flint", 1),
        );
        assert!(json["inputs"][0].get("count").is_none());
        assert!(json.get("count").is_none());
        assert_eq!(json["result"], s("minecraft:flint"));
    }

    #[test]
    fn a_count_above_one_is_written_on_both_sides() {
        let json = object(
            Job::Fletcher,
            &craft("flint", frozen![many("minecraft:gravel", 3)]).gives("minecraft:string", 4),
        );
        assert_eq!(json["inputs"][0]["count"], i(3));
        assert_eq!(json["count"], i(4));
    }

    #[test]
    fn the_match_key_is_match_type_with_a_capital_t() {
        // `NbtTagConstants.java:727`. A lower-case key is read by nobody, and the
        // sibling builder writes one (`generation/workers.rs:107`).
        assert_eq!(MATCH_KEY, "matchType");
        let json = object(Job::Enchanter, &custom("tome1", frozen![any_nbt("minecolonies:ancienttome")]));
        assert_eq!(json["inputs"][0][MATCH_KEY], s("ignore"));
        assert!(json["inputs"][0].get("matchtype").is_none());
    }

    #[test]
    fn the_tool_is_written_only_when_it_is_not_none() {
        // `requiredTool` skips `none` (`CustomRecipeProvider.java:110-115`).
        let json = object(
            Job::Lumberjack,
            &craft("x", frozen![one("minecraft:bamboo_block")]).needs(ToolKind::Axe),
        );
        assert_eq!(json["tool"], s("minecolonies:axe"));
        let json = object(
            Job::Lumberjack,
            &craft("x", frozen![one("minecraft:bamboo_block")]).needs(ToolKind::None),
        );
        assert!(json.get("tool").is_none());
        let json = object(Job::Lumberjack, &craft("x", frozen![one("minecraft:oak_log")]));
        assert!(json.get("tool").is_none());
    }

    #[test]
    fn one_research_is_a_string_and_two_are_an_array() {
        // `Job::StoneMason` is the port's spelling of Java's `JobStonemason`
        // (`core/colony/jobs/JobStonemason.java:12`; the enum entry is
        // `src/jobs/job.rs:127`, path `stonemason`). `Stonemason` is the *display*
        // name (`manual_en_us.json`), not the variant — the same pair
        // `ai_work_05/mod.rs:152` maps (`Trade::Stonemason => Job::StoneMason`).
        let json = object(
            Job::StoneMason,
            &craft("x", frozen![one("minecraft:sandstone")]).gated_by(&["minecolonies:effects/a"]),
        );
        assert_eq!(json["research-id"], s("minecolonies:effects/a"));
        let json = object(
            Job::Crusher,
            &craft("x", frozen![one("minecraft:tuff")])
                .gated_by(&["minecolonies:effects/a", "minecolonies:effects/b"]),
        );
        assert_eq!(
            json["research-id"],
            arr(vec![s("minecolonies:effects/a"), s("minecolonies:effects/b")])
        );
    }

    #[test]
    fn a_withdrawn_recipe_writes_not_research_id() {
        // `CustomRecipe.RECIPE_EXCLUDED_RESEARCHID_PROP` (`CustomRecipe.java:127`).
        let json = object(
            Job::Crusher,
            &craft("x", frozen![one("minecraft:bone")]).withdrawn_by(&["minecolonies:effects/crushing11unlock"]),
        );
        assert_eq!(json["not-research-id"], s("minecolonies:effects/crushing11unlock"));
        assert!(json.get("research-id").is_none());
    }

    #[test]
    fn the_path_names_the_job_folder_and_the_id() {
        let file = emit(Job::ConcreteMixer, &custom("white_concrete", frozen![one("minecraft:sand")]));
        assert_eq!(
            file.path,
            "minecolonies/crafterrecipes/concretemixer/white_concrete.json"
        );
    }

    #[test]
    fn the_tooltip_field_is_true_and_never_false() {
        let json = object(Job::Chef, &craft("x", frozen![one("minecraft:beef")]).tooltip());
        assert_eq!(json["show-tooltip"], Json::Bool(true));
        let json = object(Job::Chef, &craft("x", frozen![one("minecraft:beef")]));
        assert!(json.get("show-tooltip").is_none());
    }

    #[test]
    fn a_secondary_output_carries_no_count() {
        // `stackAsJson(List)` writes the same shape as one stack (`:238-246`), so a
        // single template is written without `count` — and the netherite recipes
        // give exactly one.
        let json = object(
            Job::Blacksmith,
            &craft("x", frozen![one("minecraft:diamond_sword")])
                .gives("minecraft:netherite_sword", 1)
                .gives_back(&["minecraft:netherite_upgrade_smithing_template"]),
        );
        assert_eq!(
            json["additional-output"][0]["item"],
            s("minecraft:netherite_upgrade_smithing_template")
        );
        assert!(json["additional-output"][0].get("count").is_none());
    }
}
