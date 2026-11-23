//! The texture a model type wears: the icon the colony map asks for, the cache
//! that decides when the name is rebuilt, and the eight style folders the mod
//! ships.
//!
//! Java reference: `api/client/render/modeltype/ISimpleModelType.java` (the body at
//! `:50-82`, the icon at `:84-97`),
//! `api/entity/citizen/AbstractEntityCitizen.java:241-292` (the cache),
//! `core/colony/CitizenData.java:98` and `:520` (the four
//! suffixes and the index), and `core/client/gui/map/WindowColonyMap.java:611`
//! (the only caller of the icon).
//!
//! **The name is built in one place, and this file does not rebuild it.**
//! [`crate::render::models::ModelType::texture`] already spells
//! `<path><sex><n><suffix>.png` and returns the styled path **and** the default
//! one, because Java asks the resource manager which exists and a wasm mod cannot
//! (`:76-81`). What is left here is the **third** folder — the icon (`:96`) — and
//! the two rules that decide *when* to ask at all.
//!
//! **The cache is a string test, and it has one measurable hole.** `getTexture`
//! rebuilds when the texture is null, when the flag is set, **or when the path does
//! not contain the current style and suffix** (`:273-286`). During the halloween
//! window the style is forced to `nether` (`:66-70`), so the stored path is
//! `textures/entity/citizen/nether/…` and never contains `default` — the style
//! `DATA_STYLE` still holds. The guard is therefore **true on every call**, and the
//! client rebuilds the string once per frame, for the rest of the session, from the
//! moment the folder turns over. [`Cache::needs_recompute`] reproduces it and the
//! test `the_halloween_folder_rebuilds_on_every_call` pins it.
//!
//! **The suffix is not a constant.** `DATA_TEXTURE_SUFFIX` is one of `_b`, `_d`,
//! `_a`, `_w` (`CitizenData.java:98`), picked once per citizen (`:520`, `:1439`)
//! and synced; the model's `numTextures` then wraps the index
//! (`(textureId % n) + 1`, `:72`) and the index comes from `nextInt(255)`
//! (`:521`) — 255 values, 0 to 254.
//!
//! # The eight style folders, measured
//!
//! A complete style holds **424** files: 41 textured rows (the 42 minus `custom`,
//! which wears the vanilla player skin) times two sexes, times four suffixes, times
//! their `numTextures`. Three styles are complete (`default`, `eastasian`, `modern`)
//! and four are short, and **none of the gaps is visible in Java** — the resource
//! manager answers "missing" and the `default/` fallback hides it. [`STYLES`] and
//! [`GAPS`] are the measurement, taken on the tree of
//! `src/main/resources/assets/minecolonies/textures/entity/citizen/` (3 446 PNGs in
//! eight folders):
//!
//! | style | files | missing | orphans |
//! | --- | --- | --- | --- |
//! | `default`, `eastasian`, `modern` | 440 | 0 | 16 |
//! | `hellenic` | 432 | 8 | 16 |
//! | `medieval`, `nordic` | 424 | 8 | 8 |
//! | `nether` | 430 | 0 | 6 |
//! | `undead` | 416 | 24 | 16 |
//!
//! **What this file does not do**: it does not open a folder. The table above is a
//! constant with the command that measured it, so a style the mod stops shipping
//! has to be removed here by hand — and that is the only way this module could go
//! stale.

use crate::citizen_handlers::colony::Accessor;
use crate::model_registry::choice::{Chosen, Look, Source, custom_skin};
use crate::model_registry::registry::{Refusal, Side};
use crate::render::models::{MODEL_TYPES, ModelType};

/// `ISimpleModelType.java:96`: the icon folder, a **third** root beside the two
/// body folders (`textures/entity/citizen/`, `ISimpleModelType.java:22`).
pub const ICON_FOLDER: &str = "textures/entity_icon/citizen/";

/// `CitizenData.SUFFIXES` (`:98`), in Java's order — the order matters because a
/// save stores the string, but a random pick indexes this list (`:520`).
pub const SUFFIXES: [&str; 4] = ["_b", "_d", "_a", "_w"];

