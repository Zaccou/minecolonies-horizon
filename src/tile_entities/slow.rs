//! Le tick lent de 500 : la porte qui appelle les `onColonyTick` concernés.
//!
//! Référence Java : `Colony.worldTickSlow` (`Colony.java:485-516`), « Called
//! every 500 ticks, for slower updates », inscrite au pas [`Step::Slow`] de la
//! machine de la colonie (`Colony.java:409`, période `MAX_TICKRATE`,
//! `TickRateConstants.java:11`). Ce pas appelle notamment les bâtiments
//! (`buildingManager.onColonyTick`, `:494` — caserne et taverne) puis les
//! tombes (`graveManager.onColonyTick`, `:495`), et `GraveManager` passe
//! `MAX_TICKRATE` comme délai à chaque tombe (`GraveManager.java:127`).
//!
//! **La porte est une tranche de `game_time`, pas un compteur.** Le nombre de
//! tranches dues est `game_time / 500` moins la dernière tranche déjà tirée :
//! 499 ticks → 0 appel, 500 → 1, 1 000 → 2, et un saut direct de 0 à 1 000 en
//! rend 2 (rattrapage explicite de l'appelant, comme `wire_tick::tick_colony`
//! pour son `delta`). La dernière tranche tirée se range dans le compound
//! ([`SlowGate::merge`], sous-clé `slowTick`, même motif que le `colonyTick`
//! de la mairie posé par T-0117), donc un rechargement au milieu d'une tranche
//! ne déplace pas l'échéance alors qu'un compteur en mémoire la repartirait à
//! zéro.
//!
//! **La porte réutilise celle de T-0117.** [`advance_town_hall`] passe par
//! `wire_tick::tick_town_hall` (compound de la mairie seule, garde
//! anti-double sur `lastGameTime`) puis avance notre tranche dans le compound
//! rendu. Le `Plan` de T-0117 n'est pas le déclencheur : sa cadence compte des
//! pas en compétition (`cadence.rs`, un pas par tick) et ne tire pas
//! `Step::Slow` exactement à 500 ; la tranche de `game_time` ci-dessus est la
//! règle que le ticket fixe, et sa période est celle de `Step::Slow` — un test
//! soude les deux nombres.
//!
//! **Six dispatchers, aucune règle nouvelle.** `advance_citizens` appelle
//! `Manager::on_tick` (`CitizenManager.onColonyTick`, `Colony.java:489`)
//! une fois par tranche due sur le gestionnaire passé en mémoire — il n'a
//! aucun compound en Java, donc pas de relecture : il rentre en paramètre
//! et ressort dans [`SlowWritten::citizen_manager`], et le slot le garde
//! d'un passage à l'autre ; `Lifecycle::tick`
//! (`EventManager.onColonyTick`, `Colony.java:493`) une fois par tranche due
//! sur l'état des raids passé en mémoire ; `advance_visitors` appelle
//! `Visitors::tick_plan` (`VisitorManager.onColonyTick`, `Colony.java:490`)
//! une fois par tranche due sur l'état relu du record de colonie, et réécrit
//! `visitManager` dedans ; [`tick_grave`] appelle
//! `Grave::on_colony_tick(500.0)` une fois par tranche due (troncature de Java
//! comprise, dans `grave.rs`) ; [`tick_tavern`] appelle `Tavern::tick` une
//! fois par tranche (le compte à rebours d'arrivée perd 500 à chaque appel) ;
//! [`tick_barracks`] appelle `spies::State::tick` une fois par tranche (la
//! caserne paie ses espions depuis le rack). Les règles de `tavern.rs` et
//! `spies.rs` ne changent pas : elles sont seulement appelées, ce qu'elles
//! n'étaient pas avant ce fichier (zéro appelant pour les trois premiers,
//! et `Lifecycle::tick` n'avait aucun appelant de production).
//!
//! **Le slot appelle [`tick_slow`].** Le slot de boucle
//! (`src/loops/hut_tick.rs`) ramasse les compounds de la mairie, des tombes,
//! de la taverne et de la caserne dans le monde, les lui remet avec les états de caserne,
//! de raids et du gestionnaire de citoyens qu'il porte, et recopie les compounds rendus dans les block
//! entities.
//! `advance_town_hall` y garde sa garde anti-double : une hutte visitée
//! après la mairie dans le même tick retrouve une tranche à zéro et ne
//! rejoue aucun dispatcher.

use mod_api::{Compound, Tag};

use super::grave::{Grave, Tick as GraveTick};
use super::nbt;
use crate::colony::{Building, Colony};
use crate::colony::colonie::KEY_CHILD_TIME;
use crate::events::raid::{Lifecycle, RaidStep};
use crate::events::trace::Trace;
use crate::manager_04::citizens::{Effect as CitizenEffect, Manager as CitizenManager, Phase};
use crate::manager_07::visitors::{TickPlan, Visitors};
use crate::ui_window_08::spies::{State as BarracksState, Transition as BarracksTransition};
use crate::visitors::tavern::{Refusal as TavernRefusal, Step as TavernStep, Tavern, reschedule};
use crate::wire_tick::child_time::update_child_time;
use crate::wire_tick::hut::store_in;
use crate::wire_tick::{Watch, tick_town_hall_with};

/// La période du tick lent, en ticks de jeu : `MAX_TICKRATE`
/// (`TickRateConstants.java:11`), déjà porté sous le nom `COLONY_TICK` par
/// `crate::manager_06` et lu par `wire_tick::Step::Slow` (T-0117).
pub const SLOW_PERIOD: u64 = crate::manager_06::COLONY_TICK as u64;

/// La sous-clé du compound où la porte range sa dernière tranche tirée.
/// C'est une clé du port, pas de Java : `worldTickSlow` ne sauvegarde rien,
/// c'est le compound de la mairie (T-0117) qui porte l'état entre deux
/// passages de la boucle.
pub const KEY_SLOW: &str = "slowTick";
const KEY_FIRED: &str = "firedTranche";
const KEY_LAST: &str = "lastGameTime";

/// La tranche de `game_time` : les tranches sont les multiples de
/// [`SLOW_PERIOD`], la tranche 0 couvre `[0, 500)`, la 1 `[500, 1000)`.
pub fn tranche(game_time: u64) -> u64 {
    game_time / SLOW_PERIOD
}

/// L'état de la porte : jusqu'où elle a déjà tiré, et le dernier `game_time`
/// vu (pour reconnaître un retour en arrière, changement de dimension).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustif : les deux nombres que le compound garde
pub struct SlowGate {
    fired: u64,
    last_game_time: u64,
}

impl SlowGate {
    /// Une porte neuve au temps zéro : rien n'a encore tiré, première
    /// échéance à `game_time == 500`.
    pub fn new() -> SlowGate {
        SlowGate::default()
    }

    /// Une porte créée dans un monde déjà en cours (`game_time` loin de
    /// zéro, colonie fondée maintenant) : elle s'ancre sur la tranche
    /// courante et ne doit rien au passé — sans quoi le premier passage
    /// tirerait toutes les tranches écoulées depuis le début du monde.
    pub fn at(game_time: u64) -> SlowGate {
        SlowGate {
            fired: tranche(game_time),
            last_game_time: game_time,
        }
    }

    pub fn fired_tranche(&self) -> u64 {
        self.fired
    }

    pub fn last_game_time(&self) -> u64 {
        self.last_game_time
    }

    /// Fait avancer la porte à `game_time` et rend le nombre de tranches
    /// dues depuis le dernier passage : 0 avant la prochaine échéance, 1 à
    /// chaque multiple de 500 franchi, davantage si l'appelant saute
    /// plusieurs tranches d'un coup (rattrapage).
    ///
    /// Un `game_time` **inférieur** au précédent (autre dimension, dont
    /// l'horloge repart de zéro) ne tire rien et réancre la porte sur la
    /// tranche courante : la prochaine échéance est le prochain multiple
    /// de 500 de la nouvelle horloge, pas un rattrapage de l'ancienne.
    pub fn advance(&mut self, game_time: u64) -> u64 {
        if game_time < self.last_game_time {
            *self = SlowGate::at(game_time);
            return 0;
        }
        self.last_game_time = game_time;
        let now = tranche(game_time);
        let due = now.saturating_sub(self.fired);
        if now > self.fired {
            self.fired = now;
        }
        due
    }

    /// La porte relue dans son compound ([`SlowGate::merge`]) ; absente,
    /// la porte neuve au temps zéro.
    pub fn from_compound(data: &Compound) -> SlowGate {
        gate_in(data).unwrap_or_default()
    }

    /// Ce qu'il faut fusionner dans le compound pour retrouver cette porte
    /// après un rechargement : la tranche tirée et le dernier `game_time`
    /// vu, sous [`KEY_SLOW`]. Les autres clés du compound ne sont pas
    /// touchées.
    pub fn merge(&self) -> Compound {
        Compound::from([(KEY_SLOW.into(), Tag::Compound(self.inner()))])
    }

    fn inner(&self) -> Compound {
        Compound::from([
            (
                KEY_FIRED.into(),
                Tag::Long(i64::try_from(self.fired).unwrap_or(i64::MAX)),
            ),
            (
                KEY_LAST.into(),
                Tag::Long(i64::try_from(self.last_game_time).unwrap_or(i64::MAX)),
            ),
        ])
    }
}

fn gate_in(data: &Compound) -> Option<SlowGate> {
    match data.get(&KEY_SLOW.into()) {
        Some(Tag::Compound(inner)) => Some(SlowGate {
            fired: number(inner, KEY_FIRED).unwrap_or(0),
            last_game_time: number(inner, KEY_LAST).unwrap_or(0),
        }),
        _ => None,
    }
}

/// Un entier dans la largeur où il a été écrit, comme `wire_tick::tick_number`.
fn number(data: &Compound, key: &str) -> Option<u64> {
    match data.get(&key.into()) {
        Some(Tag::Byte(value)) => u64::try_from(i64::from(*value)).ok(),
        Some(Tag::Short(value)) => u64::try_from(i64::from(*value)).ok(),
        Some(Tag::Int(value)) => u64::try_from(i64::from(*value)).ok(),
        Some(Tag::Long(value)) => u64::try_from(*value).ok(),
        _ => None,
    }
}

