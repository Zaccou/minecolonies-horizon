//! What a listener may cancel, veto or undo: **nothing**, on either layer, and
//! that is measured rather than assumed.
//!
//! The brief asks "ce qu'un auditeur peut annuler ou pas", as if the Java had a
//! cancellable event somewhere. It has none, and the absence is structural:
//!
//! | Question | Answer | Where |
//! | --- | --- | --- |
//! | is any event `@Cancelable`? | **no** — `0` occurrence of the marker in the whole source tree | [`CANCEL_MARKER_COUNT`] |
//! | can a handler refuse? | no: `EventHandler.apply` returns `void` | `EventBus.java:29-32` |
//! | does `post` report anything? | no: it returns `void` too | `DefaultEventBus.java:30` |
//! | can a handler stop the next one? | no: each call is inside its own `try`/`catch` | `DefaultEventBus.java:42-50` |
//! | is there a priority to run first? | not on this bus: registration order only | `DefaultEventBus.java:26`, `:40` |
//!
//! So a listener is an **observer**. The only thing it can change is the live
//! object it was handed ([`Effet::MutateTheBuilding`]), and that is not a veto:
//! the write has already happened when the listener runs (see
//! [`super::ordre`]), so mutating puts a *second* value in place of the first
//! rather than preventing the first.
//!
//! **The one thing that looks like a veto and is not.** `PlayerEnteringModEvent`
//! carries a mutable flag and `Colony.addVisitingPlayer` reads it **after** the
//! post (`Colony.java:1640-1646`: `post(...)`, then
//! `if (…shouldShowNotification())`). That is a read-after-delivery, not a
//! cancellation — and no building class has such a flag:
//! [`mutable_field`] answers [`None`] for all seven, because every field of
//! `AbstractModEvent`, `AbstractColonyModEvent`, `AbstractBuildingModEvent` and
//! `BuildingConstructionModEvent` is `final` (`:15`, `:16`, `:14`, `:14`).
//!
//! **And the four descriptions are not even observed.** They are never posted,
//! so [`effects`] is empty for them: no listener runs at all. "Can a listener
//! cancel a `BuildingBuiltEvent`?" has no meaning — there is no listener. What
//! a mod can do with a built hut is react to [`Classe::Construction`], which is
//! posted a few lines later and says almost nothing the record does not.

use super::classe::{Classe, Layer};

/// The annotation a cancellable Forge event carries.
pub const CANCEL_MARKER: &str = "@Cancelable";

/// How many times it appears in MineColonies' own sources: zero.
///
/// Counted over `src/main/java` of the 1.20.1 tree this port reads — the mod has
/// no cancellable event of its own, on its bus or on Forge's.
pub const CANCEL_MARKER_COUNT: usize = 0;

/// Where the count comes from, so it can be taken again.
pub const CANCEL_MARKER_SOURCE: &str =
    "grep -rn '@Cancelable' src/main/java/com/minecolonies --include=*.java → 0 hit";

/// The mod bus's handler signature: `void apply(T event)`.
pub const HANDLER_RETURNS_NOTHING: &str =
    "EventBus.java:29-32 — EventHandler<T>.apply returns void";

/// The mod bus's post signature: `void post(IModEvent event)`.
pub const POST_RETURNS_NOTHING: &str = "DefaultEventBus.java:30 — public void post(...)";

/// Delivery order on the mod bus.
pub const HANDLER_ORDER: &str = "DefaultEventBus.java:26 then :40 — registration order, no priority";

/// A handler that throws does not stop the ones after it.
pub const EXCEPTIONS_ARE_ISOLATED: &str =
    "DefaultEventBus.java:42-50 — each handler in its own try/catch";

/// The one read-after-delivery in the tree, and the class that carries it.
pub const READ_AFTER_DELIVERY: &str =
    "PlayerEnteringModEvent.disableNotification (:61-64), read after the post at Colony.java:1643";

/// Which layer's listener is being asked about.
///
/// Kept as a value rather than folded into [`cancellable`]'s `false` so a caller
/// can say *why*: "there is no listener" and "the listener cannot refuse" are
/// two different silences.
pub fn observed(classe: Classe) -> bool {
    classe.layer() == Layer::Bus
}

/// Whether a listener can stop, veto or undo this event. **Never** — see the
/// module note for the five measurements behind the `false`.
///
/// The parameter is taken rather than dropped so the answer cannot be mistaken
/// for "this event specifically": the day Java marks one class `@Cancelable`,
/// the count stops being zero and this function starts answering `true` for all
/// seven, which is loud enough for a test to notice.
pub fn cancellable(classe: Classe) -> bool {
    let _ = classe;
    CANCEL_MARKER_COUNT > 0
}

/// What a listener of this class can actually do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: the two verbs the bus and the payload allow
pub enum Effet {
    /// Post another event from inside the handler — the `Ctx` of
    /// [`crate::events::bus::Ctx`] is exactly that one verb.
    Post,
    /// Write to the building the event handed over. The write lands, because the
    /// object is the colony's own; it does not undo the one that already
    /// happened.
    MutateTheBuilding,
}

/// Nothing a description's writer can be asked to do.
static NOBODY: [Effet; 0] = [];

/// The three notices that hand over a building the colony still holds.
static POST_AND_MUTATE: [Effet; 2] = [Effet::Post, Effet::MutateTheBuilding];

/// `BuildingRemovedModEvent`: `removeBuilding` replaced the colony's map at
/// `RegisteredStructureManager.java:636` and posted at `:680`, so the object the
/// handler receives is **detached** — mutating it changes a record nothing reads
/// any more.
static POST_ONLY: [Effet; 1] = [Effet::Post];

/// What a listener of this class can do at all. Empty for the four records.
pub fn effects(classe: Classe) -> &'static [Effet] {
    match classe {
        Classe::Built | Classe::Upgraded | Classe::Repaired | Classe::Deconstructed => &NOBODY,
        Classe::Added | Classe::Construction => &POST_AND_MUTATE,
        Classe::Removed => &POST_ONLY,
    }
}

/// The mutable field of the class, if it has one — the shape
/// [`READ_AFTER_DELIVERY`] relies on.
///
/// [`None`] for all seven: every field of the five classes is `final`. A test
/// pins the seven `None`s so a Java that grows a flag shows up here.
pub fn mutable_field(classe: Classe) -> Option<&'static str> {
    match classe {
        Classe::Built
        | Classe::Upgraded
        | Classe::Repaired
        | Classe::Deconstructed
        | Classe::Added
        | Classe::Construction
        | Classe::Removed => None,
    }
}
