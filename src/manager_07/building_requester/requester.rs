//! Who asks: one hut, one identity, and the lookup that finds the hut again.
//!
//! Java reference: `core/colony/requestsystem/requesters/BuildingBasedRequester.java:29-124`
//! (the record, its six answers and the lazy lookup) and
//! `requesters/factories/BuildingBasedRequesterFactory.java:34-46` (how one is
//! built out of a building: its position, its colony's dimension, one fresh
//! token).
//!
//! **Three fields, and the fourth is Java's cache.** The record holds the colony
//! it was built for, the site (Java's `ILocation`), and the requester's identity;
//! `resolved` is the `building` field of `:33`, which Java fills on the first
//! lookup and never empties (`:113-116`). The colony is the one addition, and it
//! is the *factory's* knowledge kept rather than thrown away: Java reads
//! `building.getColony().getDimension()` at `BuildingBasedRequesterFactory.java:42`
//! and then stores nothing about the colony, which is why a lookup made in the
//! wrong colony cannot be noticed there (`Refusal::OtherColony`).
//!
//! **Two lookups, on purpose.** [`BuildingRequester::held`] answers today — what
//! stands at this position *now*. [`BuildingRequester::building`] answers what
//! Java answers, cache included, because that is the method the three callbacks
//! and the display name actually call (`:88`, `:94`, `:101`). A caller that wants
//! to know whether a request can still reach its hut asks `held`; a caller
//! replaying Java's own behaviour asks `building`. Both are tested against the
//! same demolished hut.

use crate::base::ident::{is_reachable, Site};
use crate::buildings_api::identity::saved_name;
use crate::colony::{Building, Colony};
use crate::colony_buildings::ModuleKey;
use crate::colony_requests::Token;
use crate::requests::Requester;

use super::Refusal;

/// The literal Java falls back to when the hut is gone: `Component.literal("<UNKNOWN>")`
/// (`BuildingBasedRequester.java:101`). Kept as a constant because the port has
/// no `Component` to build one from, and a caller that compares against a
/// hard-coded string would drift from the Java the day it changes.
pub const UNKNOWN_NAME: &str = "<UNKNOWN>";

/// What the lookup answers when it answers: the colony and the hut
/// (`BuildingBasedRequester.java:123`; `Colony.java:1368-1371`).
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    /// The colony the hut stands in — the one the lookup was made against, which
    /// Java takes from `manager.getColony()` (`:107`).
    pub colony: &'a Colony,
    /// The hut itself, borrowed from that colony's list.
    pub building: &'a Building,
}

/// Who asked, in full: the colony, the hut, and the module that raised it.
///
/// **The module is the port's own, and Java has none.** A requester is one per
/// building (`AbstractBuilding.java:173`), never one per module, and the module
/// that asks is not stored nor saved anywhere on this path. What the module
/// buys is a log line and a de-duplication key — "the builder's minimum-stock
/// module already asked for those planks" — so it is carried here, outside the
/// record and outside the save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// The colony the hut belongs to.
    pub colony: i32,
    /// The hut's registry name, as `crate::colony::Building::kind` stores it.
    pub building: String,
    /// The hut block, which is the building's identity in Java (`WorkManager.java:450`).
    pub at: [i32; 3],
    /// The module of that hut which raised the request.
    pub module: ModuleKey,
}

/// What `IBuildingBasedRequester` adds to `IRequester`: the hut, found again
/// (`api/colony/requestsystem/requesters/IBuildingBasedRequester.java:10-20`).
///
/// **Five Java classes implement it, four of them resolvers**: the building
/// requester (`BuildingBasedRequester.java:21`), the two crafting resolvers
/// (`resolvers/core/AbstractCraftingRequestResolver.java:40`,
/// `resolvers/core/AbstractCraftingProductionResolver.java:32`) and the
/// building-dependent resolver
/// (`resolvers/core/AbstractBuildingDependentRequestResolver.java:21`). All four
/// write the same three lines — look up the colony's building at my own location
/// (`AbstractCraftingRequestResolver.java:86-94`) — and one condition the hut
/// version does not have: on the client side they answer empty without asking
/// (`:88-91`), because a client's colony has no buildings to ask. That condition
/// is a host fact (`getWorld().isClientSide`), so it is not in this trait; an
/// implementor that lives on a client answers [`Refusal::NoColony`] instead,
/// which is the same absence named.
pub trait BuildingBased {
    /// Where the asker stands — `IRequester.getLocation()`
    /// (`api/colony/requestsystem/requester/IRequester.java:28`), which is
    /// Java's `ILocation` and the port's `base::ident::Site`.
    fn site(&self) -> &Site;

