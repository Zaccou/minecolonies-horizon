//! Les trois branchements de `damage.rs`, sur le faux hôte du port.
//!
//! Le montage est celui de `gesture_hook.rs` / `item_hook.rs` : `FakeHost`
//! répond pour le monde, ce fichier tient l'`Attachments` où l'index des
//! colonies vit, et [`DamageHost`] répond les lectures que ces trois hooks
//! demandent en plus : la position, le créatif et le niveau d'opérateur du
//! joueur (la flèche se juge à sa position), et — pour `living_damage_pre` —
//! les attachements du niveau, puisque son hôte est un `LevelRandomHost` :
//! [`DamageHost`] implémente les deux faces, serveur et niveau, sur le même
//! store, de sorte que le hook de dégât lise l'attachement citoyen que
//! `entity_join_level` pose en jeu.
//!
//! Java : `ColonyPermissionEventHandler.java:562-565` (la flèche), `:576-586`
//! (le coup du citoyen) et `:321-329` (l'explosion amorcée).

use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
use mod_api::prelude::*;
use mod_api::{
    ArrowLooseEvent, AttachmentStore, Attachments, Backend, BackendMut, BackendMutRef,
    BackendRef, BlockEntityRef, BlockInteraction, Commands, Compound, DamageContainer,
    EntityRef, ExplosionStartEvent, Flow, Holder, Host, HurtSource, ItemStack, LevelHost,
    LevelRandomHost,
    LevelRef, Levels, LivingDamagePreEvent, PlayerRef, Players, ServerHost, Tag,
};

use crate::colony::Colony;
use crate::colony::permissions::{Action, Rank};
use crate::harness::FakeHost;
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wire_tick::citizen::{CITIZEN, Saved};
use crate::wiring::colony_claims;

use super::damage::{self, attacker_is_citizen, decide, decide_citizen_hurt};
use super::explosions::Explosions;
use super::policy::{Allowance, Config, Decision, Denial};

/// Le propriétaire de la colonie montée par [`DamageHost::found`].
const OWNER: u128 = 1;
/// Ni membre ni opérateur : `Neutral` — pas de `SHOOT_ARROW`.
const STRANGER: u128 = 3;
/// Un membre : `SHOOT_ARROW` est un bit d'ami (`Permissions.java:200`).
const FRIEND: u128 = 4;
const ID: i32 = 3;
/// La mairie, et le claim de quatre chunks qu'elle pose.
const MAIN: [i32; 3] = [100, 64, 100];
/// Un bloc du claim de [`MAIN`] : là où le tireur du fixture se tient.
const INSIDE: [i32; 3] = [101, 64, 100];
/// Un bloc de personne.
const OUTSIDE: [i32; 3] = [500, 64, 500];
/// L'entité d'un citoyen du fixture, quand elle frappe.
const CITIZEN_ID: u32 = 42;

/// `FakeHost` plus les réponses que les trois hooks demandent : le joueur (son
/// niveau, son créatif, son niveau d'opérateur, sa position) et le store
/// d'attachements du niveau, lu par les deux faces serveur et niveau.
struct DamageHost {
    host: FakeHost,
    store: Attachments,
    uuid: u128,
    creative: bool,
    op_level: u8,
    /// La position du joueur : celle que Java juge pour la flèche (`:564`).
    at: [i32; 3],
}

impl DamageHost {
    fn new(uuid: u128, creative: bool, op_level: u8, at: [i32; 3]) -> DamageHost {
        let mut host = FakeHost::new();
        host.join(uuid);
        DamageHost {
            host,
            store: Attachments::default(),
            uuid,
            creative,
            op_level,
            at,
        }
    }

    /// Le joueur qui agit, tel que `FakeHost::join` l'a posé.
    fn acting(&self) -> Option<PlayerRef> {
        self.host.players().acting_player()
    }

    /// Une colonie dont `OWNER` est propriétaire, `FRIEND` membre, à [`MAIN`],
    /// dont la mairie garde le manager et l'index l'entrée.
    fn found(&mut self) {
        let mut manager = Manager::new();
        let mut colony = Colony::new(ID, "Bridgewater", OVERWORLD, MAIN, OWNER);
        colony.members.set(FRIEND, Rank::Friend);
        manager.insert(colony).expect("a free id");
        manager
            .claim_ground(OVERWORLD, MAIN, 4, ID)
            .expect("a known colony");
        self.host.level.put_block(MAIN, TOWN_HALL_BLOCK, None);
        self.host.level.put_data(
            MAIN,
            Compound::from([(
                KEY_STORE.into(),
                Tag::Compound(crate::manager::persist::write(&manager)),
            )]),
        );
        assert!(colony_claims::remember(&mut self.store, MAIN, ID));
    }