/// **La porte, portée par la mairie** (T-0117) : avance d'abord la machine de
/// la colonie par `wire_tick::tick_town_hall_with` — compound sans `colonyStore`
/// inchangé et zéro tranche due, même `game_time` deux fois de suite tiré
/// une seule fois — puis avance notre tranche de `game_time` dans le
/// compound rendu.
///
/// Sans sous-clé `slowTick` (mairie jamais passée par ici), la porte
/// s'ancre sur la tranche courante ([`SlowGate::at`]) : une colonie fondée
/// à `game_time` loin de zéro ne rattrape pas les tranches du monde entier,
/// et sa première échéance est le prochain multiple de 500.
///
/// **Le pas ChildTime.** À chaque tranche due, `advance_child_time` applique
/// `update_child_time` (`Colony.java:616-626`, appelé par `worldTickSlow`
/// `:513`) au record décodé du `colonyStore`, une fois par tranche — un saut
/// direct de deux tranches l'applique donc deux fois, dépassement du plafond
/// compris — et réécrit `childTime` dans le compound rendu. Zéro tranche due,
/// ou le même `game_time` rejoué (garde de T-0117), ne touche à rien.
pub fn advance_town_hall_with(
    data: &Compound,
    game_time: u64,
    watch: &Watch,
) -> (Compound, u64) {
    if store_in(data).is_none() {
        return (data.clone(), 0);
    }
    let (mut updated, _plan) = tick_town_hall_with(data, game_time, watch);
    let mut gate = gate_in(&updated).unwrap_or_else(|| SlowGate::at(game_time));
    let due = gate.advance(game_time);
    for (key, tag) in gate.merge() {
        updated.insert(key, tag);
    }
    if due > 0 {
        advance_child_time(&mut updated, due);
    }
    (updated, due)
}

/// [`advance_town_hall_with`] sans aucun regard ([`Watch::none()`]).
pub fn advance_town_hall(data: &Compound, game_time: u64) -> (Compound, u64) {
    advance_town_hall_with(data, game_time, &Watch::none())
}

/// Le pas `ChildTime` (`Colony.java:616-626`) sur le record du `colonyStore` :
/// décodé, avancé d'une tranche par tranche due via `update_child_time` avec
/// le scan [`Colony::has_children`] (`updateHasChilds`, `:1846-1857`), puis
/// `childTime` réécrit dans le record — aucune autre clé n'est touchée.
///
/// Deux formes de magasin, mesurées : en jeu, `colonyStore` est le compound
/// du magasin (`manager::persist::write`, `src/manager/persist.rs:178`), dont
/// les records vivent dans la liste `colonies` ; un record plat peut aussi
/// tenir directement sous `colonyStore`, et se décode alors tel quel. Dans
/// les deux formes, seuls les records sont relus et seul `childTime` y est
/// réécrit : remplacer le magasin par un record régénéré perdrait ses clés
/// (`colonymanager`, claims, `abandoned`…).
fn advance_child_time(updated: &mut Compound, dues: u64) {
    let Some(store) = store_in(updated).cloned() else {
        return;
    };
    let colonies_key = crate::manager::persist::KEY_COLONIES;
    let colonies = match store.get(&colonies_key.into()) {
        Some(Tag::List(records)) => Some(records.clone()),
        _ => None,
    };
    if let Some(records) = colonies {
        let written_records: Vec<Tag> = records
            .iter()
            .map(|tag| {
                let Tag::Compound(record) = tag else {
                    return tag.clone();
                };
                let mut colony = Colony::from_compound(record);
                let has_children = colony.has_children();
                for _ in 0..dues {
                    update_child_time(&mut colony, has_children);
                }
                let mut written_record = record.clone();
                written_record.insert(
                    KEY_CHILD_TIME.into(),
                    Tag::Int(colony.additional_child_time),
                );
                Tag::Compound(written_record)
            })
            .collect();
        let mut written = store;
        written.insert(colonies_key.into(), Tag::List(written_records));
        updated.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(written),
        );
        return;
    }
    let mut colony = Colony::from_compound(&store);
    let has_children = colony.has_children();
    for _ in 0..dues {
        update_child_time(&mut colony, has_children);
    }
    let mut written = store;
    written.insert(
        KEY_CHILD_TIME.into(),
        Tag::Int(colony.additional_child_time),
    );
    updated.insert(
        crate::wire_founding::KEY_STORE.into(),
        Tag::Compound(written),
    );
}

/// Le pas `Citizens` (`CitizenManager.onColonyTick`, `Colony.java:489` :
/// le premier pas de `worldTickSlow`, avant les visiteurs) : le
/// gestionnaire — qui n'a aucun compound à relire ni à réécrire — est
/// tické une fois par tranche due, en place, et ses effets sont rendus
/// dans l'ordre des tranches. Zéro tranche due : aucun tick, l'état
/// passé est rendu tel quel par l'appelant.
///
/// La [`Phase`] se construit par [`Phase::of`] sur le record du
/// `colonyStore` rendu (premier record de la liste, ou record plat —
/// les deux formes d'`advance_visitors`) : `has_town_hall` vient de la
/// présence du magasin dans le compound de la mairie que le slot tient,
/// `move_in` vaut `false` faute de source mesurée (pas de lecteur du
/// `MOVE_IN` stocké, `BuildingTownHall.java:64`). Le pas `Spawn` reste
/// donc éteint ; seul le premier bloc de Java — le compteur
/// `entities` et le `Refresh` qu'il finit par rendre (`:587-591`) —
/// tourne réellement : avec `move_in` faux, `on_tick` ne lit du record
/// que `has_town_hall` (le niveau et les comptes n'influent que sur le
/// pas éteint) — le slot ne porte qu'un gestionnaire, celui de la mairie
/// qu'il a trouvée.
fn advance_citizens(
    manager: &mut CitizenManager,
    town_hall: &Compound,
    dues: u64,
) -> Vec<CitizenEffect> {
    if dues == 0 {
        return Vec::new();
    }
    let has_town_hall = store_in(town_hall).is_some();
    let colony = colony_of_town_hall(town_hall);
    let phase = Phase::of(&colony, has_town_hall, false);
    let mut effects = Vec::new();
    for _ in 0..dues {
        effects.extend(manager.on_tick(phase));
    }
    effects
}

/// Le record de colonie lu dans le `colonyStore` de la mairie, pour
/// [`Phase::of`] : le premier record de la liste `colonies` quand le
/// magasin porte la liste, sinon le magasin plat lui-même — les deux
/// formes d'`advance_visitors`. Sans magasin, la mairie elle-même,
/// relue à vide (aucune tranche n'est alors due).
fn colony_of_town_hall(town_hall: &Compound) -> Colony {
    let Some(store) = store_in(town_hall) else {
        return Colony::from_compound(town_hall);
    };
    let colonies_key = crate::manager::persist::KEY_COLONIES;
    if let Some(Tag::List(records)) = store.get(&colonies_key.into()) {
        if let Some(Tag::Compound(record)) = records.first() {
            return Colony::from_compound(record);
        }
    }
    Colony::from_compound(store)
}

/// Le pas `Visitors` (`VisitorManager.onColonyTick`, `Colony.java:490`,
/// `VisitorManager.java:327-336`) sur le record du `colonyStore`, sœur de
/// [`advance_child_time`] : l'état des visiteurs est relu du record
/// (`Visitors::read`, clé `visitManager`), `Visitors::tick_plan` est appelé
/// une fois par tranche due avec `alive` pour `usable`, et `visitManager`
/// est réécrit dans le record — les autres clés ne sont pas touchées. Le
/// plan de la dernière tranche due est rendu à l'appelant.
///
/// Sans mairie — pas de `colonyStore`, même garde que
/// [`advance_town_hall_with`] — rien n'est lu ni écrit, comme le `:329` de
/// Java (`has_town_hall` faux : aucun record n'est touché). Zéro tranche
/// due : aucun tick, aucun plan, et le record n'est pas renormalisé par un
/// aller-retour `read`/`write`. Les deux formes de magasin sont celles
/// d'`advance_child_time` : liste `colonies` (plans fusionnés dans l'ordre
/// des records) ou record plat.
///
/// Les plans des tranches dues successives portent les mêmes `respawn` :
/// l'état est relu neuf à ce passage et garde peu d'entités persistées
/// (`read` remet `entity` à `None`), donc rendre chaque tranche doublerait
/// les demandes d'entité. On rend le plan de la dernière tranche due.
fn advance_visitors(
    updated: &mut Compound,
    dues: u64,
    alive: &dyn Fn(i32) -> bool,
) -> TickPlan {
    if dues == 0 {
        return TickPlan::default();
    }
    let Some(store) = store_in(updated).cloned() else {
        return TickPlan::default();
    };
    let has_town_hall = store_in(updated).is_some();
    let colonies_key = crate::manager::persist::KEY_COLONIES;
    let colonies = match store.get(&colonies_key.into()) {
        Some(Tag::List(records)) => Some(records.clone()),
        _ => None,
    };
    if let Some(records) = colonies {
        let mut plan = TickPlan::default();
        let written_records: Vec<Tag> = records
            .iter()
            .map(|tag| {
                let Tag::Compound(record) = tag else {
                    return tag.clone();
                };
                let (record_plan, written_record) =
                    tick_visitors_of_record(record, dues, has_town_hall, alive);
                plan.detach.extend(record_plan.detach);
                plan.respawn.extend(record_plan.respawn);
                Tag::Compound(written_record)
            })
            .collect();
        let mut written = store;
        written.insert(colonies_key.into(), Tag::List(written_records));
        updated.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(written),
        );
        return plan;
    }
    let (plan, written) = tick_visitors_of_record(&store, dues, has_town_hall, alive);
    updated.insert(
        crate::wire_founding::KEY_STORE.into(),
        Tag::Compound(written),
    );
    plan
}

