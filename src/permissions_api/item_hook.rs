//! Les deux branchements de `items.rs`, sur le faux hôte du port.
//!
//! Le montage est celui de `gesture_hook.rs` / `click_hook.rs` : `FakeHost`
//! répond pour le monde, ce fichier tient l'`Attachments` où l'index des
//! colonies vit, et [`ItemHost`] répond les quatre lectures que ces deux
//! hooks demandent en plus : la position du joueur
//! (`entity_block_position`, son entité), son UUID (`entity_uuid`), la pile
//! et le lanceur de l'entité-objet (`item_entity_stack`, `item_entity_owner`),
//! et il **enregistre** les piles rendues (`player_give_stack`) — c'est
//! l'enregistrement qui prouve que le refus du jet rend l'objet au lieu de
//! le perdre.
//!
//! Java : `ColonyPermissionEventHandler.java:509-515` (jet) et `:525-530`
//! (ramassage).

use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, Backend, BackendMut, BackendMutRef, BackendRef, BlockEntityRef,
    Commands, Compound, EntityRef, Flow, Host, ItemEntityRef, ItemPickedUpEvent, ItemStack,
    ItemTossEvent, LevelRef, Levels, PlayerDataRefusal, PlayerRef, Players, ServerHost, Tag,
    TriState, WorldEpoch,
};

use crate::colony::Colony;
use crate::colony::permissions::{Action, Rank};
use crate::harness::{EPOCH, FakeHost};
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wiring::colony_claims;

use super::items::{self, Gesture, decide};
use super::policy::{Allowance, Decision, Denial};

/// Le propriétaire de la colonie montée par [`ItemHost::found`].
const OWNER: u128 = 1;
/// Ni membre ni opérateur : `Neutral` — ni `TOSS_ITEM`, ni `PICKUP_ITEM`.
const STRANGER: u128 = 3;
/// Un membre : `TOSS_ITEM` et `PICKUP_ITEM` sont dans ses bits propres
/// (`colony/permissions.rs:126-131`).
const FRIEND: u128 = 4;
const ID: i32 = 3;
/// La mairie, et le claim de quatre chunks qu'elle pose.
const MAIN: [i32; 3] = [100, 64, 100];
/// Un bloc du claim de [`MAIN`] : là où le joueur du fixture se tient.
const INSIDE: [i32; 3] = [101, 64, 100];
/// Une entité que le fixture n'a pas posée : lanceur d'un objet « d'un autre ».
const OTHER_ENTITY: u32 = 998;

/// Une entité-objet que le fixture a posée : sa pile et son lanceur, ce que
/// `item_entity_stack` / `item_entity_owner` relisent.
struct FakeItem {
    handle: ItemEntityRef,
    stack: ItemStack,
    owner: Option<EntityRef>,
}

/// `FakeHost` plus les réponses que les deux hooks demandent : la position
/// du joueur, la pile et le lanceur des objets posés, et l'enregistrement
/// des piles rendues au joueur.
struct ItemHost {
    host: FakeHost,
    store: Attachments,
    uuid: u128,
    /// La position du joueur : celle que Java juge (`:511`, `:529`).
    at: [i32; 3],
    items: Vec<FakeItem>,
    /// Les piles que `player_give_stack` a reçues, dans l'ordre.
    given: Vec<ItemStack>,
}

impl ItemHost {
    fn new(uuid: u128, at: [i32; 3]) -> ItemHost {
        let mut host = FakeHost::new();
        host.join(uuid);
        ItemHost {
            host,
            store: Attachments::default(),
            uuid,
            at,
            items: Vec::new(),
            given: Vec::new(),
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

    /// Une entité-objet portant une pile neuve, lancée par `owner`.
    fn spawn(&mut self, owner: Option<EntityRef>) -> (ItemEntityRef, ItemStack) {
        let slot = 100 + u32::try_from(self.items.len()).expect("a test holds few items");
        let key = mod_api::__private::parts_installation::item_key(slot);
        let stack = ItemStack::of(key);
        let entity = EntityRef::new(
            WorldEpoch::new(EPOCH),
            900 + u32::try_from(self.items.len()).expect("a test holds few items"),
        );
        let handle = ItemEntityRef::new(entity);
        self.items.push(FakeItem {
            handle,
            stack: stack.clone(),
            owner,
        });
        (handle, stack)
    }
}

impl Host for ItemHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for ItemHost {}
impl BackendMut for ItemHost {}

impl ServerHost for ItemHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
    }
}

impl ModStateHost for ItemHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for ItemHost {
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

impl BlockEntitiesHost for ItemHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl BlockEntitiesBackend for ItemHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        self.host.block_entity_data(entity)
    }
}

impl EntitiesBackend for ItemHost {
    /// Le seul joueur sait où il se tient ; c'est sa position que Java juge.
    fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
        (self.acting()?.entity() == entity).then_some(self.at)
    }
}

impl EntitiesBackendMut for ItemHost {
    /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée n'en a pas.
    fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
        (self.acting()?.entity() == entity).then_some(self.uuid)
    }
}

impl ItemEntitiesBackend for ItemHost {
    fn item_entity_stack(&self, item: ItemEntityRef) -> Option<ItemStack> {
        self.items
            .iter()
            .find(|placed| placed.handle == item)
            .map(|placed| placed.stack.clone())
    }
    fn item_entity_owner(&self, item: ItemEntityRef) -> Option<EntityRef> {
        self.items
            .iter()
            .find(|placed| placed.handle == item)
            .and_then(|placed| placed.owner)
    }
}

impl PlayersHost for ItemHost {
    /// Le seul joueur de ce monde : `FakeHost::join` en pose un par fixture.
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        (uuid == self.uuid).then(|| self.acting()).flatten()
    }
}

