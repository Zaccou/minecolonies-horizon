//! The model-type registry: what the client puts in, and what a lookup takes out.
//!
//! Java reference: `api/client/render/modeltype/registry/IModelTypeRegistry.java`
//! (39 lines, two methods), `core/client/render/modeltype/registry/
//! ModelTypeRegistry.java` (30 lines, one `ConcurrentHashMap`), `apiimp/
//! initializer/ModModelTypeInitializer.java` (148 lines, the 42 rows),
//! `api/MinecoloniesAPIProxy.java:127-130`, and `core/MineColonies.java:171-172`,
//! which picks the API impl a side gets.
//!
//! **A registry is four lines of Java and three rules worth keeping.** `register`
//! is `modelMap.put(type.getName(), type)` (`ModelTypeRegistry.java:20-23`) —
//! **silently replacing** an id already there, with no log and no refusal.
//! `getModelType` is `modelMap.get(name)` (`:26-29`), so a missing id is `null`
//! and the two callers that do not check it die on it (`RenderBipedCitizen:83`,
//! `WindowColonyMap:611`, measured below). And the registry only exists on a
//! **client**: `CommonMinecoloniesAPIImpl.getModelTypeRegistry()` returns `null`
//! (`:165-168`), which is the impl a dedicated server installs
//! (`MineColonies.java:172`).
//!
//! **The `put` is silent, so the port says what happened.** [`Registry::register`]
//! returns a [`Registration`] rather than `()`, and [`load`] returns a [`Report`]
//! that counts the replacements. Java cannot tell you whether a third-party mod
//! took the settler's id; this can.
//!
//! **The lookup is a `ResourceLocation`, not a path.** `getModelType` compares the
//! whole id, and the id it compares against was built with a namespace
//! (`ModModelTypes.java:8-50`: `new ResourceLocation(Constants.MOD_ID, "settler")`).
//! A bare `settler` is **not** that id — `new ResourceLocation("settler")` is
//! `minecraft:settler` (the SDK's `Identifier::parse` does the same,
//! `horizon-core/src/identifier.rs:56-67`) — so [`Registry::get`] refuses it by
//! naming the namespace it got, instead of falling through to a miss that reads
//! like a typo in the mod.
//!
//! **What this file does not do**: it does not register a layer with the game. A
//! row's `male_layer`/`female_layer` are NeoForge `ModelLayerLocation`s, and the
//! id `ClientHost::bake_layer` wants is `<model>#<layer>`
//! (`crates/horizon-mod-vocab/src/hooks/register_layer_definitions.rs:6-9`,
//! `src/host/draw.rs:23`). [`Registry::layer_id`] joins the two halves, and
//! [`LAYER_SEPARATOR`] is that grammar's character.

use crate::render::models::{MODEL_TYPES, ModelType, NAMESPACE};
use mod_api::Identifier;
use std::collections::BTreeMap;

/// `ModelLayerLocation`'s two halves, separated as Horizon names a baked layer:
/// `mymod:golem#main` (`hooks/register_layer_definitions.rs:6-9`, one string, and
/// `ClientHost::bake_layer` takes it as is, `src/host/draw.rs:23`).
pub const LAYER_SEPARATOR: char = '#';

/// The side a registry is asked on. `MineColonies.java:171-172` installs
/// `ClientMinecoloniesAPIImpl` on the client and `CommonMinecoloniesAPIImpl`
/// everywhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two sides, and Java gives them different API impls
pub enum Side {
    /// `Dist.CLIENT`: the impl that owns a `ModelTypeRegistry`
    /// (`ClientMinecoloniesAPIImpl.java:9`).
    Client,
    /// `Dist.DEDICATED_SERVER`: the impl whose `getModelTypeRegistry` answers
    /// `null` (`CommonMinecoloniesAPIImpl.java:165-168`).
    Server,
}

