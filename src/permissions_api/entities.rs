//! Le câblage de trois gestes que Java refuse dans une colonie : **le clic
//! droit sur une entité** (`PlayerInteractEvent.EntityInteract` et sa variante
//! `EntityInteractSpecific`) et **l'attaque d'une entité** (`AttackEntityEvent`).
//!
//! Java : `ColonyPermissionEventHandler.java:429-447` (le clic), `:491-507`
//! (le clic précis) et `:595-641` (l'attaque). La règle est portée et testée
//! dans [`super::policy::Rules`] (`touch_entity`, `attack`) ; ce module ne
//! fait que lui apporter les faits que les événements ne portent pas — qui
//! agit, où se tient la cible, de quelle sorte elle est. Même trio que
//! [`super::gestures`], [`super::clicks`] et [`super::items`] :
//! `decide` / `attempt_of` / `verdict`.
//!
//! # `entity_interact` : un remplacement, pas une annulation
//!
//! Le contrat de ce hook est `replace`, pas `cancel` : il rend un
//! `Option<InteractionResult>` (`hooks/entity_interact.rs:7-20`, SDK) et
//! n'a pas de `Flow`. Java annule l'événement (`checkEventCancelation`,
//! `:447`), et l'`InteractionResult` qui dit « rien ne se passe et le clic
//! s'arrête » est [`InteractionResult::Fail`] (`item/types.rs:762-785`) :
//! le refus rend donc `Some(Fail)`. Une autorisation ne rend rien (`None`) :
//! le défaut `Pass` laisse le clic continuer, comme le `return` de `:433`
//! et `:441` laisse passer le geste. Les deux autres hooks sont au contrat
//! `cancel` ordinaire et rendent [`Flow::Cancel`] sur un refus.
//!
//! # La position jugée est celle de la cible
//!
//! Java juge à `event.getPos()` (`:443`, `:498`), la position de l'entité
//! cliquée, et à la position du joueur pour l'attaque (`:602`, puis celle
//! de la cible pour le refus, `:617`, `:631`) ; le port juge à la cible
//! dans les trois cas, à portée de bras de l'attaquant. `entity_interact`
//! et `entity_interact_specific` ne portent aucune position de bloc : la
//! cible se relit par `host.entity(id)` puis `EntityRef::block_position`.
//! `attack_entity` porte la position de la cible (`event.pos`, en `f64` :
//! le bloc est son plancher). Sans position lisible, pas de fait à juger —
//! le geste passe, comme une position hors de toute colonie.
//!
//! # `free` et `tagged`
//!
//! `free` vaut **`false`** (`MANQUANT.md` §7) : le port n'a ni
//! `colony.getFreeBlocks()` ni `getFreePositions()`, donc une position
//! déclarée libre reste protégée — plus strict que Java, jamais moins.
//! `tagged` est le type de la cible dans `ModTags.freeToInteractWith`
//! (`:438`), lu par `host.entity_type_in_tag(kind, "minecolonies:allowinteract")`
//! (`ModTags.java:82`, `TagConstants.java:49` — le host sait tester un tag
//! d'entité, `host/items.rs:51`). Le clic précis ne teste **pas** le tag :
//! son gestionnaire (`:491-507`) n'a pas la branche de `:438`, et il passe
//! donc `tagged: false`.
//!
//! # La proie de l'attaque
//!
//! Java distingue `Monster` (`:598`), `EntityCitizen` (`:609`, garde ou
//! non) et `Enemy` (`:626`). Le port n'a que la catégorie du type
//! (`EntityRef::classification`) : le citoyen se reconnaît à son kind
//! ([`crate::citizen::KIND`]), et le reste suit le même style que
//! [`super::explosions::entity_victim_of`] — catégorie `Monster` rendue
//! `Monster`, tout le reste [`Prey::Other`]. Un `Enemy` de vanilla porte
//! cette catégorie (les implémentations directes d'`Enemy` aussi,
//! `explosions.rs:260-274`), donc [`Prey::Enemy`] n'est produit par aucun
//! câblage : la distinction ne change aucune réponse sous le réglage par
//! défaut, où monstre et ennemi sont tous deux autorisés.
//!
//! **Le garde n'est pas lu** : `guard` vaut `false`. Le métier d'un
//! citoyen est un fait du port (`src/citizens/`), pas une lecture du host
//! pour une entité du niveau ; tant qu'il n'a pas de nom ici, un garde
//! attaqué par un rang hostile est refusé comme un citoyen ordinaire
//! (`MANQUANT.md` §10). Plus strict que Java, jamais moins.
//!
//! # Ce que le module ne calcule pas
//!
//! - **Le réglage** : [`crate::server_config::current`], lu à chaque décision —
//!   les quatre valeurs du fichier du serveur (`ServerConfiguration.java:182-188`),
//!   à leurs défauts du Java quand aucun fichier n'a été lu.
//! - **L'abandon** : `false`, même raison (`MANQUANT.md` §2).
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `cancel`
//!   ne lit jamais `Attempt::war` ; le fait vaut `false`.

use mod_api::{
    AttackEntityEvent, EntityInteractEvent, EntityInteractSpecificEvent, Flow, InteractionResult,
    PlayerRef, ServerHost,
};