impl PlayersBackend for ItemHost {
    fn player_level(&self, player: PlayerRef) -> Option<LevelRef> {
        (Some(player) == self.acting()).then(|| self.host.level.level())
    }
    fn player_is_creative(&self, player: PlayerRef) -> Option<bool> {
        (Some(player) == self.acting()).then_some(false)
    }
    fn player_permission_level(&self, player: PlayerRef) -> Option<u8> {
        (Some(player) == self.acting()).then_some(0)
    }
}

/// Empty: no client read is reachable from a server hook, exactly as `FakeHost`
/// names it (`src/harness/host.rs:243`).
impl PlayersClientBackend for ItemHost {}

impl PlayersBackendMut for ItemHost {
    /// Enregistre la pile rendue au lieu de la donner : c'est l'appel que le
    /// test du jet refusé compte.
    fn player_give_stack(
        &mut self,
        _player: PlayerRef,
        stack: ItemStack,
    ) -> Result<(), PlayerDataRefusal> {
        self.given.push(stack);
        Ok(())
    }
}

mod_api::impl_host_areas!(ItemHost, except(block_entities, mod_state, players));
mod_api::impl_server_host_areas!(ItemHost, except(services));
mod_api::impl_backend_areas!(
    ItemHost,
    except(block_entities, players, entities, item_entities)
);
mod_api::impl_backend_mut_areas!(ItemHost, except(entities, players));

/// Le hook `item_toss` de l'objet `item`, jeté par le joueur du fixture.
fn toss(host: &mut ItemHost, item: ItemEntityRef) -> Flow {
    let mut event = ItemTossEvent {
        player: host.uuid,
        item,
        cancelled: false,
    };
    items::item_toss(host, &mut event)
}

/// Le hook `item_picked_up` de l'objet `item` touché par le joueur du
/// fixture : le `TriState` après le hook. `Default` = le jeu décide.
fn pick_up(host: &mut ItemHost, item: ItemEntityRef) -> TriState {
    let mut can_pickup = TriState::Default;
    let mut event = ItemPickedUpEvent {
        player: host.uuid,
        item,
        can_pickup: &mut can_pickup,
    };
    items::item_picked_up(host, &mut event);
    can_pickup
}

/// L'entité d'un autre lanceur : jamais le joueur du fixture.
fn other() -> EntityRef {
    EntityRef::new(WorldEpoch::new(EPOCH), OTHER_ENTITY)
}

#[test]
fn a_stranger_tossing_inside_the_colony_gets_the_stack_back() {
    // `:511-513` : `TOSS_ITEM` refusé à `Neutral` annule le jet, et Java rend
    // la pile (`getInventory().add`). Le contrat du hook perd les objets
    // annulés : sans le retour, cette pile serait détruite — c'est l'appel
    // enregistré qui le prouve, une fois, avec la pile de l'objet.
    let mut host = ItemHost::new(STRANGER, INSIDE);
    host.found();
    let (item, stack) = host.spawn(None);
    assert_eq!(toss(&mut host, item), Flow::Cancel);
    assert_eq!(host.given, vec![stack], "the refused stack goes back");
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Toss),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::TossItem,
        }))
    );
}

#[test]
fn a_friend_tossing_inside_the_colony_throws() {
    // `:511` : `TOSS_ITEM` est un bit d'ami (`permissions.rs:130`), donc le
    // jet passe — et rien n'est rendu, il n'y a pas de refus à compenser.
    let mut host = ItemHost::new(FRIEND, INSIDE);
    host.found();
    let (item, _) = host.spawn(None);
    assert_eq!(toss(&mut host, item), Flow::Continue);
    assert!(host.given.is_empty(), "an allowed toss gives nothing back");
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(&mut host, friend, INSIDE, Gesture::Toss),
        Some(Decision::Allow(Allowance::Rank))
    );
}

#[test]
fn a_stranger_picking_up_another_items_stack_is_refused() {
    // `:529` : `PICKUP_ITEM` refusé à `Neutral` annule le ramassage — ici,
    // `can_pickup = False`. L'objet n'est pas le sien (`:527` ne s'applique
    // pas : le lanceur est une autre entité).
    let mut host = ItemHost::new(STRANGER, INSIDE);
    host.found();
    let (item, _) = host.spawn(Some(other()));
    assert_eq!(pick_up(&mut host, item), TriState::False);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Pickup { own: false }),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::PickupItem,
        }))
    );
}

#[test]
fn a_friend_picking_up_inside_the_colony_takes_it() {
    // `:529` : `PICKUP_ITEM` est un bit d'ami (`permissions.rs:131`), donc le
    // ramassage passe — le hook laisse `can_pickup` à `Default`, la main au
    // jeu, au lieu de le forcer.
    let mut host = ItemHost::new(FRIEND, INSIDE);
    host.found();
    let (item, _) = host.spawn(Some(other()));
    assert_eq!(pick_up(&mut host, item), TriState::Default);
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(&mut host, friend, INSIDE, Gesture::Pickup { own: false }),
        Some(Decision::Allow(Allowance::Rank))
    );
}

#[test]
fn a_stranger_picking_up_his_own_thrown_item_is_allowed() {
    // `:527` : ramasser son propre objet jeté passe avant toute question de
    // rang — le lanceur est l'entité du joueur lui-même, lu par
    // `item.owner(host)` puis comparé en UUID.
    let mut host = ItemHost::new(STRANGER, INSIDE);
    host.found();
    let own_entity = host.acting().expect("the acting player").entity();
    let (item, _) = host.spawn(Some(own_entity));
    assert_eq!(pick_up(&mut host, item), TriState::Default);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Pickup { own: true }),
        Some(Decision::Allow(Allowance::OwnThrownItem))
    );
}
