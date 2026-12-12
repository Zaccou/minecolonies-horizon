//! Le câblage d'`explosion_detonate`, sur le faux hôte du port.
//!
//! Deux choses que `explosions.rs` ne peut pas tenir l'une sans l'autre : la
//! **liste d'entités** et la **liste de blocs** sont des `&mut Vec` remplies par
//! le hook, et la question « cette position est-elle dans une colonie » se lit
//! dans l'index du niveau (`crate::wiring::colony_claims`) puis dans le manager
//! que la mairie garde (`wire_founding/hook.rs:188-215`).
//!
//! Le `ClaimHost` ci-dessous est le même montage que `wiring.rs`'s `StoreHost` :
//! le `FakeHost` du port répond pour le monde, et le test garde l'`Attachments`
//! où l'index vit, parce que `FakeHost` ne l'expose pas.
//!
//! **La classification des entités passe par `ClaimHost`** : le backend du faux
//! hôte du port (`harness::host.rs`) ne rend pas les trois lectures d'entité
//! (`entity_kind`, `entity_classification`, `entity_block_position`) ; `ClaimHost`
//! fournit donc son propre backend et les répond pour les entités qu'il a
//! inscrites, si bien que la liste d'entités est filtrée de bout en bout par
//! `detonate_with`.

use mod_api::__private::game::BackendRefOf;
use mod_api::__private::resolved_entity_type_key;
use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, Backend, BackendMutRef, BackendRef, BlockEntityRef, Commands,
    Compound, EntityRef, EntityTypeKey, ExplosionDetonateEvent, Host, LevelRef, Levels, MobCategory,
    Players, ServerHost, Tag, WorldEpoch,
};

use crate::colony::Colony;
use crate::harness::EPOCH;
use crate::harness::FakeHost;
use crate::manager::Manager;
use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
use crate::wiring::colony_claims;

use super::explosions::{Victim, detonate_with, entity_victim_of, spares};
use super::Explosions;

const OWNER: u128 = 7;
const ID: i32 = 3;
/// The town hall of the one colony the fixture founds.
const MAIN: [i32; 3] = [100, 64, 100];
/// A second town hall, whose store is deliberately broken.
const BROKEN: [i32; 3] = [900, 64, 900];

/// `FakeHost` plus the level's attachment store, which is where
/// [`colony_claims`] keeps the index and which the fake does not expose.
///
/// It is also the backend its own reads go through, because the fake's backend
/// answers no entity read: the kind, category and block position an explosion asks
/// for are the [`FakeEntity`] fields.
struct ClaimHost {
    host: FakeHost,
    store: Attachments,
    entities: Vec<FakeEntity>,
}

/// The entity-type names the fixture spawns. This test binary installs no parts, so
/// the registry the SDK names kinds from is exactly these (`testing.rs:235-262`
/// resolves the same way for its own fake host).
fn resolve_kinds() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        mod_api::__private::resolve_entity_types([
            "minecraft:player",
            "minecraft:zombie",
            "minecraft:cow",
            "minecraft:sheep",
            "minecraft:rabbit",
            "minecraft:horse",
        ])
        .expect("the fixture's six entity types resolve");
    });
}

/// One entity an event can carry: what the three SDK reads answer for it.
struct FakeEntity {
    handle: EntityRef,
    kind: &'static str,
    key: EntityTypeKey,
    category: MobCategory,
    at: [i32; 3],
}

impl ClaimHost {
    fn new() -> ClaimHost {
        ClaimHost {
            host: FakeHost::new(),
            store: Attachments::default(),
            entities: Vec::new(),
        }
    }

    /// An entity the event will carry at `at`, whose type `kind` is a built-in one.
    fn spawn(&mut self, kind: &'static str, category: MobCategory, at: [i32; 3]) -> EntityRef {
        resolve_kinds();
        let key = resolved_entity_type_key(kind).expect("a built-in entity type");
        let handle = EntityRef::new(WorldEpoch::new(EPOCH), self.entities.len() as u32 + 1);
        self.entities.push(FakeEntity {
            handle,
            kind,
            key,
            category,
            at,
        });
        handle
    }

    fn facts(&self, entity: EntityRef) -> Option<&FakeEntity> {
        self.entities.iter().find(|facts| facts.handle == entity)
    }

    /// Writes `id` at `main` in the index, as `wiring::write_colony` does.
    fn remember(&mut self, main: [i32; 3], id: i32) {
        assert!(colony_claims::remember(&mut self.store, main, id));
    }

    /// A town hall at `at` whose manager claims `radius` chunks around `at`.
    fn found(&mut self, at: [i32; 3], id: i32, radius: i32) {
        let mut manager = Manager::new();
        manager
            .insert(Colony::new(id, "Bridgewater", OVERWORLD, at, OWNER))
            .expect("a free id");
        manager
            .claim_ground(OVERWORLD, at, radius, id)
            .expect("a known colony");
        self.host.level.put_block(at, TOWN_HALL_BLOCK, None);
        self.host.level.put_data(
            at,
            Compound::from([(
                KEY_STORE.into(),
                Tag::Compound(crate::manager::persist::write(&manager)),
            )]),
        );
        self.remember(at, id);
    }
}