/// Le pas `CleanUpBuildings` (`Colony.java:488`, premier pas de
/// `worldTickSlow` ; la sonde est celle de
/// `RegisteredStructureManager.java:348`) sur le record du
/// `colonyStore`, sœur de [`advance_child_time`] : chaque `Building`
/// dont le bloc a disparu — la sonde `present(at)` répond « encore
/// là » pour un bloc debout comme pour un bloc qu'elle ne peut pas
/// juger (chunk déchargé, niveau inconnu), parce que Java ne retire
/// que ce qu'il peut lire — sort du record, les autres restent dans
/// leur ordre, et les retirés reviennent à l'appelant dans l'ordre
/// du record. Un bâtiment à l'origine n'est jamais sondé ni retiré :
/// c'est le défaut d'une hutte jamais rapportée, pas un bloc disparu
/// (voir [`Colony::retain_present_buildings`], qui porte la règle).
///
/// Une seule passe par appel, quand l'appelant a des tranches dues :
/// c'est l'appelant qui décide (`dues > 0`), ce helper ne compte pas
/// les tranches. Seuls les records dont un bâtiment est sorti sont
/// réécrits — la clé `buildings` seule y est remplacée, toutes les
/// autres clés intactes ; un record sans retrait, même mal formé,
/// ressort tel quel. Les deux formes de magasin sont celles
/// d'`advance_child_time`.
///
/// Le record est l'autorité de ce pas : le registre de
/// `manager_05::registry` (l'autre magasin de bâtiments) n'est pas
/// synchronisé ici — voir le rapport du ticket.
fn clean_up_buildings(
    updated: &mut Compound,
    present: &dyn Fn([i32; 3]) -> bool,
) -> Vec<Building> {
    let Some(store) = store_in(updated).cloned() else {
        return Vec::new();
    };
    let colonies_key = crate::manager::persist::KEY_COLONIES;
    let colonies = match store.get(&colonies_key.into()) {
        Some(Tag::List(records)) => Some(records.clone()),
        _ => None,
    };
    if let Some(records) = colonies {
        let mut removed = Vec::new();
        let mut changed = false;
        let written_records: Vec<Tag> = records
            .iter()
            .map(|tag| {
                let Tag::Compound(record) = tag else {
                    return tag.clone();
                };
                let mut colony = Colony::from_compound(record);
                let gone = colony.retain_present_buildings(present);
                if gone.is_empty() {
                    return tag.clone();
                }
                changed = true;
                removed.extend(gone);
                let mut written_record = record.clone();
                written_record.extend(colony.buildings_merge());
                Tag::Compound(written_record)
            })
            .collect();
        if changed {
            let mut written = store;
            written.insert(colonies_key.into(), Tag::List(written_records));
            updated.insert(
                crate::wire_founding::KEY_STORE.into(),
                Tag::Compound(written),
            );
        }
        return removed;
    }
    let mut colony = Colony::from_compound(&store);
    let removed = colony.retain_present_buildings(present);
    if !removed.is_empty() {
        let mut written = store;
        written.extend(colony.buildings_merge());
        updated.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(written),
        );
    }
    removed
}

/// Un record de colonie passé par le pas `Visitors` : relu
/// (`Visitors::read` avec l'`id` et la `dimension` du record), tické une
/// fois par tranche due via `Visitors::tick_plan`, et `visitManager`
/// réécrit dans une copie du record — toutes les autres clés intactes.
fn tick_visitors_of_record(
    record: &Compound,
    dues: u64,
    has_town_hall: bool,
    alive: &dyn Fn(i32) -> bool,
) -> (TickPlan, Compound) {
    let colony = Colony::from_compound(record);
    let mut visitors = Visitors::new();
    visitors.read(record, colony.id, &colony.dimension);
    let mut plan = TickPlan::default();
    for _ in 0..dues {
        plan = visitors.tick_plan(has_town_hall, alive);
    }
    let mut written = record.clone();
    written.extend(visitors.write());
    (plan, written)
}

/// Les tranches dues appliquées à une tombe : `on_colony_tick(500.0)` une
/// fois par tranche (`GraveManager.java:127` passe `MAX_TICKRATE`), dans
/// l'ordre. Rend la dernière issue, ou `None` quand rien n'était dû. Une
/// tombe `Removed` ne ticke plus : l'appelant lâche le butin et retire le
/// bloc (`:243-245`, `GraveManager.java:127-131`).
pub fn tick_grave(grave: &mut Grave, dues: u64) -> Option<GraveTick> {
    let mut outcome = None;
    for _ in 0..dues {
        outcome = Some(grave.on_colony_tick(SLOW_PERIOD as f64));
        if outcome == Some(GraveTick::Removed) {
            break;
        }
    }
    outcome
}

/// Les tranches dues appliquées à la taverne : `Tavern::tick` une fois par
/// tranche, chacune décrémentant le compte à rebours d'arrivée de 500
/// (`TavernBuildingModule.java:157-160`). `draw` n'est tiré qu'à une arrivée,
/// après l'élagage des invités, comme le `nextInt(3000)` de Java (`:155`,
/// `:162-166`) : le tirer frais à chaque tranche consommerait un tirage aux
/// tranches sans arrivée.
pub fn tick_tavern(
    tavern: &mut Tavern,
    dues: u64,
    citizens: i32,
    cap: i32,
    alive: &dyn Fn(i32) -> bool,
    draw: &mut dyn FnMut() -> i32,
) -> Result<Vec<TavernStep>, TavernRefusal> {
    let mut steps = Vec::new();
    for _ in 0..dues {
        // `Tavern::tick` prend le tirage par valeur : l'évaluer ici le ferait
        // passer avant l'élagage (`alive`, `TavernBuildingModule.java:155`)
        // et à chaque tranche, alors que Java ne tire qu'à l'arrivée
        // (`:162-166`). On lui passe donc un tirage neutre et, sur une
        // arrivée décidée, on tire alors seulement et on repose le délai
        // (`postpone`) : `reschedule` est la formule du tick (`:165-166`).
        let before = tavern.budget();
        let decremented = if before > 0 {
            before - i32::try_from(SLOW_PERIOD).unwrap_or(i32::MAX)
        } else {
            before
        };
        match tavern.tick(citizens, cap, alive, 0)? {
            TavernStep::Nothing => steps.push(TavernStep::Nothing),
            TavernStep::Arrive { .. } => {
                let next = match reschedule(tavern.level(), citizens, cap, draw()) {
                    Ok(next) => next,
                    Err(refusal) => {
                        // Le tick au tirage réel aurait refusé après avoir
                        // décrémenté, sans poser de délai : même état.
                        tavern.postpone(decremented);
                        return Err(refusal);
                    }
                };
                tavern.postpone(next);
                steps.push(TavernStep::Arrive { next });
            }
        }
    }
    Ok(steps)
}

/// Les tranches dues appliquées à la caserne : `spies::State::tick` une fois
/// par tranche (`BuildingBarracks.java:136-159` : le raid fini désarme les
/// espions, sinon le tick paie cinq lingots depuis le rack).
pub fn tick_barracks(state: &mut BarracksState, dues: u64) -> Vec<BarracksTransition> {
    let mut transitions = Vec::new();
    for _ in 0..dues {
        transitions.push(state.tick());
    }
    transitions
}

/// Ce que le slot remet au tick lent pour la caserne : son état gardé entre
/// passages, sa position et son compound ramassés dans le monde comme ceux
/// de la taverne. L'état n'est sérialisé nulle part (`RaidManager.java` ne
/// sérialise pas `spiesEnabled`) : le slot le porte d'un passage à l'autre
/// et le reçoit de retour dans [`SlowWritten::barracks`]. Le compound, lui,
/// traverse et revient inchangé dans [`SlowWritten::barracks_compound`] :
/// le tick de caserne n'écrit aucune clé (l'or du rack et du joueur restent
/// ceux de l'état passé — le port n'a pas d'inventaire de hutte à les lire),
/// mais la position et le compound rendus permettent au slot de recopier
/// dans le bon block entity, comme pour la taverne.
#[derive(Clone, Debug)]
pub struct BarracksInput {
    /// L'état de caserne gardé par le slot (`spies::State`) ; son champ
    /// `raiding` est recalculé par [`tick_slow_with`] depuis le `Lifecycle`
    /// passé (voir là-bas), jamais lu du compound.
    pub state: BarracksState,
    /// La position du block entity de la caserne dans le monde.
    pub at: [i32; 3],
    /// Le compound de la caserne, tel que ramassé par le slot.
    pub compound: Compound,
}

/// Les clés sauvées de la taverne (`TavernBuildingModule.java:68`, `:254-255` :
/// `novisit` est le compte à rebours, `visitors` la liste des invités, chaque
/// entrée `{visitor: id}` à `:250`). Java les écrit dans le compound du
/// bâtiment ; le port les lit et les réécrit ici, dans le dispatcher, plutôt
/// que dans le slot.
pub const KEY_NOVISIT: &str = "novisit";
pub const KEY_VISITORS: &str = "visitors";
const KEY_VISITOR: &str = "visitor";

/// Les compounds écrits par un passage du tick lent, plus les issues de
/// chaque dispatcher, dans l'ordre des tranches dues, et le plan visiteurs.
///
/// `graves` est parallèle au `graves` passé à [`tick_slow`] (même ordre,
/// même nombre) ; `tavern` est le compound réécrit de la taverne quand une
/// taverne était passée, sinon `None`. L'état de caserne rentre par
/// [`SlowWritten::barracks`] — c'est lui qui a été tické, pas un compound —,
/// et sa position et son compound passés rentrent tels quels dans
/// [`SlowWritten::barracks_at`] et [`SlowWritten::barracks_compound`],
/// pour que l'appelant recopie dans le block entity de la caserne.
/// Les raids rentrent de même par [`SlowWritten::raids`] : `EventManager`
/// ne sérialise pas ses événements en cours en Java, donc aucun compound
/// ne les porte et l'appelant garde l'état d'un passage à l'autre. Le
/// gestionnaire de citoyens rentre de même par
/// [`SlowWritten::citizen_manager`] : `CitizenManager` ne sérialise en
/// Java que la liste des citoyens (`:173-204`, portée par le record de
/// colonie), pas ses deux compteurs, donc aucun compound ne les rend et
/// l'appelant réinjecte l'état rendu au passage suivant.
#[derive(Clone, Debug)]
// exhaustif : les trois compounds écrits, les issues, les trois états en
// mémoire et le plan visiteurs. Ni `PartialEq` ni `Eq` : `Lifecycle` ne les
// porte pas.
pub struct SlowWritten {
    /// Le compound de la mairie après [`advance_town_hall`] (garde et
    /// tranche `slowTick` rangées dedans, T-0117).
    pub town_hall: Compound,
    /// Le nombre de tranches de 500 tirées par ce passage (0 avant 500,
    /// 1 à 500, 2 sur un saut de 0 à 1 000).
    pub dues: u64,
    /// Les compounds des tombes réécrits, dans l'ordre reçu ; inchangés
    /// (copies) quand aucune tranche n'était due.
    pub graves: Vec<Compound>,
    /// L'issue de chaque tombe sur la dernière tranche due, parallèle à
    /// `graves` ; `None` quand rien n'était dû.
    pub grave_ticks: Vec<Option<GraveTick>>,
    /// Le compound de la taverne réécrit (`novisit` et `visitors` refaits,
    /// les autres clés préservées), ou `None` sans taverne.
    pub tavern: Option<Compound>,
    /// Une issue par tranche due de la taverne, dans l'ordre.
    pub tavern_steps: Vec<TavernStep>,
    /// L'état de caserne après ses ticks, à garder par l'appelant : les
    /// espions n'ont pas de compound en Java (`RaidManager.java` ne sérialise
    /// pas `spiesEnabled`) ni dans le port, donc aucun compound ne les rend.
    pub barracks: Option<BarracksState>,
    /// La position de la caserne passée à [`tick_slow_with`], rendue telle
    /// quelle pour la recopie dans son block entity ; `None` sans caserne.
    pub barracks_at: Option<[i32; 3]>,
    /// Le compound de la caserne passé à [`tick_slow_with`], rendu inchangé :
    /// le tick de caserne n'écrit aucune clé. `None` sans caserne.
    pub barracks_compound: Option<Compound>,
    /// Une transition par tranche due de la caserne, dans l'ordre.
    pub barracks_transitions: Vec<BarracksTransition>,
    /// L'état des raids après ses ticks, à garder par l'appelant : les
    /// événements en cours n'ont pas de compound en Java (`EventManager`
    /// ne les sérialise pas) ni dans le port, donc aucun compound ne les rend.
    pub raids: Option<Lifecycle>,
    /// Un pas par raid tické, dans l'ordre des tranches dues et, dans une
    /// tranche, de `Lifecycle::tick` ; vide sans raids ou sans tranche due.
    pub raid_steps: Vec<RaidStep>,
    /// Le gestionnaire de citoyens après ses ticks, à réinjecter au
    /// passage suivant : ses deux compteurs (`entities`, `spawn`) ne
    /// vivent dans aucun compound en Java ni dans le port, donc aucun
    /// compound ne les rend. `None` quand aucun gestionnaire n'était passé.
    pub citizen_manager: Option<CitizenManager>,
    /// Les effets du gestionnaire de citoyens, dans l'ordre des tranches
    /// dues (`CitizenManager.java:587-591` : un `Refresh` quand le compteur
    /// d'entités passe sous zéro) ; vide sans gestionnaire ou sans tranche
    /// due. Le pas `Spawn` n'y paraît jamais tant que `move_in` n'a pas de
    /// source (voir [`advance_citizens`]).
    pub citizen_effects: Vec<CitizenEffect>,
    /// Le plan des visiteurs de la dernière tranche due
    /// (`Visitors::tick_plan`, `VisitorManager.java:327-336`) : `detach`
    /// les entités à lâcher, `respawn` les records à redemander. Vide sans
    /// tranche due ou sans mairie ; l'état relu et réécrit vit dans
    /// `visitManager` du record de colonie, au sein de [`SlowWritten::town_hall`].
    pub visitor_plan: TickPlan,
    /// Les bâtiments retirés du record par le balayage
    /// `CleanUpBuildings` (`Colony.java:488`) de ce passage, dans
    /// l'ordre du record : le record réécrit de [`SlowWritten::town_hall`]
    /// ne les porte plus, cet appelant les rend à qui doit les
    /// réinjecter (le registre de bâtiments, notamment). Vide sans
    /// tranche due ou quand aucun bloc n'a disparu.
    pub buildings_removed: Vec<Building>,
}

