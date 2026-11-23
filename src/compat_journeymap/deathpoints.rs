//! When a grave gets a waypoint, when that waypoint goes away, and who is
//! allowed to see it.
//!
//! Java reference: `v6/ColonyDeathpoints.java` (190 lines) and
//! `EventListener.java:82-89`.
//!
//! # The three questions, and where each one is answered
//!
//! | question | Java | here |
//! | --- | --- | --- |
//! | may this grave have a waypoint at all | `tryCreatingWaypoint`, `:164-189` | [`waypoint`] → `Result<Deathpoint, GraveRefusal>` |
//! | may **this player** see it | `:87-88` | [`may_place`] → `Result<(), SeenRefusal>` |
//! | when does it go away | `:90-110`, `:126-141`, `EventListener.java:57-58` | [`Expiry`] |
//!
//! The cache itself — which colony remembers which grave — is
//! [`crate::compatibility::markers::Deathpoints`], which already carries
//! `updateGraves` (`sync`) and `updateChunk` (`pending_in`). This file adds the
//! two decisions that cache cannot make for itself: what the block on the ground
//! is, and who is looking.
//!
//! # Why a waypoint has to be *built*, and why that fails
//!
//! The grave's name is not in the network packet the client gets: it lives in
//! the grave **block entity**, in the loaded chunk
//! (`AbstractTileEntityGrave.getGraveData()`, `:173`). So a grave whose chunk is
//! unloaded has no waypoint until the chunk loads, and that is the whole reason
//! [`crate::compatibility::markers::Deathpoints`] has a `Pending` state and
//! `pending_in` exists: the client waits for `ChunkEvent.Load` and tries again
//! (`EventListener.java:61-72`).
//!
//! Three refusals, three different nights for the player: the chunk is not there
//! yet (retry on load), the block is not a grave any more (never retry), the
//! grave lost its data (never retry, and it is a bug on the server).
//!
//! # The waypoint is deliberately not persistent
//!
//! `WaypointFactory.createWaypoint(MOD_ID, pos, …, dimension, false)` (`:179`) —
//! the last argument is *persistent*, and it is `false`. Nothing is written to
//! JourneyMap's waypoint file: the deathpoints are rebuilt from the colony's
//! grave list on every login, so a grave that expired while the player was away
//! does not leave a waypoint pointing at air. That is also why [`Expiry`] has
//! nothing to erase on disk.

use crate::colony::{Action, Colony};
use crate::compatibility::Documented;
use crate::compatibility::markers::{
    Deathpoint, DeathpointLabel, MarkerOptions, may_see_deaths,
};

/// The colour every grave waypoint takes: `waypoint.setColor(0x888888)` (`:182`)
/// — a grey that reads on both the light and the dark map styles.
pub const GRAVE_COLOUR: Documented<u32> = Documented::new(0x0088_8888, "ColonyDeathpoints.java:182");

/// The icon's declared size: `setIconTextureSize(16, 16)` (`:181`).
pub const GRAVE_ICON_SIZE: Documented<(u32, u32)> =
    Documented::new((16, 16), "ColonyDeathpoints.java:181");

/// What is at the grave's position, as the four answers
/// `tryCreatingWaypoint` can see (`:158-186`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum BlockAt {
    /// `colony.getWorld().getChunk(x, z, ChunkStatus.FULL, false)` answered
    /// `null` (`:159-161`): the chunk is not loaded on the client, so nothing can
    /// be read and the waypoint waits for `ChunkEvent.Load`.
    Unloaded,
    /// A block entity that is not `AbstractTileEntityGrave` (`:171`).
    Terrain,
    /// A grave whose `getGraveData()` answered `null` (`:173-174`): the block is
    /// a grave, its contents are not there yet or are corrupt.
    GraveWithoutData,
    /// A grave with its data.
    Grave {
        /// `getCitizenName()`, the name the waypoint is labelled with (`:177-178`).
        citizen: String,
        /// `getCitizenJobName()`: `null` when the citizen had no job, which
        /// selects the shorter label (`:176-178`).
        job: Option<String>,
    },
}

/// Why a grave has no waypoint. Each variant is one `return null` of
/// `tryCreatingWaypoint` (`:161`, `:174`, `:188`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum GraveRefusal {
    /// The chunk is not loaded: **retry when it loads** (`EventListener.java:70`).
    ChunkNotLoaded,
    /// No grave block there: nothing to retry, the grave is gone.
    NotAGrave,
    /// A grave with no data: nothing to retry either, and the server owes a fix.
    NoGraveData,
}

impl GraveRefusal {
    /// Whether a later `ChunkEvent.Load` can change the answer — the difference
    /// between "not yet" and "never" (`:159-161` vs `:171`, `:174`).
    pub fn is_retryable(self) -> bool {
        matches!(self, GraveRefusal::ChunkNotLoaded)
    }
}