impl Host for ClaimHost {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
    }
}

impl Backend for ClaimHost {}

impl BlockEntitiesBackend for ClaimHost {
    fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
        self.host.block_entity_data(entity)
    }
}

impl EntitiesBackend for ClaimHost {
    fn entity_kind(&self, entity: EntityRef) -> Option<EntityTypeKey> {
        self.facts(entity).map(|facts| facts.key)
    }
    fn entity_classification(&self, entity: EntityRef) -> Option<MobCategory> {
        self.facts(entity).map(|facts| facts.category)
    }
    fn entity_block_position(&self, entity: EntityRef) -> Option<[i32; 3]> {
        self.facts(entity).map(|facts| facts.at)
    }
}

impl KeysBackend for ClaimHost {
    fn entity_type_key_id(&self, key: EntityTypeKey) -> String {
        self.entities
            .iter()
            .find(|facts| facts.key == key)
            .expect("the test names a type it spawned")
            .kind
            .to_owned()
    }
}

impl ServerHost for ClaimHost {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        self.host.backend_mut()
    }
}

impl BlockEntitiesHost for ClaimHost {
    fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
        self.host.block_entity(level, pos)
    }
}

impl ModStateHost for ClaimHost {
    fn attachments(&mut self) -> &mut dyn AttachmentStore {
        &mut self.store
    }
}