/// What `nextInt(255)` can answer (`CitizenData.java:521`, `:1439`): 0 to **254**,
/// 255 excluded — a half-open range, so `textureId % 255` and `nextInt(255)` agree.
pub const TEXTURE_IDS: std::ops::Range<u32> = 0..255;

/// How many PNGs a style holds when nothing is missing: 41 textured rows times two
/// sexes, their `numTextures`, and the four suffixes. [`expected_files`] computes it
/// from the model table, and a test checks that each of the eight rows satisfies
/// `files + missing - orphan == this`.
pub const FILES_PER_COMPLETE_STYLE: usize = 424;

/// One of the eight folders under `textures/entity/citizen/`, with what is wrong
/// with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: five fields, all read by the tests
pub struct Style {
    /// The folder name, which is also `DATA_STYLE`'s expected value.
    pub name: &'static str,
    /// PNGs present (`ls | wc -l`).
    pub files: u16,
    /// Expected files the folder lacks.
    pub missing: u16,
    /// Files present that no model type and no index can ask for.
    pub orphan: u16,
    /// What is missing or wandering, in one line.
    pub note: &'static str,
}

/// The eight styles of `assets/minecolonies/textures/entity/citizen/`, measured
/// 23/11/2026 by comparing `ls` against [`expected_files`]'s rule, per model and
/// per suffix.
///
/// **The two that matter are `medieval` and `nordic`**: they ship the courier's
/// eight files under `deliveryman*`, the *layer* name, so the resolver — which asks
/// for `courier*` because that is the model's path
/// (`ModModelTypeInitializer.java:41`) — finds nothing there and falls back to
/// `default/`. It is the one gap a player sees as a different-looking citizen
/// rather than a missing texture.
pub const STYLES: [Style; 8] = [
    Style {
        name: "default",
        files: 440,
        missing: 0,
        orphan: 16,
        note: "complete; 16 orphans: archeologist and netherexplorer, 8 each",
    },
    Style {
        name: "eastasian",
        files: 440,
        missing: 0,
        orphan: 16,
        note: "complete; the same 16 orphans as `default`",
    },
    Style {
        name: "hellenic",
        files: 432,
        missing: 8,
        orphan: 16,
        note: "netherworker absent, both sexes",
    },
    Style {
        name: "medieval",
        files: 424,
        missing: 8,
        orphan: 8,
        note: "carpenter absent; the courier ships as `deliveryman*`, its layer name",
    },
    Style {
        name: "modern",
        files: 440,
        missing: 0,
        orphan: 16,
        note: "complete; the same 16 orphans as `default`",
    },
    Style {
        name: "nether",
        files: 430,
        missing: 0,
        orphan: 6,
        note: "beekeepermale2_a (the model owns one texture), chickenherder1_b (its layer name), couriermaleparcel1_{a,b,d,w}",
    },
    Style {
        name: "nordic",
        files: 424,
        missing: 8,
        orphan: 8,
        note: "carpenter absent; the courier ships as `deliveryman*`, its layer name",
    },
    Style {
        name: "undead",
        files: 416,
        missing: 24,
        orphan: 16,
        note: "aristocrat female 1_a/1_b/2_d/2_w/3_* and male 2_*/3_*, plus netherworker, both sexes",
    },
];

/// One measured gap: a style lacking files of one model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three fields
pub struct Gap {
    /// The style folder.
    pub style: &'static str,
    /// The model path whose files are absent.
    pub model: &'static str,
    /// How many files.
    pub files: u16,
}

/// The five gaps the eight folders hold, adding up to each style's `missing`.
pub const GAPS: [Gap; 5] = [
    Gap {
        style: "hellenic",
        model: "netherworker",
        files: 8,
    },
    Gap {
        style: "medieval",
        model: "carpenter",
        files: 8,
    },
    Gap {
        style: "nordic",
        model: "carpenter",
        files: 8,
    },
    Gap {
        style: "undead",
        model: "aristocrat",
        files: 16,
    },
    Gap {
        style: "undead",
        model: "netherworker",
        files: 8,
    },
];

