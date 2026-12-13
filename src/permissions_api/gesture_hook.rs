//! Les deux branchements de `gestures.rs`, sur le faux hôte du port.
//!
//! Le montage est celui d'`explosion_hook.rs` : `FakeHost` répond pour le monde,
//! et ce fichier tient l'`Attachments` où l'index des colonies vit, parce que le
//! faux hôte ne l'expose pas. Ce que ce fixture ajoute, c'est le squelette d'un
//! **joueur** : `FakeHost` répond `acting_player` mais ne répond ni les lectures
//! de mode de jeu, ni `entity_uuid` — c'est [`GestureHost`] qui les répond, de la
//! même façon que `ClaimHost` répond les lectures d'entité.
//!
//! Java : `ColonyPermissionEventHandler.java:95-149` (pose) et `:222-268`
//! (cassage).

use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, Backend, BackendMut, BackendMutRef, BackendRef, BlockEntityRef,
    BlockKey, BlockPos, BlockState, BlockStateRecord, BreakBlockEvent, Commands, Compound,
    EntityPlaceEvent, EntityRef, Flow, Host, LevelRef, Levels, Placement, PlayerRef, Players,
    ServerHost, Tag, WorldEpoch,
};

use crate::colony::Building as Record;
use crate::colony::Colony;
use crate::colony::permissions::{Action, Rank};
use crate::harness::{EPOCH, FakeHost, block_key};
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wiring::colony_claims;

use super::gestures::{self, Broken, Gesture, decide};
use super::policy::{Allowance, Decision, Denial};

/// Le propriétaire de la colonie montée par [`GestureHost::found`].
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
/// La hutte du [`BUILDER`], et son nom : `kind_of_block` la reconnaît.
const BUILDER: [i32; 3] = INSIDE;
const BUILDER_HUT: &str = "minecolonies:blockhutbuilder";

/// L'unique montage de colonie des cinq fixtures de ce module : une colonie
/// dont `OWNER` est propriétaire, à [`MAIN`], dont la mairie garde le manager
/// et l'index l'entrée, plus les `members` et `buildings` propres au hook
/// appelant. `gesture_hook` et `click_hook` passent un officier et leurs deux
/// bâtiments ; `item_hook`, `entity_hook` et `damage_hook` passent le seul
/// ami et aucun bâtiment — le corps, lui, ne se recopie plus.
pub(super) fn found_colony(
    host: &mut FakeHost,
    store: &mut Attachments,
    members: &[(u128, Rank)],
    buildings: &[(&str, [i32; 3])],
) {
    let mut manager = Manager::new();
    let mut colony = Colony::new(ID, "Bridgewater", OVERWORLD, MAIN, OWNER);
    for &(uuid, rank) in members {
        colony.members.set(uuid, rank);
    }
    for &(kind, at) in buildings {
        colony.buildings.push(Record::new(kind, at, 1));
    }
    manager.insert(colony).expect("a free id");
    manager
        .claim_ground(OVERWORLD, MAIN, 4, ID)
        .expect("a known colony");
    host.level.put_block(MAIN, TOWN_HALL_BLOCK, None);
    host.level.put_data(
        MAIN,
        Compound::from([(
            KEY_STORE.into(),
            Tag::Compound(crate::manager::persist::write(&manager)),
        )]),
    );
    assert!(colony_claims::remember(store, MAIN, ID));
}

/// `FakeHost` plus les quatre réponses qu'un joueur demande : son niveau, son
/// créatif, son niveau d'opération et l'UUID de son entité.
struct GestureHost {
    host: FakeHost,
    store: Attachments,
    uuid: u128,
    creative: bool,
    op_level: u8,
    /// Les noms des blocs dont ce fixture a bâti une `BlockState` : `BlockKey::id`
    /// les relit, et le faux hôte n'a pas de registre pour le faire.
    names: Vec<(BlockKey, &'static str)>,
}

impl GestureHost {
    fn new(uuid: u128, creative: bool, op_level: u8) -> GestureHost {
        let mut host = FakeHost::new();
        host.join(uuid);
        GestureHost {
            host,
            store: Attachments::default(),
            uuid,
            creative,
            op_level,
            names: Vec::new(),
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
        found_colony(
            &mut self.host,
            &mut self.store,
            &[(OFFICER, Rank::Officer), (FRIEND, Rank::Friend)],
            &[
                ("minecolonies:townhall", MAIN),
                ("minecolonies:builder", BUILDER),
            ],
        );
    }

    /// La `BlockState` d'`name`, enregistrée pour que `BlockKey::id` la nomme.
    fn state_of(&mut self, name: &'static str) -> BlockState {
        let key = block_key(name);
        if !self.names.iter().any(|(known, _)| *known == key) {
            self.names.push((key, name));
        }
        BlockStateRecord::new(key, 0).into()
    }
}

impl Host for GestureHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for GestureHost {}
impl BackendMut for GestureHost {}

impl ServerHost for GestureHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
    }
}