    /// Pose l'attachement citoyen sur l'entité `id`, comme `enrol` le fait à
    /// l'arrivée d'un citoyen dans le niveau.
    fn enrol_citizen(&mut self, id: u32) {
        assert!(
            CITIZEN.set(&mut self.store, Holder::Entity(id), Saved::new()).is_ok(),
            "the citizen attachment stores"
        );
    }
}

impl Host for DamageHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for DamageHost {}
impl BackendMut for DamageHost {}

impl ServerHost for DamageHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
    }
}

impl ModStateHost for DamageHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for DamageHost {
    fn commands(&mut self) -> &mut dyn Commands {
        self.host.commands()
    }
    fn levels(&self) -> &dyn Levels {
        self.host.levels()
    }
    fn players(&self) -> &dyn Players {
        self.host.players()
    }
}

impl BlockEntitiesHost for DamageHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl BlockEntitiesBackend for DamageHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        BlockEntitiesBackend::block_entity_data(&self.host, entity)
    }
}

impl EntitiesBackend for DamageHost {
    /// Le seul joueur sait où il se tient ; c'est sa position que Java juge.
    fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
        (self.acting()?.entity() == entity).then_some(self.at)
    }
}

impl EntitiesBackendMut for DamageHost {
    /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée n'en a pas.
    fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
        (self.acting()?.entity() == entity).then_some(self.uuid)
    }
}

impl PlayersHost for DamageHost {
    /// Le seul joueur de ce monde : `FakeHost::join` en pose un par fixture.
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        (uuid == self.uuid).then(|| self.acting()).flatten()
    }
}

impl PlayersBackend for DamageHost {
    fn player_level(&self, player: PlayerRef) -> Option<LevelRef> {
        (Some(player) == self.acting()).then(|| self.host.level.level())
    }
    fn player_is_creative(&self, player: PlayerRef) -> Option<bool> {
        (Some(player) == self.acting()).then_some(self.creative)
    }
    fn player_permission_level(&self, player: PlayerRef) -> Option<u8> {
        (Some(player) == self.acting()).then_some(self.op_level)
    }
}

/// Empty: no client read is reachable from a server hook, exactly as `FakeHost`
/// names it (`src/harness/host.rs:243`).
impl PlayersClientBackend for DamageHost {}

/// La face niveau du même hôte : `living_damage_pre` ne reçoit que celle-ci.
/// Toutes les lectures de `LevelHost` restent celles du faux hôte (aucune) —
/// le hook n'en demande aucune ; seul le store d'attachements est réel, et
/// c'est le même que la face serveur.
impl LevelHost for DamageHost {}

impl LevelRandomHost for DamageHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

mod_api::impl_host_areas!(
    DamageHost,
    except(block_entities, mod_state, players)
);
mod_api::impl_server_host_areas!(DamageHost, except(services));
mod_api::impl_backend_areas!(DamageHost, except(block_entities, players, entities));
mod_api::impl_backend_mut_areas!(DamageHost, except(entities));

/// Le hook `arrow_loose` du tireur du fixture.
fn shoot(host: &mut DamageHost) -> Flow {
    let stack = ItemStack::of(mod_api::__private::parts_installation::item_key(100));
    let mut event = ArrowLooseEvent {
        stack: &stack,
        has_ammo: true,
        charge: 10,
        cancelled: false,
    };
    damage::arrow_loose(host, &mut event)
}

/// Une explosion `minecraft:explosion` centrée en `center`, dans `OVERWORLD`.
fn explosion(center: [f64; 3]) -> mod_api::ExplosionStart<'static> {
    mod_api::__private::built::ExplosionStart {
        dimension: OVERWORLD,
        center,
        radius: 4.0,
        fire: false,
        interaction: BlockInteraction::Destroy,
        damage_type: "minecraft:explosion",
        source: None,
        owner: None,
    }
    .into()
}

