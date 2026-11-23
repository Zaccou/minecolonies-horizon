//! One object that answers the public face of a hut: its identity, its level, its
//! schematic, its modules, its people and what it produces.
//!
//! Java reference: `api/colony/buildings/IBuilding.java` (547 lines) and its two
//! parents `ICommonBuilding` (65) and `ISchematicProvider` (166). Those interfaces
//! are one object in Java — `AbstractBuilding` implements all three — and the
//! question this file answers is *"why is that one object not one page here"*.
//!
//! # A composition, not a second model
//!
//! The rules are already written, in six places, and this file **calls them**:
//!
//! | Question | The module that owns the rule |
//! | --- | --- |
//! | level, parent, stage, worker, saved modules | `crate::building::Building` |
//! | module table, seats, claim radius, sorting, crafting | `crate::colony_buildings::rules::Hut` |
//! | max level per kind | `crate::colony_buildings::spec_of` |
//! | equipment ceiling | `crate::jobs::tool::max_equipment_level` |
//! | job, skills, rain | [`super::workers`] |
//! | food | `crate::items::food::citizen_can_eat` |
//!
//! **If a number here disagrees with the module it came from, that module is right
//! and this file is the bug.** The only things [`Surface`] adds are the ones no
//! module could own, because they are about *the interface* and not about a rule:
//! the display name ([`super::identity`]), the rotation sentinel
//! ([`super::schematic`]), the tags ([`super::tags`]) and the refusals a `Surface`
//! can answer that no record can ([`super::Refusal`]).
//!
//! # The four answers the brief asked for, and where each one lands
//!
//! - **son type** — [`Surface::kind`], [`Surface::identity`], [`Surface::single_block`],
//!   [`Surface::is_mystical_site`];
//! - **son niveau** — [`Surface::level`], [`Surface::level_equivalent`],
//!   [`Surface::max_level`], [`Surface::can_be_built_by_builder`],
//!   [`Surface::pending_construction`];
//! - **ses modules** — [`Surface::modules`], [`Surface::has_module`],
//!   [`Surface::module_key`], [`Surface::seats`];
//! - **ses habitants** — [`Surface::assigned`], [`Surface::can_assign_citizens`],
//!   [`Surface::max_equipment_level`] and the whole of [`super::workers`];
//! - **ce qu'il produit** — [`Surface::production`], [`Surface::products`].
//!
//! # What it deliberately does not answer
//!
//! The request system's half of `IBuilding` (14 methods, `IBuilding.java:282-369`)
//! and the tile entity's half of `IBuildingContainer` (`:68-97`). Both need a colony
//! manager and a block entity; `MANQUANT.md` M-3 and M-4 measure each gap and name
//! what a caller still has to do.

use crate::building::{Building, Footprint, Kind, Site, Standing, Stage};
use crate::buildings_core::Guard;
use crate::colony::{Colony, WorkOrder};
use crate::colony_buildings::{Hut, ModuleKey};
use crate::items::food::{EatRefusal, Food};

use super::identity::Identity;
use super::schematic::{Rotation, Schematic};
use super::tags::Locations;
use super::Refusal;

/// `NO_WORK_ORDER`: the level a building holds while no builder has been asked for
/// anything, **`-1`** and not `0` (`api/util/constant/BuildingConstants.java:16`).
pub const NO_WORK_ORDER: i32 = -1;

/// The kinds that are one block and not a structure, and so carry the
/// `IRSComponent` marker: the postbox and the stash
/// (`core/colony/buildings/workerbuildings/PostBox.java:31`,
/// `core/colony/buildings/workerbuildings/Stash.java:16`).
///
/// The marker's job is to make the colony skip the schematic: the structure manager
/// drops a one-block building from the registered set
/// (`core/colony/managers/RegisteredStructureManager.java:595`) and the placement
/// handler refuses to consume it (`core/placementhandlers/main/SurvivalHandler.java:251`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java declares exactly two implementations of the marker
pub enum SingleBlock {
    /// `Stash` (`Stash.java:16`).
    Stash,
    /// `PostBox` (`PostBox.java:31`).
    Postbox,
}