    /// The hut at [`Self::site`], or the named reason there is none —
    /// `IBuildingBasedRequester.java:19`, `BuildingBasedRequester.java:105-109`.
    ///
    /// The token Java's signature also takes is **not** a parameter here: the
    /// body never reads it (`:105-109`).
    fn building(&mut self, colony: Option<&Colony>) -> Result<&Building, Refusal>;
}

/// Java's `BuildingBasedRequester`: the connection between a hut and the
/// request system (`BuildingBasedRequester.java:18-22`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingRequester {
    /// The colony this requester was built for — the factory knew it
    /// (`BuildingBasedRequesterFactory.java:42`) and Java then forgot it.
    colony: i32,
    /// Java's `location` (`:29`): the hut block, in the colony's dimension.
    site: Site,
    /// Java's `requesterId` (`:31`): one fresh token, never derived from the
    /// position or the kind.
    requester_id: Token,
    /// Java's `building` (`:33`): filled once, never emptied (`:113-116`).
    resolved: Option<Building>,
}

impl BuildingRequester {
    /// A requester from the three fields Java's constructor takes (`:35-39`),
    /// with the colony the factory read.
    pub fn new(colony: i32, site: Site, requester_id: Token) -> BuildingRequester {
        BuildingRequester {
            colony,
            site,
            requester_id,
            resolved: None,
        }
    }

    /// **The factory's rule** (`BuildingBasedRequesterFactory.java:42-45`): the
    /// location is the hut block in the colony's dimension, and the identity is
    /// a fresh token the caller supplies — a `UUID.randomUUID()` in Java
    /// (`:43`), a counter here (`colony_requests::Tokens`), for the reason
    /// `src/colony_requests/token.rs:23-28` states.
    pub fn on_building(colony: &Colony, at: [i32; 3], requester_id: Token) -> BuildingRequester {
        // `building.getPosition()` and `building.getColony().getDimension()`.
        BuildingRequester::new(colony.id, Site::new(colony.dimension.as_str(), at), requester_id)
    }

    /// The colony this requester belongs to.
    pub fn colony(&self) -> i32 {
        self.colony
    }

    /// Java's `getLocation` (`:78-83`), which is `@NotNull` there: the port has
    /// no null location, so the guard `updateBuilding` writes for one
    /// (`if (building != null || location == null)`, `:113`) cannot be reached
    /// here and is not written.
    pub fn site(&self) -> &Site {
        &self.site
    }

    /// `location.getInDimensionLocation()` (`:123`, `StaticLocation.java:43-46`):
    /// the position as it stands, for a static location.
    pub fn at(&self) -> [i32; 3] {
        self.site.at
    }

    /// `location.getDimension()` (`:55-58`) — the colony's dimension, since the
    /// factory builds the location from it (`BuildingBasedRequesterFactory.java:42`).
    pub fn dimension(&self) -> &str {
        self.site.dimension.as_str()
    }

    /// Java's `getId` (`:73-76`).
    pub fn id(&self) -> Token {
        self.requester_id
    }

    /// The hut Java's cache holds, if the first lookup already found one
    /// (`:33`, `:113-116`). `None` means "not asked yet", not "gone".
    pub fn cached(&self) -> Option<&Building> {
        self.resolved.as_ref()
    }

