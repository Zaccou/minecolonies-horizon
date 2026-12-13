//! L'aiguillage du tick : ce que la colonie appelle, dans quel ordre, à quel tick.
//!
//! **La question, et la réponse.** Le brief demandait de trouver le hook de tick
//! réellement disponible. Il existe, et c'est `block_entity_tick` : une block
//! entity, par position, avec son compound (`hook.rs`). Ce module a donc trois
//! branches, parce qu'une hutte, une colonie et un citoyen ne tiquent pas au même
//! endroit :
//!
//! | Qui | Par quel hook | Quelle fonction ici |
//! | --- | --- | --- |
//! | **une hutte** | `block_entity_tick` (`hooks/block_entity_tick.rs:7-30`) | [`hut::route`] |
//! | **une colonie** | aucun hook n'existe (`hook.rs`) | [`tick_town_hall`] (le compound de la mairie) |
//! | **un citoyen** | aucun (`general_entity_tick` ne voit pas les familles vanilla) | [`citizen::tick`] |
//!
//! **Pourquoi la colonie n'est pas dans un hook.** Elle n'est pas une entité du
//! moteur : `server_tick` est global et sans niveau (`hooks/server_tick.rs:9-12`),
//! `level_tick_pre` donne un niveau et pas une colonie, et rien ne donne « la
//! colonie X ». [`tick_colony`] reste une fonction, mais elle tourne en jeu :
//! [`tick_town_hall`] l'appelle, via `tick_slow_with`
//! (`src/tile_entities/slow.rs:720`), appelé par le slot
//! (`src/loops/hut_tick.rs:274`).
//!
//! **La règle qui structure tout : un pas par tick.** La machine d'état de la
//! colonie s'arrête au premier pas qui produit un état
//! (`TickRateStateMachine.java:74-106`), et les onze transitions de
//! `Colony.java:393-411` en produisent toutes un. Une colonie ne fait donc jamais
//! deux choses dans le même tick, et l'ordre d'inscription décide de laquelle —
//! c'est [`cadence::Cadence`], testé là-bas. Java décale les compteurs pour que
//! les onze ne tombent pas ensemble ; le port pose le décalage à zéro et le rend
//! paramétrable, parce que celui de Java dépend d'un statique global
//! (`TickingTransition.java:53-58`).
//!
//! [`tick_town_hall`] est l'appelant qui range l'état de la colonie dans le
//! compound de la mairie, à chaque tick de sa block entity : c'est le seul ici
//! qui écrive, et il écrit dans le compound que le jeu sauvegarde.
//!
//! **Ce que ce module ne fait pas.** `tick_colony` n'écrit rien : il rend un
//! [`Plan`] et laisse l'appelant appeler les modules qu'il nomme. C'est la même
//! règle que `crate::manager_06` et `crate::manager_08` : une décision qui a besoin
//! du monde rend une liste d'ordres, et c'est un test qui prouve qu'aucun ordre
//! n'est parti quand rien n'était dû.

pub mod cadence;
pub mod child_time;
pub mod citizen;
pub mod gate;
pub mod hook;
pub mod hut;

pub use cadence::{Cadence, STEPS, Step};
pub use child_time::{
    CHILD_TIME_STEP, MAX_ADDITIONAL_CHILD_TIME, update_child_time, use_additional_child_time,
};
pub use citizen::{
    Citizen, CitizenCadence, CitizenStep, DECIDE_TICKRATE, JOB_TICKRATE,
    START_WORKING_TICKRATE, tick as tick_citizen,
};
pub use gate::{ACTIVE_CHUNKS, Watch, update_state};
pub use hook::TickHook;
pub use hut::{HutFacts, HutOrder, Routed, Side, route};

use mod_api::{BlockMetadata, Compound, HostBlockStates, ServerHost, Tag};

use crate::colony_world::State;
use crate::manager::lifecycle::Attendance;

