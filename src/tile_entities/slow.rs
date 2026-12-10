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
//! **Trois dispatchers, aucune règle nouvelle.** [`tick_grave`] appelle
//! `Grave::on_colony_tick(500.0)` une fois par tranche due (troncature de Java
//! comprise, dans `grave.rs`) ; [`tick_tavern`] appelle `Tavern::tick` une
//! fois par tranche (le compte à rebours d'arrivée perd 500 à chaque appel) ;
//! [`tick_barracks`] appelle `spies::State::tick` une fois par tranche (la
//! caserne paie ses espions depuis le rack). Les règles de `tavern.rs` et
//! `spies.rs` ne changent pas : elles sont seulement appelées, ce qu'elles
//! n'étaient pas avant ce fichier (zéro appelant pour les trois).
//!
//! **Ce qui n'est pas branché ici.** Le slot de boucle (`src/loops/hut_tick.rs`,
//! hors du périmètre de ce ticket) jette encore le `Plan` de
//! `tick_town_hall` au lieu d'appeler [`advance_town_hall`] puis ces
//! dispatchers : le chemin est complet et testé, son appelant de boucle est
//! la ligne suivante, dans un fichier que ce ticket ne possède pas.

use mod_api::{Compound, Tag};

use super::grave::{Grave, Tick as GraveTick};
use crate::ui_window_08::spies::{State as BarracksState, Transition as BarracksTransition};
use crate::visitors::tavern::{Refusal as TavernRefusal, Step as TavernStep, Tavern};
use crate::wire_tick::hut::store_in;
use crate::wire_tick::tick_town_hall;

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
/// la colonie par `wire_tick::tick_town_hall` — compound sans `colonyStore`
/// inchangé et zéro tranche due, même `game_time` deux fois de suite tiré
/// une seule fois — puis avance notre tranche de `game_time` dans le
/// compound rendu.
///
/// Sans sous-clé `slowTick` (mairie jamais passée par ici), la porte
/// s'ancre sur la tranche courante ([`SlowGate::at`]) : une colonie fondée
/// à `game_time` loin de zéro ne rattrape pas les tranches du monde entier,
/// et sa première échéance est le prochain multiple de 500.
pub fn advance_town_hall(data: &Compound, game_time: u64) -> (Compound, u64) {
    if store_in(data).is_none() {
        return (data.clone(), 0);
    }
    let (mut updated, _plan) = tick_town_hall(data, game_time);
    let mut gate = gate_in(&updated).unwrap_or_else(|| SlowGate::at(game_time));
    let due = gate.advance(game_time);
    for (key, tag) in gate.merge() {
        updated.insert(key, tag);
    }
    (updated, due)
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
/// (`TavernBuildingModule.java:157-160`). `draw` est tiré frais à chaque
/// tranche, comme le `nextInt(3000)` de Java à chaque arrivée (`:165`).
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
        steps.push(tavern.tick(citizens, cap, alive, draw())?);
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

#[cfg(test)]
mod tests {
    use super::*;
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
}
