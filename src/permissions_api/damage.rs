//! Le câblage des trois derniers refus de `ColonyPermissionEventHandler` : **une
//! flèche tirée** (`ArrowLooseEvent`), **un citoyen qui blesse un joueur**
//! (`LivingHurtEvent`, le hook `living_damage_pre`) et **une explosion amorcée**
//! (`ExplosionEvent.Start`, le hook `explosion_start`).
//!
//! Java : `:562-565` (la flèche), `:576-586` (le coup du citoyen) et `:321-329`
//! (l'explosion). Les trois règles sont déjà portées et testées dans [`super::policy`]
//! (`shoot_arrow`, `citizen_hurts_player`) et [`super::explosions::stops_explosion`] ;
//! ce module ne fait que leur apporter les faits que chaque hôte sait répondre — et
//! le trio habituel de [`super::gestures`] (`decide` / `attempt_of` / `verdict`) pour
//! le premier. Même patron que `clicks`, `items` et `entities`.
//!
//! # Les trois hôtes ne se valent pas
//!
//! `arrow_loose` et `explosion_start` reçoivent un `&mut dyn ServerHost` : le joueur
//! qui agit, son niveau, les colonies lues à leur mairie — tout ce que les autres
//! modules lisent. `living_damage_pre` reçoit un `&mut dyn LevelRandomHost`
//! (`world/types.rs:1430` dans le SDK) : un hôte de **niveau**, pas de serveur. Il ne
//! sait ni lister les joueurs, ni lire une entité par son id, ni nommer une dimension,
//! ni obtenir le block entity d'une position (`LevelHost::block_entity_data` demande
//! un `BlockEntityRef` que le mod ne peut pas construire). Ce qu'il sait lire : les
//! blocs du niveau, son hasard, et ses `attachments()` — dont l'index des colonies
//! (`wiring::colony_claims`, qui ne donne que les mairies, pas leurs records) et les
//! attachements d'entité. C'est ce que le troisième hook utilise, et rien de plus.
//!
//! # La flèche se juge à la position du tireur
//!
//! Java passe `event.getEntity().blockPosition()` (`:564`). L'événement du SDK ne
//! porte ni joueur ni position : le joueur qui agit se lit par
//! `host.players().acting_player()` — le « joueur dont l'action est entendue », comme
//! pour `attack_entity` — et sa position par `entity().block_position(host)`. Sans
//! joueur qui agit ou sans position lisible, il n'y a pas de fait à juger et la
//! flèche part, comme une position hors de toute colonie.
//!
//! # L'explosion amorcée : le piège du réglage par défaut
//!
//! [`super::explosions::stops_explosion`] est la condition du Java (`:321-329`) :
//! protection active, réglage exactement `DAMAGE_NOTHING`, origine dans la colonie.
//! [`explosion_start`] lit [`crate::server_config::current`] : sous le défaut
//! `DAMAGE_ENTITIES` (`ServerConfiguration.java:187`) il ne refuse jamais, et un
//! fichier qui dit `DAMAGE_NOTHING` le rend actif. [`explosion_start_with`]
//! existe pour que le test prouve les deux valeurs du réglage de bout en bout,
//! comme `detonate_with` le fait pour les listes.
//!
//! # Le citoyen qui blesse : une règle en attente de ses faits
//!
//! Java annule quand la victime est un joueur (`:578`), que la source est un citoyen
//! de **cette** colonie (`:579-580`), que la colonie est en raid (`:581`) et que le
//! rang de la victime n'est pas `Hostile` (`:581-582`). Sur le `LevelRandomHost`,
//! deux de ces faits se lisent : la victime est un joueur quand `event.kind` vaut
//! `minecraft:player` (`:578`), et l'attaquant est un citoyen de ce port quand il
//! porte l'attachement `CITIZEN` que `entity_join_level` lui pose à son arrivée
//! (`wire_tick::citizen::enrol`) — l'id de l'attaquant est `source.causing`.
//!
//! Les deux autres ne se lisent pas : le port ne relie pas une entité citoyenne à
//! sa colonie (aucun champ de colonie dans `Saved`, `wire_tick/citizen.rs:362`),
//! donc ni la colonie du citoyen, ni le rang de la victime dans cette colonie —
//! l'id de la victime (`event.entity`) ne se résout en aucun UUID sur ce hôte — ni
//! l'état de raid, qui vit dans `manager_03::raid::Manager::is_raided(now, events)`
//! et demande une horloge et un `Lifecycle` que le record `Colony` ne porte pas
//! (`Colony` n'a aucun `RaidManager`, `colony/colonie.rs:238`). Le hook passe donc
//! `rank: None` et `raided: false` à [`decide_citizen_hurt`] : la règle répond
//! toujours « laissé passer » et le dégât n'est jamais mis à zéro. **Le câblage est
//! honnête et inerte**, comme le piège de l'explosion ci-dessus — et `MANQUANT.md`
//! §10 le dit. La règle elle-même est testée pour les deux valeurs de `raided`
//! dans `policy.rs` et, ici, à l'appel de [`decide_citizen_hurt`] avec les faits
//! qu'un futur hôte saura fournir.
//!
//! # Ce que le module ne calcule pas
//!
//! - **Le réglage** : [`crate::server_config::current`], lu à chaque décision —
//!   les quatre valeurs du fichier du serveur (`ServerConfiguration.java:182-188`),
//!   à leurs défauts du Java quand aucun fichier n'a été lu.
//! - **L'abandon** : `false`, même raison (`MANQUANT.md` §2).
//! - **La guerre** : `pvp_mode` vaut `false` dans le défaut, donc `cancel` ne lit
//!   jamais `Attempt::war` ; le fait vaut `false`.