/// The folder a style name names, or `None` for one the mod does not ship.
pub fn style(name: &str) -> Option<&'static Style> {
    STYLES.iter().find(|row| row.name == name)
}

/// The gaps of one style, by value: `Gap` is `Copy`, so an iterator over the table
/// owns its items and no caller borrows a constant.
pub fn gaps_of(name: &str) -> impl Iterator<Item = Gap> + '_ {
    GAPS.into_iter().filter(move |gap| gap.style == name)
}

/// How many PNGs a complete style holds, from [`MODEL_TYPES`] — so the 424 is the
/// table's own arithmetic and not a number copied out of a `ls`.
///
/// `custom` is excluded on purpose: it wears the vanilla player skin and ships no
/// citizen texture (`ModModelTypeInitializer.java:26`).
pub fn expected_files() -> usize {
    let mut files = 0usize;
    for row in MODEL_TYPES {
        if row.path == crate::model_registry::choice::CUSTOM_PATH {
            continue;
        }
        files += usize::from(row.textures) * 2 * SUFFIXES.len();
    }
    files
}

/// The icon `WindowColonyMap.java:611` draws, or the refusal that names why not.
///
/// **No fallback, unlike the body.** `getTextureIcon` (`ISimpleModelType.java:84-97`)
/// returns one location: `textures/entity_icon/citizen/<style>/<base><sex><n><suffix>.png`.
/// A style without that icon shows a missing texture on the map, and the `default/`
/// second chance `getTexture` has at `:76-81` does not exist here.
pub fn icon(
    model: &ModelType,
    female: bool,
    texture_id: u32,
    suffix: &str,
    style: &str,
) -> Result<String, Refusal> {
    if model.textures == 0 {
        return Err(Refusal::Texture(
            crate::render::models::Refusal::NoTextures { model: model.path },
        ));
    }
    // `:92` — the same wrap as the body: an id past the count comes back round.
    let index = (texture_id % u32::from(model.textures)) + 1;
    let mut path = String::with_capacity(ICON_FOLDER.len() + style.len() + model.path.len() + 16);
    path.push_str(ICON_FOLDER);
    path.push_str(style);
    path.push('/');
    // `getTextureBase()` is `name.getPath()` (`SimpleModelType.java:55-58`), which
    // for all 42 rows is `path`; a subtype that overrode it would move both halves,
    // which is why the icon and the body never disagree.
    path.push_str(model.path);
    path.push_str(if female { "female" } else { "male" });
    path.push_str(&index.to_string());
    path.push_str(suffix);
    path.push_str(".png");
    Ok(path)
}

/// The style folder the **icon** reads, which is not the one the body reads.
///
/// `getTextureIcon` tests `cachedHalloweenStyle != null && !isEmpty` (`:86-90`)
/// where `getTexture` tests `!isEmpty` on a value it **fills first** (`:52-64`). So
/// the icon depends on whether anything has asked for a body texture yet: before
/// that, the cache is `null` and the entity's own style wins; after it, the frozen
/// one does. [`Option`] is that "not yet asked" state.
pub fn icon_style<'a>(entity_style: &'a str, cached: Option<&'a str>) -> &'a str {
    match cached {
        Some(style) if !style.is_empty() => style,
        _ => entity_style,
    }
}

/// `AbstractEntityCitizen`'s texture cache (`:113`, `:241-292`), as three fields.
///
/// The stored value is the **path string**, not the id: Java rebuilds when the
/// current style and suffix are not substrings of it, which is a property of the
/// name and not of the row ([`Cache::needs_recompute`]).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two fields Java keeps
pub struct Cache {
    /// `texture` (`:112`): the path last chosen, `None` before the first one.
    worn: Option<String>,
    /// `textureDirty` (`:113`): Java starts it **`true`**.
    dirty: bool,
}

