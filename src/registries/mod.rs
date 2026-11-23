//! The two registries of the port that answer "what does this body get", and one
//! widget that answers "what does this icon show next".
//!
//! **One sentence.** A model registry keyed by a model id, a navigation registry
//! keyed by a class of body, and the rotating icon of the research tree — each
//! with the key it takes, the refusal it names when the key is unknown, and the
//! fallback Java silently applies instead.
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`model_type`] | which of the 42 rows an id names, from each of the three call sites | `IModelTypeRegistry` (38), `ModelTypeRegistry` (30) |
//! | [`path_navigation`] | which navigator a body gets, and the five tunings applied after | `IPathNavigateRegistry` (21), `PathNavigateRegistry` (38) |
//! | [`rotating_icon`] | what the research tree's icon shows, and when it turns | `RotatingItemIcon` (113) |
//!
//! # What was already there, and what these files add
//!
//! **`crate::model_registry` already held the map.** `registry.rs` has
//! [`crate::model_registry::registry::Registry`] — registration that reports a
//! replacement, a lookup that refuses a malformed, bare or foreign id by name —
//! and `choice.rs` already resolves a frame's model and texture, the `custom`
//! skin override included. [`model_type`] adds the two things neither file could
//! add on its own: **the singleton** (`IModelTypeRegistry.getInstance()`, which
//! nothing in the port owned, so `choice::choose` had no registry to be handed)
//! and **the three call sites as a table**, each with the line it copies and
//! what it does when the id is unknown — a log and an old texture for one, a
//! `NullPointerException` for the other two.
//!
//! **`crate::pathfinding` had no registry at all**, and that is not an omission
//! of the port: the mod registers **zero** rules (measured below). [`path_navigation`]
//! carries the registry anyway — it is the API a third-party mod extends — and
//! beside it the table that actually decides a navigator today: the five
//! `getNavigation()` bodies.
//!
//! **`crate::render::above` already draws badges over a head**, but nothing of
//! the rotating icon: [`rotating_icon`] is new, and it is GUI, not world.
//!
//! # Three premises of the brief, checked against the source
//!
//! 1. **"celui qui associe un type d'entité à son modèle de rendu" — the key is a
//!    model id, not an entity type.** `register` puts under `type.getName()`
//!    (`ModelTypeRegistry.java:20-23`) and `getModelType` reads the same id
//!    (`:26-29`); every caller passes `citizen.getModelType()`, a
//!    `ResourceLocation` written by `CitizenJobHandler.setModelDependingOnJob`
//!    (ported in [`crate::citizen_handlers::job`]). The entity-type → id step
//!    happens **before** the registry, on the job handler, and is not part of
//!    either of the two files this module ports.
//! 2. **"celui qui associe un type d'entité à sa navigation" — nothing registers
//!    into it.** `registerNewPathNavigate` (`IPathNavigateRegistry.java:18`) has
//!    **one** implementation (`PathNavigateRegistry.java:23-29`) and **zero**
//!    call sites in `minecolonies-src` (grep over the whole tree: the interface,
//!    the class, and the five `getNavigateFor` callers — no `register`). So
//!    `getNavigateFor` always answers `DEFAULT` (`:18`, `:31-38`), and what
//!    distinguishes a citizen's navigator from a pirate's is the body that asks:
//!    each of the five `getNavigation()` methods tunes the returned navigator.
//!    [`path_navigation`] ports both halves and says which is which.
//! 3. **"sa période" — the field is milliseconds, the javadoc says ticks.**
//!    `duration` is `2000` (`RotatingItemIcon.java:27`) and `drawSelf` compares it
//!    with `System.currentTimeMillis()` (`:82-83`), while `setDuration`'s javadoc
//!    announces "ticks … defaults to 40 (2 seconds), minimum of 1 tick" (`:62-64`).
//!    The code is right and the doc is wrong twice over — 40 ticks *is* 2 seconds
//!    and 2 000 *is* 2 000 ms, so nothing misbehaves, but a caller who reads the
//!    doc and passes `40` gets a 40 ms icon. [`rotating_icon::DEFAULT_DURATION`]
//!    is in milliseconds and says so.
//!
//! # The chain
//!
//! ```text
//! CitizenJobHandler.setModelDependingOnJob     crate::citizen_handlers::job
//!   writes MODEL_ID  "minecolonies:farmer"
//!        |
//!        v
//! model_type::client()           42 rows, loaded once      IModelTypeRegistry
//!        |
//!        +--> CallSite::Render    -> choice::choose  (row + layer + texture source)
//!        +--> CallSite::Texture   -> Registry::get   (row, or log-and-keep in Java)
//!        +--> CallSite::MapIcon   -> texture::icon   (the 4x4 PNG of the colony map)
//!
//! AbstractEntityCitizen.getNavigation()      crate::registries::path_navigation
//!   -> Registry::selection(body)   (Java: always DEFAULT, 0 rules registered)
//!   -> Profile of the calling class  (the five tunings)
//!   -> Stuck, with the server's raidersbreakblocks
//! ```
//!
//! **No host call anywhere in this module**, like `pathfinding` and `inventory`:
//! it holds rules and values, and the caller supplies the positions, the world
//! and the clock. `MANQUANT.md` lists what a wasm mod cannot reach — a
//! `PathNavigation` object, a `Mob` predicate, `System.currentTimeMillis` — with
//! what each was for.

pub mod model_type;
pub mod path_navigation;
pub mod rotating_icon;
