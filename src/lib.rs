//! `ported_minecolonies` — the first slice of the MineColonies port, in code.
//!
//! **One sentence.** A hut block that is placed, keeps its data, answers a
//! right click, and a citizen that appears and walks.
//!
//! Nine hooks (`block_entity`, `right_click_block`, `register_commands`,
//! `run_mod_command`, `entity_join_level`, `finalize_spawn`, `entity_tick_listened`,
//! `entity_tick_pre` and `explosion_detonate`), and no new API surface: every
//! method this crate calls
//! is declared in `crates/horizon-mod-vocab/src/host/`. Nothing here is written to
//! `crates/`, and `cargo horizon-mod sdk diff` must stay empty.
//!
//! **The two tick hooks are the citizen's.** `entity_tick_pre` is global — every
//! ticking entity, every tick (`hooks/entity_tick_pre.rs:13-14`) — and is only
//! called once `entity_tick_listened` says this mod wants it
//! (`hooks/entity_tick_listened.rs:5-16`). The pair exists here for one entity
//! type: `wire_tick::citizen::entity_tick` compares the kind first and leaves
//! every other entity alone. The citizen's state lives on the entity, in
//! `wire_tick::citizen::CITIZEN`, which `entity_join_level` gives it on arrival.
//!
//! **The hooks are thin on purpose.** They decide *when*; the modules decide
//! *what*. `wiring` is the one place that reads a colony out of the world's data
//! and writes it back — `/colony …` (`commands`), the click's summary
//! (`commands::reply`) and the hire's count (`colony::Colony`) all go through
//! it, so there is one answer to "where does the colony live" (`src/wiring.rs`,
//! *Where a colony lives*).
//!
//! The mod is **wasm** (`cargo horizon-mod build --wasm`), which is why the hut
//! keeps its state in the block entity's saved compound instead of a
//! `BlockEntityPartState`: a state without a codec is refused for a mod the game
//! loaded as wasm (`docs/modding/src/concepts/parts/block-entity-types.md:95-97`).
//!
//! Three things this slice does **not** do, each with the gap it costs:
//! no button in the menu (§3 **M1**), no slot layout (§3 **M2**), and no
//! renderer of its own: the citizen is a `minecraft:wandering_trader` wearing
//! this mod's type, so it is tracked and drawn as one.

pub mod advancements;
pub mod ai_work_01;
pub mod ai_work_02;
pub mod ai_work_03;
pub mod ai_work_04;
pub mod ai_work_05;
pub mod ai_work_06;
pub mod ai_work_07;
pub mod ai_work_08;
pub mod ai_work_09;
pub mod ai_work_10;
pub mod ai_work_11;
pub mod ai_work_12;
pub mod ai_build;
pub mod ai_gather;
pub mod ai;
pub mod base;
pub mod blueprint;
pub mod blocks;
pub mod building;
pub mod citizen;
pub mod citizens;
pub mod channel;
pub mod colony;
pub mod colony_world;
pub mod compat;
pub mod commands;
// `crafting` : une erreur de type a trancher (crafter.rs:503 / register.rs:37). Non declare tant
// qu elle n est pas resolue, pour que le depot compile. Le code est dans src/crafting/.
pub mod crafting;
pub mod entity;
pub mod entity_mobs;
pub mod events;
pub mod founding;
pub mod harness;
pub mod hire;
pub mod hut;
pub mod items;
pub mod inventory;
pub mod jobs;
pub mod manager_01;
pub mod manager_02;
pub mod manager_03;
pub mod manager_04;
pub mod manager_05;
pub mod manager_06;
pub mod manager_07;
pub mod manager_08;
pub mod manager_09;
pub mod manager;
pub mod menu;
pub mod network;
pub mod persistence;
pub mod tile_entities;
pub mod pathfinding;
pub mod research;
pub mod recipes_content;
pub mod quests;
pub mod requests;
pub mod placement;
pub mod structures;
pub mod render;
pub mod worldgen;
pub mod data_listeners;
pub mod widgets;
pub mod ui_window_01;
pub mod ui_window_02;
pub mod ui_window_03;
pub mod ui_window_04;
pub mod ui_window_05;
pub mod ui_window_06;
pub mod ui_window_07;
pub mod ui_window_08;
pub mod ui_window_09;
pub mod ui_window_10;
pub mod ui_window_11;
pub mod ui_window_12;
pub mod ui_window_13;
pub mod ui_window_14;
pub mod ui_window_15;
pub mod ui_window_16;
pub mod ui_window_17;
pub mod ui;
pub mod client_gui;
pub mod client_model;
pub mod generation;
pub mod game_events;
pub mod util;
pub mod compatibility;
pub mod colony_buildings;
pub mod network_messages;
pub mod entity_ai;
pub mod entity_pathfinding;
pub mod colony_requests;
pub mod wire_commands;
pub mod wire_persistence;
pub mod wire_click;
pub mod wire_tick;
pub mod hook_placed;
pub mod wire_founding;
pub mod entity_mobs_api;
pub mod entity_mobs_behaviour;
pub mod commands_citizen;
pub mod commands_general;
pub mod requests_factory;
pub mod visitors;
pub mod pathfinding_proxy;
pub mod citizen_handlers;
pub mod jei_transfer;
pub mod model_registry;
pub mod raider_models;
pub mod plantation_specific;
pub mod workorders_view;
pub mod building_settings_api;
pub mod rs_factory;
pub mod rs_management;
pub mod job_views;
pub mod colony_modules;
pub mod api_impl;
pub mod camps;
pub mod combat_threat;
pub mod compat_mods;
pub mod registries;
pub mod building_events_api;
pub mod util_api;
pub mod buildings_core;
pub mod crafting_api;
pub mod moduleviews;
pub mod navigation;
pub mod worldgen_workers;
pub mod requestable_api;
pub mod research_api;
pub mod workorders_core;
pub mod client_models;
pub mod colony_commands;
pub mod manager_views;
pub mod settings_factories;
pub mod research_factories;
pub mod loot_supply;
pub mod loot_conditions;
pub mod buildings_api;
pub mod advancements_api;
pub mod path_results;
pub mod building_utils;
pub mod misc_api;
pub mod requestsystem_location;
pub mod interaction_registry;
pub mod pathfinding_api;
pub mod compat_journeymap;
pub mod cavalry;
pub mod goal_selector;
pub mod graves;
pub mod permissions_api;
pub mod quests_api;
pub mod items_scrolls;
pub mod decisions;
pub mod blueprint_iterators;
pub mod entity_other;
pub mod recipe_utils;
pub mod research_unlocks;
pub mod misc_behaviour;
pub mod wiring;
pub mod recipes_custom;
pub mod crafter_recipes;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex};

use mod_api::{
    AddServerReloadListenersEvent, ArrowLooseEvent, AttackEntityEvent, AttributeTooltip,
    BlockEntityEvent, BlockEntityOnLoadEvent, BlockEntityPart, BlockEntityRef,
    BlockEntityTicksEvent, BlockPart, BreakBlockEvent, Compound, ContainerLootFilledEvent,
    EntityInteractEvent, EntityInteractSpecificEvent, EntityJoinLevelEvent, EntityPlaceEvent,
    EntityTickListenedEvent, EntityTickPreEvent, ExplosionDetonateEvent, ExplosionStartEvent,
    FillBucketEvent, FinalizeSpawnEvent, Flow, Host, Hooks, HostSide, InteractionResult,
    ItemPickedUpEvent, ItemTossEvent, LevelHost, LevelRandomHost, LevelSide,
    LivingDamagePreEvent, LootConditionEvent, RegisterCommandsEvent, RegistrationContext,
    Registrar, RightClickBlockEvent, RunModCommandEvent, Sentiment, ServerHost, Tag,
};

