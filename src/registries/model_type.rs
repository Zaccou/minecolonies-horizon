//! The model-type registry as its three call sites use it: one singleton, one
//! table, and the row each lookup hands back.
//!
//! Java reference: `api/client/render/modeltype/registry/IModelTypeRegistry.java`
//! (38 lines — `getInstance` `:18-21`, `register` `:28`, `getModelType` `:37`),
//! `core/client/render/modeltype/registry/ModelTypeRegistry.java` (30 lines — the
//! `ConcurrentHashMap` `:12`, `put` `:20-23`, `get` `:26-29`), and the three
//! callers: `AbstractEntityCitizen.setTexture` (`:243-259`),
//! `RenderBipedCitizen.setupMainModelFrom` (`:80-98`),
//! `WindowColonyMap.addCitizens` (`:611`).
//!
//! **The map is not here.** [`crate::model_registry::registry`] already carries
//! it, with the replacement counters and the three refusals a malformed, bare or
//! foreign id earns; [`crate::model_registry::choice`] already resolves a frame's
//! model, layer, texture source and the `custom` skin override. What neither
//! could carry is *the* registry: `getInstance()` (`IModelTypeRegistry.java:18-21`)
//! is a singleton, and `choice::choose` takes a `&Registry` it does not own. So
//! [`client_load`] loads the 42 rows once, for the life of the mod, and
//! [`client`] hands that same registry to anyone who asks.
//!
//! **The side matters.** `ClientMinecoloniesAPIImpl.getModelTypeRegistry`
//! (`:12`) answers a registry; `CommonMinecoloniesAPIImpl.getModelTypeRegistry`
//! answers **`null`** (`:165-168`), and that is the impl a dedicated server
//! installs (`MineColonies.java:172`). [`on`] keeps that answer as a name
//! ([`Refusal::ServerSide`]) instead of a null that three frames later does not
//! compile here and throws there.
//!
//! **The three call sites differ in exactly one thing: what a miss does.**
//!
//! | Call site | On an unknown id | Source |
//! | --- | --- | --- |
//! | `Texture` | logs `Null model type for: …`, clears `textureDirty`, keeps the old texture | `AbstractEntityCitizen.java:248-253` |
//! | `Render` | dereferences `null` — a `NullPointerException` | `RenderBipedCitizen.java:82-84` |
//! | `MapIcon` | casts then dereferences — a `NullPointerException` | `WindowColonyMap.java:611` |
//!
//! [`CallSite::on_miss`] is that column, and [`CallSite::lookup`] refuses the miss
//! the same way at all three (`Refusal::Unknown`) — a caller that knows its own
//! site decides whether to log and keep, or to let the frame go.

use std::sync::OnceLock;

use crate::model_registry::choice::{Chosen, Look};
use crate::model_registry::registry::{self, Load, Refusal, Registry, Side};
use crate::model_registry::texture;
use crate::render::models::ModelType;

/// The model type a job writes into the sync data, and the registry reads back.
///
/// Kept as the id `ResourceLocation` printed (`ModModelTypes.java:8-50`,
/// `new ResourceLocation(Constants.MOD_ID, "settler")`), never as a bare path:
/// `new ResourceLocation("settler")` is `minecraft:settler`
/// (`horizon-core/src/identifier.rs:56-67`) and no row of this mod answers to it.
pub const KEY_KIND: &str = "minecolonies model type id";

/// One of the three places that ask the registry.
///
/// A closed set of three, because `getModelType` has exactly three callers in
/// `minecolonies-src` (measured: `grep getModelType` over the tree gives the
/// interface, the impl, the API proxy and these three).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three callers of `getModelType`
pub enum CallSite {
    /// `AbstractEntityCitizen.setTexture` (`:243-259`), reached from
    /// `getTexture()` (`:277-286`) when the cache is empty, dirty, or recorded
    /// under another style or suffix.
    Texture,
    /// `RenderBipedCitizen.setupMainModelFrom` (`:80-98`), once per frame.
    Render,
    /// `WindowColonyMap.addCitizens` (`:611`), once per citizen when the colony
    /// map opens.
    MapIcon,
}