impl Cache {
    /// A cache nothing has computed yet: null path, dirty — Java's field
    /// initialisers (`:112-113`).
    pub const fn new() -> Cache {
        Cache {
            worn: None,
            dirty: true,
        }
    }

    /// `getTexture`'s guard (`:273-286`), the four cases in Java's order.
    ///
    /// The fourth and the third are `!texture.getPath().contains(style)` and
    /// `!contains(suffix)`; both are substring tests, so a style of `""` is always
    /// contained and never forces a rebuild.
    pub fn needs_recompute(&self, style: &str, suffix: &str) -> bool {
        match &self.worn {
            None => true,
            Some(path) => self.dirty || !path.contains(style) || !path.contains(suffix),
        }
    }

    /// `setTexture`'s success path (`:256-257`): keep the path, lower the flag.
    pub fn store(&mut self, path: String) {
        self.worn = Some(path);
        self.dirty = false;
    }

    /// `setTexture`'s **null-model** path (`:249-254`): the flag is lowered and the
    /// old path is kept, so a citizen whose model id stops resolving keeps the skin
    /// it had — unless it had none, in which case `:275` keeps asking and Java logs
    /// on every call.
    pub fn refused(&mut self) {
        self.dirty = false;
    }

    /// `setTextureDirty` (`:288-291`).
    pub fn mark(&mut self) {
        self.dirty = true;
    }

    /// The path in use, for a caller that has to bind a texture.
    pub fn worn(&self) -> Option<&str> {
        self.worn.as_deref()
    }

