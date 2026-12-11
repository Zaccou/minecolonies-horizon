//! Le câblage de deux gestes que Java refuse dans une colonie : **le clic droit
//! sur un bloc** (`PlayerInteractEvent.RightClickBlock`) et **le seau rempli**
//! (`FillBucketEvent`).
//!
//! Java : `ColonyPermissionEventHandler.java:338-428` (le clic, dont
//! `isFreeToInteractWith` à `:417-420`) et `:541-552` (le seau). La règle est
//! portée et testée dans [`super::policy::Rules`] (`touch_block`, `fill_bucket`) ;
//! ce module ne fait que lui apporter les faits que les événements ne portent
//! pas — qui clique, quel bloc, quelle colonie, ce que la main tient — et rendre
//! [`Flow::Cancel`] quand la décision refuse. Même trio que [`super::gestures`] :
//! `decide` / `attempt_of` / `verdict`.
//!
//! # Ce que le clic donne, et ce qu'il ne donne pas
//!
//! - `right_click_block` donne le joueur (`click.player`, `block/types.rs:423`),
//!   la position et la pile (`click.stack`). Le bloc se relit au niveau :
//!   `level.block(host, pos)` puis `BlockKey::id`, comme [`super::gestures`]
//!   lit l'id du bloc cassé.
//! - `fill_bucket` ne donne **aucune identité** : le joueur qui agit se lit par
//!   `host.players().acting_player()`, que le SDK documente pour ce hook
//!   (`hooks/fill_bucket.rs`). Java juge à la position de la cible du rayon
//!   (`:542-550`) ; l'événement ne porte que `pos`, et c'est `pos` qui est jugé.
//!
//! # Les faits de `Touch`, lus sur l'id du bloc
//!
//! Java teste des classes et des tags (`instanceof AbstractBlockHut`,
//! `BlockTags.DOORS`, `instanceof BaseEntityBlock`, `:348`, `:362`, `:375`) ;
//! le port n'a que le nom, et chaque fait le lit dessus :
//!
//! - `hut` : [`crate::building::behaviour::casse::kind_of_block`] reconnaît le
//!   nom (`src/building/behaviour/casse.rs`), comme le cassage.
//! - `door` : les tables de tags ne se lisent pas par clic (`MANQUANT.md` §7) ;
//!   les suffixes tiennent lieu du tag — `_door` en `minecraft:`
//!   ([`crate::placement::kind::is_vanilla_door`]) et `_fence_gate`, les deux
//!   listes entières de `minecraft:doors` / `minecraft:fence_gates`.
//! - `container` : la liste des blocs à entité de
//!   [`crate::placement::kind::is_container`] (`:375` `BaseEntityBlock` en ids).
//!   Une hutte n'y figure pas : elle est déjà jugée `ACCESS_HUTS` avant
//!   (`:348-353`), comme dans le Java.
//! - `block_entity` : `host.block_entity(level, pos).is_some()` (`:382`).
//! - `air` : pas de clé de bloc à la position — l'id vide — ou un des trois
//!   airs vanilla (`:369` `AirBlock`).
//! - `free` : **`false`** (`MANQUANT.md` §10). Le port n'a ni
//!   `colony.getFreeBlocks()` ni `getFreePositions()` ni le tag
//!   `colonyProtectionException` (`:417-420`) : plus strict que Java, jamais
//!   moins — un bloc déclaré libre reste protégé.
//! - `held` : lu sur `click.stack`, dans l'ordre du Java (`:388-405`) —
//!   nourriture par [`crate::items::food::of`] sur le chemin nu de l'id (la
//!   table du port ne porte que les nourritures MineColonies ; un comestible
//!   vanilla tombe en `Other`, qui laisse passer comme `Food`), les trois ids
//!   potion vanilla (`PotionItem`), et `structurize:sceptersteel`, le seul
//!   `ItemScanTool` — `minecolonies:scan_analyzer` est une autre classe, que
//!   Java ne reconnaît pas ici.
//!
//! # Ce que le module ne calcule pas
//!
//! - **Le réglage** : [`crate::server_config::current`], lu à chaque décision —
//!   les quatre valeurs du fichier du serveur (`ServerConfiguration.java:182-188`),
//!   à leurs défauts du Java quand aucun fichier n'a été lu.
//! - **L'abandon** : `false`, même raison (`MANQUANT.md` §2).
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `cancel`
//!   ne lit jamais `Attempt::war` ; le fait vaut `false`.

use std::collections::BTreeMap;

use mod_api::{FillBucketEvent, Flow, Host, ItemStack, PlayerRef, RightClickBlockEvent, ServerHost};

use super::explosions::colonies_of;
use super::policy::{Attempt, Decision, Held, Rules, Touch};

/// Le geste que le hook a entendu, et le fait que la règle demande en plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two hooks this module wires
pub(super) enum Gesture {
    /// `PlayerInteractEvent.RightClickBlock` (`:339-408`) : les sept faits de
    /// [`Touch`] lus sur le bloc cliqué et la main.
    Touch(Touch),
    /// `FillBucketEvent` (`:541-552`) : seul `FILL_BUCKET` est jugé, à `pos`.
    Bucket,
}