impl ModStateHost for GestureHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for GestureHost {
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

impl BlockEntitiesHost for GestureHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl BlockEntitiesBackend for GestureHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        self.host.block_entity_data(entity)
    }
}

impl PlayersHost for GestureHost {
    /// Le seul joueur de ce monde : `FakeHost::join` en pose un par fixture.
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        (uuid == self.uuid).then(|| self.acting()).flatten()
    }
}

impl PlayersBackend for GestureHost {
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
impl PlayersClientBackend for GestureHost {}

impl KeysBackend for GestureHost {
    fn block_key_id(&self, key: BlockKey) -> String {
        self.names
            .iter()
            .find(|(known, _)| *known == key)
            .map(|(_, name)| (*name).to_owned())
            .expect("the fixture names every block it places")
    }
}

impl EntitiesBackendMut for GestureHost {
    /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée n'en a pas,
    /// ce qui est le cas d'un mob ou d'un dispenser (`:143-148`).
    fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
        (self.acting()?.entity() == entity).then_some(self.uuid)
    }
}

mod_api::impl_host_areas!(
    GestureHost,
    except(block_entities, mod_state, players)
);
mod_api::impl_server_host_areas!(GestureHost, except(services));
mod_api::impl_backend_areas!(GestureHost, except(block_entities, players, keys));
mod_api::impl_backend_mut_areas!(GestureHost, except(entities));

/// Le hook `break_block` à `pos`, l'expérience restant au jeu.
fn break_at(host: &mut GestureHost, pos: [i32; 3]) -> Flow {
    break_block_at(host, pos, "minecraft:stone")
}

/// Le même hook, cassant le bloc nommé : la branche se lit sur l'id du bloc.
fn break_block_at(host: &mut GestureHost, pos: [i32; 3], block: &'static str) -> Flow {
    let state = host.state_of(block);
    let mut experience = None;
    let mut event = BreakBlockEvent {
        pos,
        state,
        exp_to_drop: &mut experience,
        cancelled: false,
    };
    gestures::break_block(host, &mut event)
}

/// Le hook `entity_place` d'un joueur à `pos`, posant `block`.
fn place_at(host: &mut GestureHost, pos: [i32; 3], block: &'static str) -> Flow {
    let state = host.state_of(block);
    let placer = host.acting().map(PlayerRef::entity);
    let mut event = EntityPlaceEvent {
        placer,
        pos: BlockPos::new(pos[0], pos[1], pos[2]),
        state,
        placed_against: state,
        placement: Placement::Single,
        cancelled: false,
    };
    gestures::place(host, &mut event)
}

#[test]
fn an_officer_breaks_and_places_inside_the_colony() {
    // `:129` puis `hasPermission` : le masque du rang d'officier porte les deux
    // bits demandés (`permissions.rs:113-125`), donc rien n'est annulé.
    let mut host = GestureHost::new(OFFICER, false, 0);
    host.found();
    let officer = host.player(OFFICER).expect("the acting officer");
    assert_eq!(
        decide(&mut host, officer, INSIDE, Gesture::Break(Broken::Block)),
        Some(Decision::Allow(Allowance::Rank))
    );
    assert_eq!(
        decide(&mut host, officer, INSIDE, Gesture::Place { hut: false }),
        Some(Decision::Allow(Allowance::Rank))
    );
    assert_eq!(break_at(&mut host, INSIDE), Flow::Continue);
    assert_eq!(place_at(&mut host, INSIDE, "minecraft:stone"), Flow::Continue);
}

#[test]
fn a_stranger_inside_the_colony_keeps_the_block() {
    // `:140` : `hasPermission` refuse à `Neutral` `BREAK_BLOCKS` et
    // `PLACE_BLOCKS` (`Permissions.java:173-219`), et `cancelEvent` annule.
    let mut host = GestureHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(break_at(&mut host, INSIDE), Flow::Cancel);
    assert_eq!(place_at(&mut host, INSIDE, "minecraft:stone"), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Break(Broken::Block)),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::BreakBlocks,
        }))
    );
}