/// What a registry lookup, a registration or a layer id can refuse.
///
/// **Not the same type as [`crate::render::models::Refusal`]**, which refuses a
/// *texture* (no texture count, the custom female, an unknown path). This one
/// refuses an **id** or a **side**, and wraps the other when a texture is what
/// failed.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: five closed reasons, one of them a wrap
pub enum Refusal {
    /// The text is not a `ResourceLocation` at all: `new ResourceLocation(text)`
    /// would have thrown (`CitizenColonyHandler.java:151`, and the port's own
    /// precedent in `src/util/json.rs:142-149`).
    Malformed {
        /// What the sync data actually held.
        text: String,
    },
    /// A well-formed id whose path is empty — `minecolonies:`. `Identifier::parse`
    /// accepts it (`horizon-core/src/identifier.rs:31-33`: no bytes to reject) and
    /// no registry key can be, so it is refused here rather than looked up.
    MissingPath {
        /// The id, as given.
        id: String,
    },
    /// A well-formed id in another namespace: the consequence of a bare path, which
    /// vanilla namespaces `minecraft` (`Identifier::parse`).
    ForeignNamespace {
        /// The id, as given.
        id: String,
        /// The namespace it parsed to, so the message can say which one.
        namespace: String,
    },
    /// `getModelType` returned `null` for an id this registry does not hold.
    Unknown {
        /// The id, as given.
        id: String,
    },
    /// The registry was asked on a dedicated server, where Java has none
    /// (`CommonMinecoloniesAPIImpl.java:165-168`).
    ServerSide,
    /// A texture the row could not build — the row is real, its textures are not.
    Texture(crate::render::models::Refusal),
    /// A [`crate::model_registry::choice::Chosen`] and the
    /// [`crate::model_registry::choice::Look`] it was handed with disagree about
    /// whether a skin replaces the model. Only a caller that kept one across a change
    /// of the other can produce it; Java cannot, because it reads both in one method.
    LookMismatch,
}

