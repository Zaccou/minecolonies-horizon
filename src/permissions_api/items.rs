//! Le câblage de deux gestes que Java refuse dans une colonie : **jeter un
//! objet** (`ItemTossEvent`) et **ramasser un objet au sol**
//! (`EntityItemPickupEvent`).
//!
//! Java : `ColonyPermissionEventHandler.java:509-515` (le jet) et `:525-530`
//! (le ramassage). La règle est portée et testée dans [`super::policy::Rules`]
//! (`toss_item`, `pickup_item`) ; ce module ne fait que lui apporter les faits
//! que les événements ne portent pas — qui jette, qui ramasse, à quelle
//! position, et si l'objet est le sien — et rendre le verdict du hook. Même
//! trio que [`super::gestures`] et [`super::clicks`] : `decide` /
//! `attempt_of` / `verdict`.
//!
//! # Ce que les événements donnent, et ce qu'ils ne donnent pas
//!
//! - `item_toss` et `item_picked_up` donnent le joueur en UUID (`player`) et
//!   l'entité-objet (`item`). Le `PlayerRef` se relit par `host.player(uuid)`.
//! - La position jugée est celle **du joueur**, pas de l'objet : Java passe
//!   `event.getPlayer().blockPosition()` (`:511`) pour le jet et
//!   `event.getEntity().blockPosition()` (`:529`) pour le ramassage. Ici c'est
//!   `player.entity().block_position(host)`.
//! - Le ramassage ajoute une question que le jet n'a pas : l'objet est-il
//!   **celui que le joueur a jeté** ? Java compare l'entité à
//!   `event.getItem().getOwner()` (`:527`) et rend la main immédiatement dans
//!   ce cas. Ici `item.owner(host)` rend l'`EntityRef` du lanceur, dont
//!   l'UUID se compare à `event.player`.
//!
//! # Le jet refusé rend la pile — le piège du contrat
//!
//! Le contrat du hook `item_toss` dit qu'un jet annulé laisse les objets
//! **hors de l'inventaire et perdus** (`hooks/item_toss.rs:4-8`, SDK) : la
//! pile est déjà sortie de l'inventaire quand l'événement passe. Java, lui,
//! les rend au joueur sur le refus (`:513`, `getInventory().add(...)`).
//! Après `Flow::Cancel`, ce module lit donc la pile de l'entité
//! (`item.stack(host)`) et la donne au joueur (`player.give_stack(host,
//! stack)`, le `Inventory.add` du SDK : remplit les piles, puis les cases
//! libres, et jette le trop-plein aux pieds du joueur). Sans ces deux
//! lignes, refuser un jet détruirait l'objet. La doc de
//! [`super::policy::Rules::toss_item`] le dit déjà : c'est une conséquence
//! pour l'appelant, pas une règle. Si la pile est illisible (`stack` rend
//! `None`), il n'y a rien à rendre — le module ne devine pas de pile.
//!
//! # Le ramassage refusé se dit en `TriState`, pas en annulation
//!
//! Le contrat de `item_picked_up` est `listen` : `False` saute le ramassage,
//! `True` le force, `Default` laisse la main au jeu (SDK). Un refus pose
//! donc `*event.can_pickup = TriState::False` ; une autorisation ne touche
//! rien — `Default` reste `Default`, et un `True`/`False` posé par un
//! écouteur précédent reste le dernier mot, comme le contrat le prévoit.
//!
//! # Ce que le module ne calcule pas
//!
//! - **Le réglage** : [`crate::server_config::current`], lu à chaque décision —
//!   les quatre valeurs du fichier du serveur (`ServerConfiguration.java:182-188`),
//!   à leurs défauts du Java quand aucun fichier n'a été lu.
//! - **L'abandon** : `false`, même raison (`MANQUANT.md` §2).
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `cancel`
//!   ne lit jamais `Attempt::war` ; le fait vaut `false`.
//!
//! `player_pick_item` n'est **pas** ce hook : c'est le pick-block (Paper),
//! NeoForge n'a pas cet événement (`hooks/player_pick_item.rs:3-12`) et
//! `ColonyPermissionEventHandler` ne l'écoute pas (`MANQUANT.md` §10).

use mod_api::{Flow, ItemPickedUpEvent, ItemTossEvent, PlayerRef, ServerHost, TriState};

use super::explosions::colonies_of;
use super::policy::{Attempt, Decision, Rules};

/// Le geste que le hook a entendu, et le fait que la règle demande en plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two hooks this module wires
pub(super) enum Gesture {
    /// `ItemTossEvent` (`:509-515`) : seul `TOSS_ITEM` est jugé.
    Toss,
    /// `EntityItemPickupEvent` (`:525-530`) : `own` est
    /// `event.getEntity().equals(event.getItem().getOwner())` (`:527`).
    Pickup { own: bool },
}

/// Le hook `item_toss` : jeter un objet dans une colonie où le joueur n'a pas
/// `TOSS_ITEM` annule le jet — et rend la pile au joueur, comme Java
/// (`:513`), parce que le contrat du hook perd les objets annulés.
pub fn item_toss(host: &mut dyn ServerHost, event: &mut ItemTossEvent) -> Flow {
    // `event.getPlayer()` (`:511`) : le joueur en UUID dans l'événement, pas
    // celui qui agit — et la position jugée est la sienne.
    let Some(player) = host.player(event.player) else {
        return Flow::Continue;
    };
    let Some(at) = player.entity().block_position(&*host) else {
        return Flow::Continue;
    };
    let flow = verdict(decide(host, player, at, Gesture::Toss));
    if matches!(flow, Flow::Cancel) {
        // `:513` : `getInventory().add(event.getEntity().getItem())`. Sans ce
        // retour, le contrat du hook laisse la pile hors de l'inventaire,
        // perdue — voir la doc du module.
        if let Some(stack) = event.item.stack(&*host) {
            let _ = player.give_stack(host, stack);
        }
    }
    flow
}

/// Le hook `item_picked_up` : ramasser dans une colonie où le joueur n'a pas
/// `PICKUP_ITEM` pose `can_pickup = False` — sauf son propre objet jeté
/// (`:527`), que la règle autorise avant toute question.
pub fn item_picked_up(host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
    // `event.getEntity()` (`:529`) : le ramasseur, en UUID dans l'événement.
    let Some(player) = host.player(event.player) else {
        return;
    };
    let Some(at) = player.entity().block_position(&*host) else {
        return;
    };
    // `:527` : `getItem().getOwner()` — `item.owner(host)` rend l'entité du
    // lanceur ; c'est son UUID qui se compare au joueur.
    let mut own = false;
    if let Some(owner) = event.item.owner(&*host) {
        own = owner.uuid(&mut *host) == Some(event.player);
    }
    if let Some(decision) = decide(host, player, at, Gesture::Pickup { own }) {
        if decision.is_denied() {
            *event.can_pickup = TriState::False;
        }
    }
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
    // Le claim du chunk est la question de `isCoordInColony` ; le record est
    // celui de la colonie qui le possède, jamais un voisin.
    let colony = colonies
        .iter()
        .find_map(|manager| manager.record_at(dimension, at).ok())?;
    let attempt = attempt_of(host, player);
    let rules = Rules::new(colony, crate::server_config::current(), false);
    Some(match gesture {
        // `:509-515` : `checkEventCancelation(TOSS_ITEM, …)`.
        Gesture::Toss => rules.toss_item(&attempt),
        // `:525-530` : son propre objet d'abord (`:527`, dans la règle),
        // puis `checkEventCancelation(PICKUP_ITEM, …)`.
        Gesture::Pickup { own } => rules.pickup_item(&attempt, own),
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