use mod_api::{
    ArrowLooseEvent, ExplosionStartEvent, Flow, Holder, LevelRandomHost, LevelRef,
    LivingDamagePreEvent, PlayerRef, ServerHost,
};

use crate::colony::permissions::Rank;

use super::explosions::{colonies_of, stops_explosion};
use super::policy::{Attempt, Config, Decision, Denial, Rules, citizen_hurts_player};

/// Le type d'une victime joueuse, tel que `living_damage_pre` le nomme dans
/// `event.kind` (`minecraft:player`, comme `explosions::entity_victim_of` le lit).
const PLAYER_KIND: &str = "minecraft:player";

/// Le hook `arrow_loose` : tirer une flèche dans une colonie où le joueur n'a pas
/// `SHOOT_ARROW` annule le tir (`:562-565`).
pub fn arrow_loose(host: &mut dyn ServerHost, _event: &mut ArrowLooseEvent<'_>) -> Flow {
    // L'événement ne porte aucun joueur : celui qui agit est celui que le SDK
    // installe pour les hooks d'action d'un joueur. Sans lui, pas de fait à juger.
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    // `:564` : `event.getEntity().blockPosition()` — la position du tireur.
    let Some(at) = player.entity().block_position(&*host) else {
        return Flow::Continue;
    };
    verdict(decide(host, player, at))
}

/// La décision pour un tir, ou `None` quand aucune colonie ne possède la position
/// du tireur — et dans ce cas Java ne refuse rien (`isCoordInColony` faux).
pub(super) fn decide(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    at: [i32; 3],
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
    let rules = Rules::new(colony, crate::server_config::current(), false);
    // `:562-565` : `checkEventCancelation(SHOOT_ARROW, …)`.
    Some(rules.shoot_arrow(&attempt))
}

/// Les cinq faits d'`Attempt` que le host sait répondre.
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

