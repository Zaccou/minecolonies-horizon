//! Le câblage de deux gestes que Java refuse dans une colonie : **casser un bloc**
//! (`BlockEvent.BreakEvent`) et **en poser un** (`BlockEvent.EntityPlaceEvent`).
//!
//! Java : `ColonyPermissionEventHandler.java:95-149` (la pose) et `:222-268` (le
//! cassage). La règle est portée et testée dans [`super::policy::Rules`] ; ce
//! module ne fait que lui apporter les faits que l'événement ne porte pas — qui,
//! quelle colonie, en créatif à quel niveau — et rendre [`Flow::Cancel`] quand la
//! décision refuse.
//!
//! # Ce que l'événement donne, et ce qu'il ne donne pas
//!
//! - `break_block` ne porte **aucune identité** (`hooks/break_block.rs:8-25`) : le
//!   joueur qui agit se lit par `host.players().acting_player()`, que le SDK
//!   documente nommément pour ce hook (`host/services.rs:245`).
//! - `entity_place` donne `placer: Option<EntityRef>` (`hooks/entity_place.rs:2-10`).
//!   `EntityRef::uuid(host)` donne son UUID, et `host.player(uuid)` dit si c'est un
//!   joueur. Un mob (enderman, golem) n'en est pas un, et Java ne refuse jamais son
//!   bloc (`:143-148`) : c'est le `None` de ce chemin.
//!
//! # Ce que le module ne calcule pas
//!
//! - **Le réglage** : [`crate::server_config::current`], lu à chaque décision —
//!   les quatre valeurs du fichier du serveur (`ServerConfiguration.java:182-188`),
//!   à leurs défauts du Java quand aucun fichier n'a été lu.
//! - **L'abandon** : `false`. Le port n'a pas de nom de propriétaire
//!   (`MANQUANT.md` §2), donc `fully_abandoned` ne se calcule pas depuis le record.
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `Rules::cancel`
//!   ne lit jamais `Attempt::war` ; le fait vaut `false`. Le jour où le réglage est
//!   lu, c'est `Colony.isValidAttackingPlayer` (`:471`) qu'il faudra fournir.
//! # Les trois branches du cassage
//!
//! Java distingue `BREAK_HUTS` (`:244`, `break_hut`) de `BREAK_BLOCKS` (`:267`), et
//! le contrôleur de décoration demande lui aussi `BREAK_HUTS` (`:257-264`,
//! `break_decoration`). Les trois faits que `break_hut` réclame se lisent sans rien
//! inventer : `exists` est le bâtiment de la colonie à la position (Java
//! `IColonyManager.getBuilding`, `:224` ; ici `Colony::building_at`), `town_hall`
//! compare l'id du bloc à [`crate::wire_founding::TOWN_HALL_BLOCK`] (`:236`), et
//! `valid_break` se calcule par [`Rules::valid_town_hall_break`] : hors pvp il vaut
//! `true` inconditionnellement (`BlockHutTownHall.java:125-127`), donc c'est
//! `BREAK_HUTS` qui décide de l'hôtel de ville ; en pvp il vaut `true` pour un rang
//! non hostile (`:122`) et `false` pour un rang hostile, dont le compteur de minage
//! (`:103-105`) n'est pas porté (`MANQUANT.md` §9) — le seul cas qui reste refusé à tous.
//!
//! La branche se lit sur l'id du bloc, faute de classe : Java teste
//! `instanceof AbstractBlockHut` puis `instanceof BlockDecorationController`
//! (`:222`, `:257`), le port compare le nom (`kind_of_block`, et le nom du bloc du
//! contrôleur).
//!
//! # Une colonie illisible
//!
//! [`super::explosions::colonies_of`] saute une colonie dont le compound de la
//! mairie ne se relit pas ; la position ne lui appartient alors pour cette passe,
//! et le geste passe. C'est la même réponse que l'explosion, et le même trou
//! (`MANQUANT.md` §11) : le port n'a pas de journal où compter les mairies sautées.

use mod_api::{BreakBlockEvent, EntityPlaceEvent, Flow, PlayerRef, ServerHost};

use super::explosions::colonies_of;
use super::policy::{Attempt, Config, Decision, Rules};

/// Le nom du bloc de `BlockDecorationController` (`BlockDecorationController.java:61`,
/// `BLOCK_NAME = "decorationcontroller"`). Java teste la classe (`:257`) ; le port
/// n'a que le nom, et c'est le même.
const DECORATION_CONTROLLER: &str = "minecolonies:decorationcontroller";

