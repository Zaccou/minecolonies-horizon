//! What names and locates a hut: the four answers of `ICommonBuilding` that do not
//! need the schematic, and the two names `IBuilding` adds.
//!
//! Java reference: `api/colony/buildings/ICommonBuilding.java:20` (level),
//! `:28` (`getPosition`), `:35` (`getBuildingType`), `:58` (`getColony`), `:64`
//! (`getPrestige`), and `api/colony/buildings/IBuilding.java:56` (`getCustomName`),
//! `:65` (`getBuildingDisplayName`).
//!
//! **The display rule is one branch, and it is Java's.** `getBuildingDisplayName`
//! answers the player's name when there is one and the **type's translation key**
//! otherwise (`core/colony/buildings/AbstractBuilding.java:241-248`) — not the
//! schematic path, not the block's name. The key itself is
//! `"com." + namespace + ".building." + path`
//! (`api/colony/buildings/registry/BuildingEntry.java:124-127`), which
//! [`crate::wire_click::fields::display_key`] already builds; this module calls it
//! rather than spelling a second copy.
//!
//! **An empty name is "no name", not a nameless hut.** Java writes the field
//! unconditionally on save (`AbstractBuilding.java:382`) and reads it back as is,
//! so `""` is the state of every hut nobody renamed. [`Identity::is_named`] is the
//! question a UI asks, and it is `!custom.is_empty()` rather than `Option`.
//!
//! **Prestige is carried, never computed.** The score is a reading of the blueprint
//! (`AbstractBuilding.java:979-991`, `SchemAnalyzerUtil`), which needs the
//! structure; the port keeps the saved number and says so instead of inventing a
//! formula (`crate::building::Building::prestige`).

use crate::building::{Building, Kind};
use crate::colony::Colony;

/// The identity of one hut, as any side may read it.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Identity {
    /// The registry path, `minecolonies:builder`: what the `type` key of a saved
    /// building holds (`api/util/constant/NbtTagConstants.java:140`).
    pub key: String,
    /// The name a UI draws: the player's, or the type's translation key.
    pub display: String,
    /// The player's name, empty when none was given — Java's `getCustomName`.
    pub custom: String,
    /// Where the hut stands. The position **is** the identity: Java's building
    /// registry is keyed by it (`RegisteredStructureManager.java:566`).
    pub at: [i32; 3],
    /// The score the hut was saved with; see the module note.
    pub prestige: i32,
    /// The colony the hut belongs to, when the caller could reach it. `None` is
    /// Java's `getColony()` answering a colony whose manager was not attached yet,
    /// which happens while a hut is being read back.
    pub colony: Option<i32>,
}

impl Identity {
    /// The identity of `building`, in the colony `colony` when one was given.
    pub fn of(building: &Building, colony: Option<&Colony>) -> Identity {
        Identity {
            key: building.kind().path(),
            display: display_name(building.custom_name(), building.kind()),
            custom: building.custom_name().to_owned(),
            at: building.at(),
            prestige: building.prestige(),
            colony: colony.map(|colony| colony.id),
        }
    }

    /// Whether a player named this hut (`!getCustomName().isEmpty()`).
    pub fn is_named(&self) -> bool {
        !self.custom.is_empty()
    }

    /// The kind, when the path still names one this port registers.
    ///
    /// A path that does not is [`super::Refusal::UnknownKind`]'s job at the read
    /// side; here the identity is already built and the answer is honestly `None`.
    pub fn kind(&self) -> Option<Kind> {
        Kind::from_path(&self.key)
    }
}

/// `IBuilding.getBuildingDisplayName` (`AbstractBuilding.java:241-248`): the
/// player's name when it is not empty, the type's translation key otherwise.
///
/// **Why the key and not the schematic name.** `IBuildingView`'s default body says
/// "the custom name (if any) or the type-based name"
/// (`api/colony/buildings/views/IBuildingView.java:70-75`) and calls
/// `getBuildingType().getTranslationKey()`; the server-side body does the same. The
/// schematic name (`getSchematicName`) is a *different* answer — it is the folder
/// the blueprint lives in (`BuildingMysticalSite.java:34-37` returns `mysticalsite`)
/// and a UI that showed it would show a path.
pub fn display_name(custom: &str, kind: Kind) -> String {
    if custom.is_empty() {
        crate::wire_click::fields::display_key(kind)
    } else {
        custom.to_owned()
    }
}

/// The name to show for the hut a save records under `kind`: its registry path, as
/// [`Identity::key`] holds it.
///
/// **Why not [`display_name`].** Java's
/// `BuildingBasedRequester.getRequesterDisplayName`
/// (`BuildingBasedRequester.java:97-102`) asks the building for a translatable
/// component; the port has no `Component`, and the record a colony keeps
/// ([`crate::colony::Building`]) carries the registry path and **no custom name**,
/// so the only name it can answer is the one the hut is filed under — the same
/// compromise `requests::Requester::building` and
/// `ui_window_13::select_request::requester_name` already make.
///
/// **A path this port does not register comes back as it stands.** The hut exists
/// in the colony, so hiding its name would be worse than showing one a newer
/// version knows; the read side that must recognise the kind is
/// [`Identity::kind`]'s job, not this one's.
pub fn saved_name(kind: &str) -> String {
    match Kind::from_path(kind) {
        Some(kind) => kind.path(),
        None => kind.to_owned(),
    }
}
