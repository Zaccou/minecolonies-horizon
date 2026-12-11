//! What fills the controller at startup: the registration list, and the table
//! from a requestable to the request class that wraps it.
//!
//! Two initializers, two different jobs.
//!
//! **`StandardFactoryControllerInitializer.onPreInit`**
//! (`StandardFactoryControllerInitializer.java:35-99`) is **59 registrations and
//! one override handler**, in an order that matters: the controller's lookups
//! return the first match, so the order is the tie-break
//! (`colony_requests/factories/mod.rs` relies on the same fact for resolvers).
//! It is also a list that spans most of the mod — tokens, locations, requestables,
//! resolvers, data stores, settings, two standard factories. Only **seven** of the
//! 59 belong to this module: the three token factories (`:37-39`), the two
//! storage factories (`:66-67`), `IntegerFactory` (`:70`) and
//! `TypeTokenFactory` (`:71`). [`DECLARED`] keeps
//! all 59 in Java's order so a later module can see where its own row sits and
//! [`Report::absent`] can say what the port still lacks, **by name** — a
//! controller that is 52 factories short must say so, not answer `null` when a
//! save asks for one.
//!
//! **`RequestSystemInitializer.onPostInit`** (`RequestSystemInitializer.java:16-31`)
//! is **12 mappings** from a requestable class to the request class that carries
//! it, held by `RequestMappingHandler` in a **`HashBiMap`**
//! (`RequestMappingHandler.java:16`). That is the rule worth porting: a `BiMap`
//! is *bijective*, so a second requestable claiming an already-bound request
//! class throws (`HashBiMap.put`), and the reverse lookup is exact. Java's
//! *forward* direction is a plain `put`, which **silently overwrites** a
//! requestable's request class — so re-running the initializer changes a mapping
//! and nothing complains. [`Requestables::register`] refuses that too.
//!
//! **Why the table is keyed by strings.** `RequestMappingHandler` keys on
//! `Class<?>`; the canonical way to write a `Class` down is `Class.getName()`,
//! which is what a nested class reports with a `$`
//! (`StandardRequests$ItemStackRequest`). The port keeps that exact spelling, so
//! a table here and a table in Java name the same thing.

use super::key::TypeName;
use super::{
    Controller, ImmutableItemStorageFactory, InitializedTokenFactory, IntegerFactory,
    ItemStorageFactory, RandomSeededTokenFactory, Refusal, StandardTokenFactory, TypeNameFactory,
    TypeTokenSubTypeOverrideHandler,
};