    /// Forgets the cached hut. **The port's own**, and the line to read before
    /// trusting `building`: Java has no invalidation at all, so a demolished hut
    /// keeps answering through `building` (`:113-116`) and only a rebuild that
    /// runs the factory again clears it (`AbstractBuilding.java:1310-1319`).
    pub fn forget(&mut self) {
        self.resolved = None;
    }

    /// **Today's answer**: the colony and the hut standing at this requester's
    /// position, or the named reason there is none.
    ///
    /// Four checks, in this order:
    ///
    /// 1. the colony this requester was built for is the one supplied — a port
    ///    guard, see [`Refusal::OtherColony`];
    /// 2. the two are in the same dimension — the rule
    ///    `ILocation.isReachableFromLocation` states (`StaticLocation.java:66-70`)
    ///    and nothing on Java's lookup path calls, see [`Refusal::Elsewhere`];
    /// 3. the position is looked up in that colony's building map, which is the
    ///    Java lookup itself: an **exact** `BlockPos` key, no radius, no
    ///    "nearest" (`:123`, `ICommonRegisteredStructureManager.java:48-51`);
    /// 4. a miss is [`Refusal::NotInColony`], the one answer Java gives for both
    ///    "demolished" and "never here" (`:123` answers null for both).
    pub fn held<'a>(&self, colony: &'a Colony) -> Result<Held<'a>, Refusal> {
        if colony.id != self.colony {
            return Err(Refusal::OtherColony {
                owner: self.colony,
                given: colony.id,
            });
        }
        // The colony's dimension, at a position that is not its business: only
        // the name is compared, as `StaticLocation.java:66-70` compares it.
        let here = Site::new(colony.dimension.as_str(), colony.center);
        if !is_reachable(&self.site, &here) {
            return Err(Refusal::Elsewhere {
                at: self.site.at,
                dimension: self.site.dimension.as_str().to_owned(),
                colony: colony.dimension.clone(),
            });
        }
        match colony.building_at(self.site.at) {
            Some(building) => Ok(Held { colony, building }),
            None => Err(Refusal::NotInColony {
                colony: colony.id,
                at: self.site.at,
            }),
        }
    }

    /// **Java's answer**, cache included: the hut this requester found the first
    /// time, or a fresh lookup when it has not looked yet
    /// (`BuildingBasedRequester.java:105-124`).
    ///
    /// The two rules of `updateBuilding`, kept in its order:
    ///
    /// * `building != null` → return it, whatever the colony looks like now
    ///   (`:113-116`). This is why the brief's "a demolished hut is refused" holds
    ///   only for a requester that has not answered before; use [`Self::forget`]
    ///   — or [`Self::held`] — when the question is about now.
    /// * `colony == null` → empty, and **nothing is cached**, so the next call may
    ///   still succeed (`:118-121`).
    ///
    /// The hut is cloned into the cache because this port's colony hands out
    /// `&Building` from a `Vec`, where Java's map holds the live object; the port
    /// therefore keeps a *snapshot* — a level gained after the first lookup is
    /// invisible through this method, which Java's cache would show. [`Self::held`]
    /// has no such divergence.
    pub fn building(&mut self, colony: Option<&Colony>) -> Result<&Building, Refusal> {
        if self.resolved.is_none() {
            let Some(colony) = colony else {
                return Err(Refusal::NoColony);
            };
            let found = self.held(colony)?.building.clone();
            self.resolved = Some(found);
        }
        match self.resolved.as_ref() {
            Some(building) => Ok(building),
            // Unreachable: the branch above either filled the field or returned.
            // Answered as the refusal the live lookup would give rather than as a
            // panic — a library that panics on its own invariant is worse than one
            // that names the absence, and the rule says no `unwrap` in this port.
            None => Err(Refusal::NotInColony {
                colony: self.colony,
                at: self.site.at,
            }),
        }
    }

    /// The name Java's `getRequesterDisplayName` answers (`:97-102`): the hut's
    /// own when it can be reached, `<UNKNOWN>` when it cannot.
    ///
    /// Java asks the *building object* for a translatable component; the port has
    /// no `Component`, so the name comes from
    /// [`crate::buildings_api::identity::saved_name`] — the registry path the hut
    /// is filed under, which is what `requests::Requester::building` already
    /// carries too, and the same compromise
    /// `ui_window_13::select_request::requester_name`
    /// (`src/ui_window_13/select_request.rs:183-187`) made for a request. The rule
    /// is not replayed here: `crate::colony::Building` keeps no custom name, and
    /// `buildings_api::identity` is the module that owns what a hut is called.
    ///
    /// Reads through the cache, as Java does: a hut demolished after the first
    /// lookup still names itself here until [`Self::forget`].
    pub fn display_name(&mut self, colony: Option<&Colony>) -> String {
        match self.building(colony) {
            Ok(building) => saved_name(&building.kind),
            Err(_) => UNKNOWN_NAME.to_owned(),
        }
    }

    /// What a request carries: the hut's kind and position, which is the whole of
    /// `crate::requests::Requester` (`src/requests/request.rs:108-122`).
    ///
    /// This is the bridge the module exists for — `Request::new` takes one of
    /// these, and nothing else in the port can produce one from a hut without
    /// first proving the hut is there.
    pub fn requester(&mut self, colony: Option<&Colony>) -> Result<Requester, Refusal> {
        let building = self.building(colony)?;
        Ok(Requester::new(building.kind.as_str(), building.at))
    }

    /// Who asked, module included — see [`Origin`] for why the module is not in
    /// the record.
    pub fn origin(
        &mut self,
        colony: Option<&Colony>,
        module: ModuleKey,
    ) -> Result<Origin, Refusal> {
        // Read before the lookup borrows `self`: the hut comes back borrowed.
        let colony_id = self.colony;
        let building = self.building(colony)?;
        Ok(Origin {
            colony: colony_id,
            building: building.kind.clone(),
            at: building.at,
            module,
        })
    }
}