impl SingleBlock {
    /// Which one this kind is, or [`Refusal::NotASingleBlock`] — the marker is a
    /// category, not a capability every hut has.
    pub fn of(kind: Kind) -> Result<SingleBlock, Refusal> {
        match kind {
            Kind::Stash => Ok(SingleBlock::Stash),
            Kind::Postbox => Ok(SingleBlock::Postbox),
            other => Err(Refusal::NotASingleBlock { kind: other }),
        }
    }
}

/// What a module puts into the colony: the recipes it may learn and the stock it
/// keeps of each item it keeps.
///
/// **Two numbers because Java has two.** A crafter's recipe list is
/// `2^level` — times five for every module that learns many
/// (`modules/AbstractCraftingBuildingModule.java:171-179`, `:87`) — and a
/// minimum-stock list is `5 * level` *entries* with a separate per-item stock
/// (`modules/MinimumStockModule.java:56-61`). Neither is "production" in a sense the
/// other can express, so both are here and either may be zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Production {
    /// The module this is about.
    pub key: ModuleKey,
    /// How many recipes the list may hold, `0` for a module that crafts nothing.
    pub recipes: i32,
    /// How many of one entry the module keeps, when it keeps a per-entry stock —
    /// `getExpectedStock` (`modules/RestaurantMenuModule.java:212-215`).
    pub keeps: Option<i32>,
}

/// The public face of one building.
///
/// Borrows its parts and owns nothing but the four values a caller had to read
/// anyway: the site, the schematic, the tags, and the building record. Copying a
/// `Hut` would copy a `&Building`; copying the rule would be the bug this module
/// exists to avoid.
#[derive(Clone, Debug)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Surface<'a> {
    building: &'a Building,
    site: Site,
    schematic: Schematic,
    tags: Locations,
}