/// What a call site does when `getModelType` answers `null`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three outcomes Java has, none of them a fallback to another row
pub enum OnMiss {
    /// Log an error, clear the dirty flag, return — the entity keeps the texture
    /// it already had (`AbstractEntityCitizen.java:250-254`). No exception, and
    /// no new texture: a citizen whose model id names nothing keeps its last skin
    /// for the rest of the session.
    LogAndKeep,
    /// `modelType.getFemaleModel()` or `getMaleModel()` on `null` — a
    /// `NullPointerException` in the renderer (`RenderBipedCitizen.java:82-84`).
    /// The `if (model == null)` that follows (`:85-89`) tests a different
    /// variable from the one that was dereferenced; it cannot catch this.
    DrawAndThrow,
    /// `((ISimpleModelType) null).getTextureIcon(...)` — a
    /// `NullPointerException` while the colony map is being filled
    /// (`WindowColonyMap.java:611`).
    IconAndThrow,
}

impl CallSite {
    /// Every call site, in the order the class above lists them.
    pub const ALL: [CallSite; 3] = [CallSite::Texture, CallSite::Render, CallSite::MapIcon];

    /// `fichier.java:ligne` of the lookup this site makes.
    pub const fn source(self) -> &'static str {
        match self {
            CallSite::Texture => "core/entity/citizen/AbstractEntityCitizen.java:248",
            CallSite::Render => "core/client/render/RenderBipedCitizen.java:82",
            CallSite::MapIcon => "core/client/gui/map/WindowColonyMap.java:611",
        }
    }

    /// What Java does with a miss here — the column of the module doc's table.
    pub const fn on_miss(self) -> OnMiss {
        match self {
            CallSite::Texture => OnMiss::LogAndKeep,
            CallSite::Render => OnMiss::DrawAndThrow,
            CallSite::MapIcon => OnMiss::IconAndThrow,
        }
    }

    /// `getModelType(id)` (`ModelTypeRegistry.java:26-29`) with `null` named.
    ///
    /// One refusal for all three sites on purpose: `null` is `null` whatever the
    /// caller does next, and a `Refusal::Unknown` that named a site would tell the
    /// reader which of three identical Java lookups to fix. The site still
    /// decides the *reaction* ([`CallSite::on_miss`]).
    ///
    /// For [`CallSite::Render`] this is only half the answer: the renderer needs
    /// the row **and** the sex's layer, so it asks [`frame`].
    pub fn lookup(self, model_id: &str) -> Result<&'static ModelType, Refusal> {
        client().get(model_id)
    }
}

/// The 42 rows, loaded once: `ModModelTypeInitializer.init` (`:19-148`), which
/// `RenderBipedCitizen`'s constructor triggers (`:43`).
///
/// Java has one registry per client, built lazily when the first citizen renderer
/// is constructed. `OnceLock` is that "once", and the load itself is
/// [`crate::model_registry::registry::load`] — the same 42 rows, the same report,
/// so a test of this file and a test of that one cannot drift.
pub fn client_load() -> &'static Load {
    static CLIENT: OnceLock<Load> = OnceLock::new();
    CLIENT.get_or_init(registry::load)
}

/// [`client_load`]'s registry, for a caller that only wants to look ids up.
pub fn client() -> &'static Registry {
    &client_load().registry
}

/// The registry a given side has: a client's, or the refusal a dedicated server
/// earns (`CommonMinecoloniesAPIImpl.java:165-168`).
pub fn on(side: Side) -> Result<&'static Registry, Refusal> {
    match side {
        Side::Client => Ok(client()),
        Side::Server => Err(Refusal::ServerSide),
    }
}

/// `setupMainModelFrom` (`RenderBipedCitizen.java:80-98`) as a value, on *the*
/// registry.
///
/// The choice itself is [`crate::model_registry::choice::choose`], unchanged —
/// this is the call site, not a second implementation of it.
pub fn frame(look: &Look<'_>) -> Result<Chosen, Refusal> {
    crate::model_registry::choice::choose(client(), look)
}