use super::explosions::{Victim, colonies_of, entity_victim_of};
use super::policy::{Attempt, Decision, Prey, Rules};

/// Le tag `ModTags.freeToInteractWith` (`ModTags.java:82`) : son nom est
/// `TagConstants.ALLOW_INTERACT` (`TagConstants.java:49`).
const ALLOW_INTERACT_TAG: &str = "minecolonies:allowinteract";

/// Le geste que le hook a entendu, et le fait que la règle demande en plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three hooks this module wires
pub(super) enum Gesture {
    /// `PlayerInteractEvent.EntityInteract` (`:429-447`) : `tagged` est
    /// le type dans `ModTags.freeToInteractWith` (`:438`).
    Interact { tagged: bool },
    /// `PlayerInteractEvent.EntityInteractSpecific` (`:491-507`) : même
    /// règle, sans la branche du tag.
    Specific,
    /// `AttackEntityEvent` (`:595-641`) : la sorte de la cible.
    Attack(Prey),
}

/// Le hook `entity_interact` : cliquer une entité dans une colonie où le
/// joueur n'a pas `RIGHTCLICK_ENTITY` rend [`InteractionResult::Fail`] —
/// et sinon `None`, le clic continue. Le hook passe des deux côtés ; le
/// client ne juge rien (`src/lib.rs` ne l'appelle que côté serveur).
pub fn entity_interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    // `:431` : `event.getEntity()` — l'événement ne le porte pas, le joueur
    // qui agit est celui que le SDK installe pour ce hook.
    let Some(player) = host.players().acting_player() else {
        return None;
    };
    let Some(at) = target_at(host, event.entity) else {
        return None;
    };
    let tagged = host.entity_type_in_tag(event.kind, ALLOW_INTERACT_TAG);
    match decide(host, player, at, Gesture::Interact { tagged }) {
        Some(decision) if decision.is_denied() => Some(InteractionResult::Fail),
        _ => None,
    }
}

/// Le hook `entity_interact_specific` : cliquer une entité en un point
/// précis, dans une colonie où le joueur n'a pas `RIGHTCLICK_ENTITY`,
/// annule le clic — sans la porte du tag (`:491-507`).
pub fn entity_interact_specific(
    host: &mut dyn ServerHost,
    event: &EntityInteractSpecificEvent<'_>,
) -> Flow {
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    let Some(at) = target_at(host, event.entity) else {
        return Flow::Continue;
    };
    verdict(decide(host, player, at, Gesture::Specific))
}

/// Le hook `attack_entity` : frapper dans une colonie ce que le rang ne
/// permet pas (un citoyen sans `ATTACK_CITIZEN`, une autre bête sans
/// `ATTACK_ENTITY`) annule le coup ; un monstre est toujours frappable
/// (`:598`).
pub fn attack_entity(host: &mut dyn ServerHost, event: &AttackEntityEvent<'_>) -> Flow {
    // L'attaquant est « celui qui agit » (`hooks/attack_entity.rs:14`).
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    let at = [
        event.pos[0].floor() as i32,
        event.pos[1].floor() as i32,
        event.pos[2].floor() as i32,
    ];
    let prey = prey_of(host, event);
    verdict(decide(host, player, at, Gesture::Attack(prey)))
}

/// La position de bloc de l'entité `id`, relue par le host : c'est
/// `event.getPos()` du Java (`:443`, `:498`). `None` quand l'entité est
/// illisible — pas de fait à juger, le geste passe.
fn target_at(host: &dyn ServerHost, entity: i32) -> Option<[i32; 3]> {
    let target = host.entity(entity as u32)?;
    target.block_position(host)
}

/// Ce que l'attaquant frappe, dans les formes de `:596-631` : un citoyen
/// se reconnaît à son kind, un monstre à la catégorie de son type — le
/// même partage que [`entity_victim_of`]. Le garde n'est pas lisible
/// (voir le module), donc `guard: false`.
fn prey_of(host: &dyn ServerHost, event: &AttackEntityEvent<'_>) -> Prey {
    if event.kind == crate::citizen::KIND {
        return Prey::Citizen { guard: false };
    }
    let category = host
        .entity(event.entity as u32)
        .and_then(|target| target.classification(host));
    match entity_victim_of(event.kind, category) {
        Victim::Monster => Prey::Monster,
        _ => Prey::Other,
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
        // `:429-447` : `touch_entity(free: false, tagged)`.
        Gesture::Interact { tagged } => rules.touch_entity(&attempt, false, tagged),
        // `:491-507` : même règle, `tagged` n'y est jamais testé.
        Gesture::Specific => rules.touch_entity(&attempt, false, false),
        // `:596-631` : dans l'ordre du Java (déjà celui de `attack`).
        Gesture::Attack(prey) => rules.attack(&attempt, prey),
    })
}

/// Les cinq faits d'`Attempt` que le host sait répondre.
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

/// `Flow::Cancel` seulement sur un refus nommé ; tout le reste laisse le geste au
/// jeu, y compris une position hors de toute colonie.
fn verdict(decision: Option<Decision>) -> Flow {
    match decision {
        Some(decision) if decision.is_denied() => Flow::Cancel,
        _ => Flow::Continue,
    }
}