use crate::compat_mods::{Installation, ThirdParty};

/// The mod id of the package this code ships in (`horizon-mod.toml`).
pub const MOD_ID: &str = "ported_minecolonies";

/// The third-party mods the last server data load announced.
///
/// `add_server_reload_listeners` reads the host's mod list once and
/// [`compat_mods::Installation::scan`] turns it into the answer every
/// `compat_mods` question reads. The slot starts absent, which is the state of a
/// bare Horizon install (`Installation::NONE`).
static COMPAT_INSTALLATION: Mutex<Installation> = Mutex::new(Installation::NONE);

/// The install [`add_server_reload_listeners`](Hooks::add_server_reload_listeners)
/// read, for the tests of this file. Nothing outside `cfg(test)` reads it yet:
/// asking a `compat_mods` question is the caller's job, and no rule of this port
/// calls one.
#[cfg(test)]
fn compat_installation() -> Installation {
    *COMPAT_INSTALLATION
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The 36 raider types of the raid lot, by their **content entity type** id:
/// the 18 raid types and their 18 camp twins, one
/// `data/minecolonies/horizon/entity_type/<path>.json` each (measured: 36
/// files, plus `citizen.json`). Read from that folder rather than rebuilt from
/// `entity_mobs::types::KINDS`, and the two are the same 36 ids — the test
/// `the_thirty_six_declared_ids_are_the_raider_table` pins them together, so a
/// type added on one side cannot be left out of the other.
///
/// Full ids, not bare paths: `owned_declaration_id` prefixes a bare name with
/// the **mod id** (`ported_minecolonies`), not with the `minecolonies`
/// namespace this package declares
/// (`horizon-mod-vocab/src/parts/owned_namespaces.rs:14-20`), exactly as for
/// the attribute above.
const RAIDER_ENTITY_TYPES: [&str; 36] = [
    "minecolonies:amazon",
    "minecolonies:amazonchief",
    "minecolonies:amazonspearman",
    "minecolonies:archerbarbarian",
    "minecolonies:archermummy",
    "minecolonies:archerpirate",
    "minecolonies:barbarian",
    "minecolonies:campamazon",
    "minecolonies:campamazonchief",
    "minecolonies:campamazonspearman",
    "minecolonies:camparcherbarbarian",
    "minecolonies:camparchermummy",
    "minecolonies:camparcherpirate",
    "minecolonies:campbarbarian",
    "minecolonies:campchiefbarbarian",
    "minecolonies:campchiefpirate",
    "minecolonies:campdrownedarcherpirate",
    "minecolonies:campdrownedchiefpirate",
    "minecolonies:campdrownedpirate",
    "minecolonies:campmummy",
    "minecolonies:campnorsemenarcher",
    "minecolonies:campnorsemenchief",
    "minecolonies:camppharao",
    "minecolonies:camppirate",
    "minecolonies:campshieldmaiden",
    "minecolonies:chiefbarbarian",
    "minecolonies:chiefpirate",
    "minecolonies:drownedarcherpirate",
    "minecolonies:drownedchiefpirate",
    "minecolonies:drownedpirate",
    "minecolonies:mummy",
    "minecolonies:norsemenarcher",
    "minecolonies:norsemenchief",
    "minecolonies:pharao",
    "minecolonies:pirate",
    "minecolonies:shieldmaiden",
];

/// What all 36 raider content files copy: `{"template": "minecraft:zombie"}`
/// and nothing else (measured, the 36 files). A declared attribute set starts
/// from the template's row, which is what the content row it replaces held
/// too (`horizon-world/src/attributes/entity.rs:213-237`).
const RAIDER_ENTITY_TEMPLATE: &str = "minecraft:zombie";

/// The mod `#[horizon_mod]` subscribes to exactly the hooks it implements.
#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declarations, once: the raider damage attribute this mod owns and the 36
    /// entity types that carry it, the block entity type and the block that
    /// carries it, its `BlockEntityPart`, the block's container with the menu
    /// it opens, and the two recipe types the mod reads.
    ///
    /// The block names are **full registry names**: a bare name would be
    /// qualified with the mod id (`ported_minecolonies`), not with the
    /// `minecolonies` namespace this package declares
    /// (`crates/horizon-mod-vocab/src/parts/owned_namespaces.rs:14-20`); the
    /// block itself is declared by
    /// `data/minecolonies/horizon/block/blockhutbuilder.json`.
    ///
    /// The attribute's path is full for the same reason, and it is not a
    /// preference: `owned_declaration_id` only prefixes a name that has no `:`,
    /// and with the mod id — so `"mc_mob_damage"` would declare
    /// `ported_minecolonies:mc_mob_damage` and leave the id the raider lot
    /// writes (`entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE`) unregistered. A
    /// full id in a namespace the manifest owns is accepted
    /// (`horizon-mod-api/src/parts/owned_namespaces.rs:134-135`, where
    /// `"porter:bare"` and `"legacy:pot"` are both what `owned_declaration_id`
    /// answers).
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        // `api/entity/mobs/RaiderMobUtils.java:45` — `new RangedAttribute(
        // "mc_mob_damage", 2.0, 1.0, 20)`, which Java registers in
        // `Constants.MOD_ID`'s namespace. Every raider's spawn writes it
        // (`entity_mobs::spawn::attributes`, third tuple, from
        // `AbstractEntityMinecoloniesMonster.java:245`), and the engine refuses a
        // write to an attribute no mod declared — which is what made
        // `spawn_raiders` remove each raider it had just made. The three numbers
        // are read from `entity_mobs::constants`, where each carries its line.
        //
        // `syncable = true`: Java leaves vanilla's `Attribute` field alone and
        // never calls `setSyncable` on this `RangedAttribute`, whose 1.20.1
        // default is `true`; `a verifier` for Horizon's 26.3.
        // `Sentiment::Positive` is `Attribute.setSentiment`'s default, and a
        // default `AttributeTooltip` is the plain `Ranged` reading a bare
        // `RangedAttribute` gets (`horizon-mod-vocab/src/entity/types.rs:1489-1512`).
        //
        // `expect` rather than `RegistrationContext::refuse`: `register` answers
        // nothing, and the file's own precedent for a declaration this mod cannot
        // do without is `block_entity_part`'s `expect`. A refused declaration
        // would also discard every other declaration of the mod, so a message
        // naming the attribute is the more useful failure.
        registrar
            .declare_attribute(
                entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE,
                entity_mobs::constants::MOB_ATTACK_DAMAGE_DEFAULT.v(),
                entity_mobs::constants::MOB_ATTACK_DAMAGE_MIN.v(),
                entity_mobs::constants::MOB_ATTACK_DAMAGE_MAX.v(),
                true,
                Sentiment::Positive,
                AttributeTooltip::default(),
            )
            .expect("`minecolonies:mc_mob_damage` is declared once, in an owned namespace");
        // `EntityAttributeCreationEvent`: the row of each raider's entity type
        // (`core/MineColonies.java:222-258`, 36 `event.put(...)`, the same line
        // for every type). A living type a **content** file declares has its
        // template's row and no attribute of its own
        // (`horizon-mod-vocab/src/parts/entity_attributes.rs:73-76`), and that
        // file cannot add one: `mod_entity_row` refuses an attribute that is not
        // already the template's (`horizon-client/src/mod_content/entity_sounds.rs:17-26`).
        // This declaration is therefore the only way `minecolonies:mc_mob_damage`
        // enters a raider's row, which is what `living_set_attribute_base`
        // requires (`horizon-mod-vocab/src/host/living.rs:516-521`).
        //
        // It does not collide with the content row: the engine builds the row
        // from the template plus these overrides and **replaces** the type's row
        // (`horizon-world/src/attributes/entity.rs:213-237`, `:344-362`), which
        // `EntityRowError` has no `Duplicate` case for (`:92-96`). The 36 files
        // carry no `attributes` of their own, so nothing is dropped. The rest of
        // the row stays the template's; the real values are written at spawn by
        // `spawn_raiders` (`entity_mobs::spawn::attributes`), not here.
        for path in RAIDER_ENTITY_TYPES {
            registrar
                .declare_entity_attributes(
                    path,
                    RAIDER_ENTITY_TEMPLATE,
                    vec![(
                        entity_mobs::spawn::ATTR_MOB_ATTACK_DAMAGE.to_owned(),
                        entity_mobs::constants::MOB_ATTACK_DAMAGE_DEFAULT.v(),
                    )],
                )
                .unwrap_or_else(|error| panic!("the attribute set of `{path}`: {error:?}"));
        }
        let kind = registrar
            .block_entity_type(hut::TYPE_ID)
            .blocks(&hut::BLOCK_IDS)
            .build();
        registrar
            .block_entity_part(&kind, HutBlockEntity)
            .expect("a mod's own block entity type takes its Part");
        // `EntityCitizen.initTasks` (`core/entity/citizen/EntityCitizen.java:350-355`)
        // remplit le sélecteur du citoyen. Le type `minecolonies:citizen` vient du
        // contenu, donc la table `CITIZEN` ne peut entrer dans ce sélecteur que par
        // une `EntityPart` : `register_goals` la remet au jeu à chaque construction
        // du mob (`src/goal_selector/part.rs`).
        registrar.entity_part(goal_selector::CITIZEN_ENTITY, goal_selector::CitizenPart);
        // La mairie porte le meme type de block entity que la hutte, et c'est son
        // item qui recoit le hook de pose (`wire_founding/hook.rs:22-40`). Sans ces
        // deux lignes, poser une mairie ne fonde rien : `founding::found` refuse
        // `NoTownHall` quand la cellule ne contient aucun block entity.
        let town_hall_item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK);
        registrar.item_part(town_hall_item, wire_founding::Placed);
        let block = registrar.block_key(hut::BLOCK_ID);
        registrar.block_container(&block, hut::container());
        // Les deux types de recette que MineColonies déclare lui-même, `composting` et
        // `zero_waste`, lus et validés au chargement (`src/recipes_custom/mod.rs`). C'est le
        // seul enregistrement de ces deux noms : `src/crafting/register.rs` ne les déclare
        // plus, parce que deux déclarations du même nom font refuser le démarrage
        // (`horizon-mod-api/src/parts/crafting_recipes.rs:12-17`, `:40-46`).
        recipes_custom::register(registrar);
        // Le canal réseau du port, déclaré une fois : Java n'a qu'un canal
        // `minecolonies:net-channel` et 139 identifiants à l'intérieur
        // (`src/channel/route.rs`, `Channel::declaration`). Sans cette ligne, l'id
        // n'existe pas au chargement et le moteur refuse le premier octet qu'un client
        // envoie — c'est ce que le ticket mesurait à zéro.
        // Le gestionnaire décompose les fragments, recompose le corps et le remet à
        // `Channel::receive`; le récepteur est encore `Discard`, un point d'entrée que
        // T-0073 ne branche volontairement sur aucun écran.
        let declaration = channel::Channel::declaration();
        registrar
            .payload_handlers()
            .registrar(&declaration.version)
            .executes_on(declaration.thread)
            .play_bidirectional(
                declaration.id,
                Arc::new(channel::Handler::new(Arc::new(channel::Discard))),
                // Le cote client a son propre gestionnaire : sans lui, le moteur refuse le
                // premier message en `Play` et deconnecte (« has no client payload handler
                // for minecolonies:net-channel »). Le recepteur reste `Discard` : aucun
                // ecran n'est branche, c'est le point d'entree que T-0073 laisse ouvert.
                Some(Arc::new(channel::Handler::new(Arc::new(channel::Discard)))),
            );
    }

    /// The click: first the colony's refusal
    /// (`ColonyPermissionEventHandler.java:338-428`), server-side only — a
    /// refused click opens nothing, hut menu included. An allowed click goes
    /// on to the status line and `Continue`, so the engine's own menu opens.
    /// The rule is [`permissions_api::policy::Rules::touch_block`].
    fn right_click_block(&self, mut host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(server) = &mut host {
            let refused = permissions_api::clicks::right_click_block(&mut **server, event);
            if matches!(refused, Flow::Cancel) {
                return Flow::Cancel;
            }
        }
        menu::right_click_block(host, event)
    }

    /// A block about to be broken: a player the colony does not allow to break
    /// blocks there keeps it
    /// (`ColonyPermissionEventHandler.java:222-268`). The rule is
    /// [`permissions_api::policy::Rules::break_block`]; this method is the
    /// subscription and nothing else.
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        permissions_api::gestures::break_block(host, event)
    }

    /// A block about to be placed (`BlockEvent.EntityPlaceEvent`): a player the
    /// colony does not allow to place blocks — or huts, when the block is one —
    /// keeps it (`ColonyPermissionEventHandler.java:95-149`). A mob's placement
    /// is never refused (`:143-148`); the rule is
    /// [`permissions_api::policy::Rules::place`].
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        permissions_api::gestures::place(host, event)
    }

    /// A bucket about to be filled (`FillBucketEvent`): a player the colony
    /// does not allow to fill buckets there fills nothing
    /// (`ColonyPermissionEventHandler.java:541-552`). The rule is
    /// [`permissions_api::policy::Rules::fill_bucket`]; this method is the
    /// subscription and nothing else.
    fn fill_bucket(&self, host: &mut dyn ServerHost, event: &mut FillBucketEvent<'_>) -> Flow {
        permissions_api::clicks::fill_bucket(host, event)
    }

    /// An item about to be tossed (`ItemTossEvent`): a player the colony does
    /// not allow to toss items there tosses nothing — and the stack is given
    /// back to them (`ColonyPermissionEventHandler.java:509-515`), because the
    /// hook's contract loses a cancelled toss's items. The rule is
    /// [`permissions_api::policy::Rules::toss_item`]; this method is the
    /// subscription and nothing else.
    fn item_toss(&self, host: &mut dyn ServerHost, event: &mut ItemTossEvent) -> Flow {
        permissions_api::items::item_toss(host, event)
    }

    /// A ground item a player touches (`EntityItemPickupEvent`): where the
    /// colony does not allow pickup, `can_pickup` is set `False` — except
    /// the player's own thrown item, always allowed
    /// (`ColonyPermissionEventHandler.java:525-530`). The rule is
    /// [`permissions_api::policy::Rules::pickup_item`].
    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        permissions_api::items::item_picked_up(host, event)
    }

    /// An entity about to be right-clicked (`PlayerInteractEvent.EntityInteract`):
    /// a player the colony does not allow to right-click entities there gets
    /// `Fail` — the click ends (`ColonyPermissionEventHandler.java:429-447`),
    /// because this hook's contract is `replace`, not `cancel`. The rule is
    /// [`permissions_api::policy::Rules::touch_entity`]; the client side
    /// judges nothing, as the Java handler is server-registered.
    fn entity_interact(
        &self,
        mut host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if let HostSide::Server(server) = &mut host {
            return permissions_api::entities::entity_interact(&mut **server, event);
        }
        None
    }

    /// An entity about to be right-clicked at a point
    /// (`PlayerInteractEvent.EntityInteractSpecific`): same refusal as
    /// `entity_interact`, without the free-tag door (:491-507). The rule is
    /// [`permissions_api::policy::Rules::touch_entity`]; this method is the
    /// subscription and nothing else.
    fn entity_interact_specific(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityInteractSpecificEvent<'_>,
    ) -> Flow {
        permissions_api::entities::entity_interact_specific(host, event)
    }

    /// An entity about to be attacked (`AttackEntityEvent`): a player the
    /// colony does not allow to attack it there — a citizen without
    /// `ATTACK_CITIZEN`, other prey without `ATTACK_ENTITY` — lands no blow
    /// (`ColonyPermissionEventHandler.java:595-641`); a monster always
    /// takes the hit. The rule is
    /// [`permissions_api::policy::Rules::attack`]; this method is the
    /// subscription and nothing else.
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        permissions_api::entities::attack_entity(host, event)
    }

    /// `/mcproto hire <pos>` and `/colony …`: the two roots this slice answers
    /// without a screen (a `menu_button` has nothing in content to trigger it,
    /// §3 M1). `/colony` comes from the one table `commands::SPECS` holds, so an
    /// alias and its subcommand cannot drift apart.
    fn register_commands(&self, host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        hire::register_commands(host, event);
        wiring::register_commands(host, event);
    }

    /// A parsed mod command, after permission checks and argument resolution.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        // `hire` first: it claims one word of `/mcproto`, and answers `Continue`
        // for everything else, which is what leaves `/colony` to the wiring.
        match hire::run(host, event) {
            Flow::Continue => wiring::run(host, event),
            answered => answered,
        }
    }

    /// The only window in which a citizen can be disarmed: it is already in the
    /// level's lists here, and its own tick has not started
    /// (`crates/horizon-mod-vocab/src/hooks/entity_join_level.rs:20-32`).
    ///
    /// The same window gives the citizen the state of its job machine
    /// (`wire_tick::citizen::enrol`): it is written once, and a citizen coming
    /// back from a save keeps the one its compound holds.
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        citizen::join(host, event);
        wire_tick::citizen::enrol(host, event.entity, event.kind);
        Flow::Continue
    }

    /// Whether this mod wants `entity_tick_pre` told at all: it does.
    ///
    /// The declaration has a single boolean per family and no per-type filter
    /// (`crates/horizon-mod-vocab/src/hooks/entity_tick_listened.rs:5-16`), so the
    /// kind is filtered in [`Self::entity_tick_pre`], which is the cheaper place
    /// than asking the game to keep a list.
    fn entity_tick_listened(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    /// The citizen's own clock: one pass of `CitizenAI`'s machine per game tick,
    /// for the citizen entity type and no other family
    /// (`crates/horizon-mod-vocab/src/hooks/entity_tick_pre.rs:7-26`).
    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        wire_tick::citizen::entity_tick(host, event);
        Flow::Continue
    }

    /// A mob the game has just made, before it runs: Java's `finalizeSpawn`
    /// (`api/entity/mobs/AbstractEntityMinecoloniesRaider.java:367-378`), which
    /// equips a raider and touches **no** attribute. `entity_mobs::spawn::finalize`
    /// keeps that split — the numbers arrive later, in `spawn_raiders`, on a mob
    /// already in the level (Java's `:410`) — and answers `Continue` for every
    /// kind that is not one of the 36 raiders
    /// (`horizon-mod-vocab/src/entity/types.rs`, `types::from_identifier`).
    ///
    /// This listener is the only thing that equips a raider **the game** builds
    /// (a natural spawn, `/summon`, a spawn egg): `spawn_raiders` equips the ones
    /// it places itself. The host here is read-only, which is why the pirate
    /// captain's coin cannot be drawn and `FALLBACK_PIRATE_ARMOUR` stands in
    /// (`entity_mobs/MANQUANT.md`, M-12).
    fn finalize_spawn(&self, host: &dyn Host, event: &mut FinalizeSpawnEvent<'_>) -> Flow {
        entity_mobs::spawn::finalize(host, event)
    }

    /// A blast about to break blocks and reach entities: what a colony is
    /// configured to spare is taken out of both lists
    /// (`ColonyPermissionEventHandler.java:276-313`).
    ///
    /// The rule and its tests are in `permissions_api::explosions`; this method
    /// is the subscription the SDK requires and nothing else. The configuration
    /// file is not wired yet, so the setting is `Config::default()` —
    /// `DAMAGE_ENTITIES`, the Java default (`ServerConfiguration.java:187`) —
    /// and `permissions_api/MANQUANT.md` §11 says so rather than pretending to
    /// read a file.
    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        permissions_api::explosions::detonate(host, event);
    }

    /// A bow about to loose (`ArrowLooseEvent`): a player the colony does not
    /// allow to shoot arrows there looses nothing
    /// (`ColonyPermissionEventHandler.java:562-565`), judged at the shooter's
    /// position (`:564`). The rule is
    /// [`permissions_api::policy::Rules::shoot_arrow`]; this method is the
    /// subscription and nothing else.
    fn arrow_loose(&self, host: &mut dyn ServerHost, event: &mut ArrowLooseEvent<'_>) -> Flow {
        permissions_api::damage::arrow_loose(host, event)
    }

    /// A blast about to start (`ExplosionEvent.Start`): under
    /// `DAMAGE_NOTHING` with colony protection on, an origin inside a colony
    /// stops it before anything happens
    /// (`ColonyPermissionEventHandler.java:321-329`). The rule is
    /// [`permissions_api::explosions::stops_explosion`]; the setting is still
    /// `Config::default()` — `DAMAGE_ENTITIES`, so this refuses nothing until
    /// the config file is wired (`permissions_api/MANQUANT.md` §10-§11).
    fn explosion_start(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionStartEvent<'_>,
    ) -> Flow {
        permissions_api::damage::explosion_start(host, event)
    }

    /// A living entity about to take damage (`LivingDamageEvent.Pre`): a
    /// citizen of a raided colony must not hurt a non-hostile player of it
    /// (`ColonyPermissionEventHandler.java:576-586`). The rule is
    /// [`permissions_api::policy::citizen_hurts_player`]. This hook's host is a
    /// level host, which cannot read the victim's rank or the raid state, so
    /// the refusal is wired but inert for now
    /// (`permissions_api/MANQUANT.md` §10); this method is the subscription
    /// and nothing else.
    fn living_damage_pre(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        permissions_api::damage::living_damage_pre(level, event)
    }

    /// The data load: the third-party mods this install has, read once.
    ///
    /// Java asks `ModList.get().isLoaded(...)` three times in
    /// `CompatibilityManager.discoverModCompat()` (`:819-834`) and keeps the
    /// answer in the static fields of `Compatibility.java:166-170`; this method
    /// asks the host once per reload and keeps the same answer in
    /// [`COMPAT_INSTALLATION`]. `Installation::scan` is the rule — a mod the
    /// host does not name is absent, and the match is exact (`tconstruct`, never
    /// `tconstruct_plus`) — and this method only hands it what `Host::is_loaded`
    /// answered (`host/levels.rs:6-13`).
    ///
    /// The listener registry is not used: the port declares no server reload
    /// listener, and the hook is the one place the SDK offers for reading the
    /// mod list at a data load (`hooks/add_server_reload_listeners.rs:3-17`).
    fn add_server_reload_listeners(
        &self,
        host: &dyn Host,
        _event: &mut AddServerReloadListenersEvent<'_>,
    ) {
        let installation = Installation::scan(
            ThirdParty::ALL
                .into_iter()
                .map(ThirdParty::id)
                .filter(|id| host.is_loaded(*id)),
        );
        *COMPAT_INSTALLATION
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = installation;
    }

    /// A container that has just been filled: `SupplyLoot.doApply`'s gate.
    ///
    /// The rule is `loot_supply::inject`, asked once per crate whose datapack
    /// list names this table (`Crate::hears`, the 14 camp tables and the 9 ship
    /// tables). What the hook cannot do yet is the `push` itself: the drop list
    /// holds SDK `ItemStack`s, whose `ItemKey` only `Host::item_key` mints, and
    /// this hook's host is a `&dyn LevelHost` (`hooks/container_loot_filled.rs`,
    /// the `level Host provides reads only`) with no item read. The missing
    /// accessor is `hook_placed/MANQUANT.md` §3 and `loot_supply/MANQUANT.md`
    /// M-1; the report names it rather than inventing a key.
    fn container_loot_filled(
        &self,
        _level: &dyn LevelHost,
        event: &mut ContainerLootFilledEvent<'_>,
    ) {
        let table = event.context.table;
        for from in crate::loot_supply::Crate::BOTH {
            if !from.hears(table) {
                continue;
            }
            let _verdict = crate::loot_supply::inject(from, table, true);
        }
    }

    /// A loot condition of this port's kinds: `minecolonies:research_unlocked`
    /// and `minecolonies:entity_in_biome_tag` (the two kinds
    /// `ModLootConditions.java:25-26` registers).
    ///
    /// The kind is named, the JSON is parsed by the module, and `holds` is the
    /// module's answer. What the hook cannot read is the colony: the event has no
    /// `Host` (`hooks/loot_condition.rs:5-8`, "No enumeration or full Host is
    /// exposed"), and the entity snapshot carries no colony id
    /// (`research_unlocks/MANQUANT.md` §2), so `colonies::Absent` is the honest
    /// reader until one of the two exists. The rule and its test are the
    /// deliverable; the in-game answer is named in the report.
    ///
    /// Same shape for the biome tag: `ctx.biome` is carried, but the event's
    /// `tags` (`world/tags.rs:24`: item/block/fluid reads only) cannot answer
    /// `biome.is(tag)`, and the biome read (`Host::level_biome_in_tag`,
    /// `host/levels.rs:173-179`) needs the `Host` the hook does not expose —
    /// so `loot_conditions::Absent` answers the third branch until then. The
    /// tag-absent and entity-absent branches already answer as Java does.
    fn loot_condition(&self, event: &mut LootConditionEvent<'_>) {
        if event.kind == research_unlocks::KIND {
            let Ok(condition) = research_unlocks::Condition::read(event.data) else {
                return;
            };
            let parameters = research_unlocks::Parameters::of(event.ctx);
            event.holds = condition
                .evaluate(&parameters, &research_unlocks::colonies::Absent)
                .value();
            return;
        }
        if event.kind == loot_conditions::KIND {
            let Ok(condition) = loot_conditions::Condition::read(event.data) else {
                return;
            };
            let parameters = loot_conditions::Parameters::of(event.ctx);
            event.holds = condition.holds(&parameters, &loot_conditions::Absent);
        }
    }
}