    /// Whether a rebuild is pending.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

impl Default for Cache {
    /// Not `#[derive(Default)]`: a derived one would start **clean**, and Java
    /// starts dirty (`:113`). A default cache that never computed anything is the
    /// bug this impl exists to avoid.
    fn default() -> Cache {
        Cache::new()
    }
}

/// Whether a client computes a texture at all.
///
/// `setTexture` answers immediately when `!isClientSide` (`:242-246`), and leaves
/// the flag alone. So on a server the path is never built — which is what makes the
/// missing registry on a dedicated server harmless there
/// ([`crate::model_registry::registry::for_side`]).
pub fn computes_texture(side: Side) -> bool {
    matches!(side, Side::Client)
}

/// Which of the nine synced accessors can change the **name**.
///
/// The nine of `onSyncDataUpdate` (`CitizenColonyHandler.java:161-169`, ported in
/// [`crate::citizen_handlers::colony::Accessor`]) all force a rebuild: Java calls
/// `setTexture()` directly after copying them (`:154`), not through the guard. Only
/// five of them can change what that rebuild **answers** — the model id picks the
/// stem, the index and the suffix its tail, the style its folder, and the sex the
/// word in the middle. The other four (`Colony`, `Citizen`, `Child`,
/// `RenderMetadata`) rebuild the same string, which is why a port may skip them
/// without changing a pixel.
pub fn touches_texture(accessor: Accessor) -> bool {
    matches!(
        accessor,
        Accessor::Model | Accessor::Texture | Accessor::Suffix | Accessor::Style | Accessor::Female
    )
}

/// What a frame binds: a file this mod ships, or a skin somebody else has to
/// resolve.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: `getTextureLocation`'s two answers (`:137-143`)
pub enum Worn {
    /// The model's own PNG, with the styled path and the default one beside it
    /// (`ISimpleModelType.java:76-81`).
    File {
        /// `textures/entity/citizen/<style>/<name>.png`.
        primary: String,
        /// `textures/entity/citizen/default/<name>.png`.
        fallback: String,
        /// Whether [`style`] knows the folder — `false` means no data pack has ever
        /// put that folder in, so only `fallback` can be on disk and a caller may bind
        /// it without asking. **`true` promises nothing about a given file**: four of
        /// the eight shipped folders are missing some ([`GAPS`]), so the primary is
        /// still worth an existence test.
        style_shipped: bool,
    },
    /// `getCustomTexture()`: a player skin, whose resolution is a session-service
    /// fetch (`VisitorDataView.java:65-78`) and therefore the host's, not this
    /// crate's — `MANQUANT.md` §1.
    Skin {
        /// The UUID the data view turned into a texture.
        uuid: String,
    },
}

/// The texture one frame wears: [`Chosen`] plus the three values Java reads off the
/// entity to spell the name.
///
/// `texture_id` is a `u32` on purpose. Java's is an `int` from a save, and
/// `(id % n) + 1` on a negative one names `…male0…` or `…male-1…`, files no folder
/// has; the port refuses to guess and takes the index already in range
/// ([`TEXTURE_IDS`]).
pub fn wear(
    chosen: &Chosen,
    look: &Look<'_>,
    texture_id: u32,
    suffix: &str,
    style: &str,
) -> Result<Worn, Refusal> {
    match (chosen.source, custom_skin(look.viewer, look.skin_uuid)) {
        (Source::Skin, Some(uuid)) => Ok(Worn::Skin {
            uuid: uuid.to_owned(),
        }),
        // `getTextureLocation`'s second branch (`:143`): the model's own PNG.
        (Source::Model, None) => {
            let path = chosen
                .model
                .texture(look.female, texture_id, suffix, style)
                .map_err(Refusal::Texture)?;
            Ok(Worn::File {
                primary: path.primary,
                fallback: path.fallback,
                style_shipped: style_is_shipped(style),
            })
        }
        // Java reads both in one method (`:82-97` then `:139`), so it cannot be handed
        // a pair that disagrees. The port can, and says so instead of drawing one of
        // the two answers at random.
        (Source::Skin, None) | (Source::Model, Some(_)) => Err(Refusal::LookMismatch),
    }
}

/// [`style`] as a `bool`, for the `style_shipped` of [`Worn::File`].
pub fn style_is_shipped(name: &str) -> bool {
    style(name).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_registry::choice::{Look, choose};
    use crate::model_registry::registry::load;
    use crate::render::models::DEFAULT_SUFFIX;

    fn registry() -> crate::model_registry::registry::Registry {
        load().registry
    }

    #[test]
    fn four_suffixes_in_javas_order_and_the_default_is_the_first() {
        assert_eq!(SUFFIXES, ["_b", "_d", "_a", "_w"]);
        // `AbstractEntityCitizen.java:307` defines `DATA_TEXTURE_SUFFIX` as `_b`,
        // which is `SUFFIXES[0]` — the two constants cannot drift.
        assert_eq!(DEFAULT_SUFFIX, SUFFIXES[0]);
    }

    #[test]
    fn the_texture_index_is_zero_to_two_hundred_and_fifty_four() {
        // `nextInt(255)` (`CitizenData.java:521`) never answers 255.
        assert_eq!(TEXTURE_IDS.start, 0);
        assert_eq!(TEXTURE_IDS.end, 255);
        assert!(TEXTURE_IDS.contains(&254));
        assert!(!TEXTURE_IDS.contains(&255));
    }

    #[test]
    fn an_icon_is_the_path_the_datagen_writes() {
        // `textures/entity_icon/citizen/default/settlermale1_b.png` is one of the
        // 3 446 citizen icons of `src/datagen/generated/minecolonies/.../entity_icon/`
        // (3 481 files with the 35 raider icons beside them, another tranche).
        let settler = crate::render::models::model_by_path("settler").expect("a row");
        assert_eq!(
            icon(settler, false, 0, DEFAULT_SUFFIX, "default"),
            Ok("textures/entity_icon/citizen/default/settlermale1_b.png".to_owned())
        );
        assert_eq!(
            icon(settler, true, 2, "_d", "nether"),
            Ok("textures/entity_icon/citizen/nether/settlerfemale3_d.png".to_owned())
        );
    }

    #[test]
    fn an_icon_wraps_its_index_like_the_body_does() {
        let settler = crate::render::models::model_by_path("settler").expect("a row");
        for (id, index) in [(0, 1), (2, 3), (3, 1), (254, 3)] {
            let path = icon(settler, false, id, "_a", "medieval").expect("three textures");
            assert!(
                path.ends_with(&format!("settlermale{index}_a.png")),
                "id {id}: {path}"
            );
        }
    }

    #[test]
    fn a_style_that_ships_no_folder_still_names_its_path() {
        // Java does not test the folder: it builds the path and asks the resource
        // manager. A style this port has never heard of is still a path.
        let farmer = crate::render::models::model_by_path("farmer").expect("a row");
        let path = icon(farmer, false, 0, "_w", "vanilla").expect("one texture");
        assert!(path.starts_with("textures/entity_icon/citizen/vanilla/"));
        assert!(!style_is_shipped("vanilla"));
        assert!(style_is_shipped("nether"));
    }

    #[test]
    fn the_icon_has_no_default_folder_to_fall_back_to() {
        // A structural fact worth a test: the builder answers one `String`, where
        // `ModelType::texture` answers a pair. `custom` is the visible cost — it
        // wears the vanilla skin and the datagen writes no icon for it.
        let custom = crate::render::models::model_by_path("custom").expect("a row");
        let path = icon(custom, false, 0, "_b", "default").expect("one texture");
        assert_eq!(
            path,
            "textures/entity_icon/citizen/default/custommale1_b.png"
        );
    }

    #[test]
    fn the_icon_reads_the_cache_only_once_it_has_been_filled() {
        // `:86-90` tests `!= null`, `:67-70` does not: the icon never fills it, so a
        // client that has drawn no body yet uses the entity's own style.
        assert_eq!(icon_style("medieval", None), "medieval");
        assert_eq!(icon_style("medieval", Some("")), "medieval");
        assert_eq!(icon_style("medieval", Some("nether")), "nether");
    }

    #[test]
    fn a_fresh_cache_recomputes_and_a_stored_one_does_not() {
        let mut cache = Cache::new();
        assert!(cache.is_dirty(), ":113 starts dirty");
        assert!(cache.worn().is_none());
        assert!(cache.needs_recompute("default", "_b"));
        cache.store("textures/entity/citizen/default/settlermale1_b.png".to_owned());
        assert!(!cache.is_dirty());
        assert!(!cache.needs_recompute("default", "_b"));
        // The suffix is part of the name: another one is another file.
        assert!(cache.needs_recompute("default", "_d"));
        // And another style is another folder.
        assert!(cache.needs_recompute("medieval", "_b"));
    }

    #[test]
    fn the_halloween_folder_rebuilds_on_every_call() {
        // The hole of `:273-286`, measured: the stored path is the `nether` one and
        // `DATA_STYLE` still says `default`, so `!contains("default")` is true for as
        // long as the session lasts — one rebuild per frame.
        let mut cache = Cache::new();
        cache.store("textures/entity/citizen/nether/settlermale1_b.png".to_owned());
        assert!(cache.needs_recompute("default", "_b"));
        assert!(cache.needs_recompute("default", "_b"), "and again");
        // The same path judged against the style it was actually built with is clean:
        // the cost is the mismatch between `DATA_STYLE` and `cachedHalloweenStyle`,
        // not the cache.
        assert!(!cache.needs_recompute("nether", "_b"));
    }

    #[test]
    fn an_empty_style_is_always_contained() {
        // `contains("")` is true, so a colony whose style is the empty string never
        // forces a rebuild through the style half of the guard.
        let mut cache = Cache::new();
        cache.store("textures/entity/citizen/default/bakermale1_b.png".to_owned());
        assert!(!cache.needs_recompute("", "_b"));
        assert!(!cache.needs_recompute("", ""));
    }

    #[test]
    fn a_refused_model_keeps_the_old_path_and_lowers_the_flag() {
        // `:249-254`: only the flag moves.
        let mut cache = Cache::new();
        cache.store("textures/entity/citizen/default/settlermale1_b.png".to_owned());
        cache.mark();
        cache.refused();
        assert!(!cache.is_dirty());
        assert_eq!(
            cache.worn(),
            Some("textures/entity/citizen/default/settlermale1_b.png")
        );
        assert!(!cache.needs_recompute("default", "_b"));
        // With nothing stored, the retry happens on every call — Java logs each time.
        let mut empty = Cache::new();
        empty.refused();
        assert!(empty.needs_recompute("default", "_b"));
    }

    #[test]
    fn a_derived_default_would_have_started_clean_and_this_one_does_not() {
        assert_eq!(Cache::default(), Cache::new());
        assert!(Cache::default().is_dirty());
    }

    #[test]
    fn a_server_never_builds_a_texture() {
        assert!(computes_texture(Side::Client));
        assert!(!computes_texture(Side::Server));
    }

    #[test]
    fn five_accessors_change_the_name_and_four_do_not() {
        let changing: Vec<Accessor> = Accessor::SYNCED
            .into_iter()
            .filter(|accessor| touches_texture(*accessor))
            .collect();
        assert_eq!(
            changing,
            vec![
                Accessor::Female,
                Accessor::Model,
                Accessor::Texture,
                Accessor::Suffix,
                Accessor::Style
            ]
        );
        // The four that only force a rebuild of the same string.
        let same: Vec<Accessor> = Accessor::SYNCED
            .into_iter()
            .filter(|accessor| !touches_texture(*accessor))
            .collect();
        assert_eq!(
            same,
            vec![
                Accessor::Colony,
                Accessor::Citizen,
                Accessor::Child,
                Accessor::RenderMetadata
            ]
        );
        assert!(!touches_texture(Accessor::Other("health")));
    }

    #[test]
    fn a_complete_style_is_four_hundred_and_twenty_four_files() {
        // 41 textured rows x 2 sexes x 4 suffixes x (6 rows of 3, 35 of 1).
        assert_eq!(expected_files(), 424);
        assert_eq!(expected_files(), FILES_PER_COMPLETE_STYLE);
        // And the arithmetic is the table's, not a literal: 53 model-sex-texture
        // triples times 8.
        assert_eq!(expected_files() / 8, 53);
    }

    #[test]
    fn the_eight_styles_hold_the_measured_three_thousand_four_hundred_forty_six() {
        let total: u32 = STYLES.iter().map(|row| u32::from(row.files)).sum();
        assert_eq!(total, 3446);
        assert_eq!(STYLES.len(), 8);
    }

    #[test]
    fn every_style_accounts_for_its_own_file_count() {
        // files = expected - missing + orphans, for each of the eight.
        for row in STYLES {
            assert_eq!(
                usize::from(row.files) + usize::from(row.missing) - usize::from(row.orphan),
                FILES_PER_COMPLETE_STYLE,
                "{}",
                row.name
            );
        }
    }

    #[test]
    fn the_measured_gaps_add_up_to_each_styles_missing_count() {
        for row in STYLES {
            let counted: u16 = gaps_of(row.name).map(|gap| gap.files).sum();
            assert_eq!(counted, row.missing, "{}", row.name);
        }
        assert_eq!(GAPS.len(), 5);
        // And every gap names a model the table declares: a gap on a path no row has
        // would be a typo nobody would notice.
        for gap in GAPS {
            assert!(
                crate::render::models::model_by_path(gap.model).is_some(),
                "{}",
                gap.model
            );
            assert!(style_is_shipped(gap.style), "{}", gap.style);
        }
    }

    #[test]
    fn four_styles_are_incomplete_and_every_folder_holds_orphans() {
        let incomplete: Vec<&str> = STYLES
            .iter()
            .filter(|row| row.missing > 0)
            .map(|row| row.name)
            .collect();
        assert_eq!(incomplete, vec!["hellenic", "medieval", "nordic", "undead"]);
        // No folder is exactly its own model list: each ships at least one PNG that
        // no model type and no index can ask for.
        assert_eq!(STYLES.iter().filter(|row| row.orphan > 0).count(), 8);
    }

    #[test]
    fn a_style_that_lacks_a_file_still_answers_both_paths() {
        // `medieval` ships the courier's eight files under `deliveryman*`, the layer
        // name, and the resolver asks for `courier*`: the file is absent and the
        // fallback is the one that draws — quietly, in the wrong style. `style_shipped`
        // cannot help, and that is the honest limit of this table: it says whether the
        // *folder* is one the mod ships, never whether a given file is in it.
        let gap = GAPS
            .iter()
            .find(|gap| gap.style == "medieval")
            .expect("a gap");
        assert_eq!(
            gap.model, "carpenter",
            "the measured absence of that style is the carpenter"
        );
        let courier = crate::render::models::model_by_path("courier").expect("a row");
        let reg = registry();
        let look = Look::wearing("minecolonies:courier", false);
        let chosen = choose(&reg, &look).expect("a row");
        let worn = wear(&chosen, &look, 0, SUFFIXES[0], "medieval").expect("one texture");
        match worn {
            Worn::File {
                primary,
                fallback,
                style_shipped,
            } => {
                assert_eq!(
                    primary,
                    "textures/entity/citizen/medieval/couriermale1_b.png"
                );
                assert_eq!(
                    fallback,
                    "textures/entity/citizen/default/couriermale1_b.png"
                );
                assert!(style_shipped, "the folder exists, the file does not");
            }
            Worn::Skin { uuid } => panic!("a model texture, not a skin: {uuid}"),
        }
        assert_eq!(courier.path, "courier");
    }

    #[test]
    fn a_model_texture_is_the_pair_render_builds() {
        let reg = registry();
        let look = Look::wearing("minecolonies:settler", true);
        let chosen = choose(&reg, &look).expect("a row");
        let worn = wear(&chosen, &look, 4, DEFAULT_SUFFIX, "default").expect("three textures");
        assert_eq!(
            worn,
            Worn::File {
                primary: "textures/entity/citizen/default/settlerfemale2_b.png".to_owned(),
                fallback: "textures/entity/citizen/default/settlerfemale2_b.png".to_owned(),
                style_shipped: true,
            }
        );
    }

    #[test]
    fn a_custom_skin_is_not_a_path_and_has_no_second_answer() {
        let reg = registry();
        let look = Look::visiting("minecolonies:baker", false, Some("0e4a1a0c"));
        let chosen = choose(&reg, &look).expect("a row");
        assert_eq!(
            wear(&chosen, &look, 0, DEFAULT_SUFFIX, "default"),
            Ok(Worn::Skin {
                uuid: "0e4a1a0c".to_owned()
            })
        );
        // And the citizen view never reaches it, whatever its uuid.
        let mut citizen_look = Look::wearing("minecolonies:baker", false);
        citizen_look.skin_uuid = Some("0e4a1a0c");
        let citizen = choose(&reg, &citizen_look).expect("a row");
        assert!(matches!(
            wear(&citizen, &citizen_look, 0, DEFAULT_SUFFIX, "default"),
            Ok(Worn::File { .. })
        ));
    }

    #[test]
    fn a_chosen_model_and_a_look_that_disagree_are_refused() {
        // Java reads both in one method; a caller that keeps one across a change of the
        // other is the only way to hand over a pair that disagrees, and the port names
        // it instead of drawing one of the two answers.
        let reg = registry();
        let plain = Look::wearing("minecolonies:baker", false);
        let skinned = Look::visiting("minecolonies:baker", false, Some("0e4a1a0c"));
        let model_choice = choose(&reg, &plain).expect("a row");
        let skin_choice = choose(&reg, &skinned).expect("a row");
        assert_eq!(
            wear(&model_choice, &skinned, 0, SUFFIXES[0], "default"),
            Err(Refusal::LookMismatch)
        );
        assert_eq!(
            wear(&skin_choice, &plain, 0, SUFFIXES[0], "default"),
            Err(Refusal::LookMismatch)
        );
        assert_eq!(
            Refusal::LookMismatch.name(),
            "model_registry.refusal.look_mismatch"
        );
    }
}