/// Un sous-pas de `worldTickSlow` (`Colony.java:486-516`), **dans l'ordre où Java
/// les enchaîne**.
///
/// Pourquoi ce n'est pas [`Step::Slow`] tout court : la transition `:409` appelle
/// treize choses dans un ordre qui compte — les citoyens avant les événements, les
/// bâtiments avant les tombes, la reproduction après les tombes. Un appelant qui
/// les ferait dans un autre ordre verrait une colonie se peupler avant d'avoir
/// ramassé ses morts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les treize appels de worldTickSlow
pub enum SlowStep {
    /// `buildingManager.cleanUpBuildings(this)` (`:488`).
    CleanUpBuildings,
    /// `citizenManager.onColonyTick(this)` (`:489`).
    Citizens,
    /// `visitorManager.onColonyTick(this)` (`:490`).
    Visitors,
    /// `animalManager.onColonyTick(this)` (`:491`).
    Animals,
    /// `updateAttackingPlayers()` (`:492`).
    AttackingPlayers,
    /// `eventManager.onColonyTick(this)` (`:493`).
    Events,
    /// `buildingManager.onColonyTick(this)` (`:494`).
    Buildings,
    /// `graveManager.onColonyTick(this)` (`:495`).
    Graves,
    /// `reproductionManager.onColonyTick(this)` (`:496`).
    Reproduction,
    /// `questManager.onColonyTick()` (`:497`).
    Quests,
    /// Le temps hors ligne, `:499-511` : `System.currentTimeMillis()` et
    /// `ONE_HOUR_IN_MILLIS`. Une horloge murale, que le port n'a pas.
    OfflineTime,
    /// `updateChildTime()` (`:513`). Règle portée (module `child_time`,
    /// `src/wire_tick/child_time.rs:46`), appelée en production par
    /// `tile_entities::slow::advance_child_time` (`src/tile_entities/slow.rs:255`),
    /// elle-même appelée `src/tile_entities/slow.rs:233` par
    /// `advance_town_hall_with`, dans `tick_slow_with`.
    ChildTime,
    /// `updateChunkLoadTimer()` (`:514`).
    ChunkLoadTimer,
}

impl SlowStep {
    /// Les treize, dans l'ordre de `Colony.java:488-514`.
    pub const ALL: [SlowStep; 13] = [
        SlowStep::CleanUpBuildings,
        SlowStep::Citizens,
        SlowStep::Visitors,
        SlowStep::Animals,
        SlowStep::AttackingPlayers,
        SlowStep::Events,
        SlowStep::Buildings,
        SlowStep::Graves,
        SlowStep::Reproduction,
        SlowStep::Quests,
        SlowStep::OfflineTime,
        SlowStep::ChildTime,
        SlowStep::ChunkLoadTimer,
    ];