/// Le Part du block entity `minecolonies:hut`, enregistré par
/// [`Hooks::register`] à la place de [`hut::Hut`] : il lui délègue le compound
/// initial et la déclaration de tick, et il ajoute la relecture de la colonie
/// au chargement.
///
/// **Pourquoi ici et pas dans `src/hut.rs`.** Le hook
/// `block_entity_on_load` est scopé Part : le dispatch généré du SDK pinné
/// n'appelle que les Parts déclarés pour le type reçu
/// (`dispatch_block_entity_on_load` filtre par type puis
/// `part.block_entity_on_load(...)`,
/// `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:14554-14557`),
/// et sa signature vit sur `BlockEntityPart`
/// (`mod_api_generated.rs:9483`), pas sur `Hooks`. Le filtrage par
/// [`hut::TYPE_ID`] est donc celui du dispatch : ce Part n'est jamais appelé
/// pour un autre type. `src/hut.rs` reste intact, chaque méthode déléguée y
/// garde sa règle et ses tests.
pub struct HutBlockEntity;

#[mod_api::horizon_part]
impl BlockPart for HutBlockEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for HutBlockEntity {
    /// Le compound initial d'une hutte, celui de [`hut::Hut`].
    fn block_entity(
        &self,
        side: LevelSide<'_>,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        <hut::Hut as BlockEntityPart>::block_entity(&hut::Hut, side, event)
    }