#[test]
fn outside_every_colony_nothing_is_refused() {
    // `isCoordInColony` faux (`:132`, `:148`, `:468`) : aucune colonie ne possède
    // la position, donc `decide` n'a pas de record et le geste passe.
    let mut host = GestureHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(break_at(&mut host, OUTSIDE), Flow::Continue);
    assert_eq!(place_at(&mut host, OUTSIDE, "minecraft:stone"), Flow::Continue);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, OUTSIDE, Gesture::Break(Broken::Block)),
        None,
        "no colony owns the position"
    );
}

#[test]
fn a_creative_operator_is_read_through_op_allows() {
    // `:700-704` : `player.isCreative() && player.hasPermissions(2)`, puis
    // `hasPermission(OP_RANK, action)` (`policy.rs:316`). `BREAK_BLOCKS` y est,
    // donc le refus du rang cède au bypass opérateur.
    let mut host = GestureHost::new(STRANGER, true, 2);
    host.found();
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Break(Broken::Block)),
        Some(Decision::Allow(Allowance::Operator))
    );
    assert_eq!(break_at(&mut host, INSIDE), Flow::Continue);

    // Le même créatif au niveau 1 est sous le seuil du défaut
    // (`permissioneventbypassminpermlevel`, `ServerConfiguration.java:188`) : le
    // niveau est bien lu, et pas seulement « créatif ».
    let mut below = GestureHost::new(STRANGER, true, 1);
    below.found();
    assert_eq!(break_at(&mut below, INSIDE), Flow::Cancel);
}

#[test]
fn a_hut_asks_place_huts_and_a_mob_is_never_refused() {
    // `:102` : `AbstractBlockHut` choisit `PLACE_HUTS` ; le refus le nomme, ce qui
    // prouve que le fait `hut` a été lu.
    let mut host = GestureHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(place_at(&mut host, INSIDE, TOWN_HALL_BLOCK), Flow::Cancel);
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(&mut host, stranger, INSIDE, Gesture::Place { hut: true }),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::PlaceHuts,
        }))
    );

    // `:143-148` : le poseur qui n'est pas un joueur (un enderman, un golem, un
    // dispenser) n'est jamais jugé.
    let state = host.state_of("minecraft:stone");
    let mut event = EntityPlaceEvent {
        placer: Some(EntityRef::new(WorldEpoch::new(EPOCH), 999)),
        pos: BlockPos::new(INSIDE[0], INSIDE[1], INSIDE[2]),
        state,
        placed_against: state,
        placement: Placement::Single,
        cancelled: false,
    };
    assert_eq!(gestures::place(&mut host, &mut event), Flow::Continue);
}

#[test]
fn an_officer_breaks_a_hut_with_break_huts() {
    // `:242-248` : la hutte demande `BREAK_HUTS`, que l'officier a
    // (`Permissions.java:180-181`) ; `getBuilding` la trouve (`:224`), donc la
    // branche n'est pas celle de `:225-228`.
    let mut host = GestureHost::new(OFFICER, false, 0);
    host.found();
    assert_eq!(
        break_block_at(&mut host, BUILDER, BUILDER_HUT),
        Flow::Continue
    );
    let officer = host.player(OFFICER).expect("the acting officer");
    assert_eq!(
        decide(
            &mut host,
            officer,
            BUILDER,
            Gesture::Break(Broken::Hut { town_hall: false })
        ),
        Some(Decision::Allow(Allowance::Rank))
    );
}

#[test]
fn a_member_without_break_huts_is_refused_on_a_hut() {
    // Un membre sans `BREAK_HUTS` : `FRIEND` n'a ni ce bit ni `BREAK_BLOCKS`
    // (`Permissions.java:192-205`), donc le **verdict** est le même qu'avant le
    // câblage — c'est le refus qui change de nom, et c'est ce que ce test mesure :
    // avant, la hutte répondait `BreakBlocks`.
    //
    // Aucun rang du dépôt ne porte `BREAK_BLOCKS` sans `BREAK_HUTS` (`own_bits`,
    // `permissions.rs:112-131` sont les deux bits de l'officier), donc le cas
    // « membre à qui il manque le seul bit de hutte » ne se fabrique qu'avec
    // `alterPermission` (`Permissions.java:303-312`), que le port n'a pas
    // (`permissions.rs:96-103`). La règle, elle, est testée dans `policy.rs:934`.
    let mut host = GestureHost::new(FRIEND, false, 0);
    host.found();
    assert_eq!(
        break_block_at(&mut host, BUILDER, BUILDER_HUT),
        Flow::Cancel,
        "the hut asks BREAK_HUTS, which a friend does not have"
    );
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(
            &mut host,
            friend,
            BUILDER,
            Gesture::Break(Broken::Hut { town_hall: false })
        ),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Friend,
            action: Action::BreakHuts,
        }))
    );
}