/// Le geste que le hook a entendu, et le fait que la règle demande en plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two hooks this module wires
pub(super) enum Gesture {
    /// `BlockEvent.BreakEvent` (`:222-268`), dans la branche que le bloc choisit.
    Break(Broken),
    /// `BlockEvent.EntityPlaceEvent` (`:95-113`) : `hut` est
    /// `event.getPlacedBlock().getBlock() instanceof AbstractBlockHut` (`:102`).
    Place { hut: bool },
}

/// La branche de `onBlockBreak` que le bloc cassé choisit (`:222-268`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three branches of ColonyPermissionEventHandler.java:222-268
pub(super) enum Broken {
    /// `event.getState().getBlock() instanceof AbstractBlockHut` (`:222`) ;
    /// `town_hall` est `== ModBlocks.blockHutTownHall` (`:236`).
    Hut { town_hall: bool },
    /// `instanceof BlockDecorationController` (`:257`).
    Decoration,
    /// Tout le reste, jugé par `BREAK_BLOCKS` (`:265-267`).
    Block,
}

/// Le hook `break_block` : casser un bloc dans une colonie où le joueur n'a pas
/// `BREAK_BLOCKS` l'annule — et une hutte, qui demande `BREAK_HUTS`.
pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    // Le SDK dit que `break_block` est un des hooks dont l'état du joueur qui agit
    // est installé (`host/services.rs:241-247`) : sans lui, il n'y a pas de fait à
    // juger, et Java ne refuse que si l'entité est un joueur (`:129`).
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    let gesture = Gesture::Break(broken_of(host, event));
    verdict(decide(host, player, event.pos, gesture))
}

/// La branche que le bloc choisit, lue sur son id — Java lit la classe (`:222`,
/// `:257`, `:265`) et le port n'a que le nom.
fn broken_of(host: &dyn ServerHost, event: &BreakBlockEvent<'_>) -> Broken {
    let id = event.state.block().id(host);
    if crate::building::behaviour::casse::kind_of_block(&id).is_some() {
        Broken::Hut {
            town_hall: id == crate::wire_founding::TOWN_HALL_BLOCK,
        }
    } else if id == DECORATION_CONTROLLER {
        Broken::Decoration
    } else {
        Broken::Block
    }
}

/// Le hook `entity_place` : poser un bloc dans une colonie où le joueur n'a pas
/// `PLACE_BLOCKS` (ou `PLACE_HUTS` pour une hutte) annule la pose.
pub fn place(host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
    // `:129` : `checkBlockEventDenied` ne juge que `entity instanceof Player` ; un
    // dispenser, un piston ou un enderman n'a donc jamais de refus (`:143-148`).
    let Some(placer) = event.placer else {
        return Flow::Continue;
    };
    let Some(uuid) = placer.uuid(host) else {
        return Flow::Continue;
    };
    let Some(player) = host.player(uuid) else {
        return Flow::Continue;
    };
    // `:102` : `event.getPlacedBlock().getBlock() instanceof AbstractBlockHut`.
    // Le port ne réécrit pas la classe : `kind_of_block` est déjà la réponse
    // « ce nom de bloc est une hutte » (`src/building/behaviour/casse.rs:98`).
    let hut = crate::building::behaviour::casse::kind_of_block(&event.state.block().id(&*host))
        .is_some();
    let at = [event.pos.x, event.pos.y, event.pos.z];
    verdict(decide(host, player, at, Gesture::Place { hut }))
}

/// La décision pour un geste, sur le réglage du fichier du serveur
/// ([`crate::server_config::current`]), ou `None` quand aucune colonie ne
/// possède la position — et dans ce cas Java ne refuse rien
/// (`isCoordInColony` faux).
pub(super) fn decide(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    at: [i32; 3],
    gesture: Gesture,
) -> Option<Decision> {
    decide_with(host, player, at, gesture, crate::server_config::current())
}

