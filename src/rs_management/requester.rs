//! Who asks, from where, and which building answers once the ask is over.
//!
//! Java reference: `core/colony/requestsystem/requesters/BuildingBasedRequester.java`
//! (125 lines), `IBuildingBasedRequester.java` (20: one method, `getBuilding`),
//! `factories/BuildingBasedRequesterFactory.java` (79: the same eight methods every
//! factory in this system has), `api/colony/requestsystem/requester/IRequester.java`
//! (an id, a location, two notifications and a display name) and
//! `api/colony/requestsystem/location/ILocation.java` (`:19-36`: a position in a
//! dimension, and whether one location is reachable from another).
//!
//! **What a `BuildingBasedRequester` is for.** A request records *who asked*
//! (`AbstractRequest.java` keeps an `IRequester`), and the requester a building files
//! with is not the building object: it is a **stub** holding a location and a token,
//! which looks its building up when it is needed and caches it
//! (`BuildingBasedRequester.java:33`, `:111-124`). That indirection is what lets a
//! request outlive the building object across a reload: the location is written to
//! the save, the building is found again from it.
//!
//! **The port's requester is the same stub, with one difference stated.** Java's
//! `ILocation` is a `BlockPos` and a `ResourceKey<Level>`
//! (`location/ILocation.java:19-28`), written by `StaticLocation` as a **packed
//! long** under `Pos` and a string under `Dim`
//! (`locations/StaticLocation.java:118-119`, `:156-157`). The port keeps the two
//! names and writes `Pos` as three ints `{x, y, z}`, because the packed long is
//! vanilla `BlockPos.asLong` — not in the reference tree — and because every other
//! position in this crate is written that way (`requests/nbt.rs:22-25`,
//! `colony/nbt.rs`). A `Pos` written here is therefore **not** readable by Java and
//! vice versa; `RAPPORT.md` §5 says so, and no rule depends on the encoding.
//!
//! **The lazy lookup caches and never invalidates, and that is Java's rule.**
//! `updateBuilding` returns the moment `building != null` (`:113-116`), so a stub
//! that has found its building keeps it even if the hut is broken or replaced —
//! `building` is a plain field with no setter. The port keeps it (a request filed by
//! a hut that is then destroyed must still resolve to *that* hut's record, not to the
//! hut that replaced it) and a test pins it.
//!
//! **`getBuilding` answers `Optional.empty`, and the two notifications swallow it.**
//! `onRequestedRequestComplete` and `onRequestedRequestCancelled` both go through
//! `ifPresent` (`:86-95`), so a stub with no building is a silent no-op; only
//! `getRequesterDisplayName` says something, the literal `<UNKNOWN>`
//! (`:97-102`). [`Reach`] is that difference made visible: a caller can tell "the
//! building was told" from "nobody was there" instead of both looking like success.
//!
//! **The factory's "no context" rule disappears by construction.** Java's
//! `getNewInstance` throws when `context.length != 0` (`:37-40`) because the
//! `Object...` signature cannot say it takes nothing else. [`BuildingRequester::for_building`]
//! takes a building, a dimension and a token source and nothing else, so the case
//! cannot be written.

use mod_api::{Compound, Tag, Text};

use crate::base::ident::Site;
use crate::colony::{Building, Colony};
use crate::colony_requests::{Token, Tokens};
use crate::requests::Requester;

use super::Refusal;

/// The address a stub stands at — Java's `ILocation`, and the request system's own
/// type (`requestsystem_location/address.rs:136`), re-exported so a caller of this
/// module names the same type the request system does.
///
/// **No second copy.** The struct this module used to declare held the same two
/// values as `Location::Fixed(Site)`; the local one is gone, so
/// `rs_management::Location` and `requestsystem_location::Location` cannot drift.
pub use crate::requestsystem_location::Location;