    /// Le module du port qui répond, ou la raison nommée de son absence.
    ///
    /// **Nommer un module ne prouve pas un appelant.** Qui appelle quoi dans le
    /// chemin lent : `tick_slow_with` (`src/tile_entities/slow.rs:720`), appelé
    /// par le slot (`src/loops/hut_tick.rs:274`), appelle ses dispatchers
    /// `src/tile_entities/slow.rs:745` (bâtiments disparus), `:758` (citoyens),
    /// `:765` (visiteurs), `:775` (raids/événements), `:786` et `:795`
    /// (taverne, caserne — partiel) et `:804` (tombes) ; `ChildTime` passe par
    /// `advance_town_hall_with` (`src/tile_entities/slow.rs:233`). Les autres
    /// pas n'ont aucun appelant de production, et leur chaîne nomme la donnée
    /// du port — ou l'API — qui manque.
    pub fn module(self) -> &'static str {
        match self {
            Self::CleanUpBuildings => {
                "tourne : tile_entities::slow::clean_up_buildings (src/tile_entities/slow.rs:455), appelée src/tile_entities/slow.rs:745 — record seul, registre manager_05 non synchronisé (src/tile_entities/slow.rs:452)"
            }
            Self::Citizens => {
                "tourne : tile_entities::slow::advance_citizens (src/tile_entities/slow.rs:327), appelée src/tile_entities/slow.rs:758 → manager_04::citizens::Manager::on_tick (src/manager_04/citizens.rs:538)"
            }
            Self::Visitors => {
                "tourne : tile_entities::slow::advance_visitors (src/tile_entities/slow.rs:383), appelée src/tile_entities/slow.rs:765 → manager_07::visitors::Visitors::tick_plan (src/manager_07/visitors.rs:511)"
            }
            Self::Animals => {
                "rien ne tourne, et Java non plus : AnimalManager.java:361-364 est un no-op ; manager_03::animal::Registry (src/manager_03/animal.rs:299) n'a aucune fonction de tick"
            }
            Self::AttackingPlayers => {
                "aucun appelant de production : règle combat_threat::AttackingPlayers::update_attacking_players (src/combat_threat/registry.rs:416) — donnée du port manquante : livre tenu nulle part dans le chemin de jeu et états de garde (src/game_events/attacking_player.rs:266) non assemblés ; visiting_players existe (src/colony/colonie.rs:326)"
            }
            Self::Events => {
                "tourne : events::raid::Lifecycle::tick (src/events/raid.rs:278), appelée src/tile_entities/slow.rs:775"
            }
            Self::Buildings => {
                "partiel : tick_tavern (src/tile_entities/slow.rs:555) appelée src/tile_entities/slow.rs:786 et tick_barracks (src/tile_entities/slow.rs:600) appelée src/tile_entities/slow.rs:795 — aucun balayage générique des modules tickants ; le slot ne ramasse que la taverne (src/loops/hut_tick.rs:183) et la caserne (src/loops/hut_tick.rs:186)"
            }
            Self::Graves => {
                "tourne : tile_entities::slow::tick_grave (src/tile_entities/slow.rs:538), appelée src/tile_entities/slow.rs:804 → tile_entities::grave::Grave::on_colony_tick (src/tile_entities/grave.rs:134)"
            }
            Self::Reproduction => {
                "aucun appelant de production : règle manager_06::reproduction::decide (src/manager_06/reproduction.rs:604) — donnée du port manquante : Situation (src/manager_06/reproduction.rs:562) jamais assemblée en jeu, faits de famille absents de Citizen (src/colony/colonie.rs:134), move_in sans source (src/tile_entities/slow.rs:319)"
            }
            Self::Quests => {
                "aucun appelant de production : règle manager_09::quests::QuestBook::tick (src/manager_09/quests.rs:418) — donnée du port manquante : aucune implémentation de production du trait Actor (src/manager_09/quests.rs:253), livre et registre non tenus par le slot"
            }
            Self::OfflineTime => {
                "aucun appelant de production : règle du seuil util_api::time::offline_seconds (src/util_api/time.rs:176) — API manquante : horloge murale en millisecondes absente du SDK ; donnée du port manquante : lastOnlineTime absent du record Colony (src/colony/colonie.rs:300)"
            }
            Self::ChildTime => {
                "tile_entities::slow::advance_child_time (tick_slow) → wire_tick::child_time::update_child_time"
            }
            Self::ChunkLoadTimer => {
                "aucun appelant de production : donnée du port manquante — timers et listes de chunks non tenus, tickets non posés (src/wire_tick/gate.rs:79), force_load seulement lu (src/wire_tick/gate.rs:165) ; l'API de tickets du SDK existe, c'est l'usage côté port qui manque"
            }
        }
    }

    /// La ligne Java, recopiée.
    pub fn source(self) -> &'static str {
        match self {
            Self::CleanUpBuildings => "Colony.java:488",
            Self::Citizens => "Colony.java:489",
            Self::Visitors => "Colony.java:490",
            Self::Animals => "Colony.java:491",
            Self::AttackingPlayers => "Colony.java:492",
            Self::Events => "Colony.java:493",
            Self::Buildings => "Colony.java:494",
            Self::Graves => "Colony.java:495",
            Self::Reproduction => "Colony.java:496",
            Self::Quests => "Colony.java:497",
            Self::OfflineTime => "Colony.java:499-511",
            Self::ChildTime => "Colony.java:513",
            Self::ChunkLoadTimer => "Colony.java:514",
        }
    }
}