impl Refusal {
    /// A stable key, namespaced, in the port's `module.refusal.name` shape.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::Malformed { .. } => "model_registry.refusal.malformed",
            Refusal::MissingPath { .. } => "model_registry.refusal.missing_path",
            Refusal::ForeignNamespace { .. } => "model_registry.refusal.foreign_namespace",
            Refusal::Unknown { .. } => "model_registry.refusal.unknown",
            Refusal::ServerSide => "model_registry.refusal.server_side",
            Refusal::Texture(inner) => inner.name(),
            Refusal::LookMismatch => "model_registry.refusal.look_mismatch",
        }
    }

    /// The same key plus the values, for a log line that names what failed.
    pub fn reason(&self) -> String {
        match self {
            Refusal::Malformed { text } => format!("{text:?} is not a resource location"),
            Refusal::MissingPath { id } => format!("{id:?} has no path"),
            Refusal::ForeignNamespace { id, namespace } => {
                format!("{id:?} is in {namespace}, not {NAMESPACE}")
            }
            Refusal::Unknown { id } => format!("no model type is registered as {id:?}"),
            Refusal::ServerSide => "a dedicated server has no model type registry".to_owned(),
            Refusal::Texture(inner) => inner.name().to_owned(),
            Refusal::LookMismatch => {
                "the chosen model and the look disagree about the custom skin".to_owned()
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// What `register` did with a row.
///
/// Java's `put` returns the previous value and the interface drops it
/// (`IModelTypeRegistry.java:28`); this keeps the outcome, because a replacement
/// is the one thing a silent map hides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two outcomes of a `put`
pub enum Registration {
    /// A path no row had yet.
    Added,
    /// A path already held: the new row is in the map and the old one is out
    /// (`ModelTypeRegistry.java:22`).
    Replaced {
        /// The row that was there.
        previous: &'static ModelType,
    },
}

/// How a whole [`load`] went.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: the three counters a load can move
pub struct Report {
    /// Rows registered on a path no row held.
    pub added: usize,
    /// Rows that took a path from a row already in the map.
    pub replaced: usize,
    /// The paths that were replaced, in the order it happened.
    pub duplicates: Vec<&'static str>,
}

/// A registry and what loading it did.
#[derive(Clone, Debug)]
pub struct Load {
    /// The registry, ready to answer.
    pub registry: Registry,
    /// The counters.
    pub report: Report,
}

/// The model types, by path, in the order they went in.
///
/// **Order is the port's, and Java's is undefined.** `ConcurrentHashMap` iterates
/// in no order at all (`ModelTypeRegistry.java:12`), so nothing in the mod can
/// depend on one; keeping the initialiser's order here makes a test, a log and a
/// diff readable, and costs one `Vec` of references.
#[derive(Clone, Debug, Default)]
pub struct Registry {
    /// Insertion order, one entry per path.
    rows: Vec<&'static ModelType>,
    /// Path to index in `rows`.
    index: BTreeMap<&'static str, usize>,
}

impl Registry {
    /// An empty registry — what exists before `ModModelTypeInitializer.init` runs.
    pub const fn new() -> Registry {
        Registry {
            rows: Vec::new(),
            index: BTreeMap::new(),
        }
    }

    /// `ModelTypeRegistry.register` (`:20-23`): `put`, last one wins, no log.
    ///
    /// The one difference is the return value: Java's `void` method cannot tell a
    /// caller that it just replaced a row, and this can.
    pub fn register(&mut self, row: &'static ModelType) -> Registration {
        match self.index.get(row.path) {
            Some(&at) => {
                let previous = self.rows[at];
                self.rows[at] = row;
                Registration::Replaced { previous }
            }
            None => {
                self.index.insert(row.path, self.rows.len());
                self.rows.push(row);
                Registration::Added
            }
        }
    }

    /// `getModelType` (`:25-29`) with `null` turned into a named refusal.
    ///
    /// Three refusals before the miss, because they read differently to whoever
    /// has to fix the id: [`Refusal::Malformed`], [`Refusal::MissingPath`] and
    /// [`Refusal::ForeignNamespace`]. Only a well-formed id in this mod's
    /// namespace can reach [`Refusal::Unknown`].
    pub fn get(&self, id: &str) -> Result<&'static ModelType, Refusal> {
        let parsed = parse(id)?;
        let namespace = parsed.namespace();
        if namespace != NAMESPACE {
            return Err(Refusal::ForeignNamespace {
                id: id.to_owned(),
                namespace: namespace.to_owned(),
            });
        }
        self.by_path(parsed.path())
            .ok_or_else(|| Refusal::Unknown { id: id.to_owned() })
    }

    /// A lookup by the bare path of a row — the half after the colon.
    pub fn by_path(&self, path: &str) -> Option<&'static ModelType> {
        self.index.get(path).map(|&at| self.rows[at])
    }

    /// Whether `get` would answer for this id.
    pub fn contains(&self, id: &str) -> bool {
        self.get(id).is_ok()
    }

    /// How many paths the registry holds.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether nothing is registered — the state of a client that never built a
    /// citizen renderer, which is what `RenderBipedCitizen:43` is the trigger for.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The paths, in the order they were registered.
    pub fn paths(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.rows.iter().map(|row| row.path)
    }

    /// The full ids, `minecolonies:settler`, in the order they were registered.
    pub fn ids(&self) -> impl Iterator<Item = String> + '_ {
        self.rows.iter().map(|row| row.id())
    }

    /// The model of one sex, which is what `RenderBipedCitizen:83` assigns before
    /// anything else.
    ///
    /// `None` only for `custom`'s female model: Java passes `null`
    /// (`ModModelTypeInitializer.java:26`) and the renderer's null test retries the
    /// same expression (`:84-88`), so a female on `custom` is the one row that
    /// crashes rather than falls back. Named here instead.
    pub fn model_for(&self, id: &str, female: bool) -> Result<&'static ModelType, Refusal> {
        let row = self.get(id)?;
        match (female, row.female_layer) {
            (true, None) => Err(Refusal::Texture(
                crate::render::models::Refusal::NoFemaleModel { model: row.path },
            )),
            _ => Ok(row),
        }
    }

    /// The id `ClientHost::bake_layer` takes for this row and sex
    /// (`src/host/draw.rs:23`): `<model>#<layer>`, both halves.
    ///
    /// **The second half is derived, and that is exact for these 42 rows.** A
    /// `ModelLayerLocation` is a pair (`location`, `layer`), `render::models::ModelType`
    /// keeps only the location, and a `ModelLayerLocation` names its layer half the
    /// same as its location half in all **94** declarations of
    /// `ClientRegistryHandler.java:56-155` (measured: identical strings, 0 of 94
    /// differ). For a row somebody else registers through [`Registry::register`],
    /// whose halves differ, this derivation is wrong — the table cannot express it,
    /// and `MANQUANT.md` §3 says so.
    pub fn layer_id(&self, id: &str, female: bool) -> Result<String, Refusal> {
        let row = self.model_for(id, female)?;
        let location = row.layer(female).ok_or(Refusal::Texture(
            crate::render::models::Refusal::NoFemaleModel { model: row.path },
        ))?;
        Ok(full_layer_id(location))
    }
}