    /// La déclaration de tick d'une hutte, celle de [`hut::Hut`].
    fn block_entity_ticks(&self, host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        <hut::Hut as BlockEntityPart>::block_entity_ticks(&hut::Hut, host, event)
    }

    /// Une hutte vient d'être attachée à son niveau, données déjà appliquées
    /// (`IBlockEntityExtension.onLoad`) : la colonie rangée à la mairie se
    /// relit. Le résultat n'a pas encore de consommateur ; ce hook est
    /// l'appelant en jeu de [`restored_on_load`], et rien de plus.
    fn block_entity_on_load(&self, host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        let _ = restored_on_load(host, event.entity);
    }
}

/// La colonie que le block entity `entity` porte, relue au chargement, ou
/// `None` quand il n'y en a pas.
///
/// Côté serveur seulement : la copie cliente d'un chunk n'a pas d'autorité à
/// relire. La position est lue **sur le compound**, dans l'ancre de
/// l'enveloppe [`wire_persistence::envelope::KEY_ANCHOR`] sous
/// [`wire_persistence::KEY_SAVE`] — le compound lu par `data()` est celui de
/// `saveWithoutMetadata`, sans position des métadonnées. Une mairie sans
/// enveloppe (jamais sauvée, ou posée avant ce module) rend `None` sans
/// rien afficher : ce n'est pas un refus, c'est l'état normal d'une mairie
/// neuve. Tout autre refus de [`wire_persistence::restore`] rend `None` de
/// même — le hook ne crie pas, il constate.
fn restored_on_load(
    host: HostSide<'_>,
    entity: BlockEntityRef,
) -> Option<wire_persistence::Restored> {
    let HostSide::Server(host) = host else {
        return None;
    };
    let reads: &dyn Host = &*host;
    let data = entity.data(reads)?;
    let Some(Tag::Compound(envelope)) = data.get(&wire_persistence::KEY_SAVE.into()) else {
        return None;
    };
    let at = hut::position_in(envelope, wire_persistence::envelope::KEY_ANCHOR)?;
    let level = entity.level(reads)?;
    wire_persistence::restore(reads, level, at).ok()
}

