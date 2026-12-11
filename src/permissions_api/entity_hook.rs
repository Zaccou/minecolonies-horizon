//! Les trois branchements de `entities.rs`, sur le faux hôte du port.
//!
//! Le montage est celui de `gesture_hook.rs` : `FakeHost` répond pour le
//! monde, ce fichier tient l'`Attachments` où l'index des colonies vit, et
//! [`EntityHost`] répond les lectures d'un joueur (niveau, créatif, niveau
//! d'opération, entité) — plus, ici, les entités du niveau : leur id se
//! relit en poignée (`EntitiesHost`, excepté pour l'implémenter), leur
//! catégorie et leur position (`EntitiesBackend`, comme `ClaimHost` dans
//! `explosion_hook.rs`), et le tag d'entité libre (`ItemsHost`).
//!
//! Java : `ColonyPermissionEventHandler.java:429-447` (clic),
//! `:491-507` (clic précis) et `:595-641` (attaque).

use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, AttackEntityEvent, Backend, BackendMut, BackendMutRef,
    BackendRef, BlockEntityRef, Commands, Compound, EntityInteractEvent,
    EntityInteractSpecificEvent, EntityRef, Flow, Hand, Host, InteractionResult, LevelRef, Levels,
    MobCategory, PlayerRef, Players, ServerHost, Tag, WorldEpoch,
};

use crate::colony::Colony;
use crate::colony::permissions::{Action, Rank};
use crate::harness::{EPOCH, FakeHost};
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wiring::colony_claims;

use super::entities::{self, Gesture, decide};
use super::policy::{Allowance, Decision, Denial, Prey};

/// Le propriétaire de la colonie montée par [`EntityHost::found`].
const OWNER: u128 = 1;
/// Ni membre ni opérateur : `Neutral` — ni `RIGHTCLICK_ENTITY`, ni
/// `ATTACK_ENTITY`, ni `ATTACK_CITIZEN`.
const STRANGER: u128 = 3;
/// Un membre : ces trois bits sont dans les siens (`permissions.rs:126-131`).
const FRIEND: u128 = 4;
const ID: i32 = 3;
/// La mairie, et le claim de quatre chunks qu'elle pose.
const MAIN: [i32; 3] = [100, 64, 100];
/// Un bloc du claim de [`MAIN`] : là où la cible du fixture se tient.
const INSIDE: [i32; 3] = [101, 64, 100];
const COW: i32 = 42;
const ZOMBIE: i32 = 43;
const CITIZEN: i32 = 44;

/// Une entité du niveau : ce que les lectures du host répondent pour elle.
struct FakeEntity {
    id: u32,
    handle: EntityRef,
    category: MobCategory,
    at: [i32; 3],
}

/// `FakeHost` plus les réponses que les trois hooks demandent : le joueur
/// qui agit, les entités du niveau, et les kinds dans le tag libre.
struct EntityHost {
    host: FakeHost,
    store: Attachments,
    uuid: u128,
    creative: bool,
    op_level: u8,
    entities: Vec<FakeEntity>,
    /// Les kinds que `entity_type_in_tag` dit dans `allowinteract`.
    tagged: Vec<&'static str>,
}

impl EntityHost {
    fn new(uuid: u128, creative: bool, op_level: u8) -> EntityHost {
        let mut host = FakeHost::new();
        host.join(uuid);
        EntityHost {
            host,
            store: Attachments::default(),
            uuid,
            creative,
            op_level,
            entities: Vec::new(),
            tagged: Vec::new(),
        }
    }

    /// Le joueur qui agit, tel que `FakeHost::join` l'a posé.
    fn acting(&self) -> Option<PlayerRef> {
        self.host.players().acting_player()
    }

    /// Une colonie dont `OWNER` est propriétaire, `FRIEND` membre, à
    /// [`MAIN`], dont la mairie garde le manager et l'index l'entrée.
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

    /// L'entité `id` de la catégorie `category`, debout à `at` dans le claim.
    fn spawn(&mut self, id: i32, category: MobCategory, at: [i32; 3]) {
        self.entities.push(FakeEntity {
            id: id as u32,
            handle: EntityRef::new(WorldEpoch::new(EPOCH), id as u32),
            category,
            at,
        });
    }