/// **Le tick lent complet, pour le slot.** Avance la tranche de 500 par
/// [`advance_town_hall`] sur le compound de la mairie, puis appelle les
/// dispatchers sur les tranches dues, dans l'ordre de Java
/// (`Colony.java:489-495` : les citoyens, puis les visiteurs, puis les
/// raids, puis les bâtiments — taverne et caserne —, puis les tombes) :
/// `advance_citizens` une fois par tranche due sur le gestionnaire passé
/// en mémoire, `advance_visitors`
/// une fois par tranche due sur le record du `colonyStore` rendu (donc
/// après `ChildTime`, déjà appliqué dedans par `advance_child_time` —
/// le deuxième pas de `SlowStep::ALL`, `src/wire_tick/mod.rs:111`, est
/// cité ici plutôt qu'un ordre inventé), `Lifecycle::tick` une fois par
/// tranche due sur l'état des raids passé, [`tick_tavern`] sur le compound de la
/// taverne reconstruit par [`tavern_from_compound`] et réécrit par
/// [`tavern_merge`], [`tick_barracks`] sur l'état de la caserne passée, [`tick_grave`] sur
/// chaque compound de tombe relu et refusionné.
///
/// **Le `raiding` de la caserne se recalcule ici, après le tick des raids et
/// avant celui de la caserne** : quand un `Lifecycle` est passé,
/// `state.raiding = lifecycle.ids().iter().any(|id| lifecycle.is_active(*id))`
/// (`IColonyRaidEvent.isRaidActive()`, `raid.rs:254`). Sans `Lifecycle`
/// (`None`), l'état passé garde son `raiding` : aucune information n'est
/// venue, rien n'est inventé. Un `Lifecycle` vide rend donc `false` — c'est
/// le cas de production aujourd'hui : `Lifecycle::add` (`raid.rs:229`) n'a
/// d'appelant qu'en test, donc aucun raid n'est actif en production et
/// `raiding` y reste faux. Ce calcul rend le fait juste ; il ne rend pas le
/// raid vivant.
///
/// Les faits que seul le monde connaît (nombre de citoyens et plafond pour
/// le délai de la taverne, visiteurs vivants, tirage, et la sonde
/// `building_present` du balayage `CleanUpBuildings`) restent des
/// paramètres, comme dans [`tick_tavern`] : le slot les donne, ce module ne
/// les devine pas. À `dues == 0` aucun dispatcher n'est appelé et les
/// compounds rendus sont des copies inchangées — un tick avant 500
/// n'écrit rien ; le balayage ne fait alors aucune passe non plus.
///
/// Le seul refus possible est celui de la taverne ([`TavernRefusal`]) : il
/// remonte tel quel et aucun compound n'est réputé écrit, donc l'appelant
/// qui saute l'écriture rejoue les mêmes tranches au passage suivant.
pub fn tick_slow_with(
    town_hall: &Compound,
    game_time: u64,
    watch: &Watch,
    graves: &[Compound],
    tavern: Option<&Compound>,
    barracks: Option<BarracksInput>,
    raids: Option<Lifecycle>,
    citizen_manager: Option<CitizenManager>,
    citizens: i32,
    cap: i32,
    alive: &dyn Fn(i32) -> bool,
    building_present: &dyn Fn([i32; 3]) -> bool,
    draw: &mut dyn FnMut() -> i32,
) -> Result<SlowWritten, TavernRefusal> {
    let (mut town_hall, dues) = advance_town_hall_with(town_hall, game_time, watch);

    // D'abord le balayage des bâtiments disparus (`Colony.java:488`,
    // premier pas de `SlowStep::ALL`) : une passe par appel quand des
    // tranches sont dues — Java le joue une fois par tick de colonie,
    // pas une fois par tranche rattrapée — sur le record rendu par
    // `advance_town_hall_with`. Les retirés reviennent dans
    // `SlowWritten::buildings_removed`, le record réécrit sans eux
    // dans `SlowWritten::town_hall`.
    let buildings_removed = if dues > 0 {
        clean_up_buildings(&mut town_hall, building_present)
    } else {
        Vec::new()
    };

    // D'abord les citoyens (`Colony.java:489`, premier pas de
    // `SlowStep::ALL`) : `advance_citizens` appelle `Manager::on_tick` une
    // fois par tranche due sur le gestionnaire passé en mémoire ; ses
    // effets (`Refresh` quand `entities` passe sous zéro) reviennent dans
    // `SlowWritten` avec l'état tické, à réinjecter au passage suivant.
    let mut citizen_state = citizen_manager;
    let mut citizen_effects = Vec::new();
    if let Some(manager) = citizen_state.as_mut() {
        citizen_effects = advance_citizens(manager, &town_hall, dues);
    }

    // Les visiteurs ensuite (`Colony.java:490`, deuxième pas de
    // `SlowStep::ALL` après `Citizens`) : `advance_visitors` relit
    // `visitManager` du record rendu, le tique une fois par tranche due
    // et le réécrit dedans ; le plan revient dans `SlowWritten`.
    let visitor_plan = advance_visitors(&mut town_hall, dues, alive);

    // Puis les raids (`Colony.java:493`) : une passe de
    // `EventManager.onColonyTick` par tranche due, les pas dans l'ordre.
    let mut raids_state = raids;
    let mut raid_steps = Vec::new();
    if let Some(lifecycle) = raids_state.as_mut() {
        if dues > 0 {
            let mut trace = Trace::default();
            for _ in 0..dues {
                raid_steps.extend(lifecycle.tick(&mut trace));
            }
        }
    }

    // Puis les bâtiments (`Colony.java:494`) : la taverne, puis la caserne.
    let mut tavern_written = tavern.cloned();
    let mut tavern_steps = Vec::new();
    if let Some(compound) = tavern {
        if dues > 0 {
            let mut state = tavern_from_compound(compound);
            tavern_steps = tick_tavern(&mut state, dues, citizens, cap, alive, draw)?;
            let mut written = compound.clone();
            written.extend(tavern_merge(&state));
            tavern_written = Some(written);
        }
    }
    let (mut barracks_state, barracks_at, barracks_compound) = match barracks {
        Some(input) => (Some(input.state), Some(input.at), Some(input.compound)),
        None => (None, None, None),
    };
    let mut barracks_transitions = Vec::new();
    if let Some(state) = barracks_state.as_mut() {
        // Le fait « raid en cours » se lit sur le `Lifecycle` déjà tické
        // ci-dessus, pas sur l'état figé passé par l'appelant : un raid
        // actif arme le tick qui suit, un `Lifecycle` vide le désarme.
        // Sans `Lifecycle`, rien n'est recalculé (voir la doc ci-dessus).
        if let Some(lifecycle) = raids_state.as_ref() {
            state.raiding = lifecycle.ids().iter().any(|id| lifecycle.is_active(*id));
        }
        barracks_transitions = tick_barracks(state, dues);
    }

    // Puis les tombes (`Colony.java:495`).
    let mut graves_written = Vec::with_capacity(graves.len());
    let mut grave_ticks = Vec::with_capacity(graves.len());
    for compound in graves {
        if dues > 0 {
            let mut grave = Grave::from_compound(compound);
            grave_ticks.push(tick_grave(&mut grave, dues));
            let mut written = compound.clone();
            written.extend(grave.merge());
            graves_written.push(written);
        } else {
            grave_ticks.push(None);
            graves_written.push(compound.clone());
        }
    }

    Ok(SlowWritten {
        town_hall,
        dues,
        graves: graves_written,
        grave_ticks,
        tavern: tavern_written,
        tavern_steps,
        barracks: barracks_state,
        barracks_at,
        barracks_compound,
        barracks_transitions,
        raids: raids_state,
        raid_steps,
        citizen_manager: citizen_state,
        citizen_effects,
        visitor_plan,
        buildings_removed,
    })
}