#[cfg(test)]
mod register_tests {
    use super::{RAIDER_ENTITY_TEMPLATE, RAIDER_ENTITY_TYPES};

    /// [`RAIDER_ENTITY_TYPES`] is the content folder's `ls`, and
    /// `entity_mobs::types::KINDS` is the raider table: the two must name the
    /// same 36 types, or a declaration would land on a type nothing spawns (and
    /// a spawner's type would keep a row without `minecolonies:mc_mob_damage`).
    #[test]
    fn the_thirty_six_declared_ids_are_the_raider_table() {
        let kinds = crate::entity_mobs::types::KINDS;
        assert_eq!(RAIDER_ENTITY_TYPES.len(), kinds.len());
        let mut declared: Vec<&str> = RAIDER_ENTITY_TYPES.to_vec();
        declared.sort_unstable();
        let mut from_table: Vec<String> = kinds
            .iter()
            .map(|kind| format!("{}:{}", crate::entity_mobs::types::NAMESPACE, kind.path))
            .collect();
        from_table.sort_unstable();
        for (declared, table) in declared.iter().zip(&from_table) {
            assert_eq!(*declared, table.as_str(), "the two tables disagree");
        }
        assert_eq!(RAIDER_ENTITY_TEMPLATE, "minecraft:zombie");
    }
}
pub mod loops;

