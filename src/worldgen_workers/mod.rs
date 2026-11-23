//! The **thirteen crafter tables of the fifteen jobs that ship recipes**: what the
//! worker of each trade can make, at which building level, behind which research,
//! and with which tool in hand.
//!
//! Java reference:
//! `core/generation/defaults/workers/` — **21 files, 2 601 lines**.
//!
//! # What that folder is, and what the brief said it was
//!
//! The brief describes it as "one default worker per trade: his name, his level,
//! his equipment, his building". **That is not what the folder holds**, and the
//! port says so rather than inventing a table to match the sentence: all 21 files
//! are `DataProvider`s — datagen — and what they emit is JSON under
//! `data/minecolonies/crafterrecipes/` and `data/minecolonies/loot_table/`. No file
//! in the folder names a citizen, a skill level or an item a worker carries; the
//! only numbers they gate on are **building** levels (`min-building-level`).
//!
//! The per-job facts that *do* exist for a colonist are already ported and are not
//! this module's: the tool a job states ([`crate::jobs::Job::tools`]) and the two
//! skills its hut hires for ([`crate::jobs::employment`]). What the folder really
//! is, per trade, is **the table of what that trade's workshop can craft** — and
//! that is what this module ports, job by job.
//!
//! # The measurements, because the counts are the whole brief
//!
//! | | |
//! | --- | --- |
//! | files in the folder | **21**, 2 601 lines |
//! | of those, `registerRecipes` is empty | **4** — sawmill, planter, glassblower, stonesmeltery (`:31-33` each) |
//! | files that write loot only | **2** — the fisherman's table, the three generic recipe tables |
//! | files that write a recipe **and** the table it rolls | **3** — sifter, nether trips, enchanter (`CustomRecipeAndLootTableProvider`) |
//! | files that write recipes only | **16**, of which the four above write nothing |
//! | recipes written by a datagen run | **161** files |
//! | already written elsewhere in the port | **26** — [`crate::generation::workers`] (16 sifts, 4 meshes, 6 nether trips) |
//! | written here | **135**, in the 13 tables of [`tables`] |
//!
//! 161 = 135 + 26, and `the_135_files_are_the_shipped_ones` proves the split: every
//! file this module produces is compared, value by value, with the JSON the 1.20.1
//! datagen run left in `src/datagen/generated/` and with the copy the mod ships in
//! `data/minecolonies/crafterrecipes/` (the two are identical — `diff -rq` on the
//! 161 files reports no difference).
//!
//! # How a table is read
//!
//! ```
//! # use ported_minecolonies::worldgen_workers::{files, JOBS};
//! // 135 files, one per recipe, under minecolonies/crafterrecipes/<job>/<id>.json
//! assert_eq!(files().len(), 135);
//! // the thirteen trades, each with the Java file and line range it came from
//! assert_eq!(JOBS.len(), 13);
//! assert_eq!(JOBS[0].source, "DefaultAlchemistCraftingProvider.java:40-46");
//! ```
//!
//! The four jobs with no table are not forgotten — they have **no recipes to
//! write**, and a port that gave the carpenter a plank recipe would be writing
//! content Java does not have (`tables.rs`, module note).
//!
//! # One divergence, and it is a bug in the neighbour
//!
//! [`crate::generation::workers`] spells the item-match key `matchtype`; Java's
//! constant is `"matchType"` (`NbtTagConstants.java:727`). Nothing catches it there
//! because no sifter input ignores NBT, but the enchanter's five tomes do, so those
//! five would lose the rule through that builder. It is
//! reported, not worked around silently: this module writes the correct key
//! ([`recipe::MATCH_KEY`]) and `MANQUANT.md` §1 says what merging the two builders
//! would take.
//!
//! # What is not here
//!
//! No file is read, no clock is consulted, no host call is made: a table is
//! constants and a `Vec<File>` is what comes out, so every rule below is testable
//! with no game. `MANQUANT.md` lists what a reader still cannot do with it — the
//! three things that matter are the loot tables the recipes point at (§2), the
//! wiring into [`crate::generation::Pack::build`] (§3), and the six baker oven
//! recipes (§4).