impl BuildingBased for BuildingRequester {
    fn site(&self) -> &Site {
        &self.site
    }

    fn building(&mut self, colony: Option<&Colony>) -> Result<&Building, Refusal> {
        BuildingRequester::building(self, colony)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::ItemName;
    use crate::requests::Request;

    const HUT: [i32; 3] = [10, 64, 10];
    const HUT_KIND: &str = "minecolonies:blockhutbuilder";
    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const OWNER: u128 = 1;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony.buildings.push(Building::new(HUT_KIND, HUT, 3));
        colony
    }

    fn planks() -> ItemName {
        ItemName::new("minecraft:oak_planks").expect("a valid name")
    }

    /// The holder answers the brief's first question: which colony, which hut,
    /// which module.
    #[test]
    fn the_holder_says_which_colony_which_hut_and_which_module() {
        let colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        assert_eq!(requester.colony(), 7);
        assert_eq!(requester.at(), HUT);
        assert_eq!(requester.dimension(), OVERWORLD);
        assert_eq!(requester.id(), Token::new(9), "getId, :73-76");

        let stock = requester
            .origin(Some(&colony), ModuleKey::MinStock)
            .expect("the hut stands where the requester says");
        let stats = requester
            .origin(Some(&colony), ModuleKey::StatsModule)
            .expect("the same hut, another module");
        assert_eq!(stock.colony, 7);
        assert_eq!(stock.building, HUT_KIND);
        assert_eq!(stock.at, HUT);
        assert_eq!(stock.module, ModuleKey::MinStock);
        assert_eq!(stock.at, stats.at, "one requester serves every module of the hut");
        assert_ne!(stock, stats, "and the module is what tells their requests apart");
    }

