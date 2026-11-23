//! Ce qu'il reste des huttes d'une colonie quand l'hôtel de ville a disparu.
//!
//! Référence Java : `core/colony/Colony.java:349-363` (le centre d'une colonie **est**
//! la position de son hôtel de ville), `core/blocks/huts/BlockHutTownHall.java:57-127`
//! (le compteur de coups et `validTownHallBreak`), `:150-153` (`getValidBreak`),
//! `core/colony/permissions/ColonyPermissionEventHandler.java:214-265` (le
//! `BlockEvent.BreakEvent`) : `:236-238` **annule** la casse d'un hôtel de ville qui
//! n'est pas « valide » et dont l'auteur n'est pas en créatif, `:250` fait
//! `building.destroy()`, et `:254` ne supprime la colonie **qu'en mode pvp**
//! (`IColonyManager.deleteColonyByWorld`).
//!
//! # Deux réponses, et le port n'a que la pire
//!
//! **En Java, casser l'hôtel de ville ne casse pas la colonie.** Le compound de la
//! colonie est un **fichier** (`api/util/constant/ColonyManagerConstants.java:21` pour
//! `colonies.dat`, `:41` pour le `colony%s.dat` de chaque colonie, écrit par
//! `core/util/BackUpHelper.java:347`) ; `building.destroy()` retire un bâtiment, et le
//! fichier garde l'identité, le roster, la recherche et les permissions. Un nouvel
//! hôtel de ville peut être posé — `BlockHutTownHall.java:219-234` refuse un **second**
//! hôtel de ville, ce qui suppose que le premier peut manquer. Et la casse est d'ailleurs
//! protégée par défaut (`:236-238`).
//!
//! **Dans ce port, la colonie *est* le compound du block entity.** Le détruire détruit
//! la colonie : il n'y a pas de fichier derrière, pas de reprise sur le fichier de
//! secours (`core/colony/IColonyManagerCapability.java:166-175` et
//! `core/util/BackUpHelper.java:175-192` pour le manager, `BackUpHelper.java:413-461`
//! pour une colonie), et aucune primitive du SDK ne lit la sauvegarde du monde. Les
//! huttes survivent avec leur lien — `{colony: 7, main: {x,y,z}}` (`src/hut.rs:51-56`)
//! — et ce lien ne mène plus à rien. Ce fichier nomme cet état au lieu de le laisser
//! arriver en silence, et [`fate`] est la phrase qu'un appelant peut afficher.
//!
//! **Pourquoi une lecture séparée de celle de `crate::wiring`.** `wiring::colony_of`
//! répond à « la colonie de **cette** hutte », et rend la colonie entière : elle lit un
//! compound, construit un `Colony`, et le fait pour une hutte à la fois. Ici la question
//! est l'inverse et porte sur **toutes** les huttes d'un coup, avec une seule chose à
//! savoir par hutte : le lien tient-il ? Un entier suffit, et c'est ce que
//! [`super::standing_at`] rend. Les trois conditions sont les mêmes que celles de
//! `wiring::colony_of` — un id, une position, et l'égalité des deux — et une hutte dont
//! l'une manque n'est pas « debout » de deux façons différentes.

use crate::hut;

/// Ce que le lien d'une hutte mène à, une fois la question posée au monde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les quatre réponses que deux clés et un id permettent
pub enum Link {
    /// Les deux clés sont là et l'enregistrement à `main` répond l'id promis.
    Standing { colony: i32 },
    /// Les deux clés sont là, et rien ne répond à `main` **pour cet id** : plus de
    /// block entity (hôtel de ville cassé), un autre endroit, une autre colonie, ou un
    /// chunk qui ne répond pas. C'est l'état d'après la casse.
    Dangling { colony: i32, main: [i32; 3] },
    /// La hutte nomme une colonie et pas l'endroit où elle se tient : un lien à moitié
    /// écrit, qui ne peut pas être suivi. `hut::State` le permet (`main` est
    /// `Option`), donc ce fichier le nomme au lieu de le confondre avec « aucune
    /// colonie ».
    HalfWritten { colony: i32 },
    /// La hutte n'appartient à aucune colonie : `colony` absent, ou `0`
    /// (`hut::colony_of` lit les deux comme « aucun lien »).
    Free,
}

impl Link {
    /// L'id de la colonie nommée, quand il y en a un.
    pub fn colony(&self) -> Option<i32> {
        match self {
            Self::Standing { colony }
            | Self::Dangling { colony, .. }
            | Self::HalfWritten { colony } => Some(*colony),
            Self::Free => None,
        }
    }