/// [`tick_slow_with`] sans aucun regard ([`Watch::none()`]) et avec
/// une sonde de bloc toujours vraie : aucun bâtiment n'est retiré,
/// faute de monde à sonder — jamais l'inverse.
pub fn tick_slow(
    town_hall: &Compound,
    game_time: u64,
    graves: &[Compound],
    tavern: Option<&Compound>,
    barracks: Option<BarracksInput>,
    raids: Option<Lifecycle>,
    citizen_manager: Option<CitizenManager>,
    citizens: i32,
    cap: i32,
    alive: &dyn Fn(i32) -> bool,
    draw: &mut dyn FnMut() -> i32,
) -> Result<SlowWritten, TavernRefusal> {
    tick_slow_with(
        town_hall,
        game_time,
        &Watch::none(),
        graves,
        tavern,
        barracks,
        raids,
        citizen_manager,
        citizens,
        cap,
        alive,
        &|_| true,
        draw,
    )
}

/// La taverne relue dans son compound : le niveau est celui de la hutte
/// (`crate::hut::level_of`), le compte à rebours et les invités sont les
/// deux clés de Java, absentes → valeurs du constructeur (`:95`, liste
/// vide). Aucune autre clé n'est interprétée.
fn tavern_from_compound(data: &Compound) -> Tavern {
    let mut tavern = Tavern::new(crate::hut::level_of(data));
    if let Some(budget) = nbt::int(data, KEY_NOVISIT) {
        tavern.postpone(budget);
    }
    for visitor in nbt::compounds(data, KEY_VISITORS) {
        if let Some(id) = nbt::int(visitor, KEY_VISITOR) {
            tavern.admit(id);
        }
    }
    tavern
}