/// The waypoint of a grave, or the reason there is none (`:164-189`).
///
/// The label is the one Java chooses: with a job, `deathpoint_namejob` and two
/// arguments; without, `deathpoint_name` and one (`:176-178`).
pub fn waypoint(at: [i32; 3], block: BlockAt) -> Result<Deathpoint, GraveRefusal> {
    match block {
        BlockAt::Unloaded => Err(GraveRefusal::ChunkNotLoaded),
        BlockAt::Terrain => Err(GraveRefusal::NotAGrave),
        BlockAt::GraveWithoutData => Err(GraveRefusal::NoGraveData),
        BlockAt::Grave { citizen, job } => Ok(Deathpoint {
            at,
            label: match job {
                Some(job) => DeathpointLabel::NameJob { name: citizen, job },
                None => DeathpointLabel::Name(citizen),
            },
        }),
    }
}

/// Why this player sees no deathpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum SeenRefusal {
    /// `!colony.getPermissions().hasPermission(player, Action.MAP_DEATHS)`
    /// (`ColonyDeathpoints.java:87`).
    NotPermitted,
    /// `!JourneymapOptions.getDeathpoints(options)` (`:88`): the player turned
    /// the layer off.
    OptionOff,
}

/// May this player see this colony's deathpoints?
/// `hasPermission(player, MAP_DEATHS) && getDeathpoints(options)` (`:87-88`).
///
/// The two are one `permitted` in Java because both branches remove every
/// waypoint (`:94`); the port keeps them apart because they are repaired
/// differently — a permission is granted by a colony officer, an option is a
/// checkbox the player already owns.
///
/// **The permission is not the border's.** `MAP_DEATHS` is held by `Owner` and
/// `Officer` only, where `MAP_BORDER` is in every stock rank's list
/// (`crate::colony::permissions`): a friendly neighbour sees the shape of your
/// land and never where your citizens died, which is the whole point of having
/// two bits.
pub fn may_place(colony: &Colony, player: u128, options: &MarkerOptions) -> Result<(), SeenRefusal> {
    if !may_see_deaths(colony, player) {
        return Err(SeenRefusal::NotPermitted);
    }
    if !options.deathpoints {
        return Err(SeenRefusal::OptionOff);
    }
    Ok(())
}

/// What happens to the remembered graves, not to the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum CacheEffect {
    /// The entry leaves the cache as well as the map: the grave is gone, the
    /// permission is gone, the layer is off, or the player logged out.
    Dropped,
    /// The waypoints leave the map and the cache **keeps** them, so coming back
    /// to the dimension does not have to find the graves again
    /// (`ColonyDeathpoints.unload`, `:56-70`: `setValue(null)`, `iterator` not
    /// used).
    Kept,
}

/// The six ways a deathpoint ends, each with the line that ends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Expiry {
    /// The grave is no longer in the colony's grave list — it was looted, or its
    /// timer ran out. `!graves.contains(key)` (`:94`).
    GraveGone,
    /// `MAP_DEATHS` was taken away (`:87`).
    NotPermitted,
    /// The player unticked `deathpoints` (`:88`).
    OptionOff,
    /// The colony ceased to exist: `getColonyView` answered `null` and Java
    /// removes every waypoint of it (`:128-141`).
    ColonyGone,
    /// The player logged out: the cache is wiped and the map is told to drop the
    /// whole mod (`EventListener.java:57-58`).
    LoggedOut,
    /// JourneyMap stopped mapping this dimension (`JourneymapPlugin.java:68-70`).
    MappingStopped,
}

impl Expiry {
    /// Every way a deathpoint ends, in the order the file meets them.
    pub const ALL: [Expiry; 6] = [
        Expiry::GraveGone,
        Expiry::NotPermitted,
        Expiry::OptionOff,
        Expiry::ColonyGone,
        Expiry::LoggedOut,
        Expiry::MappingStopped,
    ];

    /// What the cache does.
    ///
    /// Only a stopped mapping keeps the graves: `unload` nulls the waypoints and
    /// nothing else. A logout **wipes** the cache, because the next server may be
    /// another world with the same colony ids.
    pub fn cache(self) -> CacheEffect {
        match self {
            Expiry::MappingStopped => CacheEffect::Kept,
            Expiry::GraveGone
            | Expiry::NotPermitted
            | Expiry::OptionOff
            | Expiry::ColonyGone
            | Expiry::LoggedOut => CacheEffect::Dropped,
        }
    }

    /// The Java line that ends a deathpoint this way.
    pub fn source(self) -> &'static str {
        match self {
            Expiry::GraveGone => "ColonyDeathpoints.java:94",
            Expiry::NotPermitted => "ColonyDeathpoints.java:87",
            Expiry::OptionOff => "ColonyDeathpoints.java:88",
            Expiry::ColonyGone => "ColonyDeathpoints.java:128-141",
            Expiry::LoggedOut => "EventListener.java:57-58",
            Expiry::MappingStopped => "JourneymapPlugin.java:68-70",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Rank, Refusal};