/// The 59 factories `StandardFactoryControllerInitializer.onPreInit` registers,
/// in the order it registers them
/// (`StandardFactoryControllerInitializer.java:37-96`), written as the Java
/// expression minus `new` and `()`.
///
/// **This is a list, not a claim.** An entry here does not mean the port has the
/// factory; [`Report::absent`] is what says which ones it does.
pub const DECLARED: [&str; 59] = [
    // Tokens and locations (`:37-41`) — 5.
    "StandardTokenFactory",
    "InitializedTokenFactory",
    "RandomSeededTokenFactory",
    "StaticLocation.Factory",
    "EntityLocation.Factory",
    // Requestables (`:42-51`) — 10.
    "StandardRequestFactories.ItemStackRequestFactory",
    "StandardRequestFactories.ItemStackListRequestFactory",
    "StandardRequestFactories.ItemTagRequestFactory",
    "StandardRequestFactories.DeliveryRequestFactory",
    "StandardRequestFactories.PickupRequestFactory",
    "StandardRequestFactories.ToolRequestFactory",
    "StandardRequestFactories.FoodRequestFactory",
    "StandardRequestFactories.SmeltableOreRequestFactory",
    "StandardRequestFactories.BurnableRequestFactory",
    "StandardRequestFactories.MinimumStackRequestFactory",
    // Requesters and resolvers (`:52-64`) — 13.
    "BuildingBasedRequesterFactory",
    "DeliveryRequestResolverFactory",
    "PickupRequestResolverFactory",
    "WarehouseRequestResolverFactory",
    "WarehouseConcreteRequestResolverFactory",
    "PrivateWorkerCraftingRequestResolverFactory",
    "PublicWorkerCraftingRequestResolverFactory",
    "PrivateWorkerCraftingProductionResolverFactory",
    "PublicWorkerCraftingProductionResolverFactory",
    "BuildingRequestResolverFactory",
    "StationRequestResolverFactory",
    "StandardPlayerRequestResolverFactory",
    "StandardRetryingRequestResolverFactory",
    // Storage and research (`:65-69`) — 5.
    "RecipeStorageFactory",
    "ItemStorageFactory",
    "ImmutableItemStorageFactory",
    "GlobalResearchFactory",
    "LocalResearchFactory",
    // **The two this module owns besides the three token factories above** (`:70-71`).
    "IntegerFactory",
    "TypeTokenFactory",
    // Data stores (`:72-80`) — 9.
    "StandardRequestIdentitiesDataStore.Factory",
    "StandardRequestResolversIdentitiesDataStore.Factory",
    "StandardProviderRequestResolverAssignmentDataStore.Factory",
    "StandardRequestResolverRequestAssignmentDataStore.Factory",
    "StandardRequestableTypeRequestResolverAssignmentDataStore.Factory",
    "StandardRequestSystemBuildingDataStore.Factory",
    "StandardRequestSystemDeliveryManJobDataStore.Factory",
    "StandardRequestSystemCrafterJobDataStore.Factory",
    "StandardDataStoreManager.Factory",
    // Crafting requestables and settings (`:81-96`) — 15.
    "StandardRequestFactories.PublicCraftingRequestFactory",
    "StandardRequestFactories.PrivateCraftingRequestFactory",
    "SettingsFactories.BoolSettingFactory",
    "SettingsFactories.StringSettingsFactory",
    "SettingsFactories.StringWithDescSettingsFactory",
    "SettingsFactories.BlockSettingFactory",
    "SettingsFactories.IntSettingFactory",
    "SettingsFactories.GuardPatrolModeSettingFactory",
    "SettingsFactories.GuardTaskSettingFactory",
    "SettingsFactories.GuardFollowModeSettingFactory",
    "SettingsFactories.CrafterRecipeSettingFactory",
    "SettingsFactories.BuilderModeSettingFactory",
    "SettingsFactories.DynamicTreesSettingFactory",
    "SettingsFactories.BeekeeperCollectionSettingsFactory",
    "SettingsFactories.RecipeSettingFactory",
];

/// The override handler `onPreInit` registers last
/// (`StandardFactoryControllerInitializer.java:98`). It belongs to
/// `TypeTokenFactory`, so it comes with that factory.
pub const OVERRIDE: &str = "TypeTokenFactory.TypeTokenSubTypeOverrideHandler";

/// The factories in [`DECLARED`] this module installs, in Java's registration
/// order, with the serialization id each one reports.
pub const OWNED: [(&str, i16); 7] = [
    ("StandardTokenFactory", 0),
    ("InitializedTokenFactory", 1),
    ("RandomSeededTokenFactory", 2),
    ("ItemStorageFactory", 27),
    ("ImmutableItemStorageFactory", 45),
    ("IntegerFactory", 30),
    ("TypeTokenFactory", 31),
];