/// Les deux hooks de tick, au niveau du trait : ce que le port branche, pas la
/// machine qu'il appelle (celle-là est testée dans `wire_tick::citizen`).
///
/// **Ce que le faux hôte ne sait pas faire.** `harness::FakeHost` laisse toutes
/// les aires de `ServerHost` au défaut paniquant du SDK sauf `services`
/// (`src/harness/host.rs:373`), et `mod_state` en fait partie : `attachments()`
/// est `unimplemented!`. Or c'est le seul appel d'hôte du chemin citoyen
/// (`wire_tick::citizen::enrol`, `wire_tick::citizen::entity_tick` lisent et
/// écrivent l'attachement `CITIZEN`). Un citoyen ne peut donc pas être tické
/// jusqu'au bout ici : la panique `attachments` est **la** preuve que le hook a
/// délégué, puisqu'aucune autre branche ne touche l'hôte. Le rapport dit ce qui
/// manque pour aller plus loin.
#[cfg(test)]
mod tick_hook_tests {
    use super::*;

    #[test]
    fn le_hook_ecoute_demande_les_ticks_d_entite() {
        let mut host = crate::harness::FakeHost::new();
        let mut event = EntityTickListenedEvent { listened: false };
        Mod.entity_tick_listened(&mut host, &mut event);
        assert!(
            event.listened,
            "sans `listened`, le jeu ne dit aucun tick (`entity_tick_listened.rs:5-16`)"
        );
        assert!(
            host.calls().is_empty(),
            "demander les ticks ne coûte aucun appel d'hôte"
        );
    }

    #[test]
    fn une_entite_qui_n_est_pas_un_citoyen_ne_coute_aucun_appel() {
        let mut host = crate::harness::FakeHost::new();
        let mut event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 42,
            kind: "minecraft:wandering_trader",
            cancelled: false,
        };
        assert_eq!(Mod.entity_tick_pre(&mut host, &mut event), Flow::Continue);
        assert!(
            host.calls().is_empty(),
            "le type est comparé avant tout appel (`wire_tick/citizen.rs:473-475`, `:495-497`)"
        );
    }

    /// `entity_join_level` porte deux appels : `citizen::join` puis
    /// `wire_tick::citizen::enrol`. Les deux rendent `Continue` sans rien
    /// demander pour une entité ordinaire, qui rejoint un niveau à chaque
    /// chargement de chunk.
    #[test]
    fn une_entite_ordinaire_qui_rejoint_le_niveau_ne_coute_aucun_appel() {
        let mut host = crate::harness::FakeHost::new();
        let mut event = EntityJoinLevelEvent {
            dimension: "minecraft:overworld",
            entity: 43,
            kind: "minecraft:item",
            pos: [0.0, 64.0, 0.0],
            loaded_from_disk: false,
            cancelled: false,
        };
        assert_eq!(Mod.entity_join_level(&mut host, &mut event), Flow::Continue);
        assert!(
            host.calls().is_empty(),
            "`citizen::join` et `enrol` filtrent le type avant l'hôte"
        );
    }

    /// Le hook **atteint** `wire_tick::citizen::entity_tick` : l'état qu'`enrol`
    /// pose sur un citoyen est lu et réécrit par un tick.
    ///
    /// `FakeHost` porte le store d'attachements du niveau depuis le commit
    /// `00795d9` (`src/harness/host.rs:378`), donc le chemin n'interrompt plus le
    /// faux hôte : la preuve est l'état qui change, pas une panique. L'entité
    /// ordinaire du test précédent, elle, laisse le store intact.
    #[test]
    fn un_citoyen_atteint_entity_tick_et_sa_machine_avance() {
        use crate::wire_tick::citizen::{CITIZEN, Saved, enrol};
        use mod_api::Holder;
        use mod_api::prelude::ModStateHost;

        let mut host = crate::harness::FakeHost::new();
        assert!(
            enrol(&mut host, 7, crate::citizen::KIND),
            "l'état du citoyen est posé sur l'entité"
        );
        let mut event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        assert_eq!(Mod.entity_tick_pre(&mut host, &mut event), Flow::Continue);
        let after = CITIZEN
            .get_existing(host.attachments(), Holder::Entity(7))
            .expect("le store répond")
            .expect("l'état enrolé est encore là");
        assert_ne!(
            after,
            Saved::new(),
            "le tick a lu l'état et l'a réécrit (`wire_tick/citizen.rs:495-512`)"
        );
    }
}

/// The three server hooks this file was missing, each on the module that carries
/// its rule.
///
/// The tests say what the wiring is worth without a game: the mod list is read
/// from the host at the data load, the fourteen camp tables pass the supply
/// gate, and the research condition answers true once the colony holds the
/// effect. The two limits the harness cannot cross are named in the report:
/// `container_loot_filled` has no item accessor on its `LevelHost`, and
/// `loot_condition` carries no colony id.
///
/// The fourth hook the original ticket named, `on_block_placed_by`, is a Part
/// hook (`scope = "item"`), already subscribed by `register` through
/// `wire_founding::Placed`; the free `Hooks` method is only the empty default
/// the generated trait declares, so no test calls it. The single-placement
/// proof is the second door below: a committed founding refuses the next one.
#[cfg(test)]
mod server_hook_tests {
    use super::*;

    use crate::compat_mods::Presence;
    use crate::founding::Ground;
    use crate::harness::{FakeHost, block_key};
    use crate::hook_placed::{Outcome, PlacedFacts, StoreFacts, commit, placed};
    use crate::manager::Manager;
    use crate::wire_founding::{TOWN_HALL_BLOCK, Writes};
    use mod_api::__private::parts_installation;
    use mod_api::prelude::{Players, ServicesServerHost};
    use mod_api::{BlockStateRecord, Compound, ItemStack, PlayerRef, Text};

    const OVERWORLD: &str = "minecraft:overworld";
    const AT: [i32; 3] = [100, 70, 100];
    const SPAWN: [i32; 3] = [0, 70, 0];

    /// A host that answers only the mod list: the one read
    /// `add_server_reload_listeners` makes. Every other area panics, so a hook
    /// that started reading the world here would fail this test.
    struct ModListHost {
        loaded: Vec<&'static str>,
    }

    impl mod_api::prelude::LevelsHost for ModListHost {
        fn is_loaded(&self, id: &str) -> bool {
            self.loaded.iter().any(|loaded| *loaded == id)
        }
    }

    mod_api::impl_host_areas!(ModListHost, except(levels));
    impl Host for ModListHost {}

    /// The mod list of the load is the `compat_mods` answer: one exact id, no
    /// prefix match, and the other three layers stay absent.
    #[test]
    fn dynamictrees_presence_is_read_at_reload() {
        let host = ModListHost {
            loaded: vec!["dynamictrees"],
        };
        let mut registry = <mod_api::ServerListenerRegistry as mod_api::__private::game::ServerReloadListenersOrder>::new();
        let mut event = AddServerReloadListenersEvent {
            listeners: &mut registry,
        };
        Mod.add_server_reload_listeners(&host, &mut event);

        let installation = compat_installation();
        assert_eq!(
            installation.is(ThirdParty::DynamicTrees),
            Presence::Installed,
            "`dynamictrees` is one of the four ids the host answered"
        );
        assert_eq!(
            installation.is(ThirdParty::Tinkers),
            Presence::Absent,
            "the scan is exact: an absent id does not install a layer"
        );
        assert_eq!(installation.count(), 1);
    }

    /// A store that counts the writes a founding costs.
    #[derive(Default)]
    struct Recorder {
        records: usize,
    }

    impl Writes for Recorder {
        fn break_block(&mut self, _at: [i32; 3]) -> bool {
            true
        }

        fn write_record(&mut self, _at: [i32; 3], colony: &crate::colony::Colony) -> bool {
            self.records += 1;
            colony.id > 0
        }

        fn link(&mut self, _at: [i32; 3], _colony: i32) -> bool {
            true
        }