/// The compound a requester writes its location under
/// (`BuildingBasedRequester.java:25`).
pub const KEY_LOCATION: &str = "Location";
/// The compound it writes its token under (`:26`).
pub const KEY_ID: &str = "Id";
/// `StaticLocation`'s position key (`locations/StaticLocation.java:118`).
pub const KEY_POS: &str = "Pos";
/// `StaticLocation`'s dimension key (`:119`).
pub const KEY_DIM: &str = "Dim";
/// The most significant half of a saved token (`token/AbstractTokenFactory.java:18`).
pub const KEY_TOKEN_MSB: &str = "Id_MSB";
/// The least significant half (`:19`).
pub const KEY_TOKEN_LSB: &str = "Id_LSB";
/// `SerializationIdentifierConstants.BUILDER_BASED_REQUESTER_ID = 14`
/// (`api/util/constant/SerializationIdentifierConstants.java:22`), which is what
/// tells the factory controller which factory wrote the stub.
pub const SERIAL: i16 = 14;
/// What a requester with no building displays (`BuildingBasedRequester.java:101`).
pub const UNKNOWN: &str = "<UNKNOWN>";

/// The address a factory builds for `at` in `dimension` — the `ILocation` made out
/// of the building's position and its colony's dimension
/// (`BuildingBasedRequesterFactory.java:36-44`) — or [`Refusal::NoDimension`] for an
/// empty name.
///
/// **Built through the enum's own `Fixed` arm, not through [`Location::fixed`].** A
/// requester saves its address as three ints under `Pos` (see the module doc), so
/// the packed-long grid that `requestsystem_location::payload` enforces — and that
/// [`Location::fixed`] applies — is not this encoding's rule: three ints hold any
/// coordinate. The empty name is still refused by name: Java cannot build an
/// `ILocation` without a `ResourceKey<Level>` (`ILocation.java:27-28`), and an empty
/// name is the port's version of that.
fn location_at(at: [i32; 3], dimension: &str) -> Result<Location, Refusal> {
    if dimension.trim().is_empty() {
        return Err(Refusal::NoDimension);
    }
    Ok(Location::Fixed(Site::new(dimension, at)))
}

/// What a notification reached.
///
/// Java's two notifications return nothing, and a stub with no building returns
/// early inside `ifPresent` (`BuildingBasedRequester.java:86-95`) — so "told the
/// hut" and "told nobody" are the same `void`. Naming the two outcomes is the
/// smallest change that makes a missing building visible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: either a building was found or it was not
pub enum Reach<'a> {
    /// The building at the location, which the caller should tell.
    Building(&'a Requester),
    /// No building: Java does nothing here.
    Nobody,
}

impl Reach<'_> {
    /// Whether anybody was reached.
    pub fn reached(&self) -> bool {
        matches!(self, Reach::Building(_))
    }
}

/// The stub a building files its requests with — Java's `BuildingBasedRequester`.
///
/// Two saved fields (a location and a token) and one cached lookup (the building).
/// Everything the request system asks a requester — its id, where it stands, what it
/// is called, and the two notifications — goes through here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingRequester {
    location: Location,
    id: Token,
    /// The building, once found. Never invalidated: see the module doc.
    building: Option<Requester>,
}

impl BuildingRequester {
    /// A stub for `location`, identifying itself as `id` — the constructor
    /// (`BuildingBasedRequester.java:35-39`). The building is not looked up yet: the
    /// stub has no colony in hand until somebody asks it with one.
    pub fn new(location: Location, id: Token) -> BuildingRequester {
        BuildingRequester { location, id, building: None }
    }

    /// What the factory builds: a stub for `building` in `dimension`, with a fresh
    /// token — `getNewInstance` (`BuildingBasedRequesterFactory.java:34-46`), which
    /// makes an `ILocation` from the building's position and its colony's dimension,
    /// then asks the controller for one token.
    ///
    /// The token is taken from the colony's source
    /// (`colony_requests::token::Tokens`, the port's `ITokenHandler`), so a stub and
    /// a request draw from the same sequence and cannot collide.
    pub fn for_building(
        building: &Building,
        dimension: &str,
        tokens: &mut Tokens,
    ) -> Result<BuildingRequester, Refusal> {
        let location = location_at(building.at, dimension)?;
        Ok(BuildingRequester::new(location, tokens.take()))
    }