/// The serialization id every factory in [`DECLARED`] reports — the number written
/// into an envelope's `NType` (`StandardFactoryController.java:267`), in
/// [`DECLARED`] order.
///
/// **How these were obtained, because an id is not a name to guess.** Each one was
/// read mechanically off the tree: `getSerializationId` in a factory returns a
/// `SerializationIdentifierConstants` field, and that field's value is in
/// `SerializationIdentifierConstants.java:8-68`. Forty-eight resolve by the class
/// that encloses the method; the eleven whose enclosing class is literally
/// `Factory` (`StaticLocation.Factory`, `EntityLocation.Factory`, the nine data
/// stores) resolve by their **file**, each of which holds exactly one such
/// constant. All 59 are distinct, which is the check that a mis-attribution would
/// have failed — an earlier pass that keyed on the nearest class declaration
/// instead of the enclosing one gave `TypeTokenFactory`'s id 31 to
/// `TypeTokenSubTypeOverrideHandler`, and the duplicate check caught it.
///
/// The twelve resolver rows also match `requests_factory/RAPPORT.md`, which
/// measured ids 15–25 and 58 independently on the same tree.
pub const VERIFIED_IDS: [(&str, i16); 59] = [
    ("StandardTokenFactory", 0),
    ("InitializedTokenFactory", 1),
    ("RandomSeededTokenFactory", 2),
    ("StaticLocation.Factory", 3),
    ("EntityLocation.Factory", 4),
    ("StandardRequestFactories.ItemStackRequestFactory", 5),
    ("StandardRequestFactories.ItemStackListRequestFactory", 6),
    ("StandardRequestFactories.ItemTagRequestFactory", 7),
    ("StandardRequestFactories.DeliveryRequestFactory", 8),
    ("StandardRequestFactories.PickupRequestFactory", 9),
    ("StandardRequestFactories.ToolRequestFactory", 10),
    ("StandardRequestFactories.FoodRequestFactory", 11),
    ("StandardRequestFactories.SmeltableOreRequestFactory", 12),
    ("StandardRequestFactories.BurnableRequestFactory", 13),
    ("StandardRequestFactories.MinimumStackRequestFactory", 60),
    ("BuildingBasedRequesterFactory", 14),
    ("DeliveryRequestResolverFactory", 15),
    ("PickupRequestResolverFactory", 16),
    ("WarehouseRequestResolverFactory", 17),
    ("WarehouseConcreteRequestResolverFactory", 18),
    ("PrivateWorkerCraftingRequestResolverFactory", 19),
    ("PublicWorkerCraftingRequestResolverFactory", 20),
    ("PrivateWorkerCraftingProductionResolverFactory", 21),
    ("PublicWorkerCraftingProductionResolverFactory", 22),
    ("BuildingRequestResolverFactory", 23),
    ("StationRequestResolverFactory", 58),
    ("StandardPlayerRequestResolverFactory", 24),
    ("StandardRetryingRequestResolverFactory", 25),
    ("RecipeStorageFactory", 26),
    ("ItemStorageFactory", 27),
    ("ImmutableItemStorageFactory", 45),
    ("GlobalResearchFactory", 28),
    ("LocalResearchFactory", 29),
    ("IntegerFactory", 30),
    ("TypeTokenFactory", 31),
    ("StandardRequestIdentitiesDataStore.Factory", 32),
    ("StandardRequestResolversIdentitiesDataStore.Factory", 33),
    ("StandardProviderRequestResolverAssignmentDataStore.Factory", 34),
    ("StandardRequestResolverRequestAssignmentDataStore.Factory", 35),
    ("StandardRequestableTypeRequestResolverAssignmentDataStore.Factory", 36),
    ("StandardRequestSystemBuildingDataStore.Factory", 37),
    ("StandardRequestSystemDeliveryManJobDataStore.Factory", 38),
    ("StandardRequestSystemCrafterJobDataStore.Factory", 39),
    ("StandardDataStoreManager.Factory", 40),
    ("StandardRequestFactories.PublicCraftingRequestFactory", 41),
    ("StandardRequestFactories.PrivateCraftingRequestFactory", 42),
    ("SettingsFactories.BoolSettingFactory", 43),
    ("SettingsFactories.StringSettingsFactory", 46),
    ("SettingsFactories.StringWithDescSettingsFactory", 50),
    ("SettingsFactories.BlockSettingFactory", 47),
    ("SettingsFactories.IntSettingFactory", 48),
    ("SettingsFactories.GuardPatrolModeSettingFactory", 51),
    ("SettingsFactories.GuardTaskSettingFactory", 52),
    ("SettingsFactories.GuardFollowModeSettingFactory", 53),
    ("SettingsFactories.CrafterRecipeSettingFactory", 55),
    ("SettingsFactories.BuilderModeSettingFactory", 56),
    ("SettingsFactories.DynamicTreesSettingFactory", 57),
    ("SettingsFactories.BeekeeperCollectionSettingsFactory", 54),
    ("SettingsFactories.RecipeSettingFactory", 59),
];

/// What `install_in_scope` did, and what the controller still lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The factories this module registered, in order.
    pub registered: Vec<&'static str>,
    /// The override handler this module registered.
    pub handler: Option<&'static str>,
    /// Declared rows the controller does not hold, in [`DECLARED`] order.
    /// **52 of 59 until the other modules land** — that number is the point of
    /// this field.
    pub absent: Vec<&'static str>,
}

impl Report {
    /// Whether every factory Java declares is registered.
    pub fn complete(&self) -> bool {
        self.absent.is_empty()
    }
}