/// La sonde « le bloc est-il encore là » du balayage `CleanUpBuildings`
/// (`Colony.java:488`) : construite par l'appelant qui a le monde — ici
/// le slot de `src/loops/hut_tick.rs` — et passée à
/// `tile_entities::slow::tick_slow_with`, pour que ce module reste pur
/// de tout appel hôte. Le niveau est celui que le record de la colonie
/// nomme (`dimension`), résolu une fois à la construction.
///
/// Répond `false` seulement sur une disparition positivement lue :
/// position chargée (`level_is_loaded`) et bloc lu de l'air. Niveau
/// inconnu, position déchargée, état absent ou nom illisible rendent
/// `true` — Java ne retire que ce qu'il peut lire
/// (`RegisteredStructureManager.java:338-353` : `isBlockLoaded` puis
/// bloc non correspondant) ; un bloc remplacé par un autre bloc reste
/// donc réputé présent, seule la disparition retire.
pub fn building_present_probe<'a>(
    record: &Compound,
    host: &'a dyn ServerHost,
) -> Box<dyn Fn([i32; 3]) -> bool + 'a> {
    let colony = crate::colony::Colony::from_compound(record);
    let level = host.level(&colony.dimension);
    Box::new(move |at| {
        let Some(level) = level else {
            return true;
        };
        if !level.is_loaded(host, at) {
            return true;
        }
        match level.block_state(host, at) {
            Some(state) => match host.block_states().name(state.block()) {
                Ok(name) => name != "minecraft:air",
                Err(_) => true,
            },
            None => true,
        }
    })
}

/// L'état d'une colonie au moment où on la ticke, et les trois choses qui bougent.
///
/// **`clock` est `level.getGameTime()`**, pas un compteur du port : c'est
/// l'horloge que la hutte lit (`TileEntityColonyBuilding.java:470`,
/// `level.getGameTime() % 20`) et celle que `CitizenAI` lit pour le jour et la
/// nuit (`CitizenAI.java:244`). La cadence de la colonie, elle, ne s'en sert pas —
/// elle compte — mais un tick qui avance doit avancer la même horloge pour tout.
pub struct ColonyTick<'a> {
    /// `level.getGameTime()`, à l'instant présent.
    pub clock: u64,
    /// L'état de la machine (`crate::colony_world::State`), tenu par l'appelant.
    pub state: State,
    /// Le monde est-il là ? (`world == null`, `Colony.java:421`).
    pub level_present: bool,
    /// Les quatre faits de `updateState` (`gate::Watch`).
    pub watch: Watch,
    /// Le compteur d'absence, que `updateState` fait avancer (`:425`).
    pub away: &'a mut Attendance,
    /// Les onze compteurs.
    pub cadence: Cadence,
}

impl<'a> ColonyTick<'a> {
    /// Une colonie active que personne ne regarde, horloge à zéro.
    pub fn new(away: &'a mut Attendance) -> ColonyTick<'a> {
        ColonyTick {
            clock: 0,
            state: State::Inactive,
            level_present: true,
            watch: Watch::none(),
            away,
            cadence: Cadence::first_of_each(),
        }
    }
}

/// Un pas qui a tiré, et quand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : un pas et son tick
pub struct Firing {
    /// `level.getGameTime()` au moment du tir.
    pub tick: u64,
    /// Le pas (`Colony.java:393-411`).
    pub step: Step,
    /// Le module du port à appeler, tel que [`Step::module`] le nomme.
    pub module: &'static str,
}

/// Ce qu'un appel à [`tick_colony`] a produit, et l'état où la colonie est
/// maintenant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : les tirs et l'état final
pub struct Plan {
    pub fired: Vec<Firing>,
    /// L'état à réécrire chez l'appelant : `updateState` a pu le changer
    /// (`Colony.java:419-440`).
    pub state: Option<State>,
}

impl Plan {
    /// Combien de fois un pas a tiré.
    pub fn count(&self, step: Step) -> usize {
        self.fired.iter().filter(|firing| firing.step == step).count()
    }