    /// The requester's identity — `getId` (`IRequester.java:20`).
    pub fn id(&self) -> Token {
        self.id
    }

    /// Where it stands — `getLocation` (`:26-28`).
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The building, if it has already been found. `None` before the first lookup.
    pub fn building(&self) -> Option<&Requester> {
        self.building.as_ref()
    }

    /// Find the building and remember it — `getBuilding` (`:104-109`) driving
    /// `updateBuilding` (`:111-124`).
    ///
    /// `None` when the stub has no building yet **and** the colony does not have one
    /// at the location. A stub that already found its building answers it whatever
    /// the colony says now: `updateBuilding` returns on `building != null` before it
    /// even looks at the colony (`:113-116`), which is the rule the module doc
    /// explains and a test pins.
    pub fn resolve<'a>(&'a mut self, colony: Option<&Colony>) -> Option<&'a Requester> {
        if self.building.is_some() {
            return self.building.as_ref();
        }
        let colony = colony?;
        let at = self.location.site()?.at;
        let found = colony.building_at(at)?;
        self.building = Some(Requester::new(&found.kind, found.at));
        self.building.as_ref()
    }

    /// The request is complete: who is to be told —
    /// `onRequestedRequestComplete` (`:85-89`).
    pub fn complete<'a>(&'a mut self, colony: Option<&Colony>) -> Reach<'a> {
        match self.resolve(colony) {
            Some(building) => Reach::Building(building),
            None => Reach::Nobody,
        }
    }

    /// The request was overruled or cancelled: who is to be told —
    /// `onRequestedRequestCancelled` (`:91-95`).
    pub fn cancelled<'a>(&'a mut self, colony: Option<&Colony>) -> Reach<'a> {
        match self.resolve(colony) {
            Some(building) => Reach::Building(building),
            None => Reach::Nobody,
        }
    }

    /// What to call it — `getRequesterDisplayName` (`:97-102`).
    ///
    /// Java returns a `MutableComponent`: the building's own requester answers a
    /// translated job name, and a stub with no building answers `Component.literal("<UNKNOWN>")`.
    /// The port returns [`Text`] — the same component, `Text::literal`
    /// (`horizon-mod-vocab/src/text/mod.rs:218-222`) — and answers the building's
    /// registry name, because that is the only name a `Requester` carries
    /// (`requests/request.rs:112-122`). The translation key a job name would need
    /// lives in `assets/minecolonies/lang/`; `MANQUANT.md` M-2 says so.
    pub fn display_name(&mut self, colony: Option<&Colony>) -> Text {
        match self.resolve(colony) {
            Some(building) => Text::literal(building.building.as_str()),
            None => Text::literal(UNKNOWN),
        }
    }

    /// The saved form — `serialize` (`:49-57`): the location compound, then the token
    /// compound.
    pub fn to_compound(&self) -> Compound {
        Compound::from([
            (KEY_LOCATION.into(), location_tag(&self.location)),
            (KEY_ID.into(), token_tag(self.id)),
        ])
    }

    /// Read a stub back — `deserialize` (`:41-47`). `None` when either compound is
    /// missing or unreadable: a stub without its location or its identity is a stub
    /// nothing can find again, and Java's `getCompound(key)` would answer an empty
    /// compound and build a requester at nowhere.
    pub fn from_compound(data: &Compound) -> Option<BuildingRequester> {
        let location = location_of(data.get(&KEY_LOCATION.into())?)?;
        let id = token_of(data.get(&KEY_ID.into())?)?;
        Some(BuildingRequester::new(location, id))
    }
}

