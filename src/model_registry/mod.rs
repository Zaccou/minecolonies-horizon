//! The registry of citizen model types: 42 rows, one lookup, and the state that
//! picks a model and a texture out of them.
//!
//! **One sentence.** A citizen carries a model id; this module says which row that
//! id names, which of the row's two models a frame bakes, and which PNG it binds —
//! without a GPU, a game or a file.
//!
//! | File | Answers |
//! | --- | --- |
//! | [`registry`] | what the loader puts in, what a lookup takes out, and the seven ways it can refuse |
//! | [`choice`] | which of the two models and which texture branch a frame gets, from the entity's state |
//! | [`texture`] | the icon folder, the rebuild cache, the four suffixes, and the eight style folders the mod ships |
//!
//! The chain is short, and every link is Java's:
//!
//! ```text
//! job / home level / age         "female or male"          the PNG
//!   citizen_handlers::job  -->  choice::choose  -->  texture::wear
//!      writes MODEL_ID            row + layer            primary + fallback
//! ```
//!
//! **Measured, not remembered.** 42 rows registered from 43 id constants (two of
//! them spell `knight`), and **83** `bakeLayer` calls — 82 of the mod's own
//! `ModelLayerLocation`s plus one vanilla player layer, because `custom` passes
//! `null` as its female model. The loader replaces nothing. The eight style folders
//! hold **3 446** body PNGs, **424** to a complete style, and four of them are short
//! (5 gaps, 48 files); every folder also ships 6 to 16 PNGs no model type can ask
//! for.
//!
//! # Three premises of the brief, checked against the source
//!
//! 1. **"les classes qui enregistrent un modèle par type" — true, and the loading
//!    is not a stage.** `ModModelTypeInitializer.init` (`:19-148`) is 42
//!    `new SimpleModelType` + `register` pairs, and it is called from
//!    **`RenderBipedCitizen`'s constructor** (`:43`), so the registry exists from
//!    the moment a citizen renderer is built and not before. It also only exists on
//!    a client: `CommonMinecoloniesAPIImpl.getModelTypeRegistry()` answers `null`
//!    (`:165-168`), and that is the impl a dedicated server installs
//!    (`MineColonies.java:172`). [`registry::for_side`] says both.
//! 2. **"resolvent un nom de modèle vers un fichier" — a PNG, not a model file.** The
//!    mod ships `assets/minecolonies/models/block/` (90 files) and `models/item/`
//!    (170) and **no `models/entity/` at all**: its 94 citizen models are Java
//!    classes built from `LayerDefinition`s, which Horizon registers as layer
//!    definitions and bakes (`hooks/register_layer_definitions.rs:1-30`). So a name
//!    resolves to a **texture**, with a second candidate beside it, and to a
//!    **layer id** the renderer bakes — never to a JSON.
//! 3. **"choisissent le modèle d'une entité selon son état (âge, profession,
//!    tenue)" — only the third of those reaches the renderer.** Age and profession
//!    are decided one handler earlier, by `CitizenJobHandler.setModelDependingOnJob`
//!    (`:48-90`), already ported in [`crate::citizen_handlers::job`]: a child is
//!    `child`, an unemployed citizen wears its **residence level** (3 `citizen`, 4
//!    `noble`, 5 `aristocrat`, else `settler`), a worker wears its job's model. What
//!    is left at render time is one ternary, **female or male** (`RenderBipedCitizen.java:83`).
//!    And "tenue" is not a model either: the outfit is the **texture folder**, the
//!    colony's `textureStyle` (default `default`, `Colony.java:334`) written into
//!    `DATA_STYLE` (`CitizenData.java:571`). A settler in a medieval colony and a
//!    settler in a modern one differ by one path segment, not by a mesh.
//!
//! **What this tranche is not.** It is not the 94 models: `MaleFarmerModel`,
//! `FemaleChildModel` and the 82 others are the next agent's work (their parts,
//! their 17 marks, and the 82 `LayerDefinition`s a bake needs). It is not the
//! raiders: the nine in `core/client/model/raiders` have their own layers, their own
//! texture index and their own renderers. And it is not the wiring: `impl Hooks for Mod`
//! lives in `src/lib.rs`, which this module does not touch — `MANQUANT.md` §2 says
//! why no frame can read the state this module takes as input.
//!
//! **What this module never does**: it opens no file, calls no host method, and draws
//! nothing. A test greps these four files for the filesystem, the network and the
//! host, and fails if one appears — which is what lets the 57 tests here run with no
//! game, no wasm and no prepared resources.

pub mod choice;
pub mod registry;
pub mod texture;