/// `<location>` to `<location>#<layer>`, with the layer half taken from the
/// location's own path.
///
/// An id that already carries `#` is returned untouched: `minecraft:player#main`
/// is vanilla's whole `ModelLayers.PLAYER` and must not be doubled.
pub fn full_layer_id(location: &str) -> String {
    if location.contains(LAYER_SEPARATOR) {
        return location.to_owned();
    }
    let half = location.split_once(':').map_or(location, |(_, path)| path);
    let mut id = String::with_capacity(location.len() + 1 + half.len());
    id.push_str(location);
    id.push(LAYER_SEPARATOR);
    id.push_str(half);
    id
}

/// Parse an id the way `new ResourceLocation(text)` did, refusing an empty path.
///
/// `Identifier::parse` is the SDK's own `ResourceLocation` (`horizon-core/
/// src/identifier.rs:56-67`): no colon means the `minecraft` namespace, an empty
/// namespace means `minecraft` too.
fn parse(id: &str) -> Result<Identifier, Refusal> {
    let parsed = Identifier::parse(id).map_err(|_| Refusal::Malformed {
        text: id.to_owned(),
    })?;
    if parsed.path().is_empty() {
        return Err(Refusal::MissingPath { id: id.to_owned() });
    }
    Ok(parsed)
}

/// `ModModelTypeInitializer.init` (`:19-148`), in registration order, with what it
/// did.
///
/// The 42 rows come from [`MODEL_TYPES`], so this loader and the renderer's table
/// cannot drift: the table is the only place a row is spelled.
pub fn load() -> Load {
    let mut registry = Registry::new();
    let mut report = Report::default();
    for row in MODEL_TYPES {
        match registry.register(row) {
            Registration::Added => report.added += 1,
            Registration::Replaced { previous } => {
                report.replaced += 1;
                report.duplicates.push(previous.path);
            }
        }
    }
    Load { registry, report }
}