/// The `Location` compound a stub writes: `Pos` as three ints, `Dim` as the name.
/// See the module doc — this is the one place the port's encoding differs from
/// `StaticLocation.java:156-157`, and it is what a save written before the address
/// type was shared still holds.
fn location_tag(location: &Location) -> Tag {
    match location {
        Location::Fixed(site) => Tag::compound([
            (
                KEY_POS,
                Tag::compound([
                    ("x", Tag::Int(site.at[0])),
                    ("y", Tag::Int(site.at[1])),
                    ("z", Tag::Int(site.at[2])),
                ]),
            ),
            (KEY_DIM, Tag::String(site.dimension.as_str().into())),
        ]),
        // `EntityLocation.Factory.serialize` writes the id and nothing else
        // (`:174-181`). A requester is never built on one — the factory always makes
        // a `StaticLocation` (`BuildingBasedRequesterFactory.java:42`) — but `new`
        // takes any address, and dropping a caller-built stub's id would be worse
        // than writing it.
        Location::Tracked(entity) => token_tag(*entity),
    }
}

/// The address a `Location` compound holds. `None` when a coordinate, the dimension,
/// or the dimension's name is missing or foreign — a requester at the origin of
/// nowhere is not a requester.
///
/// The shape decides, as in `requestsystem_location::address_in`: the `Pos`/`Dim`
/// pair this module writes (three ints under `Pos`, not the packed long) or the two
/// id halves a tracked address writes.
fn location_of(tag: &Tag) -> Option<Location> {
    if tag.get(KEY_POS).is_some() || tag.get(KEY_DIM).is_some() {
        let position = tag.get(KEY_POS)?;
        let at = [int(position, "x")?, int(position, "y")?, int(position, "z")?];
        let dimension = match tag.get(KEY_DIM) {
            Some(Tag::String(name)) => name.to_string_lossy(),
            _ => return None,
        };
        return location_at(at, &dimension).ok();
    }
    Some(Location::tracked(token_of(tag)?))
}

/// A token written the way `AbstractTokenFactory` writes one: two longs under
/// `Id_MSB` and `Id_LSB` (`token/AbstractTokenFactory.java:42-43`).
fn token_tag(token: Token) -> Tag {
    Tag::compound([
        (KEY_TOKEN_MSB, Tag::Long(token.msb())),
        (KEY_TOKEN_LSB, Tag::Long(token.lsb())),
    ])
}

/// The token a tag holds, or `None` when a half is missing or not a long.
fn token_of(tag: &Tag) -> Option<Token> {
    let msb = match tag.get(KEY_TOKEN_MSB) {
        Some(Tag::Long(value)) => *value,
        _ => return None,
    };
    let lsb = match tag.get(KEY_TOKEN_LSB) {
        Some(Tag::Long(value)) => *value,
        _ => return None,
    };
    Some(Token::from_halves(msb, lsb))
}