/// `getTextureIcon` (`WindowColonyMap.java:611`) on *the* registry: the 4×4 PNG
/// the colony map shows for a citizen.
///
/// Three steps, each already written elsewhere and joined here, in Java's order:
/// the row (`getModelType`), the style the icon reads
/// ([`texture::icon_style`] — the *icon* folder's rule, not the body's, which is
/// why it is a separate function), then the path ([`texture::icon`]).
///
/// `cached` is `ISimpleModelType.cachedHalloweenStyle` (`:86-90`): `None` before
/// anything has asked for a body texture, `Some("nether")` during the Halloween
/// window, `Some("")` outside it.
pub fn map_icon(
    model_id: &str,
    female: bool,
    texture_id: u32,
    suffix: &str,
    style: &str,
    cached: Option<&str>,
) -> Result<String, Refusal> {
    let row = CallSite::MapIcon.lookup(model_id)?;
    texture::icon(
        row,
        female,
        texture_id,
        suffix,
        texture::icon_style(style, cached),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_registry::choice::{Source, Viewer};

    #[test]
    fn the_client_registry_is_loaded_once_and_holds_forty_two_rows() {
        let first = client_load();
        let second = client_load();
        assert!(std::ptr::eq(first, second), "the singleton was rebuilt");
        assert_eq!(first.registry.len(), 42);
        assert_eq!(first.report.added, 42);
        assert_eq!(first.report.replaced, 0);
    }

    #[test]
    fn a_dedicated_server_has_no_registry_and_that_is_named() {
        // `.err()` rather than a `Result` comparison: `Registry` has no
        // `PartialEq`, and the argument name is what matters here.
        assert_eq!(on(Side::Server).err(), Some(Refusal::ServerSide));
        assert_eq!(on(Side::Client).map(|registry| registry.len()), Ok(42));
    }

    #[test]
    fn each_call_site_names_the_java_line_it_copies() {
        assert_eq!(
            CallSite::ALL.map(CallSite::source),
            [
                "core/entity/citizen/AbstractEntityCitizen.java:248",
                "core/client/render/RenderBipedCitizen.java:82",
                "core/client/gui/map/WindowColonyMap.java:611",
            ]
        );
        // Distinct, and each one a real file:line, so a reader can go and check.
        for site in CallSite::ALL {
            assert!(site.source().contains(".java:"), "{}", site.source());
        }
    }

    #[test]
    fn only_the_texture_site_survives_a_miss() {
        assert_eq!(CallSite::Texture.on_miss(), OnMiss::LogAndKeep);
        assert_eq!(CallSite::Render.on_miss(), OnMiss::DrawAndThrow);
        assert_eq!(CallSite::MapIcon.on_miss(), OnMiss::IconAndThrow);
    }

    #[test]
    fn an_unknown_model_id_is_refused_by_name_at_every_site() {
        for site in CallSite::ALL {
            let refused = site
                .lookup("minecolonies:no_such_model")
                .expect_err("no row is called that");
            assert_eq!(
                refused,
                Refusal::Unknown {
                    id: "minecolonies:no_such_model".to_owned()
                }
            );
            assert_eq!(refused.name(), "model_registry.refusal.unknown");
        }
    }

    #[test]
    fn a_bare_id_is_refused_because_java_namespaced_every_row() {
        // `new ResourceLocation("settler")` is `minecraft:settler`, and no row is
        // visible under that namespace.
        assert_eq!(
            CallSite::Texture.lookup("settler"),
            Err(Refusal::ForeignNamespace {
                id: "settler".to_owned(),
                namespace: "minecraft".to_owned()
            })
        );
    }

    #[test]
    fn the_renderer_site_hands_its_answer_to_the_existing_choice() {
        let chosen = frame(&Look::wearing("minecolonies:farmer", false)).expect("farmer is a row");
        assert_eq!(chosen.model.path, "farmer");
        assert_eq!(chosen.source, Source::Model);
        assert!(!chosen.young);
    }

    #[test]
    fn a_visitor_with_a_skin_gets_the_custom_row_through_the_same_call() {
        let look = Look::visiting("minecolonies:farmer", true, Some("deadbeef"));
        let chosen = frame(&look).expect("the custom row exists");
        assert_eq!(chosen.model.path, crate::model_registry::choice::CUSTOM_PATH);
        assert_eq!(chosen.source, Source::Skin);
        assert_eq!(look.viewer, Viewer::Visitor);
    }

    #[test]
    fn the_map_icon_chains_the_registry_the_style_and_the_folder() {
        assert_eq!(
            map_icon("minecolonies:citizen", false, 0, "_a", "default", None),
            Ok("textures/entity_icon/citizen/default/citizenmale1_a.png".to_owned())
        );
        // The icon reads the *cached* style when there is one, which is not the
        // rule the body texture follows.
        assert_eq!(
            map_icon("minecolonies:citizen", true, 0, "_b", "default", Some("nether")),
            Ok("textures/entity_icon/citizen/nether/citizenfemale1_b.png".to_owned())
        );
    }

    #[test]
    fn the_map_icon_of_an_unknown_id_is_a_refusal_not_a_missing_texture() {
        assert_eq!(
            map_icon("minecolonies:nobody", false, 0, "_a", "default", None),
            Err(Refusal::Unknown {
                id: "minecolonies:nobody".to_owned()
            })
        );
    }

    #[test]
    fn the_key_is_a_namespaced_id_and_not_a_path() {
        assert_eq!(KEY_KIND, "minecolonies model type id");
        assert!(client().contains("minecolonies:settler"));
        assert!(!client().contains("settler"));
    }
}