/// [`load`], or the refusal a dedicated server earns.
///
/// `IModelTypeRegistry.getInstance()` (`IModelTypeRegistry.java:18-21`) reads
/// `MinecoloniesAPIProxy`'s impl, and on a dedicated server that is
/// `CommonMinecoloniesAPIImpl`, whose answer is `null`. A caller that keeps the
/// side explicitly gets a name instead of a null dereference three frames later.
pub fn for_side(side: Side) -> Result<Load, Refusal> {
    match side {
        Side::Client => Ok(load()),
        Side::Server => Err(Refusal::ServerSide),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row nobody else declares, for the replacement tests. A `static` and not a
    /// `const`, so `&TAKEN` is a real `&'static`.
    static TAKEN: ModelType = ModelType::new(
        "settler",
        1,
        "minecolonies:male_taken",
        None,
        "registry.rs:test",
    );

    #[test]
    fn the_loader_registers_forty_two_paths_and_replaces_nothing() {
        // 42 `reg.register(...)` calls in `ModModelTypeInitializer.java:23-147`,
        // 42 `new SimpleModelType(...)`, and 43 id constants of which two spell the
        // same string (`KNIGHT_GUARD_ID` `:20` and `KNIGHT_ID` `:48`).
        let load = load();
        assert_eq!(load.report.added, 42);
        assert_eq!(load.report.replaced, 0);
        assert!(load.report.duplicates.is_empty());
        assert_eq!(load.registry.len(), 42);
        assert_eq!(load.registry.len(), MODEL_TYPES.len());
    }

    #[test]
    fn the_registry_keeps_the_initialiser_order() {
        // Java's map has no order; the port keeps the loader's so a log or a diff
        // reads like the file it came from.
        let load = load();
        let paths: Vec<&str> = load.registry.paths().collect();
        let expected: Vec<&str> = MODEL_TYPES.iter().map(|row| row.path).collect();
        assert_eq!(paths, expected);
        assert_eq!(paths.first(), Some(&"settler"), ":23 is the first row");
        assert_eq!(paths.last(), Some(&"alchemist"), ":146 is the last");
    }

    #[test]
    fn a_full_id_resolves_and_its_bare_path_does_not() {
        let load = load();
        let settler = load.registry.get("minecolonies:settler").expect("a row");
        assert_eq!(settler.path, "settler");
        // `new ResourceLocation("settler")` is `minecraft:settler`, which no row
        // declares: the refusal names the namespace rather than the miss.
        let err = load.registry.get("settler").expect_err("wrong namespace");
        assert_eq!(
            err,
            Refusal::ForeignNamespace {
                id: "settler".to_owned(),
                namespace: "minecraft".to_owned(),
            }
        );
        assert_eq!(err.name(), "model_registry.refusal.foreign_namespace");
        assert!(err.reason().contains("minecraft"), "{}", err.reason());
    }

    #[test]
    fn an_unknown_id_refuses_by_name() {
        let load = load();
        let err = load
            .registry
            .get("minecolonies:archeologist")
            .expect_err("no such row");
        // `archeologist` is a texture stem in the assets with no model type at all:
        // the exact id somebody would guess from the files.
        assert_eq!(
            err,
            Refusal::Unknown {
                id: "minecolonies:archeologist".to_owned()
            }
        );
        assert_eq!(err.name(), "model_registry.refusal.unknown");
        assert_eq!(err.to_string(), "model_registry.refusal.unknown");
    }

    #[test]
    fn a_malformed_id_is_refused_before_the_lookup() {
        let load = load();
        for text in ["not an id!", "Minecolonies:settler", "minecolonies:Inval id"] {
            let err = load.registry.get(text).expect_err(text);
            assert_eq!(
                err,
                Refusal::Malformed {
                    text: text.to_owned()
                },
                "{text}"
            );
            assert_eq!(err.name(), "model_registry.refusal.malformed");
        }
    }

    #[test]
    fn an_id_with_no_path_is_refused_by_name() {
        // `Identifier::parse("minecolonies:")` is `Ok` with an empty path: no byte
        // is illegal, so the emptiness is this module's test and not the parser's.
        let load = load();
        let err = load.registry.get("minecolonies:").expect_err("no path");
        assert_eq!(
            err,
            Refusal::MissingPath {
                id: "minecolonies:".to_owned()
            }
        );
        // And the empty string is the same id in `minecraft`.
        let empty = load.registry.get("").expect_err("nothing at all");
        assert_eq!(
            empty,
            Refusal::MissingPath {
                id: String::new()
            }
        );
    }

    #[test]
    fn a_second_row_on_one_path_replaces_it_and_says_so() {
        // `ModelTypeRegistry.java:22` is a `put`: the old row is out, no log.
        let mut registry = Registry::new();
        let first = &MODEL_TYPES[0];
        assert_eq!(registry.register(first), Registration::Added);
        assert_eq!(
            registry.register(&TAKEN),
            Registration::Replaced { previous: first }
        );
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry.get("minecolonies:settler").expect("the new row").textures,
            1
        );
    }

    #[test]
    fn registering_the_same_row_twice_is_one_entry() {
        let mut registry = Registry::new();
        let row = &MODEL_TYPES[3];
        registry.register(row);
        assert_eq!(
            registry.register(row),
            Registration::Replaced { previous: row }
        );
        assert_eq!(registry.len(), 1);
        assert!(!registry.is_empty());
    }

    #[test]
    fn a_dedicated_server_has_no_registry_to_load() {
        // `MineColonies.java:172` + `CommonMinecoloniesAPIImpl.java:165-168`.
        assert_eq!(
            for_side(Side::Server).expect_err("a server has none"),
            Refusal::ServerSide
        );
        assert_eq!(
            Refusal::ServerSide.name(),
            "model_registry.refusal.server_side"
        );
        let client = for_side(Side::Client).expect("a client has one");
        assert_eq!(client.registry.len(), 42);
    }

    #[test]
    fn every_row_of_the_table_resolves_through_the_registry() {
        let load = load();
        for row in MODEL_TYPES {
            let id = row.id();
            let found = load
                .registry
                .get(&id)
                .unwrap_or_else(|err| panic!("{id}: {}", err.reason()));
            assert_eq!(found.path, row.path);
            assert_eq!(found, row);
            assert!(load.registry.contains(&id));
        }
        let ids: Vec<String> = load.registry.ids().collect();
        assert_eq!(ids.len(), 42);
        assert_eq!(ids[0], "minecolonies:settler");
    }

    #[test]
    fn a_settlers_bake_id_carries_both_halves() {
        // `register_layer_definitions`' grammar, `hooks/register_layer_definitions.rs:6-9`.
        let load = load();
        assert_eq!(
            load.registry.layer_id("minecolonies:settler", false),
            Ok("minecolonies:male_settler#male_settler".to_owned())
        );
        assert_eq!(
            load.registry.layer_id("minecolonies:settler", true),
            Ok("minecolonies:female_settler#female_settler".to_owned())
        );
        // The courier's layer is not its path: `ModModelTypeInitializer.java:41`.
        assert_eq!(
            load.registry.layer_id("minecolonies:courier", false),
            Ok("minecolonies:male_deliveryman#male_deliveryman".to_owned())
        );
    }

    #[test]
    fn the_vanilla_player_layer_is_not_doubled() {
        // `ModelLayers.PLAYER` is the whole id already: `minecraft:player#main`.
        assert_eq!(full_layer_id("minecraft:player#main"), "minecraft:player#main");
        assert_eq!(full_layer_id("minecraft:player"), "minecraft:player#player");
        assert_eq!(full_layer_id("male_settler"), "male_settler#male_settler");
        let load = load();
        assert_eq!(
            load.registry.layer_id("minecolonies:custom", false),
            Ok("minecraft:player#main".to_owned())
        );
    }

    #[test]
    fn a_female_on_custom_has_no_model_and_says_which_row() {
        // `ModModelTypeInitializer.java:26` passes `null` as the female model.
        let load = load();
        let err = load
            .registry
            .layer_id("minecolonies:custom", true)
            .expect_err("no female model");
        assert_eq!(
            err,
            Refusal::Texture(crate::render::models::Refusal::NoFemaleModel { model: "custom" })
        );
        assert_eq!(err.name(), "render.refusal.no_female_model");
    }

    #[test]
    fn eighty_two_mod_layers_and_one_vanilla_bake() {
        // 42 rows x 2 models = 84, minus `custom`'s female `null` = 83 bakes, of
        // which 82 are the mod's own `ModelLayerLocation`s
        // (`ClientRegistryHandler.java:56-137`) and 1 is vanilla's player layer.
        // The `bakeLayer` count of `ModModelTypeInitializer.java` is 83, measured.
        let load = load();
        let mut ids: Vec<String> = Vec::new();
        for row in MODEL_TYPES {
            ids.push(load.registry.layer_id(&row.id(), false).expect("a male model"));
            if row.female_layer.is_some() {
                ids.push(load.registry.layer_id(&row.id(), true).expect("a female model"));
            }
        }
        assert_eq!(ids.len(), 83);
        let vanilla = ids.iter().filter(|id| id.starts_with("minecraft:")).count();
        assert_eq!(vanilla, 1, "only `custom` borrows a vanilla layer");
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 83, "two rows ask for one bake");
    }

    #[test]
    fn the_forty_two_rows_are_the_forty_two_ids_of_the_initialiser() {
        // The 43 constants of `ModModelTypes.java:8-50` hold 42 distinct strings:
        // `KNIGHT_GUARD_ID` (`:20`) and `KNIGHT_ID` (`:48`) are both `knight`, and
        // `ModModelTypes.KNIGHT` (`:92`) is the field nobody ever assigns.
        let load = load();
        let mut ids: Vec<String> = load.registry.ids().collect();
        ids.sort();
        let mut unique = ids.clone();
        unique.dedup();
        assert_eq!(unique.len(), 42);
        assert_eq!(
            load.registry.by_path("knight").map(|row| row.path),
            Some("knight")
        );
        assert_eq!(
            ids.iter()
                .filter(|id| id.as_str() == "minecolonies:knight")
                .count(),
            1
        );
    }
}