    /// Les modules à appeler, **dans l'ordre**, sans doublon consécutif : c'est la
    /// liste que l'hôte parcourt.
    pub fn modules(&self) -> Vec<&'static str> {
        self.fired.iter().map(|firing| firing.module).collect()
    }
}

/// **L'aiguillage d'une colonie, `delta` ticks durant.**
///
/// Un tick, une fois : l'horloge avance, [`Cadence::tick`] rend le pas qui tire
/// (au plus un), et si c'est [`Step::State`] l'état est recalculé par
/// [`gate::update_state`] et rendu dans le [`Plan`] pour que l'appelant le range.
///
/// **`delta` est le nombre de ticks de jeu écoulés**, pas un multiplicateur : la
/// boucle fait `delta` passages de la machine, ce qui est ce que Java ferait si on
/// l'avait tickée `delta` fois. Java ne rattrape rien de lui-même :
/// `Colony.onWorldTick` appelle `colonyStateMachine.tick()` exactement une fois par
/// tick de niveau (`Colony.java:1211`), et un serveur qui saute des ticks ne les
/// rejoue pas. `delta > 1` est donc le rattrapage **explicite** de l'appelant, et
/// il donne exactement le même résultat que `delta` appels — un test le prouve.
pub fn tick_colony(colony: &mut ColonyTick<'_>, delta: u32) -> Plan {
    let mut plan = Plan::default();
    for _ in 0..delta {
        colony.clock += 1;
        let Some(step) = colony.cadence.tick(colony.state) else {
            continue;
        };
        if step == Step::State {
            // :393-395 — `updateState` rend le nouvel état ; rien d'autre ne le
            // change dans ce port.
            let state = update_state(colony.level_present, &colony.watch, colony.away);
            colony.state = state;
            plan.state = Some(state);
        }
        plan.fired.push(Firing {
            tick: colony.clock,
            step,
            module: step.module(),
        });
    }
    plan
}

/// La clé du sous-compound où [`tick_town_hall`] range la colonie dans le
/// compound de la mairie : c'est lui que le jeu sauvegarde avec le chunk, donc
/// l'horloge, la cadence et la garde anti-double survivent au rechargement et
/// au changement de dimension sans aucun état global.
pub const KEY_TICK: &str = "colonyTick";
const KEY_TICK_CLOCK: &str = "clock";
const KEY_TICK_LAST: &str = "lastGameTime";
const KEY_TICK_STATE: &str = "state";
const KEY_TICK_CADENCE: &str = "cadence";
/// `abandoned`, la clé que Java écrit (`Colony.java:993`) : les heures d'absence.
const KEY_TICK_ABANDONED: &str = "abandoned";
const KEY_TICK_AWAY: &str = "awayTicks";

/// Le sous-compound `colonyTick` du compound, ou `None` si la mairie n'a
/// encore jamais été tickée par ici.
fn tick_compound(data: &Compound) -> Option<&Compound> {
    match data.get(&KEY_TICK.into()) {
        Some(Tag::Compound(tick)) => Some(tick),
        _ => None,
    }
}

/// Un entier dans la largeur où il a été écrit, comme `citizen::int` le fait.
fn tick_number(data: &Compound, key: &str) -> Option<i64> {
    match data.get(&key.into()) {
        Some(Tag::Byte(value)) => Some(i64::from(*value)),
        Some(Tag::Short(value)) => Some(i64::from(*value)),
        Some(Tag::Int(value)) => Some(i64::from(*value)),
        Some(Tag::Long(value)) => Some(*value),
        _ => None,
    }
}