impl<'a> Surface<'a> {
    /// A hut with everything a caller read about it.
    ///
    /// Four arguments and no `Option`: a hut whose blueprint has not been read has
    /// empty strings and no tags, which [`Schematic`] and [`Locations`] can say —
    /// while an `Option` would make every caller unwrap a doubt that does not
    /// exist.
    pub fn new(
        building: &'a Building,
        site: Site,
        schematic: Schematic,
        tags: Locations,
    ) -> Surface<'a> {
        Surface {
            building,
            site,
            schematic,
            tags,
        }
    }

    /// The record the other modules take.
    pub fn building(&self) -> &'a Building {
        self.building
    }

    /// The rules of the kind's table, over this record.
    pub fn hut(&self) -> Hut<'a> {
        Hut::new(self.building)
    }

    pub fn site(&self) -> &Site {
        &self.site
    }

    pub fn schematic(&self) -> &Schematic {
        &self.schematic
    }

    pub fn tags(&self) -> &Locations {
        &self.tags
    }

    // ---- ICommonBuilding -------------------------------------------------

    pub fn kind(&self) -> Kind {
        self.building.kind()
    }

    /// `getBuildingLevel` (`ICommonBuilding.java:20`): `0` for a hut placed and not
    /// built, `1..=5` after (`AbstractSchematicProvider.java:52`).
    pub fn level(&self) -> i32 {
        self.building.level()
    }

    /// `getBuildingLevelEquivalent` (`ICommonBuilding.java:42-45`): the level
    /// itself, except for the gatehouse, whose three rungs stand for 1, 3 and 5
    /// (`workerbuildings/BuildingGateHouse.java:98-107`).
    ///
    /// This is the number the equipment ceiling, the vision bonus and the food
    /// rules read — a gatehouse at 2 counts as a level-3 home.
    pub fn level_equivalent(&self) -> i32 {
        crate::colony_buildings::level_equivalent(self.kind(), self.level())
    }

    /// `getMaxBuildingLevel` (`ISchematicProvider.java:145`): the kind's own
    /// ceiling, not the global 5.
    pub fn max_level(&self) -> i32 {
        Schematic::max_level(self.kind())
    }

    /// `getSchematicName` (`ISchematicProvider.java:138`): the kind's name.
    pub fn schematic_name(&self) -> &'static str {
        Schematic::schematic_name(self.kind())
    }

    /// `getPosition` (`ICommonBuilding.java:28`), which is also `getID`
    /// (`ISchematicProvider.java:34`).
    pub fn at(&self) -> [i32; 3] {
        self.building.at()
    }

    /// What names this hut (`ICommonBuilding` + `IBuilding.java:56`, `:65`).
    pub fn identity(&self, colony: Option<&Colony>) -> Identity {
        Identity::of(self.building, colony)
    }

    /// `getBuildingDisplayName` (`IBuilding.java:65`).
    pub fn display_name(&self) -> String {
        super::identity::display_name(self.building.custom_name(), self.kind())
    }

    // ---- ISchematicProvider ----------------------------------------------

    /// `getCorners` (`ISchematicProvider.java:27`): the box the schematic fills,
    /// read from the site rather than recomputed.
    pub fn corners(&self) -> Footprint {
        self.site.footprint
    }

    /// `isInBuilding` (`IBuilding.java:403`), with Java's **one block of slack** on
    /// every side (`AbstractSchematicProvider.java:518-520`): a hut block may sit
    /// against its own wall.
    pub fn is_in_building(&self, at: [i32; 3]) -> bool {
        self.site.footprint.contains(at)
    }

    /// `getParent` / `hasParent` (`ISchematicProvider.java:41`, `:48`).
    pub fn parent(&self) -> Option<[i32; 3]> {
        self.site.parent
    }

    /// `getChildren` (`ISchematicProvider.java:60`): every hut that names this one
    /// as its parent, which Java filters out of the colony
    /// (`AbstractSchematicProvider.java:326-333`).
    pub fn children(&self, standing: &Standing) -> Vec<[i32; 3]> {
        crate::building::behaviour::children_of(standing, self.at())
    }

    /// `isDeconstructed` (`ISchematicProvider.java:152`). A hut in this state has
    /// `isBuilt` **still true** — Java only sets the pickup flag
    /// (`AbstractSchematicProvider.java:142-145`) — which is why
    /// [`crate::colony_buildings::Hut::stands`] tests the stage as well.
    pub fn is_deconstructed(&self) -> bool {
        self.building.stage() == Stage::Deconstructed
    }

    /// `isBuilt` (`IBuilding.java:203`), as the stage states it: built and not a
    /// hole in the ground.
    pub fn is_built(&self) -> bool {
        self.building.stage() == Stage::Built
    }

    /// `canAssignCitizens` (`IBuilding.java:464-467`): `level > 0 && isBuilt()`,
    /// with the port's extra stage test, through
    /// [`crate::colony_buildings::Hut::stands`].
    pub fn can_assign_citizens(&self) -> bool {
        self.hut().stands()
    }

    // ---- IBuilding -------------------------------------------------------

    /// `isPendingConstruction` (`IBuilding.java:136`): Java asks whether the field
    /// still holds a work-order level (`AbstractBuilding.java:584-587`, compared to
    /// `NO_WORK_ORDER`).
    ///
    /// **The port has to check the position**, because a colony holds one list of
    /// orders while Java holds the order on the hut: an order at another hut's
    /// position is not this hut's construction. A finished order is not pending
    /// either — Java has removed it from the map by then
    /// (`WorkManager.java:80-95`) — so the state is read through
    /// [`crate::colony::OrderState::is_live`].
    pub fn pending_construction(&self, order: Option<&WorkOrder>) -> bool {
        match order {
            Some(order) => order.at == self.at() && order.state.is_live(),
            None => false,
        }
    }

    /// The level the work order asks for, or [`NO_WORK_ORDER`]:
    /// `getCurrentWorkOrderLevel` (`AbstractBuilding.java:589-596`).
    pub fn current_work_order_level(&self, order: Option<&WorkOrder>) -> i32 {
        match order {
            Some(order) if self.pending_construction(Some(order)) => order.target_level,
            _ => NO_WORK_ORDER,
        }
    }

    /// `canBeBuiltByBuilder` (`IBuilding.java:126`): **false for every kind but the
    /// builder's hut**, which answers "I can reach one level above my own"
    /// (`workerbuildings/BuildingBuilder.java:189-192`).
    ///
    /// This is asked **of the builder's hut**, not of the hut being built — Java's
    /// `this` at `AbstractBuilding.java:459-463` is the building the order is for,
    /// and the override that returns true lives in `BuildingBuilder`. Asking a
    /// builder's hut `can_be_built_by_builder(4)` while it stands at 3 answers true,
    /// which is what lets a level-3 builder raise a level-4 town hall.
    pub fn can_be_built_by_builder(&self, new_level: i32) -> bool {
        self.kind() == Kind::Builder && self.level() + 1 == new_level
    }

    /// `getClaimRadius(int)` (`IBuilding.java:151`) at this hut's level: 2 to 5 for
    /// a guard tower, 5 for a town hall at level 5, 0 for a gatehouse above its third
    /// rung (`crate::colony_buildings::claim_radius`).
    pub fn claim_radius(&self) -> i32 {
        crate::colony_buildings::claim_radius(self.kind(), self.level())
    }

    /// `canSort` (`IBuilding.java:522-525`), which is false by default and true for
    /// the warehouse from level 3 (`workerbuildings/BuildingWareHouse.java:194-197`).
    pub fn can_sort(&self) -> Result<(), Refusal> {
        self.hut().may_sort().map_err(Refusal::from)
    }

    /// `getMaxEquipmentLevel` (`IBuilding.java:447-458`): `i32::MAX` at the top
    /// level, `1` (stone) at level 0, and the level itself in between.
    ///
    /// Java reads the level and the kind's ceiling; the port's
    /// `crate::jobs::tool::max_equipment_level` does the same arithmetic and is
    /// called rather than restated.
    pub fn max_equipment_level(&self) -> i32 {
        crate::jobs::tool::max_equipment_level(self.level(), self.max_level())
    }

    /// What a crusher or a sifter may do in a day, and `None` for every other kind
    /// (`workerbuildings/BuildingCrusher.java:88-96`,
    /// `BuildingSifter.java:80-88`).
    pub fn daily_limit(&self) -> Option<i32> {
        self.hut().daily_limit()
    }

    /// `canEat` (`IBuilding.java:505-508`): the colony-wide food rule at this hut's
    /// **equivalent** level (`api/util/FoodUtils.java:50`, `:208`).
    ///
    /// **The eight per-kind overrides are not here.** The farmer refuses its own
    /// seeds and wheat, the baker its flour (`BuildingFarmer.java:144-160`,
    /// `BuildingBaker.java:91-…`) — each needs the module's item list, and
    /// `MANQUANT.md` M-5 names it. A caller that needs the exception asks the module.
    pub fn can_eat(&self, food: &Food) -> Result<(), EatRefusal> {
        crate::items::food::citizen_can_eat(food, self.level_equivalent())
    }

    // ---- modules ---------------------------------------------------------

    /// Every module the kind's entry registers (`BuildingEntry.java:139-145`), in
    /// Java's declaration order — **not** the ones a level unlocks, because Java has
    /// no such concept (`crate::colony_buildings::catalog`).
    pub fn modules(&self) -> &'static [ModuleKey] {
        self.hut().spec_modules()
    }

    /// `hasModule` (`AbstractBuilding.java:190-194`), answered from the table.
    pub fn has_module(&self, key: ModuleKey) -> bool {
        self.hut().accepts(key)
    }

    /// The module a key names, read back from a saved compound
    /// (`AbstractBuilding.java:385-393`), or [`Refusal::UnknownModuleKey`].
    ///
    /// Java never parses: it holds producer objects. The port must, because a
    /// compound holds strings — and a typo is not the same bug as "this hut does not
    /// carry that module", which is [`crate::colony_buildings::Refusal::ModuleNotOnThisHut`].
    pub fn module_key(&self, name: &str) -> Result<ModuleKey, Refusal> {
        ModuleKey::from_key(name).ok_or_else(|| Refusal::UnknownModuleKey {
            key: name.to_owned(),
        })
    }

    /// How many the module holds at this level (`IAssignsCitizen.getModuleMax`,
    /// `api/colony/buildings/modules/IAssignsCitizen.java:36-46`), refusing for a
    /// module the hut does not carry, a hut that is not standing, and a module that
    /// counts nothing.
    pub fn seats(&self, key: ModuleKey) -> Result<i32, Refusal> {
        self.hut().seats(key).map_err(Refusal::from)
    }

    // ---- habitants -------------------------------------------------------

    /// `getAllAssignedCitizen` (`IBuilding.java:473`).
    ///
    /// **This is the record's single slot and not the hut's total**, and that is a
    /// known and named limitation: Java's set is the union of every assignment
    /// module's list (`modules/AbstractAssignedCitizenModule.java:60-96`), and the
    /// port's `Building` holds one worker. `crate::colony_buildings::staff_pool` is
    /// the rule that says which modules *share* a pool; the citizens themselves live
    /// in the colony's citizen list, not here.
    pub fn assigned(&self) -> Vec<i32> {
        self.building.worker().into_iter().collect()
    }

    // ---- what it produces ------------------------------------------------

    /// What one module puts into the colony, as far as a hut's own numbers go.
    ///
    /// The recipe count is [`crate::colony_buildings::Hut::capacity`] at this
    /// level — `2^level`, times five for a module that learns many — and `0` for a
    /// module that does not craft, which is stated rather than refused: a smithy's
    /// furnace module produces nothing *as a recipe list*, and a UI wants the row.
    ///
    /// The kept stock is `Some` only for the two modules Java gives a per-dish stock
    /// (`modules/RestaurantMenuModule.java:212-215`).
    pub fn production(&self, key: ModuleKey) -> Result<Production, Refusal> {
        if !self.has_module(key) {
            return Err(Refusal::from(
                crate::colony_buildings::Refusal::ModuleNotOnThisHut {
                    kind: self.kind(),
                    key,
                },
            ));
        }
        Ok(Production {
            key,
            recipes: if key.crafts() {
                self.hut().capacity(key).at(self.level())
            } else {
                0
            },
            keeps: self.hut().expected_stock(key),
        })
    }

    /// Every module of the hut that crafts, with its recipe count: what the hut
    /// produces, module by module.
    ///
    /// **A hut can craft in two modules** — the plantation grows and crafts
    /// (`BuildingPlantation.CraftingModule`, `plantation_craft`), the restaurant
    /// offers and its kitchen cooks — which is why this is a list and not one
    /// number.
    pub fn products(&self) -> Vec<Production> {
        self.modules()
            .iter()
            .copied()
            .filter(|key| key.crafts())
            .filter_map(|key| self.production(key).ok())
            .collect()
    }

    // ---- the three markers, and the guard --------------------------------

    /// `IRSComponent` (`IRSComponent.java:1-10`): a building that is one block.
    pub fn single_block(&self) -> Result<SingleBlock, Refusal> {
        SingleBlock::of(self.kind())
    }

    /// `IMysticalSite` (`IMysticalSite.java:1-5`): an interface with no method, so
    /// the question is the kind and nothing else.
    pub fn is_mystical_site(&self) -> bool {
        self.kind() == Kind::MysticalSite
    }

    /// `IGuardBuilding` (`IGuardBuilding.java:10`), which a hut either is or is
    /// not: Java casts, and a failed cast is an exception.
    ///
    /// The state itself — the post, the patrol ring, the rally leash — is
    /// `crate::buildings_core::Guard`, taken as an argument because the port keeps
    /// it beside the record rather than inside it.
    pub fn as_guard(&self, guard: &'a Guard) -> Result<&'a Guard, Refusal> {
        if self.kind() == Kind::GuardTower || self.kind() == Kind::BarracksTower {
            Ok(guard)
        } else {
            Err(Refusal::NotAGuardHut { kind: self.kind() })
        }
    }

    // ---- tags ------------------------------------------------------------

    /// `getLocationsFromTag` (`IBuilding.java:516`): every position tagged `tag`,
    /// empty for a tag this hut does not carry (`AbstractBuildingContainer.java:196-204`).
    pub fn tag_all(&self, tag: &str) -> &[[i32; 3]] {
        self.tags.all(tag)
    }

    /// `getFirstLocationFromTag` (`AbstractBuildingContainer.java:184-191`), which
    /// Java marks `@Nullable`.
    pub fn tag_first(&self, tag: &str) -> Result<[i32; 3], Refusal> {
        self.tags.first(tag)
    }
}

/// The rotation a saved hut carries, refusing the `-1` sentinel: the one place a
/// caller converts the number the block state holds into a [`Rotation`].
///
/// A free function rather than a `Surface` method because it is read from the block
/// entity, which is exactly what this module cannot hold
/// (`core/util/BuildingUtils.java:124-152`).
pub fn rotation_of(saved: i32) -> Result<Rotation, Refusal> {
    Rotation::of(saved)
}