/// Le hook `explosion_start` sur le réglage `config`.
fn start_at(host: &mut DamageHost, center: [f64; 3], config: Config) -> Flow {
    let explosion = explosion(center);
    let mut event = ExplosionStartEvent {
        explosion: &explosion,
        cancelled: false,
    };
    damage::explosion_start_with(host, &mut event, config)
}

/// Le hook `explosion_start` tel que `lib.rs` l'appelle : réglage par défaut.
fn start_default(host: &mut DamageHost, center: [f64; 3]) -> Flow {
    let explosion = explosion(center);
    let mut event = ExplosionStartEvent {
        explosion: &explosion,
        cancelled: false,
    };
    damage::explosion_start(host, &mut event)
}

/// Le hook `living_damage_pre` pour une victime `kind` frappée par `causing` :
/// le dégât restant après le hook.
fn hurt(host: &mut DamageHost, kind: &str, causing: i32, damage: f32) -> f32 {
    let source = HurtSource {
        damage_type: "minecraft:generic",
        causing,
        direct: causing,
        position: Some([101.0, 64.0, 100.0]),
    };
    let mut container = DamageContainer::new(damage);
    {
        let mut event = LivingDamagePreEvent {
            entity: 7,
            kind,
            source: &source,
            container: &mut container,
        };
        damage::living_damage_pre(host, &mut event);
    }
    container.new_damage()
}

/// Le centre d'explosion sur le bloc `at`.
fn centre(at: [i32; 3]) -> [f64; 3] {
    [f64::from(at[0]), f64::from(at[1]), f64::from(at[2])]
}

#[test]
fn a_stranger_shooting_inside_the_colony_looses_nothing() {
    // `:562-565` : `SHOOT_ARROW` refusé à `Neutral` annule le tir, jugé à la
    // position du tireur (`:564`).
    let mut host = DamageHost::new(STRANGER, false, 0, INSIDE);
    host.found();
    assert_eq!(shoot(&mut host), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::ShootArrow,
        }))
    );
}

#[test]
fn a_friend_shooting_inside_the_colony_looses_the_arrow() {
    // `SHOOT_ARROW` est un bit d'ami (`Permissions.java:200`) : le tir passe.
    let mut host = DamageHost::new(FRIEND, false, 0, INSIDE);
    host.found();
    assert_eq!(shoot(&mut host), Flow::Continue);
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(&mut host, friend, INSIDE),
        Some(Decision::Allow(Allowance::Rank))
    );
}

#[test]
fn shooting_outside_every_colony_is_never_refused() {
    // `isCoordInColony` faux : aucune colonie ne possède la position du tireur,
    // donc `decide` n'a pas de record et le tir passe.
    let mut host = DamageHost::new(STRANGER, false, 0, OUTSIDE);
    host.found();
    assert_eq!(shoot(&mut host), Flow::Continue);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, OUTSIDE),
        None,
        "no colony owns the shooter's position"
    );
}

#[test]
fn damage_nothing_stops_an_explosion_starting_inside_the_colony() {
    // `:321-329` : protection active, réglage `DAMAGE_NOTHING`, origine dans la
    // colonie — l'explosion est annulée avant de partir. Hors colonie, elle
    // démarre.
    let mut host = DamageHost::new(STRANGER, false, 0, INSIDE);
    host.found();
    let config = Config {
        explosions: Explosions::DamageNothing,
        ..Config::default()
    };
    assert_eq!(start_at(&mut host, centre(INSIDE), config), Flow::Cancel);
    assert_eq!(
        start_at(&mut host, centre(OUTSIDE), config),
        Flow::Continue,
        "an origin outside every colony lets the explosion start"
    );
}

#[test]
fn the_default_setting_never_stops_an_explosion_start() {
    // Le piège mesuré : `Config::default().explosions` vaut `DAMAGE_ENTITIES`
    // (`MANQUANT.md` §11), donc ni le hook par défaut ni le réglage par défaut
    // explicite ne refusent jamais, même au centre de la colonie. Le refus
    // n'existe qu'avec le fichier de configuration branché.
    let mut host = DamageHost::new(STRANGER, false, 0, INSIDE);
    host.found();
    assert_eq!(
        start_default(&mut host, centre(INSIDE)),
        Flow::Continue,
        "the hook as wired reads DAMAGE_ENTITIES and lets it start"
    );
    assert_eq!(
        start_at(&mut host, centre(INSIDE), Config::default()),
        Flow::Continue,
        "the default setting is the inert one, proven on both spellings"
    );
    let unprotected = Config {
        explosions: Explosions::DamageNothing,
        protection: false,
        ..Config::default()
    };
    assert_eq!(
        start_at(&mut host, centre(INSIDE), unprotected),
        Flow::Continue,
        "protection off lets even DAMAGE_NOTHING start (`:323`)"
    );
}

