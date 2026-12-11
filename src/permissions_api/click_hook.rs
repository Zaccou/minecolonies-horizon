//! Les deux branchements de `clicks.rs`, sur le faux hôte du port.
//!
//! Le montage est celui de `gesture_hook.rs` : `FakeHost` répond pour le
//! monde, ce fichier tient l'`Attachments` où l'index des colonies vit, et
//! [`ClickHost`] répond les lectures d'un joueur (niveau, créatif, niveau
//! d'opération, entité) — plus, ici, les noms des **items** tenus, que
//! `held_of` relit par `item_key_id` comme `gesture_hook` relit les blocs.
//!
//! Java : `ColonyPermissionEventHandler.java:338-428` (clic droit sur un
//! bloc) et `:541-552` (seau rempli).

use mod_api::__private::built;
use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, Backend, BackendMut, BackendMutRef, BackendRef, BlockClick,
    BlockEntityRef, BlockHit, BlockKey, Commands, Compound, EntityRef, FillBucketEvent, Flow,
    Hand, Host, InteractionResult, ItemKey, ItemStack, LevelDimension, LevelRef, Levels,
    LogicalSide, PlayerRef, Players, RightClickBlockEvent, ServerHost, Tag, TriState,
};

use crate::colony::Building as Record;
use crate::colony::Colony;
use crate::colony::permissions::{Action, Rank};
use crate::harness::{FakeHost, block_key};
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wiring::colony_claims;

use super::clicks::{self, Gesture, decide};
use super::policy::{Allowance, Decision, Denial, Held, Touch};

/// Le propriétaire de la colonie montée par [`ClickHost::found`].
const OWNER: u128 = 1;
/// Un officier : les deux bits `BREAK_BLOCKS` et `PLACE_HUTS` (`permissions.rs:113-125`).
const OFFICER: u128 = 2;
/// Ni membre ni opérateur : `Neutral`.
const STRANGER: u128 = 3;
/// Un membre : ni `BREAK_HUTS` ni `BREAK_BLOCKS` (`Permissions.java:192-205`), les
/// deux bits que l'officier a — c'est là que le refus nomme l'action demandée.
const FRIEND: u128 = 4;
const ID: i32 = 3;
/// La mairie, et le claim de quatre chunks qu'elle pose.
const MAIN: [i32; 3] = [100, 64, 100];
/// Un bloc du claim de [`MAIN`].
const INSIDE: [i32; 3] = [101, 64, 100];
/// Un bloc de personne.
const OUTSIDE: [i32; 3] = [500, 64, 500];
/// La hutte du [`BUILDER`].
const BUILDER: [i32; 3] = INSIDE;

/// `FakeHost` plus les quatre réponses qu'un joueur demande : son niveau, son
/// créatif, son niveau d'opération et l'UUID de son entité.
struct ClickHost {
    host: FakeHost,
    store: Attachments,
    uuid: u128,
    creative: bool,
    op_level: u8,
    /// Les noms des blocs dont ce fixture a bâti une `BlockState` : `BlockKey::id`
    /// les relit, et le faux hôte n'a pas de registre pour le faire.
    names: Vec<(BlockKey, &'static str)>,
    /// Les noms des items dont ce fixture a bâti une pile : `ItemKey::id` les
    /// relit (`held_of`), même absence de registre.
    items: Vec<(ItemKey, &'static str)>,
}

impl ClickHost {
    fn new(uuid: u128, creative: bool, op_level: u8) -> ClickHost {
        let mut host = FakeHost::new();
        host.join(uuid);
        ClickHost {
            host,
            store: Attachments::default(),
            uuid,
            creative,
            op_level,
            names: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Le joueur qui agit, tel que `FakeHost::join` l'a posé.
    fn acting(&self) -> Option<PlayerRef> {
        self.host.players().acting_player()
    }

    /// Une colonie dont `OWNER` est propriétaire, `OFFICER` officier, `FRIEND`
    /// membre, à [`MAIN`], dont la mairie garde le manager et l'index l'entrée.
    /// Deux bâtiments y sont enregistrés : l'hôtel de ville à [`MAIN`] et une hutte
    /// de constructeur à [`BUILDER`], ce que Java lit par `getBuilding` (`:224`).
    fn found(&mut self) {
        let mut manager = Manager::new();
        let mut colony = Colony::new(ID, "Bridgewater", OVERWORLD, MAIN, OWNER);
        colony.members.set(OFFICER, Rank::Officer);
        colony.members.set(FRIEND, Rank::Friend);
        colony
            .buildings
            .push(Record::new("minecolonies:townhall", MAIN, 1));
        colony
            .buildings
            .push(Record::new("minecolonies:builder", BUILDER, 1));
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

    /// Une pile d'`name`, enregistrée pour que `ItemKey::id` la nomme. La clé
    /// vient du constructeur de jetons du jeu (`parts_installation`), comme
    /// les piles des tests de `wire_click`.
    fn stack_of(&mut self, name: &'static str) -> ItemStack {
        let slot = 100 + u32::try_from(self.items.len()).expect("a test holds few items");
        let key = mod_api::__private::parts_installation::item_key(slot);
        self.items.push((key, name));
        ItemStack::of(key)
    }

    /// Le bloc `name` posé à `pos`, et son nom enregistré pour `BlockKey::id`.
    fn put(&mut self, pos: [i32; 3], name: &'static str) {
        self.host.level.put_block(pos, name, None);
        if !self.names.iter().any(|(_, known)| *known == name) {
            self.names.push((block_key(name), name));
        }
    }
}

impl Host for ClickHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for ClickHost {}
impl BackendMut for ClickHost {}

impl ServerHost for ClickHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
    }
}

impl ModStateHost for ClickHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for ClickHost {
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

impl BlockEntitiesHost for ClickHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl BlockEntitiesBackend for ClickHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        self.host.block_entity_data(entity)
    }
}

impl LevelsBackend for ClickHost {
    fn level_block(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
        self.host.level_block(level, pos)
    }
    fn level_block_property(&self, level: LevelRef, pos: [i32; 3], key: &str) -> Option<String> {
        self.host.level_block_property(level, pos, key)
    }
}

impl PlayersHost for ClickHost {
    /// Le seul joueur de ce monde : `FakeHost::join` en pose un par fixture.
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        (uuid == self.uuid).then(|| self.acting()).flatten()
    }
}

impl PlayersBackend for ClickHost {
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
impl PlayersClientBackend for ClickHost {}

impl KeysBackend for ClickHost {
    fn block_key_id(&self, key: BlockKey) -> String {
        self.names
            .iter()
            .find(|(known, _)| *known == key)
            .map(|(_, name)| (*name).to_owned())
            .expect("the fixture names every block it places")
    }