        fn write_store(&mut self, _at: [i32; 3], _store: &Compound) -> bool {
            true
        }

        fn tell(&mut self, _line: Text) -> bool {
            true
        }
    }

    /// A ground that holds the hall everywhere: a fresh town hall sees itself.
    struct Hall;

    impl Ground for Hall {
        fn is_free(&self, _at: [i32; 3]) -> bool {
            true
        }

        fn holds_town_hall(&self, _at: [i32; 3]) -> bool {
            true
        }
    }

    const HALL: Hall = Hall;

    fn stack() -> ItemStack {
        ItemStack::new(parts_installation::item_key(1), 1).expect("one item")
    }

    fn state_of(name: &str) -> mod_api::BlockState {
        BlockStateRecord::new(block_key(name), 0).into()
    }

    fn owner() -> PlayerRef {
        let mut host = FakeHost::new();
        host.join(7);
        host.players().acting_player().expect("the player joined")
    }

    fn hall<'a>(stack: &'a ItemStack) -> PlacedFacts<'a> {
        PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), stack)
            .town_hall(block_key(TOWN_HALL_BLOCK))
            .dimension(OVERWORLD)
            .named("Simon")
            .with_spawn(SPAWN)
            .ground(&HALL)
    }

    /// The placement door founds once, and the same door, given the store the
    /// first founding wrote, refuses the second placement: one placement, one
    /// colony, not two.
    ///
    /// The Part hook (`wire_founding::Placed`) is the only placement writer and
    /// its `ItemPart::on_block_placed_by` needs a full `ServerHost` the fake host
    /// does not carry past the player read; `placed`/`commit` delegate to the
    /// same `wire_founding::place`/`apply` the Part runs, so the test drives
    /// exactly that pair.
    #[test]
    fn a_second_founding_door_is_refused_once_the_store_holds_the_colony() {
        let stack = stack();
        let mut manager = Manager::new();
        let mut writes = Recorder::default();
        let first = placed(&hall(&stack));
        assert!(
            matches!(first, Outcome::Founded { .. }),
            "the first door founds the hall"
        );
        commit(&first, &mut manager, &mut writes).expect("the record is accepted");
        assert_eq!(writes.records, 1, "one colony, one record");
        assert_eq!(manager.len(), 1);

        let again = hall(&stack).store(StoreFacts::Read(&manager));
        assert!(
            matches!(placed(&again), Outcome::Refused(_)),
            "the second door, with the store the first one wrote, does not found again"
        );
        assert_eq!(manager.len(), 1, "still one colony");
    }

    /// A level the loot hook can ask; all of `LevelHost`'s reads are defaults.
    struct OpenLevel;

    impl LevelHost for OpenLevel {}

    /// Each of the fourteen tables the camp modifier names passes the gate, and
    /// the hook reaches that gate for a container fill.
    ///
    /// What this test proves is the **predicate**: `Crate::hears` on the
    /// fourteen tables and `inject(...).appends()`. The hook's call to `inject`
    /// has no observable effect here — `LevelHost` names no item, so the drop
    /// list cannot grow — and `drops.is_empty()` is true whether the branch runs
    /// or not. The append is the limit named in the report, not a second
    /// assertion.
    #[test]
    fn supply_crate_is_appended_to_the_14_camp_tables() {
        let camp = crate::loot_supply::Crate::Camp;
        assert_eq!(camp.listens_to().len(), 14, "the datapack names fourteen");
        for table in camp.listens_to() {
            assert!(camp.hears(table), "`{table}` is one of the camp's tables");
            assert!(
                crate::loot_supply::inject(camp, table, true).appends(),
                "`{table}` passes `SupplyLoot.doApply`'s gate"
            );
        }
        assert!(
            !camp.hears("minecraft:chests/underwater_ruin_small"),
            "a ship table is not the camp's"
        );

        let context: mod_api::ContainerLootFilled<'_> =
            mod_api::__private::built::ContainerLootFilled {
                table: camp.listens_to()[0],
                dimension: OVERWORLD,
                origin: [0.0, 0.0, 0.0],
                block: None,
                entity: None,
                opener: None,
            }
            .into();
        let mut drops: Vec<ItemStack> = Vec::new();
        let mut event = ContainerLootFilledEvent {
            context: &context,
            drops: &mut drops,
        };
        Mod.container_loot_filled(&OpenLevel, &mut event);
        assert!(
            drops.is_empty(),
            "no `item_key` on `LevelHost`: the gate above is what this test proves, \
             not an append"
        );
    }

    /// The condition answers true once the colony holds the effect, and the
    /// killer branch is the source that answered. The hook itself is then
    /// called on the `KIND`: the SDK's loot context carries no colony id, so
    /// `Parameters::of` leaves `Subject::colony` at `None`
    /// (`research_unlocks/MANQUANT.md` §2) and `Absent` answers **false** — the
    /// negative path of the wiring, not a shortcut around it.
    #[test]
    fn research_unlocked_condition_is_true_after_the_research() {
        use crate::research_unlocks::{Branch, Condition, Held, Parameters, Server, Step, Subject};

        let mut held = Held::new();
        held.set(7, "fishingtreasure", 1.0);
        let manager = Manager::new();
        let server = Server::new(&manager, &held);
        let parameters = Parameters {
            killer: Some(Subject::of("minecolonies:citizen", Some(7))),
            ..Parameters::default()
        };

        let condition = Condition::effect("minecolonies:effects/fishingtreasure");
        let decision = condition.evaluate(&parameters, &server);
        assert!(decision.value(), "the colony holds the effect");
        assert_eq!(
            decision.step(Branch::Killer),
            Step::Holds,
            "the killer's colony answered, and the chain stopped there"
        );

        /// No tag read: the condition's rule never asks for one.
        struct NoTags;
        impl mod_api::Tags for NoTags {}

        let data = condition.json();
        let ctx = mod_api::LootContext::new(7);
        let mut event = LootConditionEvent {
            kind: crate::research_unlocks::KIND,
            data: &data,
            ctx: &ctx,
            tags: &NoTags,
            holds: true,
        };
        Mod.loot_condition(&mut event);
        assert!(
            !event.holds,
            "the hook reached `Condition::read` and `Absent` answered no"
        );
    }

    /// `minecolonies:entity_in_biome_tag` is claimed by the hook too: `any()`
    /// (`EntityInBiomeTag.java:51-54`) holds even with no entity in the
    /// context, and `holds` starts false so only the hook can have set it.
    #[test]
    fn loot_conditions_entity_in_biome_tag_any_holds_without_entity() {
        struct NoTags;
        impl mod_api::Tags for NoTags {}

        let data = crate::loot_conditions::Condition::any().json();
        let ctx = mod_api::LootContext::new(7);
        let mut event = LootConditionEvent {
            kind: crate::loot_conditions::KIND,
            data: &data,
            ctx: &ctx,
            tags: &NoTags,
            holds: false,
        };
        Mod.loot_condition(&mut event);
        assert!(event.holds, "the hook claimed the kind and `any()` held");
    }

    /// With a tag, no entity answers false (`:56-62`). `holds` starts true,
    /// so only the hook reaching `Condition::read` can have cleared it — an
    /// unclaimed kind would have left the preset untouched.
    #[test]
    fn loot_conditions_entity_in_biome_tag_with_tag_needs_the_entity() {
        struct NoTags;
        impl mod_api::Tags for NoTags {}

        let data = crate::loot_conditions::Condition::of("minecraft:is_ocean").json();
        let ctx = mod_api::LootContext::new(7);
        let mut event = LootConditionEvent {
            kind: crate::loot_conditions::KIND,
            data: &data,
            ctx: &ctx,
            tags: &NoTags,
            holds: true,
        };
        Mod.loot_condition(&mut event);
        assert!(
            !event.holds,
            "the hook reached `Condition::read` and no entity answered no"
        );
    }
}