#[test]
fn a_citizen_spared_player_hurts_only_when_raided_and_the_rank_is_read() {
    // `:576-586` lue à l'envers : chaque conjoint manquant laisse passer, et le
    // rang `Hostile` passe même en raid. Le refus nomme le rang et le coup.
    assert_eq!(
        decide_citizen_hurt(true, true, Some(Rank::Friend), true),
        Err(Denial::HurtByCitizen { rank: Rank::Friend })
    );
    assert_eq!(
        decide_citizen_hurt(true, true, Some(Rank::Hostile), true),
        Ok(()),
        "a hostile player takes the citizen's blow even in a raid (`:581-582`)"
    );
    assert_eq!(
        decide_citizen_hurt(true, true, Some(Rank::Friend), false),
        Ok(()),
        "outside a raid the citizen hits the player (`:581`)"
    );
    assert_eq!(
        decide_citizen_hurt(true, true, None, true),
        Ok(()),
        "an unreadable rank leaves the blow through — the hook's path today"
    );
    assert_eq!(
        decide_citizen_hurt(false, true, Some(Rank::Friend), true),
        Ok(()),
        "a non-player victim is never spared by this rule (`:578`)"
    );
    assert_eq!(
        decide_citizen_hurt(true, false, Some(Rank::Friend), true),
        Ok(()),
        "a non-citizen attacker is this rule's business no more than Java's (`:579`)"
    );
}

#[test]
fn the_citizen_attacker_is_read_from_his_attachment() {
    // Le seul fait d'attaquant lisible sur un `LevelRandomHost` : la présence
    // de l'attachement `CITIZEN` sur l'entité `causing`. `0` et les ids négatifs
    // ne sont jamais des citoyens. Le store de ce harnais est une carte unique
    // qui repond pour tout porteur (`impl AttachmentHost for Attachments`, « a
    // lone map answers for any holder ») : il ne distingue donc pas deux entites,
    // et l'absence se prouve sur un niveau neuf, jamais sur un id voisin de
    // celui qui est enrolé.
    let mut host = DamageHost::new(STRANGER, false, 0, INSIDE);
    host.enrol_citizen(CITIZEN_ID);
    assert!(attacker_is_citizen(&mut host, CITIZEN_ID as i32));
    assert!(!attacker_is_citizen(&mut host, 0), "no attacker at all");
    assert!(!attacker_is_citizen(&mut host, -1), "a negative id names nobody");

    let mut clean = DamageHost::new(STRANGER, false, 0, INSIDE);
    assert!(
        !attacker_is_citizen(&mut clean, CITIZEN_ID as i32),
        "no attachment on a fresh level, no citizen"
    );
}

#[test]
fn the_damage_hook_leaves_every_blow_through_today() {
    // Le hook lit la victime joueuse et le citoyen attaquant (test ci-dessus),
    // mais le rang de la victime et l'état de raid sont illisibles sur son hôte :
    // `decide_citizen_hurt` reçoit `None` et `false`, et le dégât n'est jamais
    // mis à zéro — le refus prouvé dans le test de la règle pure ne se déclenche
    // pas encore en jeu (`MANQUANT.md` §10).
    let mut host = DamageHost::new(STRANGER, false, 0, INSIDE);
    host.found();
    host.enrol_citizen(CITIZEN_ID);
    assert_eq!(
        hurt(&mut host, "minecraft:player", CITIZEN_ID as i32, 5.0),
        5.0,
        "a citizen hitting a player: wired, and inert until the rank is readable"
    );
    assert_eq!(
        hurt(&mut host, "minecraft:zombie", CITIZEN_ID as i32, 5.0),
        5.0,
        "a non-player victim was never this rule's case"
    );
    assert_eq!(
        hurt(&mut host, "minecraft:player", 43, 5.0),
        5.0,
        "a non-citizen attacker was never this rule's case either"
    );
}