/// Le hook `explosion_start` sur le réglage du fichier du serveur
/// ([`crate::server_config::current`]) : sous le défaut `DAMAGE_ENTITIES` il ne
/// refuse jamais ; `DAMAGE_NOTHING` au fichier le rend actif (`:321-329`).
pub fn explosion_start(host: &mut dyn ServerHost, event: &mut ExplosionStartEvent<'_>) -> Flow {
    explosion_start_with(host, event, crate::server_config::current())
}

/// [`explosion_start`] sur un réglage donné, comme `detonate_with` le fait pour
/// les listes : l'origine est le centre de l'explosion ramené à son bloc
/// (`BlockPos.containing(event.getExplosion().getPosition())`, `:325`), et
/// l'appartenance se lit comme dans `explosions::detonate_with` — `owner_at` sur
/// les colonies lues à leur mairie, une colonie illisible étant sautée.
pub fn explosion_start_with(
    host: &mut dyn ServerHost,
    event: &mut ExplosionStartEvent<'_>,
    config: Config,
) -> Flow {
    let dimension = event.explosion.dimension;
    let Some(level) = level_of(host, dimension) else {
        return Flow::Continue;
    };
    let (colonies, _skipped) = colonies_of(host, level, dimension);
    let at = [
        event.explosion.center[0].floor() as i32,
        event.explosion.center[1].floor() as i32,
        event.explosion.center[2].floor() as i32,
    ];
    let origin_inside = colonies
        .iter()
        .any(|colony| colony.owner_at(dimension, at).is_some());
    // `:321-329` : les trois conjoints, dans `stops_explosion`.
    if stops_explosion(config.protection, config.explosions, origin_inside) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

/// Le niveau que `dimension` nomme, quand le serveur l'a ouvert : la même
/// recherche que `explosions::level_of`, sans le joueur qui agit, qu'une
/// explosion n'a pas non plus.
fn level_of(host: &dyn ServerHost, dimension: &str) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension_id() == dimension)
}

/// Le hook `living_damage_pre` : un citoyen qui blesse un joueur que sa colonie
/// raidée protège mettrait le dégât à zéro — le `setCanceled(true)` du Java
/// (`:578-585`) n'a pas de forme dans ce hook, dont le contrat est `listen` : on
/// change `new_damage`, et la santé prend ce qui reste. En l'état, les faits que
/// ce hôte ne sait pas lire (rang de la victime, état de raid) valent `None` et
/// `false`, donc rien n'est jamais mis à zéro : voir la doc du module.
pub fn living_damage_pre(level: &mut dyn LevelRandomHost, event: &mut LivingDamagePreEvent<'_>) {
    let denied = decide_citizen_hurt(
        event.kind == PLAYER_KIND,
        attacker_is_citizen(level, event.source.causing),
        None,
        false,
    );
    if denied.is_err() {
        event.container.set_new_damage(0.0);
    }
}

/// La règle du coup du citoyen (`:576-586`), sur les faits déjà lus : la victime
/// est un joueur, l'attaquant est un citoyen, et — quand ils sont lisibles — le
/// rang de la victime dans la colonie du citoyen et l'état de raid de cette
/// colonie. Un rang illisible (`None`) laisse passer : c'est le chemin du hook
/// en l'état, pas une permission accordée par la règle.
pub(super) fn decide_citizen_hurt(
    player_victim: bool,
    citizen_attacker: bool,
    rank: Option<Rank>,
    raided: bool,
) -> Result<(), Denial> {
    if !player_victim || !citizen_attacker {
        return Ok(());
    }
    let Some(rank) = rank else {
        return Ok(());
    };
    citizen_hurts_player(rank, raided)
}