/// An integer under `key`, in whichever width it was saved — Java's `getInt` reads
/// a byte, a short or an int, and this is the same tolerance `requests/nbt.rs:78-84`
/// keeps for every other number in the crate.
fn int(tag: &Tag, key: &str) -> Option<i32> {
    match tag.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        Some(Tag::Byte(value)) => Some(i32::from(*value)),
        Some(Tag::Short(value)) => Some(i32::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::requestsystem_location::NoWorld;

    const HUT: [i32; 3] = [10, 64, 10];
    const OTHER: [i32; 3] = [40, 70, -6];
    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const BUILDER: &str = "minecolonies:blockhutbuilder";

    fn colony() -> Colony {
        let mut colony = Colony::new(1, "Bois-le-Duc", OVERWORLD, [0, 64, 0], 7);
        colony.buildings.push(Building::new(BUILDER, HUT, 3));
        colony
    }

    fn address(at: [i32; 3], dimension: &str) -> Location {
        location_at(at, dimension).expect("a named dimension")
    }

    fn stub() -> BuildingRequester {
        BuildingRequester::new(address(HUT, OVERWORLD), Token::new(3))
    }

    /// T-0048's requirement, stated as a test: the address the requester holds is
    /// the request system's own type, not a copy of it.
    #[test]
    fn requester_address_uses_requestsystem_location() {
        let stub = stub();
        // The annotation is the proof: the field is `requestsystem_location::Location`.
        let address: &crate::requestsystem_location::Location = stub.location();
        assert_eq!(address, &Location::Fixed(Site::new(OVERWORLD, HUT)));
        assert_eq!(address.site().map(|site| site.at), Some(HUT));
        // The empty dimension is still a refusal by name, never an `Option`
        // (`ILocation.java:27-28`: Java cannot build one without a `ResourceKey`).
        assert_eq!(location_at(HUT, ""), Err(Refusal::NoDimension));
    }

    #[test]
    fn a_stub_writes_its_address_under_the_two_java_keys() {
        let stub = BuildingRequester::new(address(OTHER, OVERWORLD), Token::new(8));
        let data = stub.to_compound();
        let location = data.get(&KEY_LOCATION.into()).expect("BuildingBasedRequester.java:25");
        assert!(location.get(KEY_POS).is_some(), "StaticLocation.java:118");
        assert_eq!(
            location.get(KEY_DIM),
            Some(&Tag::String(OVERWORLD.into())),
            "StaticLocation.java:119 — the dimension as a name"
        );
        assert_eq!(BuildingRequester::from_compound(&data), Some(stub));
    }

    #[test]
    fn a_location_without_a_dimension_is_refused_and_unreadable_ones_are_none() {
        assert_eq!(location_at(HUT, ""), Err(Refusal::NoDimension));
        assert_eq!(location_at(HUT, "   "), Err(Refusal::NoDimension));
        let full = location_tag(&address(HUT, OVERWORLD));
        let no_pos = Tag::compound([(KEY_DIM, Tag::String(OVERWORLD.into()))]);
        let no_dim = Tag::compound([("Pos", Tag::compound([("x", Tag::Int(1))]))]);
        let empty_dim = Tag::compound([
            ("Pos", Tag::compound([("x", Tag::Int(1)), ("y", Tag::Int(2)), ("z", Tag::Int(3))])),
            (KEY_DIM, Tag::String("".into())),
        ]);
        let wrong_kind = Tag::compound([
            ("Pos", Tag::compound([("x", Tag::Int(1)), ("y", Tag::Int(2)), ("z", Tag::Int(3))])),
            (KEY_DIM, Tag::Int(4)),
        ]);
        assert_eq!(location_of(&full), Some(address(HUT, OVERWORLD)));
        assert_eq!(location_of(&no_pos), None);
        assert_eq!(location_of(&no_dim), None);
        assert_eq!(location_of(&empty_dim), None, "an empty name names nothing");
        assert_eq!(location_of(&wrong_kind), None);
        assert_eq!(location_of(&Tag::Int(1)), None, "not even a compound");
    }

    /// A record written **before** the address type was shared: the compound below
    /// is spelled out by hand, not produced by `to_compound`, so the test would go
    /// red if this ticket changed the saved form.
    #[test]
    fn a_record_written_before_this_ticket_still_reads_back() {
        let handwritten = Compound::from([
            (
                KEY_LOCATION.into(),
                Tag::compound([
                    (
                        KEY_POS,
                        Tag::compound([
                            ("x", Tag::Int(-3)),
                            ("y", Tag::Int(71)),
                            ("z", Tag::Int(1208)),
                        ]),
                    ),
                    (KEY_DIM, Tag::String(NETHER.into())),
                ]),
            ),
            (
                KEY_ID.into(),
                Tag::compound([
                    (KEY_TOKEN_MSB, Tag::Long(0x0123_4567_89ab_cdef)),
                    (KEY_TOKEN_LSB, Tag::Long(-42)),
                ]),
            ),
        ]);
        let read = BuildingRequester::from_compound(&handwritten).expect("a save written before T-0048");
        assert_eq!(read.location(), &Location::Fixed(Site::new(NETHER, [-3, 71, 1208])));
        assert_eq!(read.id(), Token::from_halves(0x0123_4567_89ab_cdef, -42));
    }

    #[test]
    fn reachability_is_the_dimension_and_nothing_else() {
        // StaticLocation.java:67-70 — the position is not compared at all.
        let here = address(HUT, OVERWORLD);
        let far = address([100_000, -20, 100_000], OVERWORLD);
        let elsewhere = address(HUT, NETHER);
        let world = NoWorld;
        assert!(here.is_reachable_from(&far, &world), "a thousand blocks away is reachable");
        assert!(far.is_reachable_from(&here, &world));
        assert!(
            !here.is_reachable_from(&elsewhere, &world),
            "one block over in another dimension is not"
        );
        assert!(!elsewhere.is_reachable_from(&here, &world));
        assert!(here.is_reachable_from(&here, &world));
    }

    #[test]
    fn a_stub_answers_its_identity_and_where_it_stands_before_any_lookup() {
        let stub = stub();
        assert_eq!(stub.id(), Token::new(3), "getId (IRequester.java:20)");
        assert_eq!(stub.location().site().map(|site| site.at), Some(HUT));
        assert_eq!(
            stub.location().site().map(|site| site.dimension.as_str()),
            Some(OVERWORLD)
        );
        assert_eq!(stub.building(), None, "nothing has been looked up yet");
    }

    #[test]
    fn resolving_finds_the_hut_at_the_location_and_caches_it() {
        let mut stub = stub();
        let colony = colony();
        let found = stub.resolve(Some(&colony)).expect("the hut is there");
        assert_eq!(found.building, BUILDER);
        assert_eq!(found.at, HUT);
        // The cache: the colony no longer has the hut, and the stub still answers it
        // — `updateBuilding` returns on `building != null` (BuildingBasedRequester.java:113-116).
        let mut emptied = colony;
        emptied.buildings.clear();
        assert_eq!(stub.resolve(Some(&emptied)).map(|found| found.building.as_str()), Some(BUILDER));
        assert_eq!(stub.building().map(|found| found.at), Some(HUT));
    }

    #[test]
    fn a_stub_with_no_colony_or_no_hut_resolves_to_nothing() {
        let mut stub = BuildingRequester::new(address(OTHER, OVERWORLD), Token::new(4));
        assert_eq!(stub.resolve(None), None, "no colony, no building");
        let colony = colony();
        assert_eq!(stub.resolve(Some(&colony)), None, "the colony has no hut at OTHER");
        assert_eq!(stub.building(), None, "and nothing was cached");
        assert_eq!(
            stub.resolve(Some(&colony)),
            None,
            "asking again does not invent one"
        );
    }

    #[test]
    fn the_two_notifications_say_whether_anybody_was_reached() {
        // BuildingBasedRequester.java:86-95 — `ifPresent`, so a missing building is a
        // silent no-op in Java.
        let mut stub = stub();
        let colony = colony();
        let reached = stub.complete(Some(&colony));
        assert!(reached.reached());
        assert_eq!(
            reached,
            Reach::Building(&Requester::new(BUILDER, HUT)),
            "the requester the building filed with"
        );
        assert!(stub.cancelled(Some(&colony)).reached());

        let mut nowhere = BuildingRequester::new(address(OTHER, OVERWORLD), Token::new(5));
        assert_eq!(nowhere.complete(Some(&colony)), Reach::Nobody);
        assert_eq!(nowhere.cancelled(None), Reach::Nobody);
        let nobody: Reach<'_> = Reach::Nobody;
        assert!(!nobody.reached());
    }

    #[test]
    fn the_display_name_is_the_buildings_and_unknown_when_there_is_none() {
        let mut stub = stub();
        let colony = colony();
        assert_eq!(
            stub.display_name(Some(&colony)),
            Text::literal(BUILDER),
            "the building's own name, as a literal component"
        );
        let mut nowhere = BuildingRequester::new(address(OTHER, OVERWORLD), Token::new(6));
        assert_eq!(
            nowhere.display_name(Some(&colony)),
            Text::literal(UNKNOWN),
            "BuildingBasedRequester.java:101 — Component.literal(\"<UNKNOWN>\")"
        );
        assert_eq!(UNKNOWN, "<UNKNOWN>");
    }

    #[test]
    fn the_factory_stakes_a_fresh_token_and_the_location_of_the_hut() {
        // BuildingBasedRequesterFactory.java:34-46 — `getPosition()`, the colony's
        // dimension, then one fresh token. No context to pass, so the `context.length
        // != 0` throw (:37-40) has nothing to refuse.
        let hut = Building::new(BUILDER, OTHER, 2);
        let mut tokens = Tokens::new();
        let first = BuildingRequester::for_building(&hut, OVERWORLD, &mut tokens).expect("named");
        let second = BuildingRequester::for_building(&hut, OVERWORLD, &mut tokens).expect("named");
        assert_eq!(first.location().site().map(|site| site.at), Some(OTHER));
        assert_eq!(
            first.location().site().map(|site| site.dimension.as_str()),
            Some(OVERWORLD)
        );
        assert_ne!(first.id(), second.id(), "one token per stub");
        assert_eq!(first.building(), None, "the factory does not look it up");
        assert_eq!(
            BuildingRequester::for_building(&hut, "", &mut tokens),
            Err(Refusal::NoDimension),
            "and takes no token when it refuses"
        );
        assert_eq!(
            tokens.take(),
            Token::new(3),
            "the refused call drew nothing: two stubs, then this one"
        );
    }

    #[test]
    fn a_stub_round_trips_and_a_half_written_one_is_refused() {
        let stub = BuildingRequester::new(
            address([-3, 71, 1208], NETHER),
            Token::new(0x0123_4567_89ab_cdef_fedc_ba98_7654_3210),
        );
        let data = stub.to_compound();
        assert_eq!(BuildingRequester::from_compound(&data), Some(stub.clone()));
        assert!(data.get(&KEY_LOCATION.into()).is_some(), "BuildingBasedRequester.java:25");
        assert!(data.get(&KEY_ID.into()).is_some(), ":26");
        // The token is two longs, as AbstractTokenFactory.java:42-43 writes it.
        let id = data.get(&KEY_ID.into()).expect("just written");
        assert_eq!(id.get(KEY_TOKEN_MSB), Some(&Tag::Long(stub.id().msb())));
        assert_eq!(id.get(KEY_TOKEN_LSB), Some(&Tag::Long(stub.id().lsb())));

        let mut no_id = data.clone();
        no_id.remove(&KEY_ID.into());
        assert_eq!(BuildingRequester::from_compound(&no_id), None);
        let mut no_location = data.clone();
        no_location.remove(&KEY_LOCATION.into());
        assert_eq!(BuildingRequester::from_compound(&no_location), None);
        let mut half_token = data.clone();
        half_token.insert(KEY_ID.into(), Tag::compound([(KEY_TOKEN_MSB, Tag::Long(1))]));
        assert_eq!(BuildingRequester::from_compound(&half_token), None, "Id_LSB is not optional");
        assert_eq!(BuildingRequester::from_compound(&Compound::new()), None);
        // The cache, separately: a stub that has found its hut still answers it when
        // no colony is passed at all (BuildingBasedRequester.java:113-116).
        let mut cached = BuildingRequester::new(address(HUT, OVERWORLD), Token::new(1));
        cached.resolve(Some(&colony())).expect("the hut is there");
        assert_eq!(
            cached.display_name(None),
            Text::literal(BUILDER),
            "the cache answers without a colony"
        );
    }

    #[test]
    fn the_factory_id_is_the_one_the_java_constants_hold() {
        // SerializationIdentifierConstants.java:22 — the row a save uses to know
        // which factory wrote this stub.
        assert_eq!(SERIAL, 14);
        for other in [15i16, 16, 23] {
            assert_ne!(SERIAL, other, "15, 16 and 23 are the three resolver factories");
        }
    }
}