    fn facts(&self, entity: EntityRef) -> Option<&FakeEntity> {
        self.entities.iter().find(|facts| facts.handle == entity)
    }
}

impl Host for EntityHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for EntityHost {}
impl BackendMut for EntityHost {}

impl ServerHost for EntityHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
    }
}

impl ModStateHost for EntityHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for EntityHost {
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

impl BlockEntitiesHost for EntityHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl BlockEntitiesBackend for EntityHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        self.host.block_entity_data(entity)
    }
}

impl EntitiesHost for EntityHost {
    /// L'id que l'événement porte, relu en poignée (`host.entity(id)`).
    fn entity(&self, id: u32) -> Option<EntityRef> {
        self.entities
            .iter()
            .find(|facts| facts.id == id)
            .map(|facts| facts.handle)
    }
}

impl ItemsHost for EntityHost {
    /// Le tag libre du fixture : les kinds qu'il a dans `tagged`.
    fn entity_type_in_tag(&self, entity_type: &str, tag: &str) -> bool {
        tag == "minecolonies:allowinteract" && self.tagged.contains(&entity_type)
    }
}

impl EntitiesBackend for EntityHost {
    fn entity_classification(&self, entity: EntityRef) -> Option<MobCategory> {
        self.facts(entity).map(|facts| facts.category)
    }
    fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
        self.facts(entity).map(|facts| facts.at)
    }
}

impl EntitiesBackendMut for EntityHost {
    /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée n'en a pas.
    fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
        (self.acting()?.entity() == entity).then_some(self.uuid)
    }
}

impl PlayersHost for EntityHost {
    /// Le seul joueur de ce monde : `FakeHost::join` en pose un par fixture.
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        (uuid == self.uuid).then(|| self.acting()).flatten()
    }
}

impl PlayersBackend for EntityHost {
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
impl PlayersClientBackend for EntityHost {}

mod_api::impl_host_areas!(
    EntityHost,
    except(block_entities, mod_state, players, entities, items)
);
mod_api::impl_server_host_areas!(EntityHost, except(services));
mod_api::impl_backend_areas!(EntityHost, except(block_entities, players, entities));
mod_api::impl_backend_mut_areas!(EntityHost, except(entities));

/// Le hook `entity_interact` sur l'entité `entity` du type `kind`, main vide.
fn interact_at(
    host: &mut EntityHost,
    entity: i32,
    kind: &'static str,
) -> Option<InteractionResult> {
    let event = EntityInteractEvent {
        dimension: OVERWORLD,
        hand: Hand::Main,
        entity,
        kind,
        stack: None,
    };
    entities::entity_interact(host, &event)
}

/// Le hook `entity_interact_specific` sur l'entité `entity` du type `kind`.
fn specific_at(host: &mut EntityHost, entity: i32, kind: &'static str) -> Flow {
    let event = EntityInteractSpecificEvent {
        entity,
        kind,
        stack: None,
        location: [101.5, 64.0, 100.5],
        cancelled: false,
    };
    entities::entity_interact_specific(host, &event)
}

/// Le hook `attack_entity` sur l'entité `entity` du type `kind`, à `at`.
fn attack_at(host: &mut EntityHost, entity: i32, kind: &'static str, at: [i32; 3]) -> Flow {
    let event = AttackEntityEvent {
        dimension: OVERWORLD,
        entity,
        kind,
        pos: [
            f64::from(at[0]) + 0.5,
            f64::from(at[1]),
            f64::from(at[2]) + 0.5,
        ],
        cancelled: false,
    };
    entities::attack_entity(host, &event)
}

/// Une colonie montée, sa vache et son zombie dans le claim.
fn mounted(uuid: u128) -> EntityHost {
    let mut host = EntityHost::new(uuid, false, 0);
    host.found();
    host.spawn(COW, MobCategory::Creature, INSIDE);
    host.spawn(ZOMBIE, MobCategory::Monster, INSIDE);
    host.spawn(CITIZEN, MobCategory::Misc, INSIDE);
    host
}

#[test]
fn a_stranger_clicking_an_entity_fails_a_member_passes() {
    // `:447` : le refus de `RIGHTCLICK_ENTITY` annule le clic Java ; le
    // contrat `replace` le rend `Fail`, et l'autorisation ne rend rien.
    let mut host = mounted(STRANGER);
    assert_eq!(
        interact_at(&mut host, COW, "minecraft:cow"),
        Some(InteractionResult::Fail)
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(
            &mut host,
            stranger,
            INSIDE,
            Gesture::Interact { tagged: false }
        ),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::RightClickEntity,
        }))
    );

    // Le membre a le bit (`permissions.rs:126-131`) : le clic continue.
    let mut host = mounted(FRIEND);
    assert_eq!(interact_at(&mut host, COW, "minecraft:cow"), None);
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(
            &mut host,
            friend,
            INSIDE,
            Gesture::Interact { tagged: false }
        ),
        Some(Decision::Allow(Allowance::Rank))
    );
}