/// Register what this module owns: the three token factories, the two storage
/// factories, the two standard factories and the `TypeToken` override handler
/// (`StandardFactoryControllerInitializer.java:37-39`, `:66-67`, `:70`, `:71`,
/// `:98`), in Java's order. `RecipeStorageFactory` (`:65`) is not among them:
/// `crate::crafting_api::recipes` has no compound round-trip for it yet.
///
/// **The override handler goes last, as in Java** (`:98`): the controller takes
/// the first matching handler (`StandardFactoryController.java:181-191`), so a
/// handler registered after it would never be reached.
///
/// A registration that the controller refuses is returned as an error rather
/// than skipped — a startup that half-populates a registry is the bug this
/// function exists to make impossible.
pub fn install_in_scope(controller: &mut Controller) -> Result<Report, Refusal> {
    controller.register(Box::new(StandardTokenFactory::new()))?;
    controller.register(Box::new(InitializedTokenFactory::new()))?;
    controller.register(Box::new(RandomSeededTokenFactory::new()))?;
    controller.register(Box::new(ItemStorageFactory::new()))?;
    controller.register(Box::new(ImmutableItemStorageFactory::new()))?;
    controller.register(Box::new(IntegerFactory::new()))?;
    controller.register(Box::new(TypeNameFactory::new()))?;
    controller.register_override(Box::new(TypeTokenSubTypeOverrideHandler::new()))?;

    let held: Vec<&'static str> = controller
        .ledger()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let absent = DECLARED
        .iter()
        .copied()
        .filter(|name| !held.contains(name))
        .collect();

    Ok(Report {
        registered: vec![
            "StandardTokenFactory",
            "InitializedTokenFactory",
            "RandomSeededTokenFactory",
            "ItemStorageFactory",
            "ImmutableItemStorageFactory",
            "IntegerFactory",
            "TypeTokenFactory",
        ],
        handler: Some(OVERRIDE),
        absent,
    })
}

/// The id [`VERIFIED_IDS`] gives a declared factory. `None` for a name that is
/// not one of the 59 — not for a row without an id, since every row has one.
pub fn verified_id(name: &str) -> Option<i16> {
    VERIFIED_IDS
        .iter()
        .find(|(declared, _)| *declared == name)
        .map(|(_, id)| *id)
}

/// The requestable→request table `RequestMappingHandler` holds
/// (`RequestMappingHandler.java:16-31`), as a bijection.
///
/// **A bijection, not two maps.** `HashBiMap` throws when a value is already
/// bound (`HashBiMap.put`), and the reverse lookup it offers is exact. Both
/// properties are rules, so both are refusals here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requestables {
    /// `(requestable, request)`, in registration order.
    rows: Vec<(String, String)>,
}

impl Requestables {
    /// The twelve mappings of `RequestSystemInitializer.onPostInit`
    /// (`RequestSystemInitializer.java:19-30`), in that order.
    pub fn standard() -> Self {
        let mut table = Self::default();
        for (requestable, request) in STANDARD {
            // The twelve are taken from the Java verbatim, so a refusal here is
            // a contradiction in this file, not a bad input.
            table
                .register(requestable, request)
                .expect("the standard table is a bijection");
        }
        table
    }

    /// The rows, in registration order.
    pub fn rows(&self) -> &[(String, String)] {
        &self.rows
    }

    /// How many requestables are mapped.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether nothing is mapped.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// `registerRequestableTypeMapping` (`RequestMappingHandler.java:18-21`).
    ///
    /// Two refusals the Java side does not both have: a **requestable already
    /// mapped** overwrites silently in Java (plain `put` on the forward
    /// direction), and a **request already bound to another requestable** throws
    /// (`HashBiMap.put`). The port names both.
    pub fn register(&mut self, requestable: &str, request: &str) -> Result<(), Refusal> {
        if requestable.trim().is_empty() || request.trim().is_empty() {
            return Err(Refusal::EmptyTypeName);
        }

        if let Some((_, held)) = self
            .rows
            .iter()
            .find(|(known, _)| known == requestable)
        {
            return Err(Refusal::DuplicateRequestable {
                requestable: requestable.to_owned(),
                held: held.clone(),
            });
        }

        if let Some((held, _)) = self.rows.iter().find(|(_, known)| known == request) {
            return Err(Refusal::DuplicateRequestType {
                request: request.to_owned(),
                requestable: requestable.to_owned(),
                held: held.clone(),
            });
        }

        self.rows
            .push((requestable.to_owned(), request.to_owned()));
        Ok(())
    }

    /// The request class that carries a requestable
    /// (`RequestMappingHandler.getRequestableMappings().get`, forward).
    pub fn request_for(&self, requestable: &str) -> Result<&str, Refusal> {
        self.rows
            .iter()
            .find(|(known, _)| known == requestable)
            .map(|(_, request)| request.as_str())
            .ok_or_else(|| Refusal::UnknownRequestable {
                requestable: requestable.to_owned(),
            })
    }