pub mod recipe;
pub mod tables;

use crate::generation::File;
use crate::jobs::Job;

use recipe::Recipe;

/// One trade's table: the job, the Java file it came from, and its recipes in the
/// order the provider registers them.
///
/// The order is Java's, not the folder's: the concrete mixer walks the `DyeColor`
/// enum (`DefaultConcreteMixerCraftingProvider.java:59`), so white comes before
/// black even though `data/minecolonies/crafterrecipes/concretemixer/` is
/// alphabetical.
#[derive(Clone, Copy, Debug)]
pub struct Table {
    /// The job whose workshop these recipes belong to.
    pub job: Job,
    /// `fichier.java:lignes` — the `registerRecipes` body this table transcribes.
    pub source: &'static str,
    /// The recipes, in registration order.
    pub recipes: &'static [Recipe],
}

/// The thirteen tables. The order is the file order of the folder, so a reader can
/// walk both side by side.
pub const JOBS: [Table; 13] = [
    tables::ALCHEMIST,
    tables::BAKER,
    tables::BLACKSMITH,
    tables::CHEF,
    tables::CONCRETE_MIXER,
    tables::CRUSHER,
    tables::DYER,
    tables::ENCHANTER,
    tables::FARMER,
    tables::FLETCHER,
    tables::LUMBERJACK,
    tables::MECHANIC,
    tables::STONEMASON,
];

/// Every file the thirteen tables produce, in table order then registration order.
///
/// `generation::Pack::build` does not call this yet: adding the line is a change to
/// `generation/mod.rs`, which this module may not make (`MANQUANT.md` §3).
pub fn files() -> Vec<File> {
    let mut files = Vec::new();
    for table in JOBS {
        for recipe in table.recipes {
            files.push(recipe::emit(table.job, recipe));
        }
    }
    files
}