/// Le hook de chargement de la mairie, exercé sans partie.
///
/// Le chemin complet est là : une colonie écrite par
/// [`wire_persistence::save`] dans le compound de la mairie, la poignée de ce
/// block entity présentée au hook [`HutBlockEntity::block_entity_on_load`],
/// et la même relecture que le hook appelle rend la colonie sauvée, avec son
/// id et son nom. Une mairie sans enveloppe ne panique pas et n'affiche rien.
///
/// `FakeHost` ne sait pas répondre `level`/`position` sur une poignée — ses
/// défauts de backend sont la panique du SDK — donc [`LoadHost`] les ajoute
/// par délégation, et rien d'autre : tout le reste du chemin (le compound,
/// la fusion de la sauvegarde) est celui de `FakeHost`.
#[cfg(test)]
mod load_hook_tests {
    use super::*;

    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::__private::parts_installation;
    use mod_api::prelude::*;
    use mod_api::{
        Backend, BackendMut, BackendMutRef, BackendRef, BlockEntityError, BlockEntityTypeKey,
        LevelRef,
    };

    use crate::harness::FakeHost;

    const HALL: [i32; 3] = [10, 64, -20];
    const ID: i32 = 7;
    const NAME: &str = "Bridgewater";

    /// `FakeHost`, plus les lectures de backend que le hook fait sur la
    /// poignée (`level`, `position`, `kind`).
    struct LoadHost {
        inner: FakeHost,
        handles: RefCell<Vec<([i32; 3], BlockEntityRef)>>,
    }

    impl LoadHost {
        fn new(inner: FakeHost) -> Self {
            Self {
                inner,
                handles: RefCell::default(),
            }
        }

        fn at(&self, entity: BlockEntityRef) -> Option<[i32; 3]> {
            self.handles
                .borrow()
                .iter()
                .find(|(_, minted)| *minted == entity)
                .map(|(pos, _)| *pos)
        }

        fn level(&self) -> LevelRef {
            self.inner.level.level()
        }
    }

    impl BlockEntitiesHost for LoadHost {
        fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
            let entity = <FakeHost as BlockEntitiesHost>::block_entity(&self.inner, level, pos)?;
            let mut known = self.handles.borrow_mut();
            if !known.iter().any(|(_, minted)| *minted == entity) {
                known.push((pos, entity));
            }
            Some(entity)
        }
    }

    impl BlockEntitiesBackend for LoadHost {
        fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
            <FakeHost as BlockEntitiesBackend>::block_entity_data(&self.inner, entity)
        }

        fn block_entity_kind(&self, entity: BlockEntityRef) -> Option<BlockEntityTypeKey> {
            self.at(entity)
                .map(|_| parts_installation::block_entity_type_key(1))
        }

        fn block_entity_position(&self, entity: BlockEntityRef) -> Option<[i32; 3]> {
            self.at(entity)
        }

        fn block_entity_level(&self, entity: BlockEntityRef) -> Option<LevelRef> {
            self.at(entity).map(|_| self.level())
        }
    }

    impl BlockEntitiesBackendMut for LoadHost {
        fn block_entity_merge_data(
            &mut self,
            entity: BlockEntityRef,
            data: Compound,
        ) -> Result<bool, BlockEntityError> {
            <FakeHost as BlockEntitiesBackendMut>::block_entity_merge_data(
                &mut self.inner,
                entity,
                data,
            )
        }
    }

    impl BlockEntitiesServerHost for LoadHost {
        fn block_entity_sync(&mut self, pos: [i32; 3]) {
            <FakeHost as BlockEntitiesServerHost>::block_entity_sync(&mut self.inner, pos)
        }
    }

    impl Host for LoadHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl ServerHost for LoadHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl Backend for LoadHost {}
    impl BackendMut for LoadHost {}

    mod_api::impl_host_areas!(LoadHost, except(block_entities));
    mod_api::impl_server_host_areas!(LoadHost, except(block_entities));
    mod_api::impl_backend_areas!(LoadHost, except(block_entities));
    mod_api::impl_backend_mut_areas!(LoadHost, except(block_entities));

    fn colony() -> crate::colony::Colony {
        let mut colony = crate::colony::Colony::new(ID, NAME, "minecraft:overworld", HALL, 42);
        colony.buildings.push(crate::colony::Building::new(
            &crate::building::Kind::TownHall.path(),
            HALL,
            1,
        ));
        colony
    }

    fn town_hall() -> crate::building::Building {
        let mut hall = crate::building::Building::new(crate::building::Kind::TownHall, HALL);
        hall.complete(1).expect("une mairie se construit au niveau 1");
        hall
    }

    /// Une mairie dont l'enregistrement vivant nomme la colonie, et où
    /// `wire_persistence::save` a rangé sa sauvegarde.
    fn saved_host() -> LoadHost {
        let mut inner = FakeHost::new();
        inner.level.put_block(HALL, crate::hut::BLOCK_ID, Some("north"));
        let mut data = crate::hut::initial_data();
        data.extend(Compound::from([(
            crate::wiring::KEY_RECORD.into(),
            Tag::Compound(colony().to_compound()),
        )]));
        inner.level.put_data(HALL, data);
        let mut host = LoadHost::new(inner);
        let level = host.level();
        let outcome = crate::wire_persistence::save(
            &mut host,
            level,
            HALL,
            &colony(),
            &[town_hall()],
            &BTreeMap::new(),
            &crate::research::Progress::default(),
        );
        assert_eq!(
            outcome.expect("la sauvegarde s'écrit"),
            crate::wire_persistence::Outcome::Wrote
        );
        host
    }

    fn loaded_event(host: &LoadHost) -> (BlockEntityRef, BlockEntityOnLoadEvent) {
        let entity = host
            .block_entity(host.level(), HALL)
            .expect("la mairie chargée a un block entity");
        let event = BlockEntityOnLoadEvent {
            id: parts_installation::block_entity_type_key(1),
            entity,
        };
        (entity, event)
    }

    #[test]
    fn une_mairie_sauvee_se_rel_it_au_chargement() {
        let mut host = saved_host();
        let (entity, mut event) = loaded_event(&host);
        // Le hook lui-même : la preuve est qu'il ne panique pas et que le
        // chemin qu'il appelle rend la colonie sauvée, id et nom compris.
        HutBlockEntity.block_entity_on_load(HostSide::Server(&mut host), &mut event);
        let restored = restored_on_load(HostSide::Server(&mut host), entity)
            .expect("la colonie rangée à la mairie se relit au chargement");
        assert_eq!(restored.colony.id, ID);
        assert_eq!(restored.colony.name, NAME);
    }

    #[test]
    fn une_mairie_sans_enveloppe_ne_fait_ni_panique_ni_refus_affiche() {
        let mut inner = FakeHost::new();
        inner.level.put_block(HALL, crate::hut::BLOCK_ID, Some("north"));
        inner.level.put_data(HALL, crate::hut::initial_data());
        let mut host = LoadHost::new(inner);
        let (entity, mut event) = loaded_event(&host);
        HutBlockEntity.block_entity_on_load(HostSide::Server(&mut host), &mut event);
        assert!(
            restored_on_load(HostSide::Server(&mut host), entity).is_none(),
            "sans enveloppe, rien à relire"
        );
        assert!(
            host.inner
                .calls()
                .iter()
                .all(|call| !matches!(call, crate::harness::Call::Feedback(_))),
            "aucun refus n'est affiché pour une mairie jamais sauvée"
        );
    }
}

pub mod ai_work_13;
pub mod ai_study;
pub mod quarrier;