    const FOUNDER: u128 = 1;
    const OFFICER: u128 = 2;
    const FRIEND: u128 = 3;
    const STRANGER: u128 = 4;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Aurore", "minecraft:overworld", [0, 64, 0], FOUNDER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony
    }

    #[test]
    fn a_grave_with_a_job_names_both_and_one_without_names_one() {
        // `:176-178`.
        let with_job = waypoint(
            [16, 70, 32],
            BlockAt::Grave {
                citizen: "Ada".to_owned(),
                job: Some("Farmer".to_owned()),
            },
        )
        .expect("a grave with data always builds");
        assert_eq!(with_job.at, [16, 70, 32]);
        assert_eq!(
            with_job.label,
            DeathpointLabel::NameJob {
                name: "Ada".to_owned(),
                job: "Farmer".to_owned()
            }
        );
        let without_job = waypoint(
            [16, 70, 32],
            BlockAt::Grave {
                citizen: "Bob".to_owned(),
                job: None,
            },
        )
        .expect("a grave with data always builds");
        assert_eq!(without_job.label, DeathpointLabel::Name("Bob".to_owned()));
    }

    #[test]
    fn an_unloaded_chunk_is_the_only_refusal_worth_retrying() {
        // `:159-161` returns null and `ChunkEvent.Load` asks again; `:171` and
        // `:174` never do.
        assert_eq!(waypoint([0, 64, 0], BlockAt::Unloaded), Err(GraveRefusal::ChunkNotLoaded));
        assert_eq!(waypoint([0, 64, 0], BlockAt::Terrain), Err(GraveRefusal::NotAGrave));
        assert_eq!(
            waypoint([0, 64, 0], BlockAt::GraveWithoutData),
            Err(GraveRefusal::NoGraveData)
        );
        assert!(GraveRefusal::ChunkNotLoaded.is_retryable());
        assert!(!GraveRefusal::NotAGrave.is_retryable());
        assert!(!GraveRefusal::NoGraveData.is_retryable());
    }

    #[test]
    fn the_owner_and_the_officer_see_the_graves() {
        // `MAP_DEATHS` is in `Owner`'s and `Officer`'s list only.
        let colony = colony();
        assert_eq!(may_place(&colony, FOUNDER, &MarkerOptions::default()), Ok(()));
        assert_eq!(may_place(&colony, OFFICER, &MarkerOptions::default()), Ok(()));
    }

    #[test]
    fn a_friend_and_a_stranger_see_the_border_but_not_the_graves() {
        // `crate::compatibility::markers::may_see_border` and `may_see_deaths` are
        // two different bits: `Rank::Friend` holds `MAP_BORDER` and not
        // `MAP_DEATHS` (`Permissions.java:175-215`).
        let colony = colony();
        assert!(crate::compatibility::markers::may_see_border(&colony, FRIEND));
        assert_eq!(
            may_place(&colony, FRIEND, &MarkerOptions::default()),
            Err(SeenRefusal::NotPermitted)
        );
        assert!(crate::compatibility::markers::may_see_border(&colony, STRANGER));
        assert_eq!(
            may_place(&colony, STRANGER, &MarkerOptions::default()),
            Err(SeenRefusal::NotPermitted)
        );
    }

    #[test]
    fn the_option_is_asked_after_the_permission() {
        // `:87` then `:88`: a refused player is refused for the first reason.
        let colony = colony();
        let off = MarkerOptions {
            deathpoints: false,
            ..MarkerOptions::default()
        };
        assert_eq!(may_place(&colony, FOUNDER, &off), Err(SeenRefusal::OptionOff));
        assert_eq!(may_place(&colony, FRIEND, &off), Err(SeenRefusal::NotPermitted));
        // And the bit really is missing: the refusal names the rank and the action.
        assert_eq!(
            colony.may(FRIEND, Action::MapDeaths),
            Err(Refusal::LacksAction {
                rank: Rank::Friend,
                action: Action::MapDeaths
            })
        );
        assert_eq!(colony.may(FRIEND, Action::MapBorder), Ok(()));
    }

    #[test]
    fn six_ways_to_end_and_only_a_stopped_mapping_keeps_the_graves() {
        // `unload` (`:56-70`) nulls the waypoints and keeps the keys; every other
        // end drops the entry or the whole cache.
        assert_eq!(Expiry::ALL.len(), 6);
        let kept: Vec<Expiry> = Expiry::ALL
            .into_iter()
            .filter(|expiry| expiry.cache() == CacheEffect::Kept)
            .collect();
        assert_eq!(kept, vec![Expiry::MappingStopped]);
        assert_eq!(Expiry::LoggedOut.cache(), CacheEffect::Dropped);
        assert_eq!(Expiry::GraveGone.cache(), CacheEffect::Dropped);
    }

    #[test]
    fn every_expiry_names_its_java_line() {
        for expiry in Expiry::ALL {
            let source = expiry.source();
            assert!(source.contains(".java:"), "{expiry:?} has no line: {source}");
        }
    }

    #[test]
    fn the_waypoint_keeps_the_grey_and_the_sixteen_pixel_icon() {
        // `:181-182`.
        assert_eq!(GRAVE_COLOUR.value, 0x0088_8888);
        assert_eq!(GRAVE_ICON_SIZE.value, (16, 16));
        assert_eq!(
            Deathpoint::ICON,
            "minecolonies:textures/icons/grave_icon.png",
            "the same icon, cited by the marker model"
        );
    }
}