impl ServicesServerHost for ClaimHost {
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

mod_api::impl_host_areas!(ClaimHost, except(block_entities, mod_state));
mod_api::impl_server_host_areas!(ClaimHost, except(services));
mod_api::impl_backend_areas!(ClaimHost, except(block_entities, entities, keys));

/// The event an explosion at the colony's centre reports: `blocks` are the
/// positions it would break, `entities` those it would touch.
fn detonate(
    host: &mut ClaimHost,
    setting: Explosions,
    blocks: Vec<[i32; 3]>,
    entities: Vec<EntityRef>,
) -> (Vec<[i32; 3]>, Vec<EntityRef>, usize) {
    let mut blocks = blocks;
    let mut entities = entities;
    let mut event = ExplosionDetonateEvent {
        dimension: OVERWORLD,
        center: [f64::from(MAIN[0]), f64::from(MAIN[1]), f64::from(MAIN[2])],
        entities: &mut entities,
        blocks: &mut blocks,
    };
    let skipped = detonate_with(host, &mut event, setting);
    (blocks, entities, skipped)
}

/// [`detonate`] for a block-only event.
fn detonate_blocks(
    host: &mut ClaimHost,
    setting: Explosions,
    blocks: Vec<[i32; 3]>,
) -> (Vec<[i32; 3]>, usize) {
    let (blocks, _, skipped) = detonate(host, setting, blocks, Vec::new());
    (blocks, skipped)
}

/// The four values of `Explosions.java:3-9`.
const ALL: [Explosions; 4] = [
    Explosions::DamageNothing,
    Explosions::DamagePlayers,
    Explosions::DamageEntities,
    Explosions::DamageEverything,
];

#[test]
fn an_explosion_at_the_centre_of_a_colony_spares_its_blocks() {
    // `:302-308` : les blocs de `getAffectedBlocks()` dont la position est dans la
    // colonie sont retirés. Une mairie à `MAIN`, deux blocs dans son claim (rayon
    // 4 chunks), un hors de tout claim.
    let inside = [[101, 64, 100], [110, 70, 100]];
    let outside = [500, 64, 500];
    for setting in [
        Explosions::DamageNothing,
        Explosions::DamagePlayers,
        Explosions::DamageEntities,
    ] {
        let mut host = ClaimHost::new();
        host.found(MAIN, ID, 4);
        let (kept, unreadable) = detonate_blocks(&mut host, setting, vec![inside[0], inside[1], outside]);
        assert_eq!(kept, vec![outside], "{setting:?}: the colony's two blocks go, the far one stays");
        assert_eq!(unreadable, 0, "{setting:?}: the store is readable, no colony is skipped");
    }
}

#[test]
fn damage_everything_takes_nothing_out() {
    // `:279-282` : le `return` sort avant de lire les listes.
    let mut host = ClaimHost::new();
    host.found(MAIN, ID, 4);
    let blocks = vec![[101, 64, 100], [500, 64, 500]];
    let (kept, unreadable) = detonate_blocks(&mut host, Explosions::DamageEverything, blocks.clone());
    assert_eq!(kept, blocks);
    assert_eq!(unreadable, 0);
}

#[test]
fn outside_every_colony_nothing_is_retired() {
    // `:285-287`, `:304` : `isCoordInColony` est faux, donc aucune des quatre
    // valeurs ne retire quoi que ce soit.
    for setting in ALL {
        let mut host = ClaimHost::new();
        host.found(MAIN, ID, 4);
        let blocks = vec![[500, 64, 500], [600, 70, 600]];
        let (kept, _) = detonate_blocks(&mut host, setting, blocks.clone());
        assert_eq!(kept, blocks, "{setting:?}");
    }
}

#[test]
fn a_colony_whose_store_cannot_be_read_is_skipped_and_counted() {
    // Une entrée d'index dont le compound n'est pas un manager : `persist::read`
    // rend `Err`, la colonie ne possède rien pour cette passe, et le compte le dit.
    let mut host = ClaimHost::new();
    host.found(MAIN, ID, 4);
    host.host.level.put_block(BROKEN, TOWN_HALL_BLOCK, None);
    host.host.level.put_data(
        BROKEN,
        Compound::from([(
            KEY_STORE.into(),
            Tag::Compound(Compound::from([(
                crate::manager::persist::KEY_COLONIES.into(),
                Tag::String("oops".into()),
            )])),
        )]),
    );
    host.remember(BROKEN, 9);

    let blocks = vec![[101, 64, 100], [500, 64, 500]];
    let (kept, unreadable) = detonate_blocks(&mut host, Explosions::DamageEntities, blocks);
    assert_eq!(kept, vec![[500, 64, 500]], "the readable colony still protects its block");
    assert_eq!(unreadable, 1, "the broken one is counted, not guessed");
}

#[test]
fn a_player_is_never_spared_and_a_monster_follows_the_setting() {
    // `:298` : `!(entity instanceof ServerPlayer)` ; `:286` : `instanceof Enemy`.
    let player = entity_victim_of("minecraft:player", Some(MobCategory::Misc));
    let monster = entity_victim_of("minecraft:zombie", Some(MobCategory::Monster));
    let other = entity_victim_of("minecraft:cow", Some(MobCategory::Creature));
    assert_eq!(player, Victim::Player);
    assert_eq!(monster, Victim::Monster);
    assert_eq!(other, Victim::Other);

    for setting in ALL {
        assert!(!spares(setting, player, true), "{setting:?}: a player takes it");
    }
    for setting in [Explosions::DamageNothing, Explosions::DamagePlayers] {
        assert!(spares(setting, other, true), "{setting:?}: a cow is spared");
    }
    assert!(spares(Explosions::DamageNothing, monster, true));
    assert!(!spares(Explosions::DamagePlayers, monster, true), ":286 lets an Enemy through");
    assert!(!spares(Explosions::DamageEntities, monster, true), ":302-308");
    assert!(!spares(Explosions::DamageEverything, monster, true));
}

#[test]
fn a_blast_removes_the_entities_the_setting_spares_and_keeps_the_players() {
    // `:285-300` : le prédicat d'entités lit `entity.blockPosition()`, les joueurs
    // étant écartés du retrait (`:298`) ; les deux listes d'un même événement sont
    // filtrées.
    let mut host = ClaimHost::new();
    host.found(MAIN, ID, 4);
    let zombie = host.spawn("minecraft:zombie", MobCategory::Monster, [101, 64, 100]);
    let cow = host.spawn("minecraft:cow", MobCategory::Creature, [102, 64, 100]);
    let far = host.spawn("minecraft:zombie", MobCategory::Monster, [500, 64, 500]);
    let player = host.spawn("minecraft:player", MobCategory::Misc, [103, 64, 100]);

    // `DAMAGE_NOTHING` : toutes les entités non-joueurs de la colonie s'en vont, et
    // les blocs aussi ; un joueur et une entité hors colonie restent.
    let (kept_blocks, kept, skipped) = detonate(
        &mut host,
        Explosions::DamageNothing,
        vec![[101, 64, 100], [500, 64, 500]],
        vec![zombie, cow, far, player],
    );
    assert_eq!(kept_blocks, vec![[500, 64, 500]], "the colony's block goes");
    assert_eq!(kept, vec![far, player], "the zombie and the cow go, the player stays");
    assert_eq!(skipped, 0, "the store is readable, no colony is skipped");

    // `DAMAGE_PLAYERS` : un monstre prend les dégâts (`:286`), le reste est épargné.
    let (_, kept, _) = detonate(
        &mut host,
        Explosions::DamagePlayers,
        Vec::new(),
        vec![zombie, cow, far, player],
    );
    assert_eq!(kept, vec![zombie, far, player], "the cow goes, the monster stays");

    // `DAMAGE_ENTITIES` : plus aucun filtre d'entité (`:302-308`), seuls les blocs.
    let (_, kept, _) = detonate(
        &mut host,
        Explosions::DamageEntities,
        Vec::new(),
        vec![zombie, cow, player],
    );
    assert_eq!(kept, vec![zombie, cow, player]);
}