#[test]
fn the_tag_door_belongs_to_entity_interact_not_to_the_specific_click() {
    // `:438-441` : le type dans `ModTags.freeToInteractWith` ouvre le clic
    // simple à un `Neutral` — mais le geste précis (`:491-507`) n'a pas
    // cette branche : le même inconnu, la même vache marquée, est refusé.
    let mut host = mounted(STRANGER);
    host.tagged.push("minecraft:cow");
    assert_eq!(
        interact_at(&mut host, COW, "minecraft:cow"),
        None,
        "the tag allows the click (host.entity_type_in_tag)"
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(
            &mut host,
            stranger,
            INSIDE,
            Gesture::Interact { tagged: true }
        ),
        Some(Decision::Allow(Allowance::FreeEntityTag))
    );
    assert_eq!(
        specific_at(&mut host, COW, "minecraft:cow"),
        Flow::Cancel,
        "the specific click never tests the tag"
    );
}

#[test]
fn a_stranger_specific_click_is_cancelled_a_member_passes() {
    // `:498` : `checkEventCancelation(RIGHTCLICK_ENTITY, …)` annule.
    let mut host = mounted(STRANGER);
    assert_eq!(specific_at(&mut host, COW, "minecraft:cow"), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Specific),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::RightClickEntity,
        }))
    );

    let mut host = mounted(FRIEND);
    assert_eq!(specific_at(&mut host, COW, "minecraft:cow"), Flow::Continue);
}

#[test]
fn a_stranger_may_hit_a_monster_never_a_cow_a_member_may() {
    // `:598` : le monstre est frappable sans permission, même `Neutral`.
    let mut host = mounted(STRANGER);
    assert_eq!(
        attack_at(&mut host, ZOMBIE, "minecraft:zombie", INSIDE),
        Flow::Continue
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Attack(Prey::Monster)),
        Some(Decision::Allow(Allowance::Monster))
    );

    // `:626-631` : une bête qui n'est pas un `Enemy` demande
    // `ATTACK_ENTITY`, que `Neutral` n'a pas — le refus le nomme.
    assert_eq!(
        attack_at(&mut host, COW, "minecraft:cow", INSIDE),
        Flow::Cancel
    );
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Attack(Prey::Other)),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::AttackEntity,
        }))
    );

    // Le membre a le bit : il frappe la bête.
    let mut host = mounted(FRIEND);
    assert_eq!(
        attack_at(&mut host, COW, "minecraft:cow", INSIDE),
        Flow::Continue
    );
}

#[test]
fn a_stranger_may_not_hit_a_citizen() {
    // `:609-622` : le citoyen demande `ATTACK_CITIZEN` (le garde lu vaut
    // `false`, `MANQUANT.md` §10) ; `Neutral` ne l'a pas, le membre l'a.
    let mut host = mounted(STRANGER);
    assert_eq!(
        attack_at(&mut host, CITIZEN, crate::citizen::KIND, INSIDE),
        Flow::Cancel
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(
            &mut host,
            stranger,
            INSIDE,
            Gesture::Attack(Prey::Citizen { guard: false })
        ),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::AttackCitizen,
        }))
    );

    let mut host = mounted(FRIEND);
    assert_eq!(
        attack_at(&mut host, CITIZEN, crate::citizen::KIND, INSIDE),
        Flow::Continue
    );
}
