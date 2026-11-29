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
//! - **Le réglage** : `Config::default()`, comme [`super::explosions::detonate`] —
//!   le fichier de configuration n'est pas branché (`MANQUANT.md` §11).
//! - **L'abandon** : `false`. Le port n'a pas de nom de propriétaire
//!   (`MANQUANT.md` §2), donc `fully_abandoned` ne se calcule pas depuis le record.
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `Rules::cancel`
//!   ne lit jamais `Attempt::war` ; le fait vaut `false`. Le jour où le réglage est
//!   lu, c'est `Colony.isValidAttackingPlayer` (`:471`) qu'il faudra fournir.
//! - **La hutte cassée** : Java distingue `BREAK_HUTS` (`:244`, `break_hut`) de
//!   `BREAK_BLOCKS` (`:267`). Ce câblage passe tout par `Rules::break_block`, comme
//!   le ticket le demande ; `break_hut` demanderait trois faits (`exists`,
//!   `town_hall`, `valid_break`) que l'événement ne porte pas.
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

/// Le geste que le hook a entendu, et le fait que la règle demande en plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two hooks this module wires
pub(super) enum Gesture {
    /// `BlockEvent.BreakEvent` (`:222-268`).
    Break,
    /// `BlockEvent.EntityPlaceEvent` (`:95-113`) : `hut` est
    /// `event.getPlacedBlock().getBlock() instanceof AbstractBlockHut` (`:102`).
    Place { hut: bool },
}

/// Le hook `break_block` : casser un bloc dans une colonie où le joueur n'a pas
/// `BREAK_BLOCKS` annule le cassage.
pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    // Le SDK dit que `break_block` est un des hooks dont l'état du joueur qui agit
    // est installé (`host/services.rs:241-247`) : sans lui, il n'y a pas de fait à
    // juger, et Java ne refuse que si l'entité est un joueur (`:129`).
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    verdict(decide(host, player, event.pos, Gesture::Break))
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

/// La décision pour un geste, ou `None` quand aucune colonie ne possède la
/// position — et dans ce cas Java ne refuse rien (`isCoordInColony` faux).
pub(super) fn decide(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    at: [i32; 3],
    gesture: Gesture,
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
    let rules = Rules::new(colony, Config::default(), false);
    Some(match gesture {
        Gesture::Break => rules.break_block(&attempt),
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