    /// L'inverse de `stack_of` : le nom qu'`held_of` relit sur la pile tenue.
    /// Un item que ce fixture n'a pas bâti n'a pas de nom — il tombe en
    /// `Other`, ce que le Java ferait d'un item hors des classes testées.
    fn item_key_id(&self, key: ItemKey) -> String {
        self.items
            .iter()
            .find(|(known, _)| *known == key)
            .map(|(_, name)| (*name).to_owned())
            .unwrap_or_default()
    }
}

impl EntitiesBackendMut for ClickHost {
    /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée n'en a pas,
    /// ce qui est le cas d'un mob ou d'un dispenser (`:143-148`).
    fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
        (self.acting()?.entity() == entity).then_some(self.uuid)
    }
}

mod_api::impl_host_areas!(
    ClickHost,
    except(block_entities, mod_state, players)
);
mod_api::impl_server_host_areas!(ClickHost, except(services));
mod_api::impl_backend_areas!(ClickHost, except(block_entities, levels, players, keys));
mod_api::impl_backend_mut_areas!(ClickHost, except(entities));

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ]
}

/// Le hook `right_click_block` à `pos`, la pile `stack` en main : l'événement
/// est bâti comme le jeu le bâtit (`harness::scenario::click`).
fn click_at(host: &mut ClickHost, pos: [i32; 3], stack: Option<&ItemStack>) -> Flow {
    let built_click = built::BlockClick {
        side: LogicalSide::Server,
        dimension: LevelDimension::Overworld,
        pos,
        hit: BlockHit::new(centre(pos), [0, 1, 0], false),
        hand: Hand::Main,
        stack,
        player: host.uuid,
        player_entity_id: 7,
    };
    let click = BlockClick::from(built_click);
    let mut use_block = TriState::Default;
    let mut use_item = TriState::Default;
    let mut cancellation_result = InteractionResult::default();
    let event = RightClickBlockEvent {
        click: &click,
        use_block: &mut use_block,
        use_item: &mut use_item,
        cancellation_result: &mut cancellation_result,
        cancelled: false,
    };
    clicks::right_click_block(host, &event)
}

/// Le hook `fill_bucket` à `pos`, un seau vide en main.
fn fill_at(host: &mut ClickHost, pos: [i32; 3]) -> Flow {
    let stack = host.stack_of("minecraft:bucket");
    let event = FillBucketEvent {
        stack: &stack,
        pos,
        cancelled: false,
    };
    clicks::fill_bucket(host, &event)
}

