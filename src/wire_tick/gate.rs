//! La porte : dans quel état est la colonie, et donc ce qui a le droit de tourner.
//!
//! Référence Java : `Colony.updateState` (`core/colony/Colony.java:419-440`), la
//! transition `Step::State` de la machine (`:393-395`), et les trois états de
//! `api/colony/ColonyState.java:13-26`.
//!
//! **Pourquoi cette porte est dans l'aiguillage et pas ailleurs.** Le choix de
//! l'état décide de **quelle liste** la machine parcourt : `INACTIVE` n'a que
//! `updateState` (`:393`), `UNLOADED` a `updateState` et `worldTickUnloaded`
//! (`:394`, `:411`), `ACTIVE` a les neuf autres (`:395-410`). Un port qui
//! appellerait les neuf pas sans cette porte ferait tourner une colonie que
//! personne ne regarde, ce que Java ne fait pas.
//!
//! L'état lui-même est [`crate::colony_world::State`], déjà porté avec ses trois
//! valeurs et `is_active()` ; ce fichier n'ajoute que la **transition**, qui
//! manquait, et le seuil de chunks qu'elle lit.

use crate::colony_world::State;
use crate::manager::lifecycle::Attendance;

/// Le seuil de chunks chargés de `Colony.java:427` : `loadedChunks.size() > 40`,
/// **strictement** plus grand. Quarante chunks et un joueur important ne suffisent
/// pas à activer une colonie ; quarante-et-un suffisent.
pub const ACTIVE_CHUNKS: usize = 40;

/// Les quatre faits que `updateState` lit, remplis par l'appelant qui a le monde.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustif : les quatre lectures de Colony.java:427-433
pub struct Watch {
    /// `packageManager.getCloseSubscribers().size()` (`:427`) : les joueurs assez
    /// proches pour que leur client reçoive la colonie.
    pub close: usize,
    /// `getImportantColonyPlayers().size()` (`:427`, `:433`) : ceux qui ont un
    /// droit sur la colonie, où qu'ils soient.
    pub important: usize,
    /// `loadedChunks.size()` (`:427`) : les chunks que la colonie force.
    pub loaded_chunks: usize,
    /// `forceLoadTimer` (`:433`) : les ticks restants d'un chargement forcé.
    pub force_load: i32,
}

impl Watch {
    /// Une colonie que personne ne regarde : aucun abonné, aucun chunk forcé.
    pub fn none() -> Watch {
        Watch::default()
    }
}

/// **`updateState`, une ligne pour une ligne** (`:419-440`).
///
/// L'ordre compte et le test le prouve : un monde absent rend `INACTIVE` **avant**
/// que le compteur d'absence ne bouge (`:421-425`), et `ACTIVE` se teste avant
/// `UNLOADED` — une colonie qui a un abonné proche est active, même si elle a
/// aussi des joueurs importants.
///
/// `away` est le compteur d'absence déjà porté
/// ([`crate::manager::lifecycle::Attendance`], `updateAwayTime` à `:425`) ; il
/// n'avance que sur ce pas, c'est-à-dire toutes les cent ticks (`:393-395`).
pub fn update_state(level_present: bool, watch: &Watch, away: &mut Attendance) -> State {
    if !level_present {
        return State::Inactive; // :421-424
    }
    // :425 — `packageManager.updateAwayTime()`, avant les deux tests.
    away.update(watch.important > 0);

    // :427-431 — un abonné proche, ou assez de chunks forcés **et** quelqu'un
    // d'important pour les vouloir.
    if watch.close > 0 || (watch.loaded_chunks > ACTIVE_CHUNKS && watch.important > 0) {
        return State::Active;
    }

    // :433-437 — plus personne à proximité, mais un ayant droit ou un chargement
    // forcé : les chunks restent, les métiers non.
    if watch.important > 0 || watch.force_load > 0 {
        return State::Unloaded;
    }

    State::Inactive // :439
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_monde_absent_rend_inactive_sans_toucher_au_compteur_d_absence() {
        let mut away = Attendance::new();
        let state = update_state(false, &Watch::none(), &mut away);
        assert_eq!(state, State::Inactive, "Colony.java:421-423");
        assert_eq!(away.ticks(), 0, ":425 n'est pas atteint quand le monde manque");
    }

    #[test]
    fn un_seul_abonne_proche_suffit_a_activer_la_colonie() {
        let watch = Watch {
            close: 1,
            ..Watch::none()
        };
        let mut away = Attendance::new();
        assert_eq!(update_state(true, &watch, &mut away), State::Active, ":427");
    }

    #[test]
    fn quarante_et_un_chunks_ne_suffisent_pas_sans_ayant_droit() {
        let mut away = Attendance::new();
        let alone = Watch {
            loaded_chunks: 41,
            ..Watch::none()
        };
        assert_eq!(
            update_state(true, &alone, &mut away),
            State::Inactive,
            ":427 exige aussi importantColonyPlayers"
        );
        let watched = Watch {
            loaded_chunks: 41,
            important: 1,
            ..Watch::none()
        };
        assert_eq!(update_state(true, &watched, &mut away), State::Active);
    }

    #[test]
    fn le_seuil_de_quarante_est_strict() {
        let at_the_edge = Watch {
            loaded_chunks: ACTIVE_CHUNKS,
            important: 1,
            ..Watch::none()
        };
        let mut away = Attendance::new();
        assert_eq!(
            update_state(true, &at_the_edge, &mut away),
            State::Unloaded,
            "quarante chunks ne sont pas « plus de quarante » (:427) ; l'ayant droit garde UNLOADED (:433)"
        );
    }

    #[test]
    fn un_chargement_force_ou_un_ayant_droit_donne_unloaded_sinon_inactive() {
        let mut away = Attendance::new();
        assert_eq!(
            update_state(true, &Watch::none(), &mut away),
            State::Inactive,
            ":439"
        );
        let forced = Watch {
            force_load: 1,
            ..Watch::none()
        };
        assert_eq!(update_state(true, &forced, &mut away), State::Unloaded, ":433");
        let absentee = Watch {
            important: 1,
            ..Watch::none()
        };
        assert_eq!(update_state(true, &absentee, &mut away), State::Unloaded);
    }
}