    /// Si le lien mène à un enregistrement qui existe : la seule question que
    /// « casser l'hôtel de ville » fait basculer de `true` à `false`.
    pub fn holds(&self) -> bool {
        matches!(self, Self::Standing { .. })
    }
}

/// Le lien d'une hutte, jugé contre ce que le monde répond à `main`.
///
/// `record` est la question posée à une position : l'id de la colonie qui y répond,
/// ou `None`. [`super::standing_at`] est l'implémentation qui lit le monde ;
/// `link_of` la prend en paramètre pour que la règle se prouve sans lui.
pub fn link_of(state: &hut::State, record: impl FnOnce([i32; 3]) -> Option<i32>) -> Link {
    let Some(colony) = state.colony else {
        return Link::Free;
    };
    let Some(main) = state.main else {
        return Link::HalfWritten { colony };
    };
    match record(main) {
        Some(found) if found == colony => Link::Standing { colony },
        _ => Link::Dangling { colony, main },
    }
}

/// Ce que le monde répond de toutes les huttes d'une colonie, compté.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustif : le compte de quatre réponses, fermé exprès
pub struct Aftermath {
    /// Les huttes dont le lien tient encore : la colonie n'a pas perdu son ancre.
    pub standing: usize,
    /// Les huttes orphelines, avec la position de la **hutte** et l'id qu'elle réclame.
    /// C'est la liste à montrer quand on demande « qui reste debout, et pour qui ? ».
    pub dangling: Vec<([i32; 3], i32)>,
    /// Les huttes dont le lien est à moitié écrit, avec l'id qu'elles nomment.
    pub half_written: Vec<([i32; 3], i32)>,
    /// Les huttes qui n'appartiennent à personne : elles ne comptent pas comme
    /// orphelines, elles n'ont jamais eu de colonie.
    pub free: usize,
}

/// Le relevé de toutes les huttes : un lien par position de hutte.
///
/// L'ordre des huttes est celui qu'on donne ; `record` est appelé une fois par lien
/// qui a un `main`, et pas du tout pour une hutte libre — une hutte libre ne fait lire
/// aucune position.
pub fn survey(
    huts: impl IntoIterator<Item = ([i32; 3], hut::State)>,
    record: impl Fn([i32; 3]) -> Option<i32>,
) -> Aftermath {
    let mut aftermath = Aftermath::default();
    for (at, state) in huts {
        match link_of(&state, &record) {
            Link::Standing { .. } => aftermath.standing += 1,
            // La position gardée est celle de la **hutte** : celle de l'ancre est déjà
            // dans son lien, et un relevé qui les mélange ferait deux listes à trier.
            Link::Dangling { colony, main: _ } => aftermath.dangling.push((at, colony)),
            Link::HalfWritten { colony } => aftermath.half_written.push((at, colony)),
            Link::Free => aftermath.free += 1,
        }
    }
    aftermath
}

/// La phrase qu'on peut donner à un joueur, ou à un journal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustif : les trois issues possibles d'un relevé
pub enum Fate {
    /// Au moins une hutte tient encore : l'enregistrement est là. Ce n'est pas une
    /// preuve que c'est *la* colonie de chaque hutte, seulement qu'une ancre répond.
    Held { huts: usize },
    /// Aucune hutte ne tient, et au moins une nommait une colonie : **la colonie est
    /// perdue** (voir l'en-tête). `huts` est le nombre de huttes qui la réclament.
    Orphaned { huts: usize },
    /// Aucune hutte ne nommait quoi que ce soit : il n'y a rien à constater.
    Empty,
}