    /// The requestable a request class carries — the `BiMap` inverse
    /// (`RequestMappingHandler.getRequestableMappings().inverse().get`).
    pub fn requestable_for(&self, request: &str) -> Result<&str, Refusal> {
        self.rows
            .iter()
            .find(|(_, known)| known == request)
            .map(|(requestable, _)| requestable.as_str())
            .ok_or_else(|| Refusal::UnknownRequestType {
                request: request.to_owned(),
            })
    }
}

/// The twelve mappings, as `Class.getName()` spells them: a nested class
/// reports `Outer$Inner`.
///
/// `SmeltAbleOreRequest` is spelled exactly as `StandardRequests` declares it —
/// the capital `A` is the Java source's, not a typo here.
pub const STANDARD: [(&str, &str); 12] = [
    (
        "com.minecolonies.api.colony.requestsystem.requestable.Stack",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ItemStackRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.Burnable",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$BurnableRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.deliveryman.Delivery",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$DeliveryRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.deliveryman.Pickup",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$PickupRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.Food",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$FoodRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.Tool",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ToolRequest",
    ),
    (
        "com.minecolonies.core.colony.requestable.SmeltableOre",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$SmeltAbleOreRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.StackList",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ItemStackListRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.crafting.PublicCrafting",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$PublicCraftingRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.crafting.PrivateCrafting",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$PrivateCraftingRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.RequestTag",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ItemTagRequest",
    ),
    (
        "com.minecolonies.api.colony.requestsystem.requestable.MinimumStack",
        "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$MinStackRequest",
    ),
];