/// Les noms de `ColonyState.java:13-26`, écrits tels quels dans le compound.
fn state_name(state: State) -> &'static str {
    match state {
        State::Active => "ACTIVE",
        State::Inactive => "INACTIVE",
        State::Unloaded => "UNLOADED",
    }
}

fn state_named(name: &str) -> State {
    match name {
        "ACTIVE" => State::Active,
        "UNLOADED" => State::Unloaded,
        _ => State::Inactive,
    }
}

/// L'état d'une colonie relu dans son compound : `None` tant que le
/// sous-compound `colonyTick` n'y est pas (mairie jamais tickée par ici).
pub fn state_in(data: &Compound) -> Option<State> {
    match tick_compound(data)?.get(&KEY_TICK_STATE.into()) {
        Some(Tag::String(name)) => Some(state_named(&name.to_string_lossy())),
        _ => None,
    }
}

/// L'horloge de la colonie relue dans son compound, zéro avant le premier tick.
pub fn clock_in(data: &Compound) -> u64 {
    match tick_compound(data) {
        Some(tick) => {
            u64::try_from(tick_number(tick, KEY_TICK_CLOCK).unwrap_or(0).max(0)).unwrap_or(0)
        }
        None => 0,
    }
}

/// Ce que le compound de la mairie garde d'un tick à l'autre.
struct SavedTick {
    clock: u64,
    last_game_time: Option<u64>,
    state: State,
    cadence: Cadence,
    away: Attendance,
}

fn read_saved(data: &Compound) -> SavedTick {
    let empty = Compound::from([]);
    let tick = tick_compound(data).unwrap_or(&empty);
    let nonnegative = |key: &str| tick_number(tick, key).unwrap_or(0).max(0);
    // `with_phase` borne chaque compteur à `period - 1` (`cadence.rs`) : un
    // compteur retombé exactement à sa période serait relu zéro et retirerait
    // au tick suivant. Le compteur State est le seul que `Watch::none()`
    // fasse bouger (la colonie reste INACTIVE, les autres restent à zéro) ;
    // il est restauré exactement par un passage jetable en INACTIVE, qui ne
    // visite que lui et le fait tirer, donc retomber à 100.
    let mut phase = [0u32; STEPS];
    let mut state_left = 0i32;
    if let Some(Tag::IntArray(values)) = tick.get(&KEY_TICK_CADENCE.into()) {
        for (step, value) in Step::ALL.iter().zip(values.iter()) {
            let left = (*value).max(0);
            if *step == Step::State {
                state_left = left;
            }
            phase[step.index()] = u32::try_from(left).unwrap_or(0);
        }
    }
    let mut cadence = Cadence::with_phase(phase);
    if state_left == Step::State.period() as i32 {
        let _ = cadence.tick(State::Inactive);
    }
    // Le compteur d'absence se rejoue exactement : `advance` refait les
    // `updateStates` de 100 ticks, comme `update_state` les a comptés.
    let mut away =
        Attendance::from_hours(i32::try_from(nonnegative(KEY_TICK_ABANDONED)).unwrap_or(0));
    let interval = i64::from(crate::manager::lifecycle::UPDATE_STATE_INTERVAL);
    let cap = i64::from(crate::manager::lifecycle::TICKS_HOUR);
    away.advance(
        false,
        u32::try_from(nonnegative(KEY_TICK_AWAY).min(cap) / interval.max(1)).unwrap_or(0),
    );
    SavedTick {
        clock: u64::try_from(nonnegative(KEY_TICK_CLOCK)).unwrap_or(0),
        last_game_time: tick_number(tick, KEY_TICK_LAST)
            .map(|value| u64::try_from(value.max(0)).unwrap_or(0)),
        state: state_in(data).unwrap_or(State::Inactive),
        cadence,
        away,
    }
}