/// Ce qu'il reste d'une colonie, à partir du relevé seul.
///
/// **Aucun appel au monde** : la décision est déjà prise par [`survey`], et deux
/// réponses différentes seraient deux vérités.
pub fn fate(of: &Aftermath) -> Fate {
    if of.standing > 0 {
        return Fate::Held { huts: of.standing };
    }
    let orphans = of.dangling.len() + of.half_written.len();
    if orphans > 0 {
        return Fate::Orphaned { huts: orphans };
    }
    Fate::Empty
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{Compound, Tag};

    const HALL: [i32; 3] = [10, 64, -20];
    const HUT: [i32; 3] = [16, 64, -20];
    const OTHER: [i32; 3] = [4, 64, -20];

    /// Une hutte liée à la colonie `colony`, qui croit que son enregistrement se tient
    /// à `main`.
    fn linked(colony: i32, main: [i32; 3]) -> hut::State {
        let data = Compound::from([
            (hut::KEY_COLONY.into(), Tag::Int(colony)),
            (hut::KEY_MAIN.into(), hut::position(main)),
        ]);
        hut::state_of(&data)
    }

    /// Une hutte qui n'appartient à personne.
    fn free() -> hut::State {
        hut::state_of(&hut::initial_data())
    }

    #[test]
    fn a_hut_whose_record_answers_the_same_id_stands() {
        assert_eq!(
            link_of(&linked(7, HALL), |at| (at == HALL).then_some(7)),
            Link::Standing { colony: 7 }
        );
    }

    #[test]
    fn a_hut_whose_record_is_gone_dangles_and_names_where_it_looked() {
        // Ce que le monde répond après la casse de l'hôtel de ville : rien.
        assert_eq!(
            link_of(&linked(7, HALL), |_| None),
            Link::Dangling {
                colony: 7,
                main: HALL
            }
        );
    }

    #[test]
    fn a_record_that_names_another_colony_is_not_followed() {
        // `wiring::colony_of` refuse le lien d'une hutte dont l'id ne correspond pas
        // à l'enregistrement : ici c'est la même règle, dite en un endroit.
        assert_eq!(
            link_of(&linked(7, HALL), |_| Some(8)),
            Link::Dangling {
                colony: 7,
                main: HALL
            }
        );
    }

    #[test]
    fn a_hut_that_names_a_colony_and_no_position_is_half_written() {
        let data = Compound::from([(hut::KEY_COLONY.into(), Tag::Int(7))]);
        let state = hut::state_of(&data);
        assert_eq!(state.main, None);
        assert_eq!(link_of(&state, |_| Some(7)), Link::HalfWritten { colony: 7 });
    }

    #[test]
    fn a_hut_of_no_colony_is_free_and_asks_the_world_nothing() {
        let mut asked = 0;
        let link = link_of(&free(), |_| {
            asked += 1;
            Some(7)
        });
        assert_eq!(link, Link::Free);
        assert_eq!(asked, 0, "une hutte libre ne fait lire aucune position");
        assert_eq!(link.colony(), None);
        assert!(!link.holds());
    }

    #[test]
    fn the_survey_counts_each_answer_and_the_fate_says_the_colony_is_orphaned() {
        let huts = vec![
            (HUT, linked(7, HALL)),
            (OTHER, linked(7, HALL)),
            ([0, 64, 0], free()),
        ];
        // L'hôtel de ville est cassé : aucune position ne répond plus.
        let aftermath = survey(huts, |_| None);
        assert_eq!(aftermath.standing, 0);
        assert_eq!(aftermath.dangling, vec![(HUT, 7), (OTHER, 7)]);
        assert_eq!(aftermath.free, 1);
        assert_eq!(fate(&aftermath), Fate::Orphaned { huts: 2 });
    }

    #[test]
    fn the_survey_says_the_colony_holds_while_one_hut_still_finds_it() {
        let huts = vec![(HUT, linked(7, HALL)), (OTHER, free())];
        let aftermath = survey(huts, |at| (at == HALL).then_some(7));
        assert_eq!(aftermath.standing, 1);
        assert!(aftermath.dangling.is_empty());
        assert_eq!(fate(&aftermath), Fate::Held { huts: 1 });
    }

    #[test]
    fn a_half_written_link_counts_as_an_orphan_beside_a_dangling_one() {
        // `fate` additionne **les deux** listes : `dangling.len() + half_written.len()`.
        // Un lien à moitié écrit réclame une colonie sans dire où elle se tient — c'est
        // un orphelin de plus, pas une hutte tenue. Le compte est la seule chose que
        // [`fate`] annonce, donc c'est la seule chose à vérifier.
        let half = hut::state_of(&Compound::from([(hut::KEY_COLONY.into(), Tag::Int(7))]));
        let aftermath = survey(vec![(HUT, linked(7, HALL)), (OTHER, half.clone())], |_| None);
        assert_eq!(aftermath.standing, 0);
        assert_eq!(aftermath.dangling, vec![(HUT, 7)]);
        assert_eq!(aftermath.half_written, vec![(OTHER, 7)]);
        assert_eq!(fate(&aftermath), Fate::Orphaned { huts: 2 });
        // Et les deux formes nomment la colonie qu'elles réclament.
        assert_eq!(link_of(&linked(7, HALL), |_| None).colony(), Some(7));
        assert_eq!(link_of(&half, |_| None).colony(), Some(7));
    }

    #[test]
    fn a_world_with_no_hut_of_any_colony_says_nothing_either_way() {
        let aftermath = survey(vec![([0, 64, 0], free())], |_| panic!("nothing to ask"));
        assert_eq!(aftermath.free, 1);
        assert_eq!(fate(&aftermath), Fate::Empty);
        assert_eq!(fate(&Aftermath::default()), Fate::Empty);
    }
}
