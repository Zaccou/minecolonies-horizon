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
//! **La classification des entités n'est pas exercée jusqu'à l'hôte** :
//! `harness::host.rs:144-152` n'implémente que `EntitiesHost::entity`, donc
//! `entity_kind`, `entity_type_key_id` et `entity_classification` gardent le
//! défaut qui panique (`MANQUANT.md` §8). Les genres sont donc testés sur
//! `entity_victim_of`, la décision que l'hôte alimente.

use mod_api::prelude::*;
use mod_api::{
    AttachmentStore, Attachments, BackendMutRef, BackendRef, BlockEntityRef, Commands, Compound,
    ExplosionDetonateEvent, Host, LevelRef, Levels, MobCategory, Players, ServerHost, Tag,
};

use crate::colony::Colony;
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
struct ClaimHost {
    host: FakeHost,
    store: Attachments,
}

impl ClaimHost {
    fn new() -> ClaimHost {
        ClaimHost {
            host: FakeHost::new(),
            store: Attachments::default(),
        }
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
        self.host.backend()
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

/// The event an explosion at the colony's centre reports: `blocks` are the
/// positions it would break.
fn detonate_blocks(
    host: &mut ClaimHost,
    setting: Explosions,
    blocks: Vec<[i32; 3]>,
) -> (Vec<[i32; 3]>, usize) {
    let mut blocks = blocks;
    let mut entities = Vec::new();
    let mut event = ExplosionDetonateEvent {
        dimension: OVERWORLD,
        center: [f64::from(MAIN[0]), f64::from(MAIN[1]), f64::from(MAIN[2])],
        entities: &mut entities,
        blocks: &mut blocks,
    };
    let unreadable = detonate_with(host, &mut event, setting);
    (blocks, unreadable)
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