/// Le hook `right_click_block` : un clic dans une colonie que le rang ne
/// permet pas (hutte, bloc, conteneur, entité de bloc, potion, scan tool)
/// annule le clic — et l'ouverture de la hutte avec lui. Le client ne juge
/// rien : c'est `src/lib.rs` qui ne l'appelle que côté serveur.
pub fn right_click_block(host: &mut dyn ServerHost, event: &RightClickBlockEvent<'_>) -> Flow {
    // `event.getEntity()` (`:341`) : le joueur du clic, pas celui qui agit —
    // le hook passe des deux côtés, et le serveur tranche sur le sien.
    let Some(player) = host.player(event.click.player) else {
        return Flow::Continue;
    };
    let Some(touch) = touch_of(host, player, event) else {
        return Flow::Continue;
    };
    verdict(decide(host, player, event.click.pos, Gesture::Touch(touch)))
}

/// Le hook `fill_bucket` : remplir un seau dans une colonie où le joueur n'a
/// pas `FILL_BUCKET` annule le remplissage.
pub fn fill_bucket(host: &mut dyn ServerHost, event: &FillBucketEvent<'_>) -> Flow {
    // `event.getEntity()` (`:551`) : l'événement ne le porte pas, le joueur
    // qui agit est celui que le SDK installe pour ce hook.
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    verdict(decide(host, player, event.pos, Gesture::Bucket))
}

/// Les sept faits de [`Touch`], lus au niveau du joueur : le bloc à `pos`
/// (`level.block`, faute de classe Java), son entité, et la main du clic.
/// Sans niveau, pas de fait à juger — et [`decide`] rendrait `None` de toute
/// façon, par le même chemin que [`super::gestures`].
fn touch_of(
    host: &dyn ServerHost,
    player: PlayerRef,
    event: &RightClickBlockEvent<'_>,
) -> Option<Touch> {
    let level = player.level(host)?;
    // Pas de clé de bloc : c'est l'air (`:369`) — l'id vide, et les trois airs
    // vanilla quand le niveau nomme le bloc.
    let id = level
        .block(host, event.click.pos)
        .map(|key| key.id(host))
        .unwrap_or_default();
    let state = crate::blueprint::BlockState {
        name: id.clone(),
        properties: BTreeMap::new(),
    };
    Some(Touch {
        hut: crate::building::behaviour::casse::kind_of_block(&id).is_some(),
        free: false,
        door: crate::placement::kind::is_vanilla_door(&state) || is_fence_gate(&id),
        air: id.is_empty()
            || matches!(
                id.as_str(),
                "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
            ),
        container: crate::placement::kind::is_container(&state),
        block_entity: host.block_entity(level, event.click.pos).is_some(),
        held: held_of(host, event.click.stack),
    })
}

/// Une porte de clôture vanilla ? — le tag `minecraft:fence_gates` (`:362`),
/// dont la liste entière finit par `_fence_gate` ; [`is_vanilla_door`] couvre
/// l'autre moitié, `minecraft:doors`.
fn is_fence_gate(id: &str) -> bool {
    id.starts_with("minecraft:") && id.ends_with("_fence_gate")
}

/// Ce que la main tient, dans les cinq formes que la chaîne de `:388-405`
/// distingue. L'id vient de `stack.item().id(host)` ; la nourriture se lit
/// sur le chemin nu, la table de [`crate::items::food`] ne portant pas de
/// namespace.
fn held_of(host: &dyn Host, stack: Option<&ItemStack>) -> Held {
    let Some(stack) = stack else {
        return Held::Nothing;
    };
    let id = stack.item().id(host);
    let path = id.rsplit(':').next().unwrap_or(&id);
    if crate::items::food::of(path).is_some() {
        Held::Food
    } else if matches!(
        id.as_str(),
        "minecraft:potion" | "minecraft:splash_potion" | "minecraft:lingering_potion"
    ) {
        Held::Potion
    } else if id == "structurize:sceptersteel" {
        Held::ScanTool
    } else {
        Held::Other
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
        // `:339-408`, dans l'ordre du Java (déjà celui de `touch_block`).
        Gesture::Touch(touch) => rules.touch_block(&attempt, &touch),
        // `:541-552` : `checkEventCancelation(FILL_BUCKET, …)`.
        Gesture::Bucket => rules.fill_bucket(&attempt),
    })
}

/// Les cinq faits d'[`Attempt`] que le host sait répondre.
///
/// La position est **dans** la colonie par construction : `decide` n'a un
/// record que si le claim du chunk appartient à cette colonie
/// (`Colony.java:1306-1307`).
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

/// `Flow::Cancel` seulement sur un refus nommé ; tout le reste laisse le
/// geste au jeu, y compris une position hors de toute colonie.
fn verdict(decision: Option<Decision>) -> Flow {
    match decision {
        Some(decision) if decision.is_denied() => Flow::Cancel,
        _ => Flow::Continue,
    }
}