#[test]
fn a_stranger_cannot_right_click_a_block_an_officer_can() {
    // `:367-373` : pas de `RIGHTCLICK_BLOCK` et bloc plein — `cancelEvent`.
    // `Neutral` ne l'a pas, l'officier l'a (`Permissions.java:173-219`).
    let mut host = ClickHost::new(STRANGER, false, 0);
    host.found();
    host.put(INSIDE, "minecraft:stone");
    assert_eq!(click_at(&mut host, INSIDE, None), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Touch(Touch::block())),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::RightClickBlock,
        }))
    );

    let mut officer = ClickHost::new(OFFICER, false, 0);
    officer.found();
    officer.put(INSIDE, "minecraft:stone");
    assert_eq!(click_at(&mut officer, INSIDE, None), Flow::Continue);
    let officer_player = officer.player(OFFICER).expect("the acting officer");
    // L'officier passe le bloc (`:367-373`) puis la chaîne s'arrête sur la main
    // vide (`:388-392`) : c'est `EmptyOrEdibleHand`, pas le bit (`policy.rs:575`).
    assert_eq!(
        decide(&mut officer, officer_player, INSIDE, Gesture::Touch(Touch::block())),
        Some(Decision::Allow(Allowance::EmptyOrEdibleHand))
    );
}

#[test]
fn a_friend_cannot_open_a_container_an_officer_can() {
    // `:375-380` : un conteneur demande `OPEN_CONTAINER`, que le membre n'a
    // pas (`actions.rs` : `[true, true, false, false, false]`). Le même
    // membre passe sur le bloc ordinaire — c'est le conteneur lu sur l'id
    // qui refuse, pas la position.
    let mut host = ClickHost::new(FRIEND, false, 0);
    host.found();
    host.put(INSIDE, "minecraft:chest");
    assert_eq!(
        click_at(&mut host, INSIDE, None),
        Flow::Cancel,
        "a chest asks OPEN_CONTAINER"
    );
    let friend = host.player(FRIEND).expect("the acting friend");
    let chest = Touch {
        container: true,
        ..Touch::block()
    };
    assert_eq!(
        decide(&mut host, friend, INSIDE, Gesture::Touch(chest)),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Friend,
            action: Action::OpenContainer,
        }))
    );

    let mut officer = ClickHost::new(OFFICER, false, 0);
    officer.found();
    officer.put(INSIDE, "minecraft:chest");
    assert_eq!(click_at(&mut officer, INSIDE, None), Flow::Continue);
}

#[test]
fn a_stranger_opens_a_door_and_a_fence_gate() {
    // `:362-365` : porte ou clôture + `ACCESS_TOGGLEABLES` — que `Neutral`
    // a (`actions.rs`) — et le clic passe avant tout refus. Les deux moitiés
    // du tag sont lues sur l'id : `_door`, `_fence_gate`.
    let mut host = ClickHost::new(STRANGER, false, 0);
    host.found();
    host.put(INSIDE, "minecraft:oak_door");
    assert_eq!(
        click_at(&mut host, INSIDE, None),
        Flow::Continue,
        "ACCESS_TOGGLEABLES opens the door"
    );

    let mut gate = ClickHost::new(STRANGER, false, 0);
    gate.found();
    gate.put(INSIDE, "minecraft:oak_fence_gate");
    assert_eq!(click_at(&mut gate, INSIDE, None), Flow::Continue);
}

#[test]
fn what_the_hand_holds_is_judged_on_air() {
    // `:388-405` : sur l'air, les branches du bloc sont sautées et la main
    // tranche — potion (`THROW_POTION`, `:395-399`) et scan tool
    // (`USE_SCAN_TOOL`, `:401-405`) refusent un `Neutral` qui n'a ni bit ;
    // main vide, la chaîne s'arrête et le clic passe.
    let mut host = ClickHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(
        click_at(&mut host, INSIDE, None),
        Flow::Continue,
        "air and an empty hand: nothing to refuse"
    );
    let potion = host.stack_of("minecraft:potion");
    assert_eq!(
        click_at(&mut host, INSIDE, Some(&potion)),
        Flow::Cancel,
        "a potion asks THROW_POTION"
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    let held_potion = Touch {
        air: true,
        held: Held::Potion,
        ..Touch::block()
    };
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Touch(held_potion)),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::ThrowPotion,
        }))
    );
    let scan_tool = host.stack_of("structurize:sceptersteel");
    assert_eq!(
        click_at(&mut host, INSIDE, Some(&scan_tool)),
        Flow::Cancel,
        "the scan tool asks USE_SCAN_TOOL"
    );
}

#[test]
fn a_stranger_cannot_fill_a_bucket_an_officer_can() {
    // `:541-552` : `FILL_BUCKET` — ni `Neutral` ni `Friend` ne l'ont,
    // l'officier l'a (`actions.rs` : `[true, true, false, false, false]`).
    let mut host = ClickHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(fill_at(&mut host, INSIDE), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Bucket),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::FillBucket,
        }))
    );
    assert_eq!(
        fill_at(&mut host, OUTSIDE),
        Flow::Continue,
        "no colony owns the position"
    );

    let mut officer = ClickHost::new(OFFICER, false, 0);
    officer.found();
    assert_eq!(fill_at(&mut officer, INSIDE), Flow::Continue);
}