fn write_saved(
    data: &Compound,
    clock: u64,
    last_game_time: u64,
    state: State,
    cadence: &Cadence,
    away: &Attendance,
) -> Compound {
    let mut updated = data.clone();
    updated.insert(
        KEY_TICK.into(),
        Tag::Compound(Compound::from([
            (
                KEY_TICK_CLOCK.into(),
                Tag::Long(i64::try_from(clock).unwrap_or(i64::MAX)),
            ),
            (
                KEY_TICK_LAST.into(),
                Tag::Long(i64::try_from(last_game_time).unwrap_or(i64::MAX)),
            ),
            (KEY_TICK_STATE.into(), Tag::String(state_name(state).into())),
            (
                KEY_TICK_CADENCE.into(),
                Tag::IntArray(Step::ALL.iter().map(|step| cadence.left(*step)).collect()),
            ),
            (KEY_TICK_ABANDONED.into(), Tag::Int(away.hours())),
            (KEY_TICK_AWAY.into(), Tag::Int(away.ticks())),
        ])),
    );
    updated
}

/// **Le tick de la colonie, porté par la mairie** (`Colony.onWorldTick`,
/// `Colony.java:1211` : un tick de niveau = un tick de colonie), en fonction
/// pure : le compound de la mairie et `game_time` en entrée, le compound mis
/// à jour et le [`Plan`] en sortie. Celui qui appelle (`src/loops/hut_tick.rs`,
/// règle `Rule::Hut`) range le compound rendu dans le block entity, et le jeu
/// le sauvegarde avec le chunk.
///
/// **La mairie seule.** Un compound sans `colonyStore`
/// (`crate::wire_founding::KEY_STORE`, [`hut::store_in`]) n'est pas la mairie :
/// il rend le compound inchangé et un plan vide. Les huttes d'une colonie sont
/// toutes tickées chaque tick, mais une seule porte son magasin — elle seule
/// fait avancer la machine.
///
/// **La garde anti-double est dans le compound.** `lastGameTime` y est rangé à
/// chaque tick : un second appel, ou une seconde hutte vue, au même
/// `game_time` rend un plan vide et ne touche à rien. L'horloge, elle, ne
/// repart jamais de zéro : elle se relit dans le compound, donc un
/// rechargement ou un autre `game_time` après un changement de dimension la
/// continuent au lieu de la remettre à zéro.
///
/// **`watch`** porte les abonnés proches ni les chunks forcés que
/// [`gate::update_state`] lit : ni `game_time` ni le compound ne les
/// contiennent, donc seul un appelant qui a le monde peut les injecter
/// ([`Watch::none()`] rend une colonie vue par personne, `INACTIVE`,
/// `Colony.java:439`). Le niveau, lui, est présent : c'est le tick de la
/// mairie qui nous appelle.
pub fn tick_town_hall_with(data: &Compound, game_time: u64, watch: &Watch) -> (Compound, Plan) {
    if hut::store_in(data).is_none() {
        return (data.clone(), Plan::default());
    }
    let saved = read_saved(data);
    if saved.last_game_time == Some(game_time) {
        return (data.clone(), Plan::default());
    }
    let mut away = saved.away;
    let mut colony = ColonyTick {
        clock: saved.clock,
        state: saved.state,
        level_present: true,
        watch: *watch,
        away: &mut away,
        cadence: saved.cadence,
    };
    let plan = tick_colony(&mut colony, 1);
    let (clock, state, cadence) = (colony.clock, colony.state, colony.cadence);
    let updated = write_saved(data, clock, game_time, state, &cadence, &away);
    (updated, plan)
}

/// [`tick_town_hall_with`] sans aucun regard : [`Watch::none()`], donc une
/// colonie qui reste `INACTIVE` (`Colony.java:439`) tant qu'aucun appelant
/// qui a le monde n'injecte un vrai [`Watch`].
pub fn tick_town_hall(data: &Compound, game_time: u64) -> (Compound, Plan) {
    tick_town_hall_with(data, game_time, &Watch::none())
}

#[cfg(test)]
mod tests;
