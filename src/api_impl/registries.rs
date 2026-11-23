//! The 19 registries `onRegistryNewRegistry` creates, in the order it creates them.
//!
//! `CommonMinecoloniesAPIImpl.java:206-326` is 120 lines of the same eight-line call,
//! and they are **not** interchangeable: creation starts with `equipmenttypes`
//! (`:209`) while the interface exposes the equipment registry next to last
//! (`IMinecoloniesAPI.java:104`). Two lists, both kept.
//!
//! **What a row is.** The port has no Forge registry — the content lives in typed
//! tables (`crate::manager_02::GUARDS`, `crate::jobs::kinds`, `crate::research::EFFECTS`).
//! A row records the **specification** Java passes to `RegistryBuilder`: the name,
//! the effective default key, and the three flags all 19 share (saving off,
//! modifiable, ids `0 .. Integer.MAX_VALUE - 1`). Creating them is what
//! `Api::on_registry_new_registry` does: validate the 19 names as `ResourceLocation`s
//! — the one thing the Java call checks — then open the slots.
//!
//! **The default key is where a copy-paste port goes wrong.** 13 registries get
//! `minecolonies:null`, `recipetypeentries` gets `minecolonies:classic` (`:272`), and
//! `guardtypes` gets **two** calls — `null` at `:239`, then `ModGuardTypes.KNIGHT_ID`
//! at `:242` — so its effective default is `minecolonies:knight`: the last
//! `setDefaultKey` wins, and a port that kept the first line would hand a third-party
//! mod a null guard type. **Four have no default key at all** (`craftingtypes` `:265`,
//! `researchrequirementtypes` `:276`, `researcheffecttypes` `:281`,
//! `researchcosttypes` `:286`) — that is what the file says, and [`Default::None`]
//! keeps it rather than inventing a `null`.

/// `.disableSaving()` on all 19 (`:212`, `:219`, …): a registry is rebuilt from code, never read back.
pub const SAVING: bool = false;

/// `.allowModification()` on all 19: another mod may add to them.
pub const MODIFIABLE: bool = true;

/// `.setIDRange(0, Integer.MAX_VALUE - 1)` on all 19 (`:214`, `:221`, …).
pub const ID_RANGE: (i32, i32) = (0, i32::MAX - 1);

/// Where the three flags above come from, in one citation.
pub const FLAGS_SOURCE: &str =
    "CommonMinecoloniesAPIImpl.java:212-214 and the 18 identical triples that follow";

/// The default key a registry really ends up with, after every `setDefaultKey`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four outcomes the file has
pub enum Default {
    /// `new ResourceLocation(Constants.MOD_ID, "null")` — 13 registries.
    Null,
    /// `…"classic"` — `recipetypeentries` (`:272`).
    Classic,
    /// `ModGuardTypes.KNIGHT_ID` (`:242`), which overwrote the `null` of `:239`.
    Knight,
    /// No `setDefaultKey` call — 4 registries.
    None,
}

impl Default {
    /// The full id the key names, or `None` where Java sets no key.
    pub fn id(self) -> Option<&'static str> {
        match self {
            Self::Null => Some("minecolonies:null"),
            Self::Classic => Some("minecolonies:classic"),
            Self::Knight => Some("minecolonies:knight"),
            Self::None => None,
        }
    }
}

/// One `event.create` call: the name it registers and the default key it gets.
pub struct Registry {
    /// The second argument of `new ResourceLocation(Constants.MOD_ID, …)`.
    pub path: &'static str,
    /// The key left after every `setDefaultKey`.
    pub default: Default,
    /// `fichier.java:ligne` — the `event.create` block, then the `setDefaultKey` line.
    pub source: &'static str,
}

/// The 19 calls, **in creation order** (`CommonMinecoloniesAPIImpl.java:209-325`).
pub static REGISTRIES: [Registry; 19] = [
    Registry { path: "equipmenttypes", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:209-215 (:210 name, :211 default)" },
    Registry { path: "buildings", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:216-222 (:217 name, :218 default)" },
    Registry { path: "buildingextensions", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:223-229 (:224 name, :225 default)" },
    Registry { path: "jobs", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:230-236 (:231 name, :232 default)" },
    Registry { path: "guardtypes", default: Default::Knight, source: "CommonMinecoloniesAPIImpl.java:237-244 (:238 name, :239 null, :242 knight)" },
    Registry { path: "interactionresponsehandlers", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:245-251 (:246 name, :247 default)" },
    Registry { path: "colonyeventtypes", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:252-257 (:253 name, :254 default)" },
    Registry { path: "colonyeventdesctypes", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:258-263 (:259 name, :260 default)" },
    Registry { path: "craftingtypes", default: Default::None, source: "CommonMinecoloniesAPIImpl.java:265-269 (:266 name, no default)" },
    Registry { path: "recipetypeentries", default: Default::Classic, source: "CommonMinecoloniesAPIImpl.java:270-275 (:271 name, :272 classic)" },
    Registry { path: "researchrequirementtypes", default: Default::None, source: "CommonMinecoloniesAPIImpl.java:276-280 (:277 name, no default)" },
    Registry { path: "researcheffecttypes", default: Default::None, source: "CommonMinecoloniesAPIImpl.java:281-285 (:282 name, no default)" },
    Registry { path: "researchcosttypes", default: Default::None, source: "CommonMinecoloniesAPIImpl.java:286-290 (:287 name, no default)" },
    Registry { path: "questobjectives", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:291-296 (:292 name, :293 default)" },
    Registry { path: "questrewards", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:297-302 (:298 name, :299 default)" },
    Registry { path: "questtriggers", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:303-308 (:304 name, :305 default)" },
    Registry { path: "questanswerresults", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:309-314 (:310 name, :311 default)" },
    Registry { path: "happinessfactortypes", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:315-320 (:316 name, :317 default)" },
    Registry { path: "happinessfunction", default: Default::Null, source: "CommonMinecoloniesAPIImpl.java:321-325 (:322 name, :323 default)" },
];

/// The spec of one registry by name, or `None` for a name the file never registers.
pub fn by_path(path: &str) -> Option<&'static Registry> {
    REGISTRIES.iter().find(|registry| registry.path == path)
}