#[test]
fn the_town_hall_is_breakable_outside_pvp_by_who_has_break_huts() {
    // Hors pvp la casse est valide inconditionnellement
    // (`BlockHutTownHall.java:125-127`) : le refus de `:236-240` ne s'applique pas, et
    // c'est `BREAK_HUTS` (`:244`) qui décide — le propriétaire, qui l'a, passe.
    let mut host = GestureHost::new(OWNER, false, 0);
    host.found();
    assert_eq!(
        break_block_at(&mut host, MAIN, TOWN_HALL_BLOCK),
        Flow::Continue
    );
    let owner = host.player(OWNER).expect("the acting owner");
    assert_eq!(
        decide(
            &mut host,
            owner,
            MAIN,
            Gesture::Break(Broken::Hut { town_hall: true })
        ),
        Some(Decision::Allow(Allowance::Rank))
    );

    // Sans `BREAK_HUTS`, le même geste est refusé par la permission — pas par
    // `TownHallNotBreakable` : la casse est valide, le bit manque.
    let mut host = GestureHost::new(FRIEND, false, 0);
    host.found();
    assert_eq!(
        break_block_at(&mut host, MAIN, TOWN_HALL_BLOCK),
        Flow::Cancel
    );
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(
            &mut host,
            friend,
            MAIN,
            Gesture::Break(Broken::Hut { town_hall: true })
        ),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Friend,
            action: Action::BreakHuts,
        }))
    );
}

#[test]
fn a_block_that_is_not_a_hut_still_asks_break_blocks() {
    // `:265-267` : la branche ordinaire ne change pas. Le **même** ami, à la même
    // position, est refusé pour `BREAK_BLOCKS` — et non `BREAK_HUTS` : c'est le
    // contraste avec `a_member_without_break_huts_is_refused_on_a_hut`.
    let mut friend = GestureHost::new(FRIEND, false, 0);
    friend.found();
    assert_eq!(break_at(&mut friend, INSIDE), Flow::Cancel);
    let player = friend.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(&mut friend, player, INSIDE, Gesture::Break(Broken::Block)),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Friend,
            action: Action::BreakBlocks,
        }))
    );

    // L'officier, lui, casse le bloc ordinaire.
    let mut officer = GestureHost::new(OFFICER, false, 0);
    officer.found();
    assert_eq!(break_at(&mut officer, INSIDE), Flow::Continue);
}

#[test]
fn the_decoration_controller_asks_break_huts_through_the_hook() {
    // `:257-264` : le contrôleur de décoration n'est pas une hutte et demande
    // pourtant `BREAK_HUTS`. Le refus le nomme, là où le même joueur sur un bloc
    // ordinaire entend `BREAK_BLOCKS` — c'est ce qui prouve que la branche est lue.
    const CONTROLLER: &str = "minecolonies:decorationcontroller";
    let mut host = GestureHost::new(FRIEND, false, 0);
    host.found();
    assert_eq!(break_block_at(&mut host, INSIDE, CONTROLLER), Flow::Cancel);
    let friend = host.player(FRIEND).expect("the acting friend");
    assert_eq!(
        decide(
            &mut host,
            friend,
            INSIDE,
            Gesture::Break(Broken::Decoration)
        ),
        Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Friend,
            action: Action::BreakHuts,
        }))
    );

    let mut officer = GestureHost::new(OFFICER, false, 0);
    officer.found();
    assert_eq!(
        break_block_at(&mut officer, INSIDE, CONTROLLER),
        Flow::Continue,
        "an officer has BREAK_HUTS"
    );
}

#[test]
fn a_hut_block_without_a_building_record_is_not_refused() {
    // `:224-228` : `getBuilding` rend null et Java sort sans annuler. Une position
    // du claim sans bâtiment enregistré n'est donc pas jugée, même pour un inconnu.
    let mut host = GestureHost::new(STRANGER, false, 0);
    host.found();
    assert_eq!(
        break_block_at(&mut host, INSIDE, BUILDER_HUT),
        Flow::Cancel,
        "the builder hut is recorded at INSIDE"
    );
    let stranger = host.player(STRANGER).expect("the acting stranger");
    assert_eq!(
        decide(
            &mut host,
            stranger,
            [102, 64, 100],
            Gesture::Break(Broken::Hut { town_hall: false })
        ),
        Some(Decision::Allow(Allowance::NoBuilding)),
        "no building under that position"
    );
}