    /// The factory's two lines: the location is the hut block, the dimension is
    /// the colony's, and neither comes from the requester.
    #[test]
    fn the_location_is_the_hut_block_in_the_colonys_dimension() {
        // BuildingBasedRequesterFactory.java:42 — `building.getPosition()` and
        // `building.getColony().getDimension()`.
        let nether = Colony::new(7, "Bridgewater", NETHER, [0, 70, 0], OWNER);
        let requester = BuildingRequester::on_building(&nether, [4, 40, -8], Token::new(1));
        assert_eq!(requester.at(), [4, 40, -8], "getInDimensionLocation, StaticLocation.java:43-46");
        assert_eq!(requester.dimension(), NETHER, "the colony's dimension, not the caller's");
        assert_eq!(requester.site().at, [4, 40, -8]);
    }

    /// The headline test: a request emitted by a hut carries that hut and that
    /// colony, and nothing is invented on the way.
    #[test]
    fn a_request_from_a_hut_carries_that_hut_and_that_colony() {
        let colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));

        let held = requester.held(&colony).expect("the hut stands at its own position");
        assert_eq!(held.colony.id, 7, "the colony of the Java, :107");
        assert_eq!(held.building.kind, HUT_KIND, "and the building, :123");
        assert_eq!(held.building.at, HUT);
        assert_eq!(held.building.level, 3);

        // And what a request then stores: the hut's kind and position.
        let who = requester.requester(Some(&colony)).expect("the hut stands");
        assert_eq!(who, Requester::new(HUT_KIND, HUT));
        let request = Request::new(1, planks(), 8, 4, who).expect("a nonzero request");
        assert_eq!(request.requester().at, HUT);
        assert_eq!(request.requester().building, HUT_KIND);
        assert!(request.assigned_to().is_none(), "a fresh request belongs to nobody yet");
    }

    /// The lookup is the map read Java writes: an exact position, no radius.
    #[test]
    fn only_the_hut_block_itself_names_the_hut() {
        // ICommonRegisteredStructureManager.java:48-51 — `getBuildings().get(pos)`.
        let colony = colony();
        let one_block_away = BuildingRequester::on_building(&colony, [11, 64, 10], Token::new(2));
        assert_eq!(
            one_block_away.held(&colony).err(),
            Some(Refusal::NotInColony { colony: 7, at: [11, 64, 10] })
        );
        let same_column_one_floor_up =
            BuildingRequester::on_building(&colony, [10, 65, 10], Token::new(3));
        assert_eq!(
            same_column_one_floor_up.held(&colony).err(),
            Some(Refusal::NotInColony { colony: 7, at: [10, 65, 10] })
        );
    }

    /// The brief's second test: the same hut demolished is a named refusal, and
    /// no request can be born from it.
    #[test]
    fn a_demolished_hut_is_a_named_refusal_and_not_an_orphan() {
        let mut colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        assert!(requester.held(&colony).is_ok(), "the hut is there first");

        // The hut block is broken: the colony's list loses the entry, exactly as
        // `getBuildings()` loses the map key.
        colony.buildings.clear();

        assert_eq!(
            requester.held(&colony).err(),
            Some(Refusal::NotInColony { colony: 7, at: HUT })
        );
        // Nothing can be filed: the only way to a `requests::Requester` is the
        // lookup, so a demolished hut cannot name an owner for a request.
        assert_eq!(
            requester.requester(Some(&colony)).err(),
            Some(Refusal::NotInColony { colony: 7, at: HUT })
        );
    }

    /// Java's first guard: no colony, empty answer, nothing remembered
    /// (`:118-121`).
    #[test]
    fn no_colony_is_the_refusal_java_answers_with_an_empty_optional() {
        let colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        assert_eq!(requester.building(None).err(), Some(Refusal::NoColony));
        assert!(requester.cached().is_none(), "an unasked question fills no cache");
        assert_eq!(requester.display_name(None), UNKNOWN_NAME, ":101 without a colony either");
        assert!(requester.building(Some(&colony)).is_ok(), "and the next call may still succeed");
    }

    /// Java's cache, both halves: it keeps answering a hut that is gone, and
    /// `forget` is the invalidation Java does not have (`:113-116`).
    #[test]
    fn the_first_answer_is_kept_after_the_hut_is_gone() {
        let mut colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        assert!(requester.building(Some(&colony)).is_ok());
        assert_eq!(requester.cached().map(|hut| hut.kind.as_str()), Some(HUT_KIND));

        colony.buildings.clear();
        assert!(
            requester.building(Some(&colony)).is_ok(),
            ":113-116 — the cache answers, as Java's does"
        );
        assert_eq!(
            requester.held(&colony).err(),
            Some(Refusal::NotInColony { colony: 7, at: HUT }),
            "while the live lookup does not"
        );

        requester.forget();
        assert!(requester.cached().is_none());
        assert_eq!(
            requester.building(Some(&colony)).err(),
            Some(Refusal::NotInColony { colony: 7, at: HUT })
        );
    }

    /// The port's first guard: a requester built for one colony, looked up in
    /// another, is refused instead of naming the wrong hut.
    ///
    /// Java would answer the second colony's hut: the record holds no colony
    /// (`:29-31`) and the manager's is used (`:107`).
    #[test]
    fn a_requester_looked_up_in_another_colony_is_refused() {
        let mine = colony();
        let mut theirs = Colony::new(8, "Elsewhere", OVERWORLD, [200, 70, 200], OWNER);
        // The same coordinates: a hut of the other colony, which Java would answer.
        theirs.buildings.push(Building::new("minecolonies:blockhuttownhall", HUT, 1));

        let mut requester = BuildingRequester::on_building(&mine, HUT, Token::new(9));
        assert_eq!(
            requester.held(&theirs).err(),
            Some(Refusal::OtherColony { owner: 7, given: 8 })
        );
        assert_eq!(requester.display_name(Some(&theirs)), UNKNOWN_NAME);
        assert_eq!(
            requester.held(&mine).expect("its own colony").building.kind,
            HUT_KIND,
            "and the right colony still answers"
        );
    }

    /// The port's second guard: the dimension Java never compares.
    #[test]
    fn a_requester_in_another_dimension_than_the_colony_is_refused() {
        let overworld = colony();
        let mut nether = Colony::new(7, "Bridgewater", NETHER, [0, 70, 0], OWNER);
        nether.buildings.push(Building::new(HUT_KIND, HUT, 3));

        let requester = BuildingRequester::on_building(&overworld, HUT, Token::new(9));
        assert_eq!(
            requester.held(&nether).err(),
            Some(Refusal::Elsewhere {
                at: HUT,
                dimension: OVERWORLD.to_owned(),
                colony: NETHER.to_owned(),
            })
        );
        assert!(requester.held(&overworld).is_ok(), "the same position, the right dimension");
    }

    /// The display name's two branches (`:97-102`).
    #[test]
    fn the_display_name_is_the_hut_or_the_unknown_literal() {
        let mut colony = colony();
        let mut requester = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        assert_eq!(requester.display_name(Some(&colony)), HUT_KIND);

        requester.forget();
        colony.buildings.clear();
        assert_eq!(requester.display_name(Some(&colony)), UNKNOWN_NAME);
        assert_eq!(UNKNOWN_NAME, "<UNKNOWN>", "the literal of :101, spelled the same");
    }

    /// The interface, used the way the four Java resolver classes use it: a
    /// non-hut asker that knows only its own site.
    struct CraftingResolver {
        inner: BuildingRequester,
    }

    impl BuildingBased for CraftingResolver {
        fn site(&self) -> &Site {
            self.inner.site()
        }

        fn building(&mut self, colony: Option<&Colony>) -> Result<&Building, Refusal> {
            self.inner.building(colony)
        }
    }

    #[test]
    fn the_interface_is_all_a_non_hut_asker_needs() {
        let colony = colony();
        let inner = BuildingRequester::on_building(&colony, HUT, Token::new(9));
        let mut resolver = CraftingResolver { inner };
        let asker: &mut dyn BuildingBased = &mut resolver;
        assert_eq!(asker.site().at, HUT, "IRequester.getLocation");
        assert_eq!(
            asker.building(Some(&colony)).expect("the hut stands").kind,
            HUT_KIND,
            "IBuildingBasedRequester.java:19"
        );
    }
}
