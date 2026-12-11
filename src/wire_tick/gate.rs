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

use crate::colony::permissions::Members;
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

/// **Les abonnés, relevés sur les joueurs en ligne** — ce que Java tient en deux
/// ensembles (`ColonyPackageManager.java:35`, `:40`) et que [`update_state`]
/// lit en tailles.
///
/// `players` est la liste des joueurs en ligne, chacun une fois, avec sa
/// position en blocs (`None` quand le monde ne la donne pas). `owns_chunk` est
/// le test d'appartenance du chunk de cette colonie : **Java n'a aucun rayon** —
/// un abonné est « proche » quand il se tient dans un chunk que la colonie
/// possède. L'événement d'entrée de chunk l'y inscrit
/// (`EventHandler.onEnteringChunk`, `:394`, sur
/// `chunkCapData.getOwningColony()`), et le ménage le retire dès que
/// `ColonyUtils.getOwningColony(chunk) != colony.getID()`
/// (`ColonyPackageManager.updateClosePlayers`, `:134-137`). Le prédicat est
/// donc fourni par l'appelant qui a le livre des claims ; ce module ne devine
/// aucune distance.
///
/// `important` est l'autre ensemble, sans condition de lieu : à la connexion,
/// Java inscrit tout joueur dont le rang est un rang de gestionnaire
/// (`EventHandler.onPlayerEnterWorld`, `:476` :
/// `getRank(player).isColonyManager()`). Dans les rangs de série, ce sont
/// `Owner` et `Officer` — `Officer` pose le drapeau
/// (`Permissions.java:191`) et `Owner` l'atteint par le fall-through du
/// switch (`Permissions.java:175-191`), ce que [`crate::colony::permissions::Rank::is_manager`]
/// porte déjà. Un membre `Friend` ou hôte en ligne ne compte donc pas ici.
///
/// `loaded_chunks` et `force_load` restent à zéro : les tickets de chunk ne
/// sont pas posés (ticket T-0232, « ce que ce ticket ne fait pas »).
pub fn watch_from_players(
    players: &[(u128, Option<[i32; 3]>)],
    members: &Members,
    owns_chunk: &dyn Fn([i32; 3]) -> bool,
) -> Watch {
    let mut watch = Watch::none();
    for &(uuid, at) in players {
        // « Proche » : dans un chunk de la colonie, quel que soit le rang —
        // l'événement d'entrée de chunk ne regarde pas les droits.
        if let Some(at) = at {
            if owns_chunk(at) {
                watch.close += 1;
            }
        }
        // « Important » : un gestionnaire en ligne, où qu'il soit, et sans
        // position connue il compte quand même — l'inscription se fait à la
        // connexion, pas à l'entrée d'un chunk.
        if members.contains(uuid) && members.rank_of(uuid).is_manager() {
            watch.important += 1;
        }
    }
    watch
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
    use crate::colony::permissions::Rank;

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
    fn watch_from_players_separe_proches_et_gestionnaires_comme_java() {
        // Propriétaire=1, officiers=2 et 6, amie=3, étrangère=9 (hors liste).
        let mut members = Members::with_owner(1);
        members.set(2, Rank::Officer);
        members.set(3, Rank::Friend);
        members.set(6, Rank::Officer);
        // Le chunk possédé, en bloc : le carré [0,16) x [0,16) du stub de
        // livre des claims — le prédicat est l'appartenance, pas un rayon.
        let owns = |at: [i32; 3]| (0..16).contains(&at[0]) && (0..16).contains(&at[2]);
        let players = [
            (1_u128, Some([8, 64, 8])),       // dans le chunk : proche + important
            (2_u128, Some([1_000, 64, 8])),   // dehors : important seul (à la connexion)
            (3_u128, Some([8, 64, 8])),       // dehors des droits, dedans le chunk : proche seul
            (9_u128, Some([8, 64, 8])),       // hors colonie, dans le chunk : proche seul
            (6_u128, None),                   // position inconnue : important seul
            (7_u128, Some([1_000, 64, 8])),   // ni membre ni proche : rien
        ];
        let watch = watch_from_players(&players, &members, &owns);
        assert_eq!(
            watch,
            Watch {
                close: 3,
                important: 3,
                loaded_chunks: 0,
                force_load: 0,
            },
            "EventHandler.java:394 (proche = chunk possédé) et :476 (important = isColonyManager)"
        );
    }

    #[test]
    fn watch_from_players_sans_joueur_rend_personne() {
        let members = Members::with_owner(1);
        assert_eq!(
            watch_from_players(&[], &members, &|_| true),
            Watch::none(),
            "aucun joueur en ligne : la colonie n'est regardée par personne"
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