/// The type name of a requestable from [`STANDARD`], for a caller that holds the
/// short class name.
pub fn requestable_named(simple: &str) -> Option<TypeName> {
    STANDARD
        .iter()
        .map(|(requestable, _)| requestable)
        .find(|name| name.rsplit('.').next() == Some(simple))
        .and_then(|name| TypeName::new(name).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rs_factory::{Factory, Hierarchy};
    use mod_api::Tag;

    #[test]
    fn the_declared_list_is_java_s_fifty_nine_rows_in_java_s_order() {
        assert_eq!(DECLARED.len(), 59);
        assert_eq!(DECLARED[0], "StandardTokenFactory");
        assert_eq!(DECLARED[58], "SettingsFactories.RecipeSettingFactory");
        // The seven this module owns sit where Java puts them.
        assert_eq!(DECLARED[1], "InitializedTokenFactory");
        assert_eq!(DECLARED[2], "RandomSeededTokenFactory");
        assert_eq!(DECLARED[29], "ItemStorageFactory");
        assert_eq!(DECLARED[30], "ImmutableItemStorageFactory");
        assert_eq!(DECLARED[33], "IntegerFactory");
        assert_eq!(DECLARED[34], "TypeTokenFactory");
    }

    #[test]
    fn no_factory_is_declared_twice() {
        for (index, name) in DECLARED.iter().enumerate() {
            assert!(
                !DECLARED[..index].contains(name),
                "{name} is declared twice"
            );
        }
    }

    #[test]
    fn the_twelve_resolver_rows_are_contiguous_and_match_their_ids() {
        // `StandardFactoryControllerInitializer.java:53-64`.
        let rows = &DECLARED[16..28];
        assert_eq!(rows[0], "DeliveryRequestResolverFactory");
        assert_eq!(rows[11], "StandardRetryingRequestResolverFactory");
        for name in rows {
            assert!(verified_id(name).is_some(), "{name} has no measured id");
        }
        assert_eq!(verified_id("DeliveryRequestResolverFactory"), Some(15));
        assert_eq!(verified_id("StationRequestResolverFactory"), Some(58));
        assert_eq!(verified_id("StandardRetryingRequestResolverFactory"), Some(25));
    }

    #[test]
    fn every_declared_row_has_an_id_and_no_two_share_one() {
        assert_eq!(VERIFIED_IDS.len(), DECLARED.len());
        for (index, (name, id)) in VERIFIED_IDS.iter().enumerate() {
            assert_eq!(
                VERIFIED_IDS[index].0, DECLARED[index],
                "row {index} is out of DECLARED order"
            );
            for (other, other_id) in &VERIFIED_IDS[index + 1..] {
                assert_ne!(id, other_id, "{name} and {other} share id {id}");
            }
        }
        // The seven this module owns, from the factories themselves
        // (`getSerializationId` in each factory; the token ids are
        // `SerializationIdentifierConstants.java:8-10`, the storage ids
        // `:35` and `:53`).
        assert_eq!(verified_id("StandardTokenFactory"), Some(0));
        assert_eq!(verified_id("InitializedTokenFactory"), Some(1));
        assert_eq!(verified_id("RandomSeededTokenFactory"), Some(2));
        assert_eq!(verified_id("ItemStorageFactory"), Some(27));
        assert_eq!(verified_id("ImmutableItemStorageFactory"), Some(45));
        assert_eq!(verified_id("IntegerFactory"), Some(30));
        assert_eq!(verified_id("TypeTokenFactory"), Some(31));
        // OWNED is those seven, in Java's registration order.
        assert_eq!(
            OWNED.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            vec![
                "StandardTokenFactory",
                "InitializedTokenFactory",
                "RandomSeededTokenFactory",
                "ItemStorageFactory",
                "ImmutableItemStorageFactory",
                "IntegerFactory",
                "TypeTokenFactory",
            ]
        );
        assert_eq!(
            OWNED.iter().map(|(_, id)| *id).collect::<Vec<_>>(),
            vec![0, 1, 2, 27, 45, 30, 31]
        );
    }

    #[test]
    fn the_two_ids_that_break_a_naive_mapping_are_the_ones_read_off_the_factories() {
        // `MinimumStack` was added late and took id 60, not 15 — the row sits
        // fifteenth in `DECLARED` but its id is the highest of all.
        assert_eq!(verified_id("StandardRequestFactories.MinimumStackRequestFactory"), Some(60));
        // `Station` is registered twenty-sixth with id 58, so registration order
        // and id order differ in both directions.
        assert_eq!(verified_id("StationRequestResolverFactory"), Some(58));
        assert!(VERIFIED_IDS.iter().all(|(_, id)| *id <= 60));
    }

    #[test]
    fn installing_this_module_registers_seven_factories_and_the_handler() {
        let mut controller = Controller::new(Hierarchy::new());
        let report = install_in_scope(&mut controller).expect("installs");

        // Java's order (`:37-39`, then `:66-67`, then `:70-71`): the tokens
        // come first, the storage factories before the two standard ones.
        assert_eq!(
            report.registered,
            vec![
                "StandardTokenFactory",
                "InitializedTokenFactory",
                "RandomSeededTokenFactory",
                "ItemStorageFactory",
                "ImmutableItemStorageFactory",
                "IntegerFactory",
                "TypeTokenFactory",
            ]
        );
        assert_eq!(report.handler, Some(OVERRIDE));
        assert_eq!(controller.len(), 7);
        assert_eq!(
            controller.ledger(),
            vec![
                ("StandardTokenFactory", 0),
                ("InitializedTokenFactory", 1),
                ("RandomSeededTokenFactory", 2),
                ("ItemStorageFactory", 27),
                ("ImmutableItemStorageFactory", 45),
                ("IntegerFactory", 30),
                ("TypeTokenFactory", 31),
            ]
        );
        assert_eq!(controller.override_ledger(), vec![OVERRIDE]);
        assert!(!report.complete(), "52 rows are still missing");
        assert_eq!(report.absent.len(), 52);
    }

    #[test]
    fn the_absent_list_names_what_the_port_lacks_and_keeps_java_s_order() {
        let mut controller = Controller::new(Hierarchy::new());
        let report = install_in_scope(&mut controller).expect("installs");
        // The first row Java declares that this module does not own.
        assert_eq!(report.absent[0], "StaticLocation.Factory");
        for owned in OWNED.iter().map(|(name, _)| *name) {
            assert!(!report.absent.contains(&owned), "{owned} is installed");
        }
        assert!(report.absent.contains(&"StandardRequestFactories.ItemStackRequestFactory"));
        // `RecipeStorageFactory` (id 26) stays absent: no compound
        // round-trip for it in `crafting_api::recipes` yet.
        assert!(report.absent.contains(&"RecipeStorageFactory"));
        assert!(!report.absent.contains(&"ItemStorageFactory"));
        assert!(!report.absent.contains(&"ImmutableItemStorageFactory"));
        // Java's order survives the filter.
        let positions: Vec<usize> = report
            .absent
            .iter()
            .map(|name| DECLARED.iter().position(|row| row == name).expect("declared"))
            .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn installing_on_a_controller_that_already_holds_them_is_refused() {
        let mut controller = Controller::new(Hierarchy::new());
        install_in_scope(&mut controller).expect("first");
        assert_eq!(
            install_in_scope(&mut controller).expect_err("twice"),
            Refusal::DuplicateSerializationId {
                id: 0,
                factory: "StandardTokenFactory",
                held: "StandardTokenFactory"
            }
        );
    }

    fn installed_controller() -> Controller {
        let mut controller = Controller::new(Hierarchy::new());
        install_in_scope(&mut controller).expect("installs");
        controller
    }

    fn standard_token_type() -> TypeName {
        TypeName::new(crate::rs_factory::STANDARD_TOKEN).expect("a name")
    }

    fn token_tag(msb: i64, lsb: i64) -> Tag {
        Tag::compound([
            (crate::rs_factory::TOKEN_MSB, Tag::Long(msb)),
            (crate::rs_factory::TOKEN_LSB, Tag::Long(lsb)),
        ])
    }

    #[test]
    fn the_standard_factory_builds_the_token_of_a_uuid_through_the_controller() {
        let controller = installed_controller();
        let uuid_type = TypeName::new(crate::rs_factory::UUID).expect("a name");
        let given = token_tag(0x0123_4567_89ab_cdef_u64 as i64, -9);
        let built = controller
            .new_instance(&uuid_type, &standard_token_type(), &given, &[])
            .expect("a token");
        assert_eq!(built, given);
        // The id it reports is the one VERIFIED_IDS measured for it.
        assert_eq!(
            StandardTokenFactory::new().serialization_id(),
            verified_id("StandardTokenFactory").expect("measured")
        );
        assert_eq!(verified_id("StandardTokenFactory"), Some(0));
    }

    #[test]
    fn a_token_round_trips_through_the_controller_envelope() {
        let controller = installed_controller();
        let token = token_tag(3, -4);
        let envelope = controller
            .write(&standard_token_type(), &token)
            .expect("written");
        assert_eq!(
            envelope.get(&crate::rs_factory::NEW_TYPE.into()),
            Some(&Tag::Short(0))
        );
        assert_eq!(controller.read(&envelope).expect("read"), token);
    }

    #[test]
    fn the_seeded_factory_renders_the_same_token_for_the_same_seed() {
        let controller = installed_controller();
        let integer = TypeName::new(crate::rs_factory::INTEGER).expect("a name");
        let seeded = |seed: i32| {
            controller
                .new_instance(&integer, &standard_token_type(), &Tag::Int(seed), &[])
                .expect("a token")
        };
        assert_eq!(seeded(42), seeded(42));
        assert_ne!(seeded(42), seeded(43));
    }

    #[test]
    fn the_initialized_factory_hands_out_a_non_zero_token_at_every_call() {
        let controller = installed_controller();
        let first = controller
            .new_instance_of(&standard_token_type())
            .expect("a token");
        let second = controller
            .new_instance_of(&standard_token_type())
            .expect("a token");
        for token in [&first, &second] {
            let Tag::Compound(data) = token else {
                panic!("a token is its two halves");
            };
            let msb = data.get(&crate::rs_factory::TOKEN_MSB.into());
            let lsb = data.get(&crate::rs_factory::TOKEN_LSB.into());
            assert!(
                !matches!((msb, lsb), (Some(Tag::Long(0)), Some(Tag::Long(0)))),
                "the zero token is not a fresh token"
            );
        }
        // Fresh, as `new StandardToken()` was: never the same token twice.
        assert_ne!(first, second);
    }

    #[test]
    fn the_installed_factories_actually_work_together() {
        // Not a registry test: the point is that what was installed can build and
        // read a value, which is what the initializer is for.
        let mut controller = Controller::new(Hierarchy::with([(
            "com.example.SpecialToken",
            "com.google.common.reflect.TypeToken",
        )]));
        install_in_scope(&mut controller).expect("installs");

        let token = TypeName::new("com.google.common.reflect.TypeToken").expect("a name");
        let envelope = controller
            .write(&token, &Tag::String("java.lang.Integer".into()))
            .expect("written");
        assert_eq!(
            controller.read(&envelope).expect("read"),
            Tag::String("java.lang.Integer".into())
        );

        // ... and the override installed last is reachable.
        let special = TypeName::new("com.example.SpecialToken").expect("a name");
        assert_eq!(controller.canonical(&special).as_str(), "com.google.common.reflect.TypeToken");
    }

    #[test]
    fn the_requestable_table_is_the_twelve_java_mappings_in_order() {
        let table = Requestables::standard();
        assert_eq!(table.len(), 12);
        assert_eq!(table.rows()[0].1, "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ItemStackRequest");
        assert_eq!(
            table.rows()[11].0,
            "com.minecolonies.api.colony.requestsystem.requestable.MinimumStack"
        );
        assert_eq!(
            table.request_for("com.minecolonies.api.colony.requestsystem.requestable.Stack")
                .expect("mapped"),
            "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$ItemStackRequest"
        );
    }

    #[test]
    fn the_table_is_a_bijection_on_both_sides() {
        let table = Requestables::standard();
        for (index, (requestable, request)) in table.rows().iter().enumerate() {
            assert!(
                !table.rows()[..index].iter().any(|(known, _)| known == requestable),
                "{requestable} appears twice"
            );
            assert!(
                !table.rows()[..index].iter().any(|(_, known)| known == request),
                "{request} appears twice"
            );
        }
    }

    #[test]
    fn the_reverse_lookup_answers_the_bi_map_inverse() {
        let table = Requestables::standard();
        let request =
            "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$FoodRequest";
        assert_eq!(
            table.requestable_for(request).expect("mapped back"),
            "com.minecolonies.api.colony.requestsystem.requestable.Food"
        );
    }

    #[test]
    fn an_unknown_requestable_or_request_is_refused_by_name() {
        let table = Requestables::standard();
        assert_eq!(
            table.request_for("com.example.Nothing"),
            Err(Refusal::UnknownRequestable {
                requestable: "com.example.Nothing".to_owned()
            })
        );
        assert_eq!(
            table.requestable_for("com.example.Nothing"),
            Err(Refusal::UnknownRequestType {
                request: "com.example.Nothing".to_owned()
            })
        );
    }

    #[test]
    fn a_requestable_registered_twice_is_refused_not_silently_overwritten() {
        // Java's forward `put` overwrites here without a word.
        let mut table = Requestables::standard();
        let err = table
            .register(
                "com.minecolonies.api.colony.requestsystem.requestable.Food",
                "com.example.OtherRequest",
            )
            .expect_err("a duplicate requestable");
        assert_eq!(
            err,
            Refusal::DuplicateRequestable {
                requestable: "com.minecolonies.api.colony.requestsystem.requestable.Food"
                    .to_owned(),
                held: "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$FoodRequest"
                    .to_owned()
            }
        );
    }

    #[test]
    fn a_request_class_already_bound_is_refused_like_hashbimap() {
        // This is `HashBiMap.put`'s own IllegalArgumentException.
        let mut table = Requestables::standard();
        let err = table
            .register(
                "com.example.NewRequestable",
                "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$FoodRequest",
            )
            .expect_err("a bound request");
        assert_eq!(
            err,
            Refusal::DuplicateRequestType {
                request: "com.minecolonies.core.colony.requestsystem.requests.StandardRequests$FoodRequest"
                    .to_owned(),
                requestable: "com.example.NewRequestable".to_owned(),
                held: "com.minecolonies.api.colony.requestsystem.requestable.Food".to_owned()
            }
        );
    }

    #[test]
    fn a_new_pair_registers_and_is_readable_both_ways() {
        let mut table = Requestables::standard();
        table
            .register("com.example.Mine", "com.example.MineRequest")
            .expect("a new pair");
        assert_eq!(table.len(), 13);
        assert_eq!(table.request_for("com.example.Mine").expect("forward"), "com.example.MineRequest");
        assert_eq!(table.requestable_for("com.example.MineRequest").expect("reverse"), "com.example.Mine");
    }

    #[test]
    fn an_empty_name_is_refused_in_the_table_too() {
        let mut table = Requestables::default();
        assert_eq!(
            table.register("", "com.example.Request"),
            Err(Refusal::EmptyTypeName)
        );
        assert_eq!(
            table.register("com.example.Requestable", "  "),
            Err(Refusal::EmptyTypeName)
        );
        assert!(table.is_empty());
    }

    #[test]
    fn a_requestable_can_be_named_from_its_short_name() {
        assert_eq!(
            requestable_named("Stack").map(|name| name.as_str().to_owned()),
            Some("com.minecolonies.api.colony.requestsystem.requestable.Stack".to_owned())
        );
        assert_eq!(
            requestable_named("SmeltableOre").map(|name| name.as_str().to_owned()),
            Some("com.minecolonies.core.colony.requestable.SmeltableOre".to_owned())
        );
        assert_eq!(requestable_named("Nothing"), None);
    }
}
