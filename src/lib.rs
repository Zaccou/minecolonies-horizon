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

use mod_api::{
    AttributeTooltip, EntityJoinLevelEvent, EntityTickListenedEvent, EntityTickPreEvent,
    ExplosionDetonateEvent, FinalizeSpawnEvent, Flow, Host, Hooks, HostSide, RegisterCommandsEvent,
    RegistrationContext, Registrar, RightClickBlockEvent, RunModCommandEvent, Sentiment, ServerHost,
};

/// The mod id of the package this code ships in (`horizon-mod.toml`).
pub const MOD_ID: &str = "ported_minecolonies";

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
    /// carries it, its `BlockEntityPart`, and the block's container with the menu
    /// it opens.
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
            .blocks(&[hut::BLOCK_ID, wire_founding::TOWN_HALL_BLOCK])
            .build();
        registrar
            .block_entity_part(&kind, hut::Hut)
            .expect("a mod's own block entity type takes its Part");
        // La mairie porte le meme type de block entity que la hutte, et c'est son
        // item qui recoit le hook de pose (`wire_founding/hook.rs:22-40`). Sans ces
        // deux lignes, poser une mairie ne fonde rien : `founding::found` refuse
        // `NoTownHall` quand la cellule ne contient aucun block entity.
        let town_hall_item = registrar.item_key(wire_founding::TOWN_HALL_BLOCK);
        registrar.item_part(town_hall_item, wire_founding::Placed);
        let block = registrar.block_key(hut::BLOCK_ID);
        registrar.block_container(&block, hut::container());
    }

    /// The click: a status line, the colony's summary when the hut knows one,
    /// and `Continue` so the engine's own menu opens.
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        menu::right_click_block(host, event)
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

    /// Le hook **atteint** `wire_tick::citizen::entity_tick` : pour la sorte
    /// citoyenne, la seule chose que la machine fait de l'hôte est
    /// `attachments()`, que `FakeHost` ne fournit pas
    /// (`src/harness/host.rs:373`). La panique le nomme ; l'entité ordinaire du
    /// test précédent, elle, passe sans paniquer.
    #[test]
    fn un_citoyen_atteint_entity_tick_que_le_faux_hote_interrompt() {
        let mut host = crate::harness::FakeHost::new();
        let mut event = EntityTickPreEvent {
            dimension: "minecraft:overworld",
            entity: 7,
            kind: crate::citizen::KIND,
            cancelled: false,
        };
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Mod.entity_tick_pre(&mut host, &mut event)
        }));
        let payload = outcome.expect_err("entity_tick lit l'attachement du citoyen");
        let message = payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| {
                payload
                    .downcast_ref::<&str>()
                    .map(|text| (*text).to_owned())
            })
            .unwrap_or_default();
        assert!(
            message.contains("attachments"),
            "panique hors du chemin attendu : {message}"
        );
    }
}
