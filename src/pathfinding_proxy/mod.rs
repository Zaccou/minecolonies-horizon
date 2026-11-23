//! The walk proxy: **which way a body is sent to a target**, and what happens
//! when it cannot simply walk there.
//!
//! **The three files, and why this is a second module.** Java's
//! `proxy/AbstractWalkToProxy.java` (320 lines), `EntityCitizenWalkToProxy.java`
//! (303) and `GeneralEntityWalkToProxy.java` (56) are not a search: they decide
//! *how* one target is walked. The arithmetic of that decision — the twenty-block
//! threshold, the chain of intermediate colony points, the weighted choice of the
//! next one — is already carried by
//! [`crate::entity_pathfinding::proxy_walk::waypoint`], and this module does not
//! repeat it: it supplies the half that needs the body, the world and the
//! colony, and it calls that chain.
//!
//! | Question | Where | Java |
//! | --- | --- | --- |
//! | which proxy a body gets, and which points it may use | [`choose`] | `EntityCitizenWalkToProxy.java:48-62`, `GeneralEntityWalkToProxy.java:30-48` |
//! | there, walking, teleported, or nothing moves | [`arrival`] | `EntityUtils.java:263-303`, `EntityCitizenWalkToProxy.java:290-302` |
//! | where a teleported body is put | [`spawn`] | `EntityUtils.java:175-216`, `BlockPosUtil.java:1035-1120` |
//! | the whole call, and what its answer means to the AI | [`proxy`] | `AbstractWalkToProxy.java:84-141`, `AbstractEntityAIBasic.java:896-911` |
//! | the miner's shaft chain | not ported, **named** | `EntityCitizenWalkToProxy.java:99-231` — `MANQUANT.md` §1 |
//!
//! **The one decision Java hides in a boolean.** `isLivingAtSiteWithMove` is
//! called for its *side effect* — it moves the body — and the answer is thrown
//! away on the proxy hop (`AbstractWalkToProxy.java:134-140`). Two of the
//! branches are not a walk at all: a body further than `TELEPORT_RANGE = 512`
//! (`EntityUtils.java:46`) is **moved outright** to the nearest valid standing
//! spot (`:270-286`), and a citizen whose navigator has not finished is
//! **not moved at all** (`EntityCitizenWalkToProxy.java:295`). So the port
//! answers [`proxy::Step`] instead of a `bool`, and each variant names one of
//! those outcomes.
//!
//! **What a caller does with it.** `AbstractEntityAIBasic.walkWithProxy`
//! (`:896-911`) turns `true` into "stop the navigator and work" and `false` into
//! "delay `DELAY_RECHECK` ticks and ask again"; [`proxy::after`] is that
//! mapping, with both constants.
//!
//! **What this module refuses, by name.** A target at the origin `(0, 0, 0)` is
//! Java's "no target" (`EntityUtils.java:265-268`); Java answers `false` and is
//! asked again every tick forever, the port refuses at the entrance
//! ([`proxy::Refused::Origin`]) because it costs nothing to say why. A colony
//! whose chunk is not loaded is a refusal a mod needs and Java does not: its
//! `getChunkAt` (`ColonyManager.java:483`) *loads* the chunk, and a mod reading
//! an unloaded one gets `None` (`host/levels.rs:330`).
//!
//! **No path, no search.** Nothing here plans a route: the proxy hands the
//! navigator a *position* and lets it walk. A caller that wants a route asks
//! [`crate::pathfinding::plan`] (or `proxy_walk::plan_through` for the doors) and
//! gets that module's [`crate::pathfinding::Refusal`]; the two layers meet only
//! at the position they both speak in.
//!
//! **No host call anywhere in this module**, like `pathfinding` and
//! `entity_pathfinding`: it holds rules and values, the caller supplies the world
//! ([`spawn::SpawnWorld`]) and the colony ([`choose::ColonyFacts`]), which is what
//! lets every rule below be tested with no game and no wasm.

mod arrival;
mod choose;
mod proxy;
mod spawn;

#[cfg(test)]
mod fake;

pub use arrival::{
    Arrival, Body, Gate, MIDDLE_BLOCK_OFFSET, MOVE_RANGE, MOVE_SPEED, TELEPORT_RANGE, arrive,
    move_to, within,
};
pub use choose::{
    Colony, ColonyFacts, Hut, Job, Kind, NoPoints, Points, Specialisation, Work, specialised,
};
pub use proxy::{
    After, DELAY_RECHECK, DEFAULT_RANGE_FOR_DELAY, Demand, Proxy, Refused, Scene, Step, Waiting,
    after,
};
pub use spawn::{SCAN_RADIUS, SpawnWorld, find_around, spawn_near};

/// The origin, as Java spells it: `x == 0 && y == 0 && z == 0` is "there is no
/// target" (`EntityUtils.java:265-268`), not a position in the world.
pub const ORIGIN: crate::pathfinding::Pos = [0, 0, 0];