/// [`decide`] sur un réglage donné, comme `explosion_start_with` le fait pour
/// les explosions : les tests prouvent les deux valeurs de `protection` sur la
/// porte entière sans basculer le global `server_config::current()` que les
/// tests parallèles des autres portes lisent aussi.
pub(super) fn decide_with(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    at: [i32; 3],
    gesture: Gesture,
    config: Config,
) -> Option<Decision> {
    let level = player.level(&*host)?;
    let dimension = level.dimension_id();
    let (colonies, _skipped) = colonies_of(host, level, dimension);
    // Le claim du chunk est la question de `isCoordInColony` ; le record est celui
    // de la colonie qui le possède, jamais un voisin.
    let colony = colonies
        .iter()
        .find_map(|manager| manager.record_at(dimension, at).ok())?;
    let attempt = attempt_of(host, player);
    let rules = Rules::new(colony, config, false);
    Some(match gesture {
        // `:222-268`, dans l'ordre du Java : la hutte, le contrôleur de décoration,
        // puis le bloc ordinaire.
        Gesture::Break(broken) => match broken {
            Broken::Hut { town_hall } => {
                // `:224-228` : `IColonyManager.getBuilding(level, pos)`. La hutte d'une
                // autre colonie n'arrive pas ici — le record est celui de la colonie
                // qui possède la position.
                let exists = colony.building_at(at).is_some();
                // `:236` : `!getValidBreak()`. Hors pvp la casse est valide
                // (`BlockHutTownHall.java:125-127`), donc `BREAK_HUTS` décide ; en pvp
                // seul un rang hostile reste sans casse valide, faute du compteur de
                // minage (`:103-105`, `MANQUANT.md` §9).
                rules.break_hut(
                    &attempt,
                    exists,
                    town_hall,
                    rules.valid_town_hall_break(&attempt),
                )
            }
            // `:257-264` : `BREAK_HUTS`, bien que ce ne soit pas une hutte.
            Broken::Decoration => rules.break_decoration(&attempt),
            Broken::Block => rules.break_block(&attempt),
        },
        Gesture::Place { hut } => rules.place(&attempt, hut),
    })
}

/// Les cinq faits d'[`Attempt`] que le host sait répondre.
///
/// La position est **dans** la colonie par construction : `decide` n'a un record
/// que si le claim du chunk appartient à cette colonie (`Colony.java:1306-1307`).
fn attempt_of(host: &dyn ServerHost, player: PlayerRef) -> Attempt {
    let mut attempt = Attempt::inside(player.uuid());
    // `:700` : `player.isCreative() && player.hasPermissions(level)`. Les deux
    // lectures rendent `None` pour un joueur indisponible ; le fait vaut alors
    // faux, et le joueur retombe sur son rang.
    if player.is_creative(host) == Some(true) {
        let level = player.permission_level(host).map_or(0, i32::from);
        attempt = attempt.creative(level);
    }
    attempt
}

/// `Flow::Cancel` seulement sur un refus nommé ; tout le reste laisse le geste au
/// jeu, y compris une position hors de toute colonie.
fn verdict(decision: Option<Decision>) -> Flow {
    match decision {
        Some(decision) if decision.is_denied() => Flow::Cancel,
        _ => Flow::Continue,
    }
}

#[cfg(test)]
mod tests {
    use mod_api::__private::game::{BackendMutRefOf, BackendRefOf};
    use mod_api::prelude::*;
    use mod_api::{
        AttachmentStore, Backend, BackendMut, BackendMutRef, BackendRef, BlockEntityRef,
        Commands, Compound, EntityRef, Host, LevelRef, Levels, Players, Tag,
    };

    use crate::colony::Colony;
    use crate::colony::permissions::{Action, Rank};
    use crate::harness::FakeHost;
    use crate::manager::Manager;
    use crate::wire_founding::{KEY_STORE, OVERWORLD};
    use crate::wiring::colony_claims;

    use super::super::policy::{Allowance, Denial};
    use super::*;

    const OWNER: u128 = 1;
    /// Ni membre ni opérateur : `Neutral`, sans `BREAK_BLOCKS`.
    const STRANGER: u128 = 3;
    const ID: i32 = 3;
    /// La mairie, et le claim de quatre chunks qu'elle pose.
    const MAIN: [i32; 3] = [100, 64, 100];
    /// Un bloc du claim de [`MAIN`].
    const INSIDE: [i32; 3] = [101, 64, 100];

    /// `FakeHost` plus les deux réponses que `decide` demande en plus de
    /// celles du faux hôte : l'UUID de l'entité du joueur, et son mode de
    /// jeu (jamais créatif ici). Le store d'attachements est celui du faux
    /// hôte, où l'index des colonies vit.
    struct GateHost {
        host: FakeHost,
        uuid: u128,
    }