/// Ce qu'il faut fusionner dans le compound de la taverne pour retrouver
/// son compte à rebours et ses invités après un rechargement
/// (`TavernBuildingModule.java:243-256`) : les autres clés du compound
/// (colonie, niveau, style…) ne sont pas touchées.
fn tavern_merge(tavern: &Tavern) -> Compound {
    Compound::from([
        (KEY_NOVISIT.into(), Tag::Int(tavern.budget())),
        (
            KEY_VISITORS.into(),
            nbt::compound_list(
                tavern
                    .guests()
                    .iter()
                    .map(|id| Compound::from([(KEY_VISITOR.into(), Tag::Int(*id))]))
                    .collect(),
            ),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Citizen;
    use crate::events::raid::{Raid, Status as RaidStatus};
    use crate::tile_entities::grave::{KEY_DECAY_TIMER, Tick};
    use crate::wire_tick::Step;

    fn everyone(_: i32) -> bool {
        true
    }

    fn town_hall() -> Compound {
        let mut data = crate::hut::initial_data();
        data.extend(crate::hut::with_colony(7, [10, 64, -10]));
        data.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(Compound::from([])),
        );
        data
    }

    #[test]
    fn la_periode_est_celle_de_step_slow_de_t0117() {
        assert_eq!(SLOW_PERIOD, 500, "TickRateConstants.java:11");
        assert_eq!(
            SLOW_PERIOD,
            u64::from(crate::manager_06::COLONY_TICK as u32)
        );
        assert_eq!(
            SLOW_PERIOD,
            u64::from(Step::Slow.period()),
            "Colony.java:409, le pas lent de wire_tick"
        );
        assert_eq!(tranche(0), 0);
        assert_eq!(tranche(499), 0);
        assert_eq!(tranche(500), 1);
        assert_eq!(tranche(1_000), 2);
    }

    #[test]
    fn tick_par_tick_499_tire_zero_500_tire_un_1000_tire_deux() {
        let mut gate = SlowGate::new();
        for game_time in 1..=499 {
            assert_eq!(
                gate.advance(game_time),
                0,
                "avant 500 : rien, game_time={game_time}"
            );
        }
        assert_eq!(gate.advance(500), 1, "500 : exactement un appel");
        assert_eq!(gate.advance(500), 0, "même game_time : pas de doublon");
        for game_time in 501..=999 {
            assert_eq!(gate.advance(game_time), 0, "entre les tranches : rien");
        }
        assert_eq!(gate.advance(1_000), 1, "1000 : le second appel");
    }

    #[test]
    fn un_saut_direct_rend_toutes_les_tranches_franchies() {
        let mut gate = SlowGate::new();
        assert_eq!(gate.advance(1_000), 2, "rattrapage explicite de l'appelant");
        assert_eq!(gate.advance(1_499), 0);
        assert_eq!(gate.advance(1_500), 1);
    }

    #[test]
    fn un_aller_retour_de_serialisation_au_milieu_ne_deplace_pas_l_echeance() {
        let mut gate = SlowGate::new();
        assert_eq!(gate.advance(250), 0);
        // Rechargement : seul le compound traverse.
        let mut merged = Compound::new();
        merged.extend(gate.merge());
        let mut reloaded = SlowGate::from_compound(&merged);
        assert_eq!(reloaded, gate);
        assert_eq!(reloaded.advance(499), 0);
        assert_eq!(
            reloaded.advance(500),
            1,
            "l'échéance est restée à 500, pas à 750"
        );
        assert_eq!(reloaded.advance(1_000), 1);
    }

    #[test]
    fn une_porte_creee_dans_un_monde_en_cours_ne_rattrape_pas_le_passe() {
        let mut gate = SlowGate::at(100_000);
        assert_eq!(gate.advance(100_000), 0);
        assert_eq!(gate.advance(100_499), 0);
        assert_eq!(gate.advance(100_500), 1, "prochain multiple de 500");
    }

    #[test]
    fn un_game_time_qui_repart_de_zero_reancre_la_porte() {
        let mut gate = SlowGate::new();
        assert_eq!(gate.advance(1_000), 2);
        assert_eq!(
            gate.advance(10),
            0,
            "changement de dimension : rien n'est dû"
        );
        assert_eq!(gate.advance(499), 0);
        assert_eq!(
            gate.advance(500),
            1,
            "prochain multiple de la nouvelle horloge"
        );
    }

    #[test]
    fn la_tombe_ne_decremente_que_par_tranche_due() {
        let mut grave = Grave::new();
        assert_eq!(tick_grave(&mut grave, 0), None);
        assert_eq!(
            grave.timer(),
            12_000,
            "zéro tranche : le compteur ne bouge pas"
        );
        assert_eq!(tick_grave(&mut grave, 1), Some(Tick::Waiting));
        assert_eq!(
            grave.timer(),
            11_500,
            "une tranche = 500 ticks de délai (:232)"
        );
    }

    #[test]
    fn la_tombe_se_decompose_quand_une_tranche_epuise_son_delai() {
        // 500 ticks restants : une tranche due les épuise.
        let mut grave =
            Grave::from_compound(&Compound::from([(KEY_DECAY_TIMER.into(), Tag::Int(500))]));
        assert_eq!(tick_grave(&mut grave, 1), Some(Tick::Decayed));
        assert!(grave.is_decayed());
        assert_eq!(grave.timer(), 12_000, "le compteur repart plein (`:238`)");
    }

    #[test]
    fn la_taverne_avance_son_compte_a_rebours_par_tranche_due() {
        let mut tavern = Tavern::new(1);
        let mut draw = || 0;
        assert_eq!(tavern.budget(), 10_000);
        assert!(
            tick_tavern(&mut tavern, 0, 10, 20, &everyone, &mut draw)
                .unwrap()
                .is_empty()
        );
        assert_eq!(tavern.budget(), 10_000, "zéro tranche : rien n'avance");
        let steps = tick_tavern(&mut tavern, 1, 10, 20, &everyone, &mut draw).unwrap();
        assert_eq!(steps, vec![TavernStep::Nothing]);
        assert_eq!(tavern.budget(), 9_500, ":159, moins un tick de colonie");
    }

    #[test]
    fn la_caserne_ne_paie_pas_ses_espions_avant_la_tranche() {
        let mut state = BarracksState::new(true, false, 0, 5);
        assert!(tick_barracks(&mut state, 0).is_empty());
        assert_eq!(
            state.rack_gold, 5,
            "zéro tranche : le rack n'est pas touché"
        );
        assert!(!state.spies_enabled);
        let transitions = tick_barracks(&mut state, 1);
        assert_eq!(
            transitions,
            vec![BarracksTransition::PaidFromRack { spent: 5, left: 0 }],
            "BuildingBarracks.java:144-153, payé depuis le rack sans clic"
        );
        assert!(state.spies_enabled);
    }

    #[test]
    fn la_porte_de_mairie_tire_aux_meme_tranches_que_la_porte_seule() {
        let mut data = town_hall();
        let mut calls = 0u64;
        for game_time in 1..=499 {
            let (next, due) = advance_town_hall(&data, game_time);
            data = next;
            calls += due;
        }
        assert_eq!(calls, 0, "499 ticks de mairie : zéro tranche");
        let (next, due) = advance_town_hall(&data, 500);
        data = next;
        assert_eq!(due, 1, "500 : exactement une tranche");
        calls += due;
        let (again, due) = advance_town_hall(&data, 500);
        assert_eq!(due, 0, "même game_time rejoué : la garde de T-0117 tient");
        assert_eq!(again, data);
        for game_time in 501..=1_000 {
            let (next, due) = advance_town_hall(&data, game_time);
            data = next;
            calls += due;
        }
        assert_eq!(calls, 2, "1 000 ticks : deux tranches au total");
    }

    #[test]
    fn une_hutte_ordinaire_ne_fait_tirer_aucune_tranche() {
        let mut hut = crate::hut::initial_data();
        hut.extend(crate::hut::with_colony(7, [10, 64, -10]));
        let (next, due) = advance_town_hall(&hut, 500);
        assert_eq!(due, 0, "sans colonyStore, ce n'est pas la mairie");
        assert_eq!(next, hut, "et son compound n'est pas touché");
    }

    #[test]
    fn un_rechargement_de_la_mairie_au_milieu_ne_deplace_pas_l_echeance() {
        let mut data = town_hall();
        for game_time in 1..=250 {
            data = advance_town_hall(&data, game_time).0;
        }
        // Rechargement : le compound cloné est tout ce qui traverse.
        let mut reloaded = data.clone();
        for game_time in 251..=499 {
            let (next, due) = advance_town_hall(&reloaded, game_time);
            reloaded = next;
            assert_eq!(due, 0, "rien avant 500, game_time={game_time}");
        }
        let (_, due) = advance_town_hall(&reloaded, 500);
        assert_eq!(due, 1, "l'échéance est restée à 500, pas à 750");
    }

    /// Un record de colonie 7, ses citoyens dans l'ordre donné (`child` pour
    /// chacun), et son compteur `childTime` d'entrée.
    fn record_colony(children: &[bool], child_time: i32) -> Colony {
        let names = ["Ada", "Bram", "Cato", "Dee"];
        let mut colony =
            Colony::new(7, "Bridgewater", "minecraft:overworld", [10, 64, -10], 1);
        for (index, child) in children.iter().enumerate() {
            let citizen =
                Citizen::new(i32::try_from(index + 1).unwrap_or(i32::MAX), names[index % 4])
                    .with_child(*child);
            colony.citizens.push(citizen);
        }
        colony.additional_child_time = child_time;
        colony
    }

    /// Une mairie dont le `colonyStore` porte le record plat de `colony`,
    /// amorcée à `game_time` 0 pour que la porte tire à 500 (sans amorce,
    /// elle s'ancre sur la tranche courante).
    fn primed_record_hall(colony: &Colony) -> Compound {
        let mut data = crate::hut::initial_data();
        data.extend(crate::hut::with_colony(7, [10, 64, -10]));
        data.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(colony.to_compound()),
        );
        advance_town_hall(&data, 0).0
    }

    /// Le `childTime` relu dans le record plat du `colonyStore` rendu.
    fn child_time_of(data: &Compound) -> i32 {
        Colony::from_compound(store_in(data).expect("la mairie porte colonyStore"))
            .additional_child_time
    }

    /// Une mairie amorcée à 0 dont le record plat porte deux visiteurs
    /// (`visitManager` écrit par un vrai `Visitors`) ; rend leurs ids.
    fn primed_hall_with_two_visitors() -> (Compound, Vec<i32>) {
        let mut visitors = Visitors::new();
        let first = visitors
            .create(7, "minecraft:overworld")
            .expect("un compteur neuf distribue un id");
        let second = visitors
            .create(7, "minecraft:overworld")
            .expect("le compteur descend encore");
        let mut record = record_colony(&[], 0).to_compound();
        record.extend(visitors.write());
        let mut data = crate::hut::initial_data();
        data.extend(crate::hut::with_colony(7, [10, 64, -10]));
        data.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(record),
        );
        (advance_town_hall(&data, 0).0, vec![first, second])
    }

    /// Une mairie amorcée à 0 dont le record plat porte `buildings`, dans
    /// l'ordre donné.
    fn primed_hall_with_buildings(buildings: Vec<Building>) -> Compound {
        let mut colony = record_colony(&[], 0);
        colony.buildings = buildings;
        primed_record_hall(&colony)
    }

    /// Les bâtiments relus dans le record plat du `colonyStore` rendu,
    /// dans l'ordre du record.
    fn buildings_of(data: &Compound) -> Vec<Building> {
        Colony::from_compound(store_in(data).expect("la mairie porte colonyStore")).buildings
    }

    #[test]
    fn le_premier_batiment_parti_seul_le_second_reste_dans_l_ordre() {
        let gone = Building::new("minecolonies:blockhutbuilder", [1, 64, 1], 1);
        let standing = Building::new("minecolonies:blockhutfarmer", [2, 64, 2], 1);
        let hall = primed_hall_with_buildings(vec![gone.clone(), standing.clone()]);
        let mut draw = || 0;
        let written = tick_slow_with(
            &hall,
            500,
            &Watch::none(),
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_| true,
            &|at| at != [1, 64, 1],
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1, "500 depuis l'amorce 0 : une tranche due");
        assert_eq!(
            buildings_of(&written.town_hall),
            vec![standing],
            "le bloc disparu sort du record, le bâtiment debout y reste"
        );
        assert_eq!(
            written.buildings_removed,
            vec![gone],
            "les retirés reviennent à l'appelant, dans l'ordre du record"
        );
    }

    #[test]
    fn tous_les_blocs_presents_la_liste_ne_bouge_pas() {
        let first = Building::new("minecolonies:blockhutbuilder", [1, 64, 1], 1);
        let second = Building::new("minecolonies:blockhutfarmer", [2, 64, 2], 1);
        let hall = primed_hall_with_buildings(vec![first.clone(), second.clone()]);
        let mut draw = || 0;
        let written = tick_slow_with(
            &hall,
            500,
            &Watch::none(),
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_| true,
            &|_| true,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1);
        assert_eq!(
            buildings_of(&written.town_hall),
            vec![first, second],
            "tous les blocs sont là : la liste est inchangée, dans l'ordre"
        );
        assert!(
            written.buildings_removed.is_empty(),
            "aucun retrait quand aucun bloc n'a disparu"
        );
    }

    #[test]
    fn un_batiment_a_l_origine_n_est_jamais_retire() {
        let unreported = Building::new("minecolonies:blockhutbuilder", [0, 0, 0], 1);
        let gone = Building::new("minecolonies:blockhutfarmer", [1, 64, 1], 1);
        let hall = primed_hall_with_buildings(vec![unreported.clone(), gone.clone()]);
        let mut draw = || 0;
        let written = tick_slow_with(
            &hall,
            500,
            &Watch::none(),
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_| true,
            &|_| false,
            &mut draw,
        )
        .unwrap();
        assert_eq!(
            buildings_of(&written.town_hall),
            vec![unreported],
            "[0, 0, 0] est le défaut d'une hutte jamais rapportée, pas un bloc disparu"
        );
        assert_eq!(written.buildings_removed, vec![gone]);
    }

    #[test]
    fn zero_tranche_due_aucune_passe_de_balayage() {
        let first = Building::new("minecolonies:blockhutbuilder", [1, 64, 1], 1);
        let second = Building::new("minecolonies:blockhutfarmer", [2, 64, 2], 1);
        let hall = primed_hall_with_buildings(vec![first.clone(), second.clone()]);
        let mut draw = || 0;
        let written = tick_slow_with(
            &hall,
            499,
            &Watch::none(),
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_| true,
            &|_| false,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 0, "499 depuis l'amorce 0 : rien n'est dû");
        assert_eq!(
            buildings_of(&written.town_hall),
            vec![first, second],
            "sans tranche due, le balayage ne fait aucune passe"
        );
        assert!(written.buildings_removed.is_empty());
    }

    #[test]
    fn les_visiteurs_morts_sont_redemandes_sur_les_tranches_dues() {
        let (hall, ids) = primed_hall_with_two_visitors();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            1_000,
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_: i32| false,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2, "deux tranches dues entre 0 et 1 000");
        let mut expected = ids.clone();
        expected.sort_unstable();
        assert_eq!(
            written.visitor_plan.respawn, expected,
            "deux visiteurs sans entité vivante : deux respawn, sans doublon \
             par tranche (VisitorManager.java:327-336)"
        );
        assert!(
            written.visitor_plan.detach.is_empty(),
            "après relecture, aucune entité n'est attachée à détacher"
        );
        let store = store_in(&written.town_hall).expect("la mairie rendue garde colonyStore");
        assert_eq!(
            store.get(&crate::manager_07::visitors::TAG_VISIT_MANAGER.into()),
            store_in(&hall).and_then(|before| {
                before.get(&crate::manager_07::visitors::TAG_VISIT_MANAGER.into())
            }),
            "visitManager est réécrit dans le record rendu"
        );
        let colony = Colony::from_compound(store);
        assert_eq!(colony.id, 7, "le reste du record est intact");
        let mut reread = Visitors::new();
        reread.read(store, colony.id, &colony.dimension);
        for id in &ids {
            assert!(
                reread.get(*id).is_some(),
                "le visiteur {id} survit à l'aller-retour d'écriture"
            );
        }
    }

    #[test]
    fn sans_mairie_aucun_plan_visiteurs_ni_ecriture() {
        let mut hut = crate::hut::initial_data();
        hut.extend(crate::hut::with_colony(7, [10, 64, -10]));
        let mut draw = || 0;
        let written = tick_slow(
            &hut,
            1_000,
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_: i32| false,
            &mut draw,
        )
        .unwrap();
        assert_eq!(
            written.visitor_plan,
            TickPlan::default(),
            "sans colonyStore, pas de mairie : aucun plan (VisitorManager.java:329)"
        );
        assert_eq!(written.town_hall, hut, "le compound n'est pas touché");
    }

    #[test]
    fn zero_tranche_due_ne_touche_pas_visit_manager() {
        let (hall, _ids) = primed_hall_with_two_visitors();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            499,
            &[],
            None,
            None,
            None,
            None,
            0,
            0,
            &|_: i32| false,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 0, "499 : aucune tranche due");
        assert_eq!(written.visitor_plan, TickPlan::default());
        let key = crate::manager_07::visitors::TAG_VISIT_MANAGER.into();
        assert_eq!(
            store_in(&written.town_hall).and_then(|store| store.get(&key)),
            store_in(&hall).and_then(|store| store.get(&key)),
            "zéro tranche due : pas de relecture ni de renormalisation"
        );
    }

    #[test]
    fn un_enfant_du_record_fait_gagner_500_de_child_time_par_tranche_due() {
        let hall = primed_record_hall(&record_colony(&[false, true], 0));
        let (next, due) = advance_town_hall(&hall, 500);
        assert_eq!(due, 1);
        assert_eq!(
            child_time_of(&next),
            500,
            "un citoyen enfant du record : +MAX_TICKRATE (Colony.java:618-620)"
        );
        let (next, due) = advance_town_hall(&next, 1_000);
        assert_eq!(due, 1);
        assert_eq!(child_time_of(&next), 1_000, "une tranche de plus, 500 de plus");
        let (again, due) = advance_town_hall(&next, 1_000);
        assert_eq!(due, 0, "même game_time rejoué : pas de double comptage");
        assert_eq!(child_time_of(&again), 1_000);
    }

    #[test]
    fn sans_enfant_du_record_le_child_time_est_remis_a_zero() {
        let hall = primed_record_hall(&record_colony(&[false, false], 5_000));
        assert_eq!(
            child_time_of(&hall),
            5_000,
            "l'amorce à 0 ne doit rien : zéro tranche due"
        );
        let (next, due) = advance_town_hall(&hall, 500);
        assert_eq!(due, 1);
        assert_eq!(
            child_time_of(&next),
            0,
            "sans enfant, remis à zéro (Colony.java:618-624)"
        );
    }

    #[test]
    fn le_plafond_de_child_time_est_depasse_comme_java_pas_borne_a_70000() {
        let ceiling = crate::wire_tick::MAX_ADDITIONAL_CHILD_TIME;
        let hall = primed_record_hall(&record_colony(&[true], ceiling - 200));
        let (next, due) = advance_town_hall(&hall, 500);
        assert_eq!(due, 1);
        assert_eq!(
            child_time_of(&next),
            ceiling + 300,
            "69 800 + 500 = 70 300 : Java additionne tant qu'on est sous le \
             plafond (Colony.java:314, :618), il ne borne pas"
        );
        let (next, due) = advance_town_hall(&next, 1_000);
        assert_eq!(due, 1);
        assert_eq!(
            child_time_of(&next),
            0,
            "à la tranche suivante, au-dessus du plafond : remis à zéro (:622-624)"
        );
    }

    #[test]
    fn un_record_dans_la_liste_colonies_du_magasin_gagne_lui_aussi_500() {
        // La forme en jeu : `colonyStore` est le compound du magasin
        // (`manager::persist::write`), records dans sa liste `colonies`.
        let colony = record_colony(&[true], 0);
        let mut data = crate::hut::initial_data();
        data.extend(crate::hut::with_colony(7, [10, 64, -10]));
        data.insert(
            crate::wire_founding::KEY_STORE.into(),
            Tag::Compound(Compound::from([
                (
                    crate::manager::persist::KEY_COLONIES.into(),
                    crate::tile_entities::nbt::compound_list(vec![colony.to_compound()]),
                ),
                (
                    crate::manager::persist::KEY_MANAGER.into(),
                    Tag::Compound(Compound::from([(
                        crate::manager::persist::KEY_DIST.into(),
                        Tag::Byte(1),
                    )])),
                ),
            ])),
        );
        let hall = advance_town_hall(&data, 0).0;
        let (next, due) = advance_town_hall(&hall, 500);
        assert_eq!(due, 1);
        let written = store_in(&next).expect("la mairie garde son magasin");
        let records =
            crate::tile_entities::nbt::compounds(written, crate::manager::persist::KEY_COLONIES);
        assert_eq!(records.len(), 1);
        assert_eq!(
            Colony::from_compound(records[0]).additional_child_time,
            500,
            "le record de la liste a gagné sa tranche (Colony.java:618-620)"
        );
        assert!(
            matches!(
                written.get(&crate::manager::persist::KEY_MANAGER.into()),
                Some(Tag::Compound(_))
            ),
            "les autres clés du magasin ne sont pas touchées"
        );
        assert!(
            written.get(&KEY_CHILD_TIME.into()).is_none(),
            "childTime vit dans le record, pas au niveau du magasin"
        );
    }

    fn tavern_compound(budget: i32, guests: &[i32], foreign: bool) -> Compound {
        let mut data = Compound::from([
            (crate::hut::KEY_LEVEL.into(), Tag::Int(1)),
            (KEY_NOVISIT.into(), Tag::Int(budget)),
            (
                KEY_VISITORS.into(),
                crate::tile_entities::nbt::compound_list(
                    guests
                        .iter()
                        .map(|id| Compound::from([(KEY_VISITOR.into(), Tag::Int(*id))]))
                        .collect(),
                ),
            ),
        ]);
        if foreign {
            data.insert(
                "style".into(),
                Tag::String(crate::hut::STYLE_DEFAULT.into()),
            );
        }
        data
    }

    fn slow_scene() -> (Compound, Vec<Compound>, Compound, BarracksState) {
        // Amorçage à 0 : sans `slowTick`, la porte s'ancre sur la tranche
        // courante (`SlowGate::at`) et un premier passage à 500 ne doit rien.
        let hall = advance_town_hall(&town_hall(), 0).0;
        (
            hall,
            vec![Compound::from([(
                crate::tile_entities::grave::KEY_DECAY_TIMER.into(),
                Tag::Int(12_000),
            )])],
            tavern_compound(10_000, &[], false),
            BarracksState::new(true, false, 0, 5),
        )
    }

    /// Le compound d'une caserne ramassée par le slot, et la position où
    /// elle était : les deux que [`barracks_input`] remet au tick lent.
    fn barracks_compound() -> Compound {
        Compound::from([(
            crate::tile_entities::building::KEY_BUILDING_TYPE.into(),
            Tag::String("minecolonies:barracks".into()),
        )])
    }

    const BARRACKS_AT: [i32; 3] = [7, 64, -3];

    fn barracks_input(state: BarracksState) -> BarracksInput {
        BarracksInput {
            state,
            at: BARRACKS_AT,
            compound: barracks_compound(),
        }
    }

    #[test]
    fn tick_slow_avant_500_ne_declenche_aucun_dispatcher() {
        let (hall, graves, tavern, barracks) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            499,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 0, "499 : aucune tranche due");
        assert_eq!(written.graves, graves, "la tombe n'est pas réécrite");
        assert_eq!(written.tavern, Some(tavern), "la taverne non plus");
        assert_eq!(written.grave_ticks, vec![None]);
        assert!(written.tavern_steps.is_empty());
        assert!(written.barracks_transitions.is_empty());
        assert_eq!(
            written.barracks,
            Some(BarracksState::new(true, false, 0, 5)),
            "la caserne n'a pas payé avant la tranche"
        );
    }

    #[test]
    fn tick_slow_a_500_declenche_chaque_dispatcher_une_fois() {
        let (hall, graves, tavern, barracks) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            500,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1, "500 exactement : une tranche");
        // Tombe : un délai de 500 sur 12 000 (grave.rs, troncature comprise).
        assert_eq!(written.grave_ticks, vec![Some(Tick::Waiting)]);
        assert_eq!(
            crate::tile_entities::nbt::int(
                &written.graves[0],
                crate::tile_entities::grave::KEY_DECAY_TIMER,
            ),
            Some(11_500)
        );
        // Taverne : son compte à rebours ressort dans `novisit`.
        assert_eq!(written.tavern_steps, vec![TavernStep::Nothing]);
        assert_eq!(
            crate::tile_entities::nbt::int(written.tavern.as_ref().unwrap(), KEY_NOVISIT),
            Some(9_500)
        );
        // Caserne : payée une fois depuis le rack.
        assert_eq!(
            written.barracks_transitions,
            vec![BarracksTransition::PaidFromRack { spent: 5, left: 0 }]
        );
        assert!(written.barracks.unwrap().spies_enabled);
    }

    #[test]
    fn tick_slow_sur_un_saut_de_0_a_1000_declenche_deux_tranches() {
        let (hall, graves, tavern, barracks) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            1_000,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2, "rattrapage : les deux tranches franchies");
        assert_eq!(
            crate::tile_entities::nbt::int(
                &written.graves[0],
                crate::tile_entities::grave::KEY_DECAY_TIMER,
            ),
            Some(11_000),
            "la tombe a tické deux fois"
        );
        assert_eq!(written.tavern_steps.len(), 2);
        assert_eq!(
            crate::tile_entities::nbt::int(written.tavern.as_ref().unwrap(), KEY_NOVISIT),
            Some(9_000),
            "la taverne a perdu 500 par tranche"
        );
        assert_eq!(
            written.barracks_transitions,
            vec![
                BarracksTransition::PaidFromRack { spent: 5, left: 0 },
                BarracksTransition::Nothing,
            ],
            "la caserne a tické deux fois : payée à la première, armée à la seconde"
        );
    }

    #[test]
    fn tick_slow_joue_chaque_tranche_une_seule_fois_meme_rejoue() {
        let (mut hall, graves, tavern, barracks) = slow_scene();
        let mut draw = || 0;
        let mut call = |hall: &Compound, game_time: u64| {
            tick_slow(
                hall,
                game_time,
                &graves,
                Some(&tavern),
                Some(barracks_input(barracks)),
                None,
                None,
                0,
                20,
                &everyone,
                &mut draw,
            )
            .unwrap()
        };
        let first = call(&hall, 500);
        assert_eq!(first.dues, 1);
        hall = first.town_hall;
        let replay = call(&hall, 500);
        assert_eq!(
            replay.dues, 0,
            "même game_time : la garde de la mairie tient"
        );
        assert!(replay.tavern_steps.is_empty());
        assert_eq!(replay.graves, graves, "les tombes ne sont pas retickées");
        let next = call(&hall, 1_000);
        assert_eq!(next.dues, 1, "la tranche suivante tire à son tour");
    }

    #[test]
    fn tick_slow_tombe_supprimee_arrete_ses_tranches_sans_toucher_au_reste() {
        let (hall, _, tavern, barracks) = slow_scene();
        let graves = vec![Compound::from([
            (
                crate::tile_entities::grave::KEY_DECAY_TIMER.into(),
                Tag::Int(400),
            ),
            (
                crate::tile_entities::grave::KEY_DECAYED.into(),
                crate::tile_entities::nbt::boolean_tag(true),
            ),
        ])];
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            1_000,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2);
        assert_eq!(
            written.grave_ticks,
            vec![Some(Tick::Removed)],
            "déjà décomposée à 400, la première tranche la supprime et arrête"
        );
        assert_eq!(
            written.tavern_steps.len(),
            2,
            "la taverne joue ses deux tranches malgré la tombe"
        );
    }

    #[test]
    fn tick_slow_relance_la_taverne_dans_l_ordre_de_java() {
        // L'ordre observable : dans le tick de la taverne, l'élagage des
        // invités (`alive`) précède le tirage de l'arrivée (`draw`), et les
        // effets des trois dispatchers sont ceux des deux tranches dues.
        // Entre dispatchers, l'ordre est celui du corps de la fonction
        // (bâtiments puis tombes, Colony.java:494-495) : ils n'ont aucun
        // effet commun, donc aucun autre signal n'existe.
        use std::cell::RefCell;
        let log = RefCell::new(Vec::<String>::new());
        let alive = |id: i32| {
            log.borrow_mut().push(format!("alive:{id}"));
            true
        };
        let mut draw = || {
            log.borrow_mut().push("draw".to_string());
            7
        };
        let (hall, graves, _, barracks) = slow_scene();
        // 400 restants : la première tranche décrémente à -100 et fait
        // arriver un invité (tirage), la seconde redécrémente le nouveau délai.
        let tavern = tavern_compound(400, &[7], true);
        let written = tick_slow(
            &hall,
            1_000,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            20,
            &alive,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2);
        assert_eq!(
            *log.borrow(),
            vec![
                "alive:7".to_string(),
                "draw".to_string(),
                "alive:7".to_string()
            ],
            "élagage avant tirage, une passe par tranche"
        );
        assert_eq!(
            written.tavern_steps[0],
            TavernStep::Arrive {
                next: 7 + 6000 * 10 / 20
            },
            "le délai suit la formule de Java (:165-166)"
        );
        let written_tavern = written.tavern.as_ref().unwrap();
        assert_eq!(
            tavern_from_compound(written_tavern).guests(),
            [7],
            "l'invité vivant est conservé au compound"
        );
        assert!(
            written_tavern.contains_key(&"style".into()),
            "une clé étrangère survit à la réécriture"
        );
        assert_eq!(
            crate::tile_entities::grave::Grave::from_compound(&written.graves[0]).timer(),
            11_000,
            "la tombe a joué ses deux tranches dans le même passage"
        );
        assert_eq!(written.barracks_transitions.len(), 2);
    }

    #[test]
    fn tick_slow_propage_le_refus_de_la_taverne() {
        let (hall, graves, _, barracks) = slow_scene();
        // Compte à rebours épuisé et plafond nul : l'arrivée refuse (:165
        // diviserait par zéro), et le refus remonte au lieu d'écrire.
        let tavern = tavern_compound(0, &[], false);
        let mut draw = || 0;
        let refused = tick_slow(
            &hall,
            500,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            0,
            &everyone,
            &mut draw,
        );
        // `unwrap_err` plutôt que comparer le `Result` entier : `SlowWritten`
        // n'est plus `PartialEq` depuis que `Lifecycle` y est entré (:392-394),
        // et seule la variante d'erreur est l'attente ici.
        assert_eq!(
            refused.unwrap_err(),
            TavernRefusal::NoCitizenCap { cap: 0 },
            "aucun compound réputé écrit quand la taverne refuse"
        );
    }

    #[test]
    fn tick_slow_sans_taverne_ni_caserne_ne_fabrique_rien() {
        let (hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall, 500, &graves, None, None, None, None, 0, 20, &everyone, &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1);
        assert_eq!(written.tavern, None);
        assert_eq!(written.barracks, None);
        assert_eq!(written.barracks_at, None, "sans caserne, aucune position rendue");
        assert_eq!(
            written.barracks_compound, None,
            "sans caserne, aucun compound rendu"
        );
        assert!(written.raids.is_none());
        assert!(written.tavern_steps.is_empty());
        assert!(written.barracks_transitions.is_empty());
        assert!(written.raid_steps.is_empty());
    }

    fn raids_with(status: RaidStatus) -> (Lifecycle, i32) {
        let mut lifecycle = Lifecycle::new();
        let id = lifecycle.take_id();
        lifecycle
            .add(Raid::new(id, "minecolonies:pirate_raid"))
            .unwrap();
        lifecycle.set_status(id, status).unwrap();
        (lifecycle, id)
    }

    #[test]
    fn tick_slow_taverne_et_caserne_la_position_de_la_caserne_arrive_au_tick_lent() {
        let (hall, graves, tavern, barracks) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            500,
            &graves,
            Some(&tavern),
            Some(barracks_input(barracks)),
            None,
            None,
            10,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1, "une tranche due pour les deux bâtiments");
        assert_eq!(
            written.barracks_at,
            Some(BARRACKS_AT),
            "la position ramassée par le slot arrive au tick lent et en revient"
        );
        assert_eq!(
            written.barracks_compound,
            Some(barracks_compound()),
            "le compound de la caserne traverse inchangé pendant que la taverne est réécrite"
        );
        assert_eq!(
            crate::tile_entities::nbt::int(written.tavern.as_ref().unwrap(), KEY_NOVISIT),
            Some(9_500),
            "la taverne du même passage a bien tické"
        );
        assert_eq!(
            written.barracks_transitions,
            vec![BarracksTransition::PaidFromRack { spent: 5, left: 0 }],
            "et la caserne aussi, à sa position rendue"
        );
    }

    #[test]
    fn tick_slow_raid_actif_rend_raiding_vrai_au_tick_de_caserne() {
        let (hall, graves, _, _) = slow_scene();
        let (raids, id) = raids_with(RaidStatus::Progressing);
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            500,
            &graves,
            None,
            Some(barracks_input(BarracksState::new(false, false, 0, 5))),
            Some(raids),
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(
            written.barracks_transitions,
            vec![BarracksTransition::PaidFromRack { spent: 5, left: 0 }],
            "raiding recalculé vrai depuis le raid actif : la caserne paie ses espions"
        );
        assert_eq!(
            written.barracks,
            Some(BarracksState::new(true, true, 0, 0)),
            "l'état rendu porte raiding vrai, espions armés, rack vidé"
        );
        assert_eq!(
            written.raids.unwrap().status(id),
            Some(RaidStatus::Progressing),
            "le raid actif reste dans le Lifecycle rendu"
        );
    }

    #[test]
    fn tick_slow_lifecycle_vide_rend_raiding_faux() {
        // Le cas de production : `Lifecycle::add` n'a d'appelant qu'en test,
        // donc le Lifecycle passé est vide et l'ancien `raiding` figé tombe.
        let (hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            500,
            &graves,
            None,
            Some(barracks_input(BarracksState::new(true, true, 0, 5))),
            Some(Lifecycle::new()),
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(
            written.barracks_transitions,
            vec![BarracksTransition::SpiesDisabled],
            "sans raid actif, le tick de caserne désarme les espions"
        );
        assert_eq!(
            written.barracks,
            Some(BarracksState::new(false, false, 0, 5)),
            "le Lifecycle vide rend raiding faux, rack et joueur intacts"
        );
    }

    #[test]
    fn tick_slow_raids_done_disparait_a_la_premiere_tranche_et_ne_revient_pas() {
        let (hall, graves, _, _) = slow_scene();
        let (raids, id) = raids_with(RaidStatus::Done);
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            1_000,
            &graves,
            None,
            None,
            Some(raids),
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2, "deux tranches dues");
        assert_eq!(
            written.raid_steps,
            vec![RaidStep::Finished { raid: id }],
            "fini à la première tranche, absent à la seconde"
        );
        let lifecycle = written.raids.unwrap();
        assert_eq!(lifecycle.status(id), None);
        assert!(lifecycle.is_empty());
    }

    #[test]
    fn tick_slow_raids_starting_reste_et_est_rendu_une_fois_par_tranche() {
        let (hall, graves, _, _) = slow_scene();
        let (raids, id) = raids_with(RaidStatus::Starting);
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            1_000,
            &graves,
            None,
            None,
            Some(raids),
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 2);
        assert_eq!(
            written.raid_steps,
            vec![
                RaidStep::Started { raid: id },
                RaidStep::Started { raid: id }
            ],
            "un pas par tranche due pour ce raid, dans l'ordre"
        );
        assert_eq!(
            written.raids.unwrap().status(id),
            Some(RaidStatus::Starting),
            "STARTING reste dans le Lifecycle"
        );
    }

    #[test]
    fn tick_slow_raids_zero_tranche_ne_touche_pas_le_lifecycle() {
        let (hall, graves, _, _) = slow_scene();
        let (raids, id) = raids_with(RaidStatus::Done);
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            499,
            &graves,
            None,
            None,
            Some(raids),
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 0, "avant 500 : aucune tranche due");
        assert!(written.raid_steps.is_empty(), "aucun pas sans tranche due");
        assert_eq!(
            written.raids.unwrap().status(id),
            Some(RaidStatus::Done),
            "un DONE non tické n'est ni fini ni retiré"
        );
    }

    #[test]
    fn tick_slow_raids_none_ne_rend_aucun_pas() {
        let (hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let written = tick_slow(
            &hall,
            500,
            &graves,
            None,
            None,
            None,
            None,
            0,
            20,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1, "la tranche est due, mais sans raids");
        assert!(written.raids.is_none());
        assert!(written.raid_steps.is_empty());
    }

    /// Un gestionnaire à un tick du `Refresh` : douze `on_tick` directs
    /// descendent `entities` de `ENTITY_TIMER` (6 000) à 0 par pas de
    /// `TIER_TICK` (500), sans jamais passer sous zéro
    /// (`CitizenManager.java:587-591`, `citizens.rs:541-545`). `move_in`
    /// faux (défaut) : le pas `Spawn` ne bouge pas `spawn`.
    fn citizen_manager_at_refresh() -> CitizenManager {
        let mut manager = CitizenManager::new();
        let phase = Phase {
            has_town_hall: true,
            ..Phase::default()
        };
        for _ in 0..12 {
            assert!(manager.on_tick(phase).is_empty());
        }
        manager
    }

    #[test]
    fn tick_slow_tranche_due_rend_exactement_un_refresh_et_avance_entities() {
        let (hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let primed = citizen_manager_at_refresh();
        let mut expected = primed.clone();
        assert_eq!(
            expected.on_tick(Phase {
                has_town_hall: true,
                ..Phase::default()
            }),
            vec![CitizenEffect::Refresh],
            "le tick manuel depuis entities == 0 sort le Refresh (:587-591)"
        );
        let written = tick_slow(
            &hall,
            500,
            &graves,
            None,
            None,
            None,
            Some(primed),
            0,
            0,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 1, "500 : une tranche due");
        assert_eq!(
            written.citizen_effects,
            vec![CitizenEffect::Refresh],
            "exactement un Refresh pour une tranche due"
        );
        assert_eq!(
            written.citizen_manager,
            Some(expected),
            "entities a subi exactement un pas de TIER_TICK : les champs sont \
             privés, l'égalité au gestionnaire tické manuellement une fois \
             en est la preuve observable"
        );
    }

    #[test]
    fn tick_slow_zero_tranche_ne_touche_pas_le_gestionnaire() {
        let (hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let primed = citizen_manager_at_refresh();
        let written = tick_slow(
            &hall,
            499,
            &graves,
            None,
            None,
            None,
            Some(primed.clone()),
            0,
            0,
            &everyone,
            &mut draw,
        )
        .unwrap();
        assert_eq!(written.dues, 0, "499 : aucune tranche due");
        assert!(
            written.citizen_effects.is_empty(),
            "aucun effet sans tranche due"
        );
        assert_eq!(
            written.citizen_manager,
            Some(primed),
            "état rendu identique : un tick depuis entities == 0 aurait \
             rendu Refresh et réarmé le compteur"
        );
    }

    #[test]
    fn tick_slow_gestionnaire_reinjecte_continue_de_compter_sans_repartir_a_zero() {
        let (mut hall, graves, _, _) = slow_scene();
        let mut draw = || 0;
        let mut manager = Some(CitizenManager::new());
        let mut all_effects = Vec::new();
        for step in 1..=13u64 {
            let written = tick_slow(
                &hall,
                step * 500,
                &graves,
                None,
                None,
                None,
                manager,
                0,
                0,
                &everyone,
                &mut draw,
            )
            .unwrap();
            assert_eq!(written.dues, 1, "passage {step} : une tranche due");
            all_effects.extend(written.citizen_effects.iter().copied());
            hall = written.town_hall;
            manager = written.citizen_manager;
        }
        assert_eq!(
            all_effects,
            vec![CitizenEffect::Refresh],
            "le Refresh ne sort qu'au 13e passage (13 × 500 = 6 500) : si \
             l'état repartait de Manager::default() à chaque passage, \
             entities redescendrait de 6 000 à 5 500 sans jamais passer \
             sous zéro"
        );
        assert_eq!(
            manager,
            Some(CitizenManager::new()),
            "après le Refresh, entities est réarmé à ENTITY_TIMER \
             (citizens.rs:542-544) : égalité au gestionnaire neuf"
        );
    }
}