pub use choice::{Chosen, CUSTOM_PATH, Look, Source, Viewer, choose, custom_skin};
pub use registry::{
    LAYER_SEPARATOR, Load, Refusal, Registration, Registry, Report, Side, for_side, full_layer_id,
    load,
};
pub use texture::{
    Cache, FILES_PER_COMPLETE_STYLE, GAPS, Gap, ICON_FOLDER, STYLES, SUFFIXES, Style, TEXTURE_IDS,
    Worn, computes_texture, expected_files, gaps_of, icon, icon_style, style, style_is_shipped,
    touches_texture, wear,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::models::{JOB_MODELS, MODEL_TYPES, model_by_path};

    /// The four sources of this module, read from the repository at compile time.
    ///
    /// A rule that called the host could not be tested without a game; a rule that
    /// opened a file could not be tested at all on a machine the resources were not
    /// copied to. Neither is allowed here, and this is the test that says so.
    const SOURCES: [(&str, &str); 4] = [
        ("mod.rs", include_str!("mod.rs")),
        ("registry.rs", include_str!("registry.rs")),
        ("choice.rs", include_str!("choice.rs")),
        ("texture.rs", include_str!("texture.rs")),
    ];

    #[test]
    fn nothing_in_this_module_opens_a_file_or_calls_a_host() {
        // Skip this test's own body: it mentions the strings it forbids.
        let forbidden = [
            ["std::", "fs"].concat(),
            ["std::", "net"].concat(),
            ["std::", "process"].concat(),
            ["mod_api::", "Host"].concat(),
        ];
        for (name, source) in SOURCES {
            let rules = source.split("fn nothing_in_this_module_opens_a_file").next().unwrap_or("");
            for needle in &forbidden {
                assert!(
                    !rules.contains(needle.as_str()),
                    "{name} uses {needle}, so its rules need the game to run"
                );
            }
        }
    }

    #[test]
    fn the_counts_of_the_doc_are_the_counts_of_the_code() {
        // 42 / 43 / 83 / 8 / 424 / 3 446: each number in the module doc is one of
        // these assertions, so the prose cannot drift away from the data.
        let load = load();
        assert_eq!(load.registry.len(), 42);
        assert_eq!(load.report.replaced, 0);
        assert_eq!(STYLES.len(), 8);
        assert_eq!(expected_files(), FILES_PER_COMPLETE_STYLE);
        assert_eq!(FILES_PER_COMPLETE_STYLE, 424);
        let total: u32 = STYLES.iter().map(|row| u32::from(row.files)).sum();
        assert_eq!(total, 3446);
        // 83 bakes: both halves of 41 rows plus `custom`'s male one.
        let mut bakes = 0;
        for row in MODEL_TYPES {
            bakes += 1;
            if row.female_layer.is_some() {
                bakes += 1;
            }
        }
        assert_eq!(bakes, 83);
        assert_eq!(GAPS.len(), 5);
    }

    #[test]
    fn the_registry_holds_every_model_the_job_table_names() {
        // The join between `render::models::JOB_MODELS` and this registry: a job that
        // names a model nobody registered would draw a citizen with no mesh.
        let reg = load().registry;
        assert_eq!(JOB_MODELS.len(), 46);
        for row in JOB_MODELS {
            let id = format!("minecolonies:{}", row.model);
            assert!(
                reg.get(&id).is_ok(),
                "{} names {}, which the registry does not hold",
                row.job,
                row.model
            );
            assert!(model_by_path(row.model).is_some());
        }
    }

    #[test]
    fn every_one_of_the_fifty_jobs_chooses_a_model_that_can_be_baked() {
        // End to end through the port's own chain: the job handler writes an id, the
        // registry resolves it, `choice` picks a layer and `texture` a path.
        let reg = load().registry;
        for job in crate::jobs::Job::ALL {
            let id = crate::citizen_handlers::job::job_model(*job);
            for female in [false, true] {
                let look = Look::wearing(id, female);
                let chosen = choose(&reg, &look)
                    .unwrap_or_else(|err| panic!("{} ({female}): {}", job.path(), err.reason()));
                let path = reg
                    .layer_id(id, female)
                    .unwrap_or_else(|err| panic!("{} ({female}): {}", job.path(), err.reason()));
                assert!(path.starts_with("minecolonies:"), "{}", path);
                let row = reg.get(id).expect("resolved above");
                assert_eq!(chosen.model, row);
                let worn = wear(&chosen, &look, 0, SUFFIXES[0], "default")
                    .unwrap_or_else(|err| panic!("{} ({female}): {}", job.path(), err.reason()));
                match worn {
                    Worn::File { primary, .. } => {
                        assert!(primary.starts_with("textures/entity/citizen/default/"), "{primary}");
                        assert!(primary.ends_with(".png"), "{primary}");
                    }
                    Worn::Skin { uuid } => panic!("no job wears a skin: {uuid}"),
                }
            }
        }
    }

    #[test]
    fn the_four_branches_of_the_job_handler_all_reach_a_model() {
        // `CitizenJobHandler:48-90`: the child branch, the job branch, and the three
        // residence levels plus the fallback.
        let reg = load().registry;
        let ids = [
            crate::citizen_handlers::job::model(true, None, None),
            crate::citizen_handlers::job::model(false, Some(crate::jobs::Job::Farmer), Some(5)),
            crate::citizen_handlers::job::model(false, None, Some(3)),
            crate::citizen_handlers::job::model(false, None, Some(4)),
            crate::citizen_handlers::job::model(false, None, Some(5)),
            crate::citizen_handlers::job::model(false, None, None),
        ];
        for id in ids {
            let chosen = choose(&reg, &Look::wearing(id, false))
                .unwrap_or_else(|err| panic!("{id}: {}", err.reason()));
            assert!(chosen.layer.starts_with("minecolonies:"));
        }
    }

    #[test]
    fn a_skin_never_reaches_the_layer_of_the_row_it_replaces() {
        // `RenderBipedCitizen:90-93`: the custom branch swaps the model **after** the
        // sex was read, so a skinned visitor of any job bakes the player layer.
        let reg = load().registry;
        let look = Look::visiting("minecolonies:farmer", true, Some("0e4a1a0c"));
        let chosen = choose(&reg, &look).expect("a row");
        assert_eq!(chosen.layer, "minecraft:player#main");
        assert_eq!(chosen.model.path, CUSTOM_PATH);
        assert_eq!(chosen.source, Source::Skin);
        assert_eq!(
            wear(&chosen, &look, 0, SUFFIXES[0], "default"),
            Ok(Worn::Skin {
                uuid: "0e4a1a0c".to_owned()
            })
        );
    }
}