    impl GateHost {
        fn new(uuid: u128) -> GateHost {
            let mut host = FakeHost::new();
            host.join(uuid);
            GateHost { host, uuid }
        }

        fn acting(&self) -> Option<PlayerRef> {
            self.host.players().acting_player()
        }

        /// Une colonie sans membre à [`MAIN`], dont la mairie garde le
        /// manager et l'index l'entrée.
        fn found(&mut self) {
            let mut manager = Manager::new();
            let colony = Colony::new(ID, "Bridgewater", OVERWORLD, MAIN, OWNER);
            manager.insert(colony).expect("a free id");
            manager
                .claim_ground(OVERWORLD, MAIN, 4, ID)
                .expect("a known colony");
            self.host.level.put_data(
                MAIN,
                Compound::from([(
                    KEY_STORE.into(),
                    Tag::Compound(crate::manager::persist::write(&manager)),
                )]),
            );
            assert!(colony_claims::remember(self.host.attachments(), MAIN, ID));
        }
    }

    impl Host for GateHost {
        fn backend(&self) -> Option<BackendRef<'_>> {
            Some(<BackendRef<'_> as BackendRefOf<'_>>::of(self))
        }
    }

    impl Backend for GateHost {}
    impl BackendMut for GateHost {}

    impl ServerHost for GateHost {
        fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
            Some(<BackendMutRef<'_> as BackendMutRefOf<'_>>::of(self))
        }
    }

    impl ModStateHost for GateHost {
        fn attachments(&mut self) -> &mut dyn AttachmentStore {
            self.host.attachments()
        }
    }

    impl ServicesServerHost for GateHost {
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

    impl BlockEntitiesHost for GateHost {
        fn block_entity(&self, level: LevelRef, pos: [i32; 3]) -> Option<BlockEntityRef> {
            self.host.block_entity(level, pos)
        }
    }

    impl BlockEntitiesBackend for GateHost {
        fn block_entity_data(&self, entity: BlockEntityRef) -> Option<Compound> {
            self.host.block_entity_data(entity)
        }
    }

    impl EntitiesBackendMut for GateHost {
        /// Un joueur a un UUID ; une entité que ce fixture n'a pas posée
        /// n'en a pas.
        fn entity_uuid(&mut self, entity: EntityRef) -> Option<u128> {
            (self.acting()?.entity() == entity).then_some(self.uuid)
        }
    }

    impl PlayersHost for GateHost {
        fn player(&self, uuid: u128) -> Option<PlayerRef> {
            (uuid == self.uuid).then(|| self.acting()).flatten()
        }
    }

    impl PlayersBackend for GateHost {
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

    /// Empty: no client read is reachable from a server hook, as on `FakeHost`.
    impl PlayersClientBackend for GateHost {}

    mod_api::impl_host_areas!(
        GateHost,
        except(block_entities, mod_state, players)
    );
    mod_api::impl_server_host_areas!(GateHost, except(services));
    mod_api::impl_backend_areas!(GateHost, except(block_entities, players));
    mod_api::impl_backend_mut_areas!(GateHost, except(entities));

    #[test]
    fn protection_off_lets_the_break_gate_pass_and_on_refuses_again() {
        // `enableColonyProtection` (`ServerConfiguration.java:186`) : à `false`,
        // le même cassage que le rang refusait passe ; à `true`, il est refusé
        // de nouveau. `decide` passe `server_config::current()` à `decide_with` ;
        // le test nomme les deux valeurs ici, sans basculer le global que les
        // tests parallèles des autres portes lisent (course vue à la porte :
        // `Allow(ProtectionOff)` chez `item_hook` et `gesture_hook`).
        let mut host = GateHost::new(STRANGER);
        host.found();
        let stranger = host.acting().expect("the acting stranger");
        let on = Config::default();
        let off = Config {
            protection: false,
            ..Config::default()
        };
        let gesture = Gesture::Break(Broken::Block);
        let denied = decide_with(&mut host, stranger, INSIDE, gesture, on);
        let allowed = decide_with(&mut host, stranger, INSIDE, gesture, off);
        let denied_again = decide_with(&mut host, stranger, INSIDE, gesture, on);
        let refusal = Some(Decision::Deny(Denial::Lacks {
            rank: Rank::Neutral,
            action: Action::BreakBlocks,
        }));
        assert_eq!(denied, refusal);
        assert_eq!(allowed, Some(Decision::Allow(Allowance::ProtectionOff)));
        assert_eq!(denied_again, refusal);
    }
}