/// L'attaquant `causing` est-il un citoyen de ce port ? Le seul signal lisible sur
/// un `LevelRandomHost` est l'attachement `CITIZEN` : `entity_join_level` le pose
/// (via `wire_tick::citizen::enrol`, qui inserte le défaut) sur chaque citoyen qui
/// entre dans le niveau, et `has` — le `hasData` de NeoForge — le lit sans rien
/// insérer. `0` est l'absence d'attaquant (`HurtSource::causing`), jamais un
/// citoyen. Un citoyen sans attachement (pas encore entré par ce hook du port)
/// est lu comme non-citoyen : le coup passe, comme hors colonie.
pub(super) fn attacker_is_citizen(level: &mut dyn LevelRandomHost, causing: i32) -> bool {
    let Ok(id) = u32::try_from(causing) else {
        return false;
    };
    if id == 0 {
        return false;
    }
    matches!(
        crate::wire_tick::citizen::CITIZEN.has(level.attachments(), Holder::Entity(id)),
        Ok(true)
    )
}

#[cfg(test)]
mod tests {
    use mod_api::prelude::*;
    use mod_api::{BlockInteraction, Compound, ExplosionStartEvent, Flow, Tag};

    use crate::colony::Colony;
    use crate::harness::FakeHost;
    use crate::manager::Manager;
    use crate::wire_founding::{KEY_STORE, OVERWORLD, TOWN_HALL_BLOCK};
    use crate::wiring::colony_claims;

    use super::super::explosions::Explosions;
    use super::super::policy::Config;
    use super::explosion_start_with;

    const OWNER: u128 = 1;
    const ID: i32 = 3;
    /// La mairie, et le claim de quatre chunks qu'elle pose.
    const MAIN: [i32; 3] = [100, 64, 100];
    /// Un bloc du claim de [`MAIN`] : le centre de l'explosion du fixture.
    const INSIDE: [i32; 3] = [101, 64, 100];

    /// Une colonie à [`MAIN`] sur le faux hôte, comme `damage_hook.rs` la
    /// monte : la mairie garde le manager, l'index du niveau garde l'entrée.
    fn found(host: &mut FakeHost) {
        let mut manager = Manager::new();
        let colony = Colony::new(ID, "Bridgewater", OVERWORLD, MAIN, OWNER);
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
        assert!(colony_claims::remember(host.attachments(), MAIN, ID));
    }

    /// Le hook `explosion_start` sur le réglage `config`, d'une explosion
    /// centrée sur le bloc [`INSIDE`]. `explosion_start` passe
    /// `server_config::current()` à `explosion_start_with`.
    fn start_inside(host: &mut FakeHost, config: Config) -> Flow {
        let explosion: mod_api::ExplosionStart<'static> =
            mod_api::__private::built::ExplosionStart {
                dimension: OVERWORLD,
                center: [f64::from(INSIDE[0]), f64::from(INSIDE[1]), f64::from(INSIDE[2])],
                radius: 4.0,
                fire: false,
                interaction: BlockInteraction::Destroy,
                damage_type: "minecraft:explosion",
                source: None,
                owner: None,
            }
            .into();
        let mut event = ExplosionStartEvent {
            explosion: &explosion,
            cancelled: false,
        };
        explosion_start_with(host, &mut event, config)
    }

    #[test]
    fn explosion_start_with_damage_nothing_refuses_inside_the_colony() {
        // `:321-329` : sous le défaut `DAMAGE_ENTITIES` le hook laisse
        // partir ; `DAMAGE_NOTHING` annule une explosion dont l'origine est
        // dans la colonie. Le réglage est nommé ici, sans basculer le global
        // `server_config::current()` que les tests parallèles lisent aussi —
        // `explosion_start` y passe `current()` en production.
        let mut host = FakeHost::new();
        found(&mut host);
        let nothing = Config {
            explosions: Explosions::DamageNothing,
            ..Config::default()
        };
        let started = start_inside(&mut host, Config::default());
        let stopped = start_inside(&mut host, nothing);
        assert_eq!(started, Flow::Continue, "the default setting lets it start");
        assert_eq!(
            stopped,
            Flow::Cancel,
            "DAMAGE_NOTHING stops an explosion starting inside"
        );
    }
}