/// How many recipes the thirteen tables hold — 135.
pub fn total() -> usize {
    JOBS.iter().map(|table| table.recipes.len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::json::{Json, i, s};
    use crate::generation::workers;

    /// A file shipped in the mod, parsed — `None` when the mod does not ship it.
    ///
    /// A missing file and an unparsable one are two different failures and the test
    /// says which: a refusal carries a name.
    fn shipped(path: &str) -> Option<Json> {
        let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join(path);
        let text = match std::fs::read_to_string(&full) {
            Ok(text) => text,
            Err(_) => return None,
        };
        match mod_api::serde_json::from_str::<Json>(&text) {
            Ok(json) => Some(json),
            Err(error) => panic!("{}: not JSON: {error}", full.display()),
        }
    }

    /// The one table of a job, by value.
    fn table(job: Job) -> Table {
        match JOBS.iter().find(|table| table.job == job) {
            Some(table) => *table,
            None => panic!("no table for {}", job.path()),
        }
    }

    fn json_of(job: Job, id: &str) -> Json {
        for file in files() {
            let expected = format!(
                "minecolonies/crafterrecipes/{}/{id}.json",
                job.path()
            );
            if file.path == expected {
                return file.json;
            }
        }
        panic!("{} has no recipe {id}", job.path())
    }

    #[test]
    fn the_thirteen_tables_hold_135_recipes() {
        assert_eq!(JOBS.len(), 13);
        assert_eq!(total(), 135);
        assert_eq!(files().len(), 135);
    }

    #[test]
    fn the_alchemist_table_has_1_file() {
        assert_eq!(table(Job::Alchemist).recipes.len(), 1);
    }

    #[test]
    fn the_baker_table_has_25_files() {
        // 25 `CustomRecipeBuilder.create` calls in `DefaultBakerCraftingProvider`
        // (`:48-261`), and 25 files in the folder.
        assert_eq!(table(Job::Baker).recipes.len(), 25);
    }

    #[test]
    fn the_blacksmith_table_has_15_files() {
        // 4 plate + 9 netherite + 2 hammers; the sixteenth blacksmith file is the
        // iron sifter mesh, which `generation::workers` writes.
        assert_eq!(table(Job::Blacksmith).recipes.len(), 15);
    }

    #[test]
    fn the_chef_table_has_15_files() {
        assert_eq!(table(Job::Chef).recipes.len(), 15);
    }

    #[test]
    fn the_concrete_mixer_table_has_32_files() {
        // `for (DyeColor color : DyeColor.values())` × 2 recipes
        // (`DefaultConcreteMixerCraftingProvider.java:59-72`).
        assert_eq!(table(Job::ConcreteMixer).recipes.len(), 32);
    }

    #[test]
    fn the_crusher_table_has_14_files() {
        assert_eq!(table(Job::Crusher).recipes.len(), 14);
    }

    #[test]
    fn the_dyer_table_has_3_files() {
        assert_eq!(table(Job::Dyer).recipes.len(), 3);
    }

    #[test]
    fn the_enchanter_table_has_9_files() {
        // 5 tomes (one per building level) + 4 scrolls.
        assert_eq!(table(Job::Enchanter).recipes.len(), 9);
    }

    #[test]
    fn the_farmer_table_has_2_files() {
        assert_eq!(table(Job::Farmer).recipes.len(), 2);
    }

    #[test]
    fn the_fletcher_table_has_2_files() {
        // Its third shipped file is the string sifter mesh, written elsewhere.
        assert_eq!(table(Job::Fletcher).recipes.len(), 2);
    }

    #[test]
    fn the_lumberjack_table_has_1_file() {
        // The other two shipped lumberjack files are hand-written
        // (`data/minecolonies/crafterrecipes/lumberjack/strip_logs.json`,
        // `strip_stems.json`): Java's provider writes neither.
        assert_eq!(table(Job::Lumberjack).recipes.len(), 1);
    }

    #[test]
    fn the_mechanic_table_has_11_files() {
        // 5 by hand + 6 deoxidising; the twelfth mechanic file is the diamond mesh.
        assert_eq!(table(Job::Mechanic).recipes.len(), 11);
    }

    #[test]
    fn the_stonemason_table_has_5_files() {
        // Its sixth shipped file is the flint mesh.
        assert_eq!(table(Job::StoneMason).recipes.len(), 5);
    }

    #[test]
    fn the_135_files_are_the_shipped_ones() {
        // The strongest claim this module makes: the tables are the JSON the
        // 1.20.1 datagen run wrote, field for field.
        let mut problems: Vec<String> = Vec::new();
        let mut checked = 0;
        for file in files() {
            match shipped(&file.path) {
                None => problems.push(format!("{}: shipped nowhere", file.path)),
                Some(expected) => {
                    if expected != file.json {
                        problems.push(format!("{}: differs", file.path));
                    }
                }
            }
            checked += 1;
        }
        assert!(problems.is_empty(), "{problems:#?}");
        assert_eq!(checked, 135);
    }

    #[test]
    fn the_shipped_folders_are_the_thirteen_tables_plus_the_three_written_elsewhere() {
        // `data/minecolonies/crafterrecipes/` has 15 folders: the thirteen here,
        // and sifter + netherworker, which `generation::workers` owns.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/minecolonies/crafterrecipes");
        let mut shipped: Vec<String> = Vec::new();
        match std::fs::read_dir(&root) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        shipped.push(name.to_owned());
                    }
                }
            }
            Err(error) => panic!("{}: {error}", root.display()),
        }
        shipped.sort();
        let mut expected: Vec<String> = JOBS
            .iter()
            .map(|table| table.job.path().to_owned())
            .collect();
        expected.push("netherworker".to_owned());
        expected.push("sifter".to_owned());
        expected.sort();
        assert_eq!(shipped, expected);
    }

    #[test]
    fn every_file_this_module_writes_is_new() {
        // `generation::workers` writes 26 of the 161; the two sets must not overlap,
        // or `every_written_path_is_unique` fails the day both are wired into the
        // pack.
        let sibling: Vec<String> = [
            workers::sifter_recipes(),
            workers::mesh_recipes(),
            workers::nether_worker_recipes(),
        ]
        .concat()
        .into_iter()
        .map(|file| file.path)
        .collect();
        assert_eq!(sibling.len(), 26);
        for file in files() {
            assert!(
                !sibling.contains(&file.path),
                "{} is written twice",
                file.path
            );
        }
    }

    #[test]
    fn every_path_is_unique_here() {
        let mut paths: Vec<String> = files().into_iter().map(|file| file.path).collect();
        let before = paths.len();
        paths.sort();
        paths.dedup();
        assert_eq!(before, paths.len(), "a path is written twice");
    }

    #[test]
    fn every_recipe_names_an_output_and_the_three_shapes_are_the_shipped_ones() {
        // **My first version of this test said "exactly one, never both" and the
        // build was right to refuse it.** Java rejects a recipe only when it names
        // *no* output at all: `!has(RECIPE_RESULT_PROP) && !has(RECIPE_LOOTTABLE_PROP)
        // && (no alternate-output || empty)` (`CustomRecipe.java:543-545`). The two
        // properties are written by two independent setters that never clear each
        // other (`CustomRecipeProvider.java:98-108` for `result`, `:110-115` for
        // `loot-table`) and are read back independently (`CustomRecipe.java:278-290`).
        //
        // And the craft spends both in one go: `RecipeStorage.insertCraftedItems`
        // is called with the primary output (`api/crafting/RecipeStorage.java:762`),
        // adds it (`:783`) *then* rolls the loot table into the same list (`:797`,
        // `:804`). That is what the eleven recipes below do — the bread gives its
        // dough and gives the empty bottle back, the crusher drops gravel beside its
        // sand.
        let mut result_only = 0;
        let mut loot_only: Vec<String> = Vec::new();
        let mut both: Vec<String> = Vec::new();
        for file in files() {
            let result = file.json.get("result").is_some();
            let loot = file.json.get("loot-table").is_some();
            match (result, loot) {
                (true, false) => result_only += 1,
                (false, true) => loot_only.push(file.path.clone()),
                (true, true) => both.push(file.path.clone()),
                (false, false) => panic!("{}: no output at all", file.path),
            }
        }
        // The counts are measured on the 135 files and they sum back to it: the four
        // sifter meshes that also live in these folders (`blacksmith/`,
        // `fletcher/`, `mechanic/`, `stonemason/`) are written by
        // `generation::workers`, not here, and the two lumberjack templates are
        // hand-written — none of the six is in `files()`.
        assert_eq!(result_only, 119);
        // The five table-only files are the enchanter's tomes: what a tome yields is
        // what `recipes/enchanter{1..5}` rolls, nothing fixed.
        assert_eq!(loot_only.len(), 5, "{loot_only:#?}");
        for path in &loot_only {
            assert!(
                path.starts_with("minecolonies/crafterrecipes/enchanter/tome"),
                "{path}"
            );
        }
        // The eleven that carry both, named so a twelfth cannot slip in unnoticed.
        both.sort();
        let expected: Vec<String> = [
            "baker/bread_dough3",
            "baker/cake_batter",
            "baker/flatbread",
            "baker/lembas_scone",
            "baker/milky_bread",
            "baker/scake_batter",
            "baker/smilky_bread",
            "baker/sugary_bread",
            "crusher/sand1",
            "crusher/sand2",
            "farmer/mud",
        ]
        .into_iter()
        .map(|id| format!("minecolonies/crafterrecipes/{id}.json"))
        .collect();
        assert_eq!(both, expected);
    }

    #[test]
    fn only_the_baker_smelts_and_only_six_times() {
        // The six `intermediate(Blocks.FURNACE)` calls
        // (`DefaultBakerCraftingProvider.java:72, 130, 146, 175, 222, 229`).
        let mut furnaces = 0;
        for file in files() {
            if file.json["intermediate"] == s("minecraft:furnace") {
                furnaces += 1;
                assert!(file.path.starts_with("minecolonies/crafterrecipes/baker/"));
                assert_eq!(file.json["crafter"], s("baker_smelting"));
            }
        }
        assert_eq!(furnaces, 6);
    }

    #[test]
    fn every_crafter_is_the_job_and_one_of_the_three_modules() {
        for table in JOBS {
            let own = format!("{}_", table.job.path());
            for recipe in table.recipes {
                let crafter = json_of(table.job, recipe.id)["crafter"].clone();
                let crafter = match crafter.as_str() {
                    Some(name) => name.to_owned(),
                    None => panic!("{}: crafter is not a string", table.job.path()),
                };
                assert!(crafter.starts_with(&own), "{crafter} vs {own}");
                let module = &crafter[own.len()..];
                assert!(
                    ["crafting", "custom", "smelting"].contains(&module),
                    "{crafter}"
                );
            }
        }
    }

    #[test]
    fn the_tool_is_stated_by_eight_recipes() {
        // Six mechanic deoxidising recipes (an axe, `:93`), the farmer's carved
        // pumpkin (shears, `:44`) and the forester's bamboo (`:44`).
        let mut tools: Vec<(String, String)> = Vec::new();
        for file in files() {
            if let Some(tool) = file.json.get("tool").and_then(|tool| tool.as_str()) {
                tools.push((file.path.clone(), tool.to_owned()));
            }
        }
        assert_eq!(tools.len(), 8, "{tools:#?}");
        let axes = tools
            .iter()
            .filter(|(_, tool)| tool.as_str() == "minecolonies:axe")
            .count();
        let shears = tools
            .iter()
            .filter(|(_, tool)| tool.as_str() == "minecolonies:shears")
            .count();
        assert_eq!((axes, shears), (7, 1), "{tools:#?}");
        for (path, _) in &tools {
            assert!(
                path.contains("/mechanic/")
                    || path.contains("/farmer/")
                    || path.contains("/lumberjack/"),
                "{path} states a tool"
            );
        }
    }

    #[test]
    fn six_crusher_recipes_are_withdrawn_by_the_gilded_hammer() {
        // `noGildedHammer` (`DefaultCrusherCraftingProvider.java:40`) is applied to
        // bonemeal1, gravel1, sand1, clay1, cobble and tuff.
        let mut withdrawn: Vec<String> = Vec::new();
        for file in files() {
            if file.json.get("not-research-id").is_some() {
                withdrawn.push(file.path.clone());
            }
        }
        assert_eq!(withdrawn.len(), 6, "{withdrawn:#?}");
        for path in &withdrawn {
            assert_eq!(
                shipped(path).map(|json| json["not-research-id"].clone()),
                Some(s("minecolonies:effects/crushing11unlock")),
                "{path}"
            );
        }
    }

    #[test]
    fn the_two_deepslate_recipes_need_two_researches() {
        // `withTheDepths` then `withGildedHammer` (`:59-62`), so `research-id` is an
        // array in that order (`CustomRecipeProvider.java:155-164`).
        for id in ["cobble2", "tuff2"] {
            let json = json_of(Job::Crusher, id);
            assert_eq!(
                json["research-id"],
                crate::generation::json::arr(vec![
                    s("minecolonies:effects/knowledgeofthedepthsunlock"),
                    s("minecolonies:effects/crushing11unlock"),
                ]),
                "{id}"
            );
        }
        for id in ["cobble", "tuff"] {
            let json = json_of(Job::Crusher, id);
            assert_eq!(
                json["research-id"],
                s("minecolonies:effects/knowledgeofthedepthsunlock"),
                "{id}: one research is a string"
            );
        }
    }

    #[test]
    fn the_five_tomes_exist_at_one_level_each() {
        for level in 1..=5u32 {
            let json = json_of(Job::Enchanter, &format!("tome{level}"));
            assert_eq!(json["min-building-level"], i(level as i64));
            assert_eq!(json["max-building-level"], i(level as i64));
            assert_eq!(json["inputs"][0]["matchType"], s("ignore"));
            assert_eq!(json["additional-output"][0]["item"], s("minecraft:enchanted_book"));
            assert_eq!(
                json["loot-table"],
                s(&format!("minecolonies:recipes/enchanter{level}"))
            );
        }
    }

    #[test]
    fn every_loot_table_named_here_is_shipped() {
        // A recipe that rolls a table nobody writes produces nothing, silently.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/minecolonies/loot_table");
        let mut named = 0;
        for file in files() {
            let Some(table) = file.json.get("loot-table").and_then(|id| id.as_str()) else {
                continue;
            };
            let path = table
                .strip_prefix("minecolonies:")
                .unwrap_or_else(|| panic!("{}: {table}", file.path));
            let full = root.join(format!("{path}.json"));
            assert!(full.exists(), "{}: {table} is not shipped", file.path);
            named += 1;
        }
        // baker 8, chef 0, crusher 2, enchanter 5, farmer 1
        assert_eq!(named, 16);
    }

    #[test]
    fn every_research_id_is_an_effects_unlock() {
        // The ten constants this module cites are all `effects/…`
        // (`ResearchConstants.java:146-186`).
        for file in files() {
            for field in ["research-id", "not-research-id"] {
                let Some(value) = file.json.get(field) else {
                    continue;
                };
                let ids: Vec<&str> = match value.as_str() {
                    Some(id) => vec![id],
                    None => match value.as_array() {
                        Some(items) => items.iter().filter_map(|item| item.as_str()).collect(),
                        None => panic!("{}: {field} is not a string or an array", file.path),
                    },
                };
                for id in ids {
                    assert!(
                        id.starts_with("minecolonies:effects/"),
                        "{}: {id}",
                        file.path
                    );
                }
            }
        }
    }

    #[test]
    fn every_item_id_is_namespaced() {
        for file in files() {
            let mut ids: Vec<&str> = Vec::new();
            for input in file.json["inputs"].as_array().into_iter().flatten() {
                if let Some(item) = input.get("item").and_then(|item| item.as_str()) {
                    ids.push(item);
                }
            }
            if let Some(result) = file.json.get("result").and_then(|result| result.as_str()) {
                ids.push(result);
            }
            for extra in file.json["additional-output"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if let Some(item) = extra.get("item").and_then(|item| item.as_str()) {
                    ids.push(item);
                }
            }
            assert!(!ids.is_empty(), "{}", file.path);
            for id in ids {
                let (namespace, path) = match id.split_once(':') {
                    Some(parts) => parts,
                    None => panic!("{}: {id} has no namespace", file.path),
                };
                assert!(!namespace.is_empty() && !path.is_empty(), "{}: {id}", file.path);
            }
        }
    }

    #[test]
    fn every_level_gate_is_between_one_and_five() {
        // A hut goes from 1 to 5 (`BuildingConstants`), so a gate outside that range
        // is a recipe nobody can ever see.
        for file in files() {
            for field in ["min-building-level", "max-building-level"] {
                if let Some(level) = file.json.get(field).and_then(|level| level.as_i64()) {
                    assert!(
                        (1..=5).contains(&level),
                        "{}: {field} is {level}",
                        file.path
                    );
                }
            }
        }
    }

    #[test]
    fn no_recipe_carries_a_field_java_never_writes() {
        // The closed list of `CustomRecipe` properties that matter to a
        // `type: recipe` file, plus the two `NbtTagConstants` props.
        let allowed = [
            "type",
            "crafter",
            "inputs",
            "result",
            "count",
            "loot-table",
            "tool",
            "intermediate",
            "research-id",
            "not-research-id",
            "min-building-level",
            "max-building-level",
            "additional-output",
            "show-tooltip",
        ];
        for file in files() {
            let object = match file.json.as_object() {
                Some(object) => object,
                None => panic!("{}: not an object", file.path),
            };
            for key in object.keys() {
                assert!(allowed.contains(&key.as_str()), "{}: {key}", file.path);
            }
        }
        // `alternate-output` and `must-exist` exist in the builder but no provider of
        // the 135 calls them.
        assert!(!allowed.contains(&"alternate-output"));
        assert!(!allowed.contains(&"must-exist"));
    }

    #[test]
    fn a_count_is_written_exactly_when_it_is_not_one() {
        for file in files() {
            for input in file.json["inputs"].as_array().into_iter().flatten() {
                if let Some(count) = input.get("count").and_then(|count| count.as_i64()) {
                    assert_ne!(count, 1, "{}: a count of one is not written", file.path);
                }
            }
        }
        // ... and the recipes that do carry one carry the right one.
        assert_eq!(json_of(Job::Mechanic, "rails")["inputs"][0]["count"], i(5));
        assert_eq!(json_of(Job::Mechanic, "rails")["count"], i(16));
        assert_eq!(json_of(Job::Baker, "cake_batter")["inputs"][1]["count"], i(3));
    }

    #[test]
    fn the_flatbread_spends_two_durum_and_not_one_stack_of_two() {
        // `List.of(new ItemStorage(...), new ItemStorage(...))`
        // (`DefaultBakerCraftingProvider.java:209-212`): two input objects, so a
        // player who brings one durum stack of two still satisfies it, but the file
        // says two entries.
        let json = json_of(Job::Baker, "flatbread");
        let inputs = match json["inputs"].as_array() {
            Some(inputs) => inputs,
            None => panic!("inputs is not an array"),
        };
        assert_eq!(inputs.len(), 3);
        assert_eq!(inputs[0]["item"], s("minecolonies:durum"));
        assert_eq!(inputs[1]["item"], s("minecolonies:durum"));
        assert!(inputs[0].get("count").is_none());
        assert!(inputs[1].get("count").is_none());
    }

    #[test]
    fn the_concrete_mixer_covers_the_sixteen_colours_in_both_forms() {
        // `DyeColor.values()` order (`DefaultConcreteMixerCraftingProvider.java:59`);
        // the first colour is white and the last black.
        let colours = [
            "white",
            "orange",
            "magenta",
            "light_blue",
            "yellow",
            "lime",
            "pink",
            "gray",
            "light_gray",
            "cyan",
            "purple",
            "blue",
            "brown",
            "green",
            "red",
            "black",
        ];
        let mut produced: Vec<String> = Vec::new();
        for file in files() {
            if let Some(rest) = file.path.strip_prefix("minecolonies/crafterrecipes/concretemixer/")
            {
                produced.push(rest.trim_end_matches(".json").to_owned());
            }
        }
        assert_eq!(produced.len(), 32);
        for colour in colours {
            assert!(
                produced.contains(&format!("{colour}_concrete")),
                "{colour}_concrete"
            );
            assert!(
                produced.contains(&format!("{colour}_concrete_powder")),
                "{colour}_concrete_powder"
            );
        }
        // The powder recipe is the one with three inputs and a count of 8.
        let powder = json_of(Job::ConcreteMixer, "black_concrete_powder");
        assert_eq!(powder["count"], i(8));
        assert_eq!(powder["inputs"].as_array().map(Vec::len), Some(3));
        // The block recipe hardens the powder and has no level gate.
        let block = json_of(Job::ConcreteMixer, "black_concrete");
        assert_eq!(
            block["inputs"][0]["item"],
            s("minecraft:black_concrete_powder")
        );
        assert!(block.get("min-building-level").is_none());
    }

    #[test]
    fn every_chef_dish_is_a_level_four_recipe_with_a_tooltip() {
        // `.showTooltip(true).minBuildingLevel(4)` on all fifteen
        // (`DefaultChefCraftingProvider.java:42-238`).
        for recipe in table(Job::Chef).recipes {
            let json = json_of(Job::Chef, recipe.id);
            assert_eq!(json["min-building-level"], i(4), "{}", recipe.id);
            assert_eq!(json["show-tooltip"], Json::Bool(true), "{}", recipe.id);
            assert!(json.get("max-building-level").is_none(), "{}", recipe.id);
            assert!(json.get("research-id").is_none(), "{}", recipe.id);
        }
    }

    #[test]
    fn the_netherite_recipes_give_the_template_back() {
        // `secondaryOutputs(Collections.singletonList(smithing_template))`
        // (`DefaultBlacksmithCraftingProvider.java:106`), nine times.
        let mut netherite = 0;
        for file in files() {
            if file.path.contains("/netherite_") {
                assert_eq!(
                    file.json["additional-output"][0]["item"],
                    s("minecraft:netherite_upgrade_smithing_template"),
                    "{}",
                    file.path
                );
                assert_eq!(file.json["min-building-level"], i(4));
                netherite += 1;
            }
        }
        assert_eq!(netherite, 9);
    }

    #[test]
    fn the_plate_armour_counts_are_the_armours_own() {
        // helmet 4 iron/1 coal, chest 7/3, legs 6/4, boots 3/1
        // (`DefaultBlacksmithCraftingProvider.java:44-47`), and one leather each.
        for (piece, iron, coal) in [
            ("helmet", 4, 1),
            ("chest", 7, 3),
            ("legs", 6, 4),
            ("boots", 3, 1),
        ] {
            let json = json_of(Job::Blacksmith, &format!("plate_armor_{piece}"));
            assert_eq!(json["inputs"][0]["count"], i(iron), "{piece}");
            assert_eq!(json["inputs"][1]["item"], s("minecraft:leather"), "{piece}");
            if coal == 1 {
                assert!(json["inputs"][2].get("count").is_none(), "{piece}: 1 is not written");
            } else {
                assert_eq!(json["inputs"][2]["count"], i(coal), "{piece}");
            }
            assert_eq!(json["min-building-level"], i(4), "{piece}");
            assert_eq!(
                json["research-id"],
                s("minecolonies:effects/platearmorunlock"),
                "{piece}"
            );
        }
    }

    #[test]
    fn the_dyer_gates_only_two_of_its_three_recipes() {
        // `red_sand` has no gate; `black_dye` is level 2 and `dark_prismarine` 3
        // (`DefaultDyerCraftingProvider.java:39-56`).
        assert!(json_of(Job::Dyer, "red_sand").get("min-building-level").is_none());
        assert_eq!(json_of(Job::Dyer, "black_dye")["min-building-level"], i(2));
        assert_eq!(
            json_of(Job::Dyer, "dark_prismarine")["min-building-level"],
            i(3)
        );
    }

    #[test]
    fn the_farmer_carves_with_shears_and_gives_the_bottle_back() {
        assert_eq!(
            json_of(Job::Farmer, "carved_pumpkin")["tool"],
            s("minecolonies:shears")
        );
        assert_eq!(
            json_of(Job::Farmer, "mud")["loot-table"],
            s("minecolonies:recipes/large_bottle")
        );
    }

    #[test]
    fn the_fletcher_trades_three_gravel_for_a_flint_and_one_wool_for_four_string() {
        assert_eq!(json_of(Job::Fletcher, "flint")["inputs"][0]["count"], i(3));
        assert_eq!(json_of(Job::Fletcher, "string")["count"], i(4));
    }

    #[test]
    fn the_only_custom_tabs_are_the_forester_the_crusher_the_enchanter_and_the_mixer() {
        // `MODULE_CUSTOM` callers among the 135 (`BuildingConstants.java:103`).
        let mut custom: Vec<String> = Vec::new();
        for file in files() {
            if let Some(crafter) = file.json["crafter"].as_str() {
                if crafter.ends_with("_custom") {
                    custom.push(crafter.to_owned());
                }
            }
        }
        custom.sort();
        custom.dedup();
        assert_eq!(
            custom,
            vec![
                "concretemixer_custom".to_owned(),
                "crusher_custom".to_owned(),
                "enchanter_custom".to_owned(),
                "lumberjack_custom".to_owned(),
            ]
        );
    }

    #[test]
    fn a_table_is_found_by_its_job_and_nowhere_else() {
        assert_eq!(table(Job::Baker).source, "DefaultBakerCraftingProvider.java:44-262");
        assert!(JOBS.iter().all(|table| table.job.path() != "fisherman"));
        assert!(JOBS.iter().all(|table| table.job.path() != "netherworker"));
        assert!(JOBS.iter().all(|table| table.job.path() != "sifter"));
    }

    #[test]
    fn files_is_deterministic() {
        // Two runs, same bytes: the tables are constants and the emit walks them
        // once, so nothing here can depend on a hash order.
        let first = files();
        let second = files();
        assert_eq!(first.len(), second.len());
        for (a, b) in first.iter().zip(second.iter()) {
            assert_eq!(a.path, b.path);
            assert_eq!(a.json, b.json);
        }
    }
}
