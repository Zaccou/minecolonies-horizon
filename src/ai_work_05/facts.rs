//! Ce que le but de l'écolier observe : l'école, ses sièges, le papier, et les cinq
//! tirages dont il dépend.
//!
//! Référence Java : `EntityAIWorkPupil.java` — `decide` (`:87-104`), `recess`
//! (`:111-120`), `study` (`:127-203`), `startWorkingAtOwnBuilding` (`:216-223`) — et
//! `BuildingSchool.java:125-144` (`getRandomPlaceToSit`), `:138-143` (le tapis
//! re-testé) et `:37` (`MAX_BUILDING_LEVEL = 5`).
//!
//! **Tout ce que l'IA lit du monde est ici, et rien d'autre.** Aucune de ces fonctions
//! n'appelle le niveau, ne déplace le citoyen, ni ne pose un bloc : la décision se
//! rejoue donc sans monde, ce qui est la seule façon de la tester. Les effets que
//! Java produit au passage (s'asseoir, changer l'objet en main, envoyer une
//! particule) sont des **demandes** rendues par la décision, pas des écritures
//! ([`super::pupil::PupilAsk`]).
//!
//! **Les cinq tirages sont des faits, et c'est volontaire.** `worker.getRandom()`
//! (`:89`, `:113`, `:149`) et `ColonyConstants.rand` (`BuildingSchool.java:130`,
//! `:137`, `:142`) sont des générateurs globaux : une décision qui les lit ne se
//! rejoue pas, donc ne se teste pas. Le port les reçoit du monde sous forme de
//! valeurs ([`PupilFacts::recess_roll`], [`PupilFacts::seat_pick`],
//! [`PupilFacts::recess_exit_roll`], [`PupilFacts::sit_draw`]) et les ramène dans
//! l'intervalle Java (`% 10`, `% len`, `% 60`) : un tirage hors bornes ne panique
//! jamais, il est ramené.

use mod_api::{Compound, Tag};

use crate::ai::facts::{Pos, WorldFacts};

use super::state::PupilRefusal;

/// Un siège de l'école, tel que Java le garde : une position et le fait qu'elle soit
/// encore un tapis.
///
/// Référence Java : `BuildingSchool.carpet` (`:47-48`), rempli à l'enregistrement du
/// bloc (`:78-81`), et re-testé au tirage (`:138-143`) — un tapis cassé depuis est
/// retiré de la liste, ce que le port rend comme une demande
/// ([`super::pupil::SeatChoice::forgot`]) plutôt que comme une écriture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seat {
    /// La position enregistrée (`registerBlockPosition`, `:84-91`).
    pub pos: Pos,
    /// `isCarpet(colony.getWorld().getBlockState(pos))` (`:143`) : le bloc est
    /// toujours un `WoolCarpetBlock`.
    pub still_a_carpet: bool,
}

impl Seat {
    /// Un tapis encore valable.
    pub const fn carpet(pos: Pos) -> Seat {
        Seat {
            pos,
            still_a_carpet: true,
        }
    }

    /// Un tapis qui n'est plus un tapis : Java le retire de l'école (`:142`).
    pub const fn stale(pos: Pos) -> Seat {
        Seat {
            pos,
            still_a_carpet: false,
        }
    }
}

/// Ce que l'écolier observe de son école et de son inventaire, à cet instant.
#[derive(Clone, Debug, PartialEq)]
pub struct PupilFacts {
    /// `walkToBuilding()` (`EntityAIWorkPupil.java:218`) : le citoyen est arrivé à
    /// son école. C'est `EntityNavigationUtils.walkToBuilding` (`:115-124`) qui
    /// répond, et sa doc dit « True when arrived » : le `true` est l'arrivée, pas la
    /// marche en cours — la doc de `AbstractEntityAIBasic.walkToWorkPos` (`:798`,
    /// « true while walking ») est périmée sur ce point, son corps (`:807`) rendant
    /// le même `walkToPosInBuilding` que `walkToBuilding`.
    pub at_building: bool,
    /// `walkToWorkPos(studyPos)` (`:134`) : le citoyen est à portée de son siège
    /// (`WOKR_IN_BUILDING_DIST = 7`, `EntityNavigationUtils.java:25`).
    pub at_seat: bool,
    /// `worker.getNavigation().isDone()` (`:113`) : la marche en cours est finie.
    pub navigation_done: bool,
    /// `building.getLocationsFromTag(TAG_SITTING)` (`BuildingSchool.java:127`),
    /// c'est-à-dire les positions marquées `sit` dans le schéma de l'école
    /// (`SchematicTagConstants.java:11`). Priorité absolue sur les tapis.
    pub sitting_tag: Vec<Pos>,
    /// Les tapis enregistrés (`:47-48`, remplis à `:78-81`), dans l'ordre
    /// d'enregistrement.
    pub carpets: Vec<Seat>,
    /// `!world.getEntitiesOfClass(EntityCitizen.class, new AABB(pos, pos)).isEmpty()`
    /// (`EntityAIWorkPupil.java:139-141`). La boîte de Java est **dégénérée** —
    /// `AABB(x, y, z, x, y, z)`, le **coin** du bloc et non son centre — donc elle ne
    /// touche que la boîte d'un citoyen qui couvre ce point exact.
    ///
    /// **Ce n'est pas « le siège est occupé ».** Un citoyen assis par
    /// `SittingEntity.sitDown` est posé au **centre** du bloc,
    /// `pos.getX() + 0.5 … pos.getZ() + 0.5` (`SittingEntity.java:246`) : sa boîte
    /// (`±0.3`) va de `x + 0.2` à `x + 0.8` et ne contient pas `x`. L'écolier assis
    /// sur son propre siège ne se voit donc pas lui-même, et un autre écolier assis
    /// sur le même tapis ne serait pas vu non plus : le test ne se déclenche que pour
    /// un citoyen dont la boîte englobante couvre le coin du bloc. C'est le
    /// comportement de Java, copié tel quel ; le fait est nommé pour que l'appelant
    /// pose *cette* question-là, pas la question intuitive.
    pub other_citizen_at_seat: bool,
    /// `InventoryUtils.findFirstSlotInItemHandlerWith(inv, PAPER) != -1` (`:153`).
    /// Le prédicat est `stack.getItem() == Items.PAPER` (`:47`).
    pub has_paper: bool,
    /// `getResearchEffects().getEffectStrength(TEACHING)` (`:186`), avec
    /// `TEACHING = minecolonies:effects/teachingmultiplier`
    /// (`ResearchConstants.java:138`). Vaut `0.0` sans recherche.
    pub teaching: f64,
    /// `worker.getRandom().nextInt(STUDY_TO_RECESS_RATIO)` (`:89`) : le tirage qui
    /// envoie un écolier sur dix en récréation. **`0` est le tirage rare** — le
    /// défaut d'une scène est `1`, c'est-à-dire le cas des neuf autres.
    pub recess_roll: u32,
    /// `ColonyConstants.rand.nextInt(size)` (`BuildingSchool.java:130`, `:137`) :
    /// l'indice tiré dans la liste des sièges — celle du tag d'abord, celle des tapis
    /// ensuite.
    pub seat_pick: usize,
    /// `worker.getRandom().nextInt(STUDY_TO_RECESS_RATIO)` (`:113`) : le tirage qui
    /// met fin à une récréation. **`0` est le tirage rare**, comme pour `:89`.
    pub recess_exit_roll: u32,
    /// `worker.getRandom().nextInt(120 / 2)` (`:149`) : la base de la durée de la
    /// leçon, en secondes, avant l'ajout des 60 secondes plancher.
    pub sit_draw: u32,
    /// `building.getCorners()` (`:118`), la boîte de l'école dans laquelle
    /// `walkToRandomPosWithin` promène l'écolier. Sert seulement à décrire la
    /// demande de marche ; la décision ne lit ni les coins ni la distance.
    pub corners: Option<(Pos, Pos)>,
}

impl Default for PupilFacts {
    /// Un écolier arrivé à son école, assis à portée, sans papier, avec une école
    /// sans siège et les tirages du cas courant — c'est-à-dire le cas le plus pauvre,
    /// à partir duquel chaque test ajoute le fait qu'il étudie.
    ///
    /// Les deux tirages de récréation valent `1`, pas `0` : `0` est le tirage **rare**
    /// (`nextInt(10) < 1`, `:89` et `:113`), et un défaut qui enverrait tout le monde
    /// en récréation serait un piège de test, pas une commodité.
    fn default() -> PupilFacts {
        PupilFacts {
            at_building: true,
            at_seat: true,
            navigation_done: true,
            sitting_tag: Vec::new(),
            carpets: Vec::new(),
            other_citizen_at_seat: false,
            has_paper: false,
            teaching: 0.0,
            recess_roll: 1,
            seat_pick: 0,
            recess_exit_roll: 1,
            sit_draw: 0,
            corners: None,
        }
    }
}

impl PupilFacts {
    /// Les sièges que `getRandomPlaceToSit` peut rendre : le tag `sit` d'abord, puis
    /// les tapis (`BuildingSchool.java:127-143`).
    ///
    /// Le compte est le dénominateur du tirage : Java tire dans **l'une ou l'autre**
    /// liste, jamais dans leur réunion (`:130-141`), et le port garde cette
    /// séparation parce qu'un tapis périmé ne doit pas décaler l'indice du tag.
    pub fn seat_sources(&self) -> (usize, usize) {
        (self.sitting_tag.len(), self.carpets.len())
    }

    /// Le nombre total de places assises possibles, tapis périmés compris : sert aux
    /// messages et aux tests, pas au tirage.
    pub fn seats(&self) -> usize {
        self.sitting_tag.len() + self.carpets.len()
    }
}

/// L'arrivée à l'école, mesurée sur le monde : le même patron que
/// `at_hut` (`crate::ai_work_12::at_hut`) — `worker.at` à
/// `BUILDING_REACH_DIST` (4, `EntityNavigationUtils.java:20`) de
/// `building.position` ou moins, arrivée inclusive (`dist <= reach`).
pub fn at_school(world: &WorldFacts) -> bool {
    world
        .worker
        .at
        .is_within_reach(world.building.position, crate::ai::worker::BUILDING_REACH_DIST)
}

/// Ce que l'IA retient entre deux ticks — les quatre champs privés du métier.
///
/// Référence Java : `maxSittingTicks` (`EntityAIWorkPupil.java:52`), `sittingTicks`
/// (`:57`), `studyPos` (`:62`) et `worker.vehicle` (`:146`, `:173`). Le dernier n'est
/// pas un champ de l'IA mais un état du citoyen ; il est ici parce que la décision le
/// lit (`:146`) et l'écrit (`:175`) et qu'un fait sur lequel on écrit n'est pas un
/// fait : c'est de la mémoire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PupilMemory {
    /// `studyPos` (`:62`) : le siège choisi par `decide` (`:102`), effacé quand il est
    /// occupé (`:142`) ou qu'il n'y en a pas (`:129-132`).
    pub study_pos: Option<Pos>,
    /// `sittingTicks` (`:57`) : **des secondes**, pas des ticks. Chaque passage de
    /// `study` dure `TICKS_SECOND = 20` ticks (`:76`) et incrémente de un (`:166`),
    /// donc l'unité est la seconde de jeu — c'est ce qui rend la comparaison avec
    /// `maxSittingTicks` juste.
    pub sitting_ticks: u32,
    /// `maxSittingTicks` (`:52`) : la durée de la leçon **en secondes**, tirée entre
    /// 60 et 119 (`:149`), remise à zéro à la fin de la leçon (`:200`).
    pub max_sitting_ticks: u32,
    /// `worker.vehicle != null` (`:146`, `:173`) : le citoyen est assis
    /// (`SittingEntity.sitDown`, `:150`). Quand le véhicule disparaît, Java le
    /// rassoit et retire une durée (`:146-151`).
    pub riding: bool,
}

impl Default for PupilMemory {
    /// Un écolier qui n'a encore rien choisi, n'est pas assis, et n'a pas de leçon en
    /// cours — l'état d'un `EntityAIWorkPupil` fraîchement construit (`:52`, `:57`).
    fn default() -> PupilMemory {
        PupilMemory {
            study_pos: None,
            sitting_ticks: 0,
            max_sitting_ticks: 0,
            riding: false,
        }
    }
}

/// La version du compound écrit par [`PupilMemory::to_compound`].
const PUPIL_MEMORY_VERSION: i32 = 1;

/// La clé de version du compound de mémoire d'écolier.
const KEY_PUPIL_MEMORY_VERSION: &str = "version";

impl PupilMemory {
    /// La mémoire de l'écolier en compound : une clé `version`, puis un champ
    /// par nom de Java (`studyPos`, `sittingTicks`, `maxSittingTicks`,
    /// `riding`), une position en `{x, y, z}` ([`crate::hut::position`]) —
    /// `studyPos` écrit seulement quand il est `Some`, absent se relit `None`.
    /// Même forme que `ServiceMemory::to_compound`
    /// (`crate::ai_work_12::ServiceMemory`), sans sous-compound : il n'y a
    /// qu'un métier ici, et pas de champ `base` à exclure.
    pub fn to_compound(&self) -> Compound {
        let mut inner = Compound::from([
            (
                KEY_PUPIL_MEMORY_VERSION.into(),
                Tag::Int(PUPIL_MEMORY_VERSION),
            ),
            (
                "sittingTicks".into(),
                Tag::Int(i32::try_from(self.sitting_ticks).unwrap_or(i32::MAX)),
            ),
            (
                "maxSittingTicks".into(),
                Tag::Int(i32::try_from(self.max_sitting_ticks).unwrap_or(i32::MAX)),
            ),
            ("riding".into(), Tag::Byte(if self.riding { 1 } else { 0 })),
        ]);
        if let Some(pos) = self.study_pos {
            inner.insert(
                "studyPos".into(),
                crate::hut::position([pos.x, pos.y, pos.z]),
            );
        }
        inner
    }

    /// La mémoire relue d'un compound de [`PupilMemory::to_compound`], champ
    /// par champ et tolérant : une clé absente ou d'un tag du mauvais type
    /// laisse son champ au défaut et garde les autres — un compound sans ces
    /// clés (d'avant ce codec) rend le défaut, jamais un refus ni une panique.
    ///
    /// `None` seulement si le compound porte une `version` lisible que ce
    /// codec ne sait pas lire (≠ 1). Une version illisible (mauvais tag)
    /// vaut une version absente — tolérance comme les autres champs.
    pub fn from_compound(data: &Compound) -> Option<PupilMemory> {
        if let Some(version) = pupil_int(data, KEY_PUPIL_MEMORY_VERSION) {
            if version != PUPIL_MEMORY_VERSION {
                return None;
            }
        }
        let defaults = PupilMemory::default();
        Some(PupilMemory {
            study_pos: pupil_pos(data, "studyPos"),
            sitting_ticks: pupil_u32(data, "sittingTicks").unwrap_or(defaults.sitting_ticks),
            max_sitting_ticks: pupil_u32(data, "maxSittingTicks")
                .unwrap_or(defaults.max_sitting_ticks),
            riding: pupil_int(data, "riding")
                .map(|value| value != 0)
                .unwrap_or(defaults.riding),
        })
    }
}

/// Un entier relu du compound, dans la largeur où il a été écrit, comme
/// `CompoundTag.getInt` les accepte toutes ; un autre tag est illisible
/// (`None`), jamais une panique.
fn pupil_int(data: &Compound, key: &str) -> Option<i32> {
    match data.get(&key.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Long(value) => i32::try_from(*value).ok(),
        _ => None,
    }
}

/// Un compteur relu du compound : absent, illisible ou négatif, `None` —
/// le champ repart alors au défaut de [`PupilMemory`].
fn pupil_u32(data: &Compound, key: &str) -> Option<u32> {
    pupil_int(data, key).and_then(|value| u32::try_from(value).ok())
}

/// Une position relue du compound ([`crate::hut::position_in`]) :
/// absente ou illisible, `None` — pas de position devinée.
fn pupil_pos(data: &Compound, key: &str) -> Option<Pos> {
    crate::hut::position_in(data, key).map(|[x, y, z]| Pos::new(x, y, z))
}

/// La scène d'un tick : le monde, les faits du métier, la mémoire, et le dernier refus.
///
/// Même découpage que `crate::ai_gather::GatherScene`, à deux détails de nom près : son
/// champ `facts` porte le monde et le sien s'appelle `world`, parce que ce module a ses
/// propres faits à côté ; et `PupilScene` ajoute `asks`, les demandes du tick, là où
/// `GatherScene` n'en a pas.
#[derive(Clone, Debug, PartialEq)]
pub struct PupilScene {
    /// Le citoyen, son inventaire et sa hutte (`crate::ai::facts`).
    pub world: WorldFacts,
    /// Ce que l'écolier observe de son école.
    pub facts: PupilFacts,
    /// Ce que l'IA retient d'un tick à l'autre.
    pub memory: PupilMemory,
    /// Le dernier refus, remis à `None` au début de chaque tick.
    pub refusal: Option<PupilRefusal>,
    /// Ce que le but a demandé au monde pendant ce tick, remis à zéro au début de
    /// chaque tick — les [`super::pupil::PupilAsk`], dans l'ordre des appels Java.
    pub asks: Vec<super::pupil::PupilAsk>,
}

impl PupilScene {
    /// Une scène au monde par défaut et aux faits fournis.
    pub fn new(facts: PupilFacts) -> PupilScene {
        PupilScene {
            world: WorldFacts::new(),
            facts,
            memory: PupilMemory::default(),
            refusal: None,
            asks: Vec::new(),
        }
    }

    /// Une école de `seats` tapis valables, prête pour une leçon : les faits que la
    /// plupart des tests veulent.
    pub fn with_carpets(seats: &[Pos]) -> PupilScene {
        PupilScene::new(PupilFacts {
            carpets: seats.iter().copied().map(Seat::carpet).collect(),
            has_paper: true,
            sit_draw: 0,
            ..PupilFacts::default()
        })
    }

    /// Mesure l'arrivée à l'école depuis le monde de la scène
    /// ([`at_school`]) et range le résultat dans `facts.at_building` :
    /// à appeler avant chaque tick, pour que le défaut `true` de
    /// [`PupilFacts::default`] ne fasse plus étudier l'écolier depuis
    /// n'importe où dans la colonie.
    pub fn measure_at_building(&mut self) {
        self.facts.at_building = at_school(&self.world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_poorest_school_is_the_default() {
        let facts = PupilFacts::default();
        assert_eq!(facts.seats(), 0, "ni tag ni tapis");
        assert_eq!(facts.seat_sources(), (0, 0));
        assert!(!facts.has_paper, "`findFirstSlotInItemHandlerWith` à -1");
        assert_eq!(facts.teaching, 0.0, "sans recherche TEACHING");
        assert!(facts.at_building, "un écolier est à son école par défaut");
        // Les tirages par défaut sont ceux du cas courant : `0` est le tirage rare.
        assert_eq!(facts.recess_roll, 1);
        assert_eq!(facts.recess_exit_roll, 1);
        let memory = PupilMemory::default();
        assert_eq!(memory.sitting_ticks, 0);
        assert_eq!(memory.max_sitting_ticks, 0);
        assert!(!memory.riding, "`worker.vehicle == null`");
        assert_eq!(memory.study_pos, None);
    }

    #[test]
    fn a_pupil_far_from_school_refuses_not_at_building_and_asks_to_walk() {
        use crate::ai_work_05::pupil::{PupilAi, PupilAsk};
        use crate::ai_work_05::state::PupilRefusal;

        let mut world = WorldFacts::new();
        world.worker.at = Pos::new(100, 64, 0);
        world.building.position = Pos::new(0, 64, 0);
        assert!(!at_school(&world), "à 100 blocs, pas à portée (4)");

        let mut ai = PupilAi::new();
        let mut scene = PupilScene::new(PupilFacts::default());
        scene.world = world;
        let mut refused = false;
        for _ in 0..40 {
            scene.measure_at_building();
            assert!(!scene.facts.at_building);
            let outcome = ai.tick(&mut scene);
            if outcome.why_not() == Some(PupilRefusal::NotAtBuilding) {
                assert!(scene.asks.contains(&PupilAsk::WalkToBuilding), "{:?}", scene.asks);
                refused = true;
            }
        }
        assert!(refused, "le refus NotAtBuilding doit être produit loin de l'école");
    }

    #[test]
    fn a_pupil_within_reach_of_school_no_longer_refuses() {
        use crate::ai_work_05::pupil::{PupilAi, PupilAsk};
        use crate::ai_work_05::state::PupilRefusal;

        let mut world = WorldFacts::new();
        // Exactement BUILDING_REACH_DIST (4) : arrivée inclusive.
        world.worker.at = Pos::new(4, 64, 0);
        world.building.position = Pos::new(0, 64, 0);
        assert!(at_school(&world), "à portée exacte, arrivé");

        let mut ai = PupilAi::new();
        let mut scene = PupilScene::new(PupilFacts::default());
        scene.world = world;
        for _ in 0..40 {
            scene.measure_at_building();
            assert!(scene.facts.at_building);
            let outcome = ai.tick(&mut scene);
            assert_ne!(outcome.why_not(), Some(PupilRefusal::NotAtBuilding));
            assert!(!scene.asks.contains(&PupilAsk::WalkToBuilding), "{:?}", scene.asks);
        }
    }

    #[test]
    fn the_two_seat_lists_stay_separate() {
        // `BuildingSchool.java:127-141` : le tag est tiré d'abord, les tapis ensuite,
        // et seulement si le tag est vide. `seat_sources` garde les deux longueurs
        // distinctes pour que le tirage ne mélange jamais les deux listes.
        let facts = PupilFacts {
            sitting_tag: vec![Pos::new(1, 64, 1), Pos::new(2, 64, 2)],
            carpets: vec![Seat::carpet(Pos::new(3, 64, 3))],
            ..PupilFacts::default()
        };
        assert_eq!(facts.seat_sources(), (2, 1));
        assert_eq!(facts.seats(), 3);
    }

    #[test]
    fn a_stale_carpet_is_still_a_seat_in_the_list() {
        // Il n'est retiré qu'au tirage (`BuildingSchool.java:138-143`), donc il compte
        // encore dans la liste tant que le tirage ne l'a pas désigné.
        let facts = PupilFacts {
            carpets: vec![Seat::stale(Pos::new(3, 64, 3))],
            ..PupilFacts::default()
        };
        assert_eq!(facts.seat_sources(), (0, 1));
        assert!(!facts.carpets[0].still_a_carpet);
    }

    #[test]
    fn a_scene_carries_the_world_the_school_and_the_memory() {
        let scene = PupilScene::with_carpets(&[Pos::new(0, 64, 0)]);
        assert_eq!(scene.world, WorldFacts::new());
        assert_eq!(scene.memory, PupilMemory::default());
        assert_eq!(scene.refusal, None);
        assert!(scene.asks.is_empty(), "un tick n'a encore rien demandé");
        assert_eq!(scene.facts.seat_sources(), (0, 1));
        assert!(scene.facts.has_paper, "l'école de test a du papier");
    }

    #[test]
    fn pupil_memory_round_trips_a_filled_memory() {
        let memory = PupilMemory {
            study_pos: Some(Pos::new(3, 64, -1)),
            sitting_ticks: 42,
            max_sitting_ticks: 90,
            riding: true,
        };
        assert_eq!(
            PupilMemory::from_compound(&memory.to_compound()),
            Some(memory),
        );
    }

    #[test]
    fn pupil_memory_default_round_trips_as_the_default() {
        let data = PupilMemory::default().to_compound();
        assert!(
            data.get(&"studyPos".into()).is_none(),
            "`None` n'est pas écrit"
        );
        assert_eq!(
            PupilMemory::from_compound(&data),
            Some(PupilMemory::default()),
        );
    }

    #[test]
    fn pupil_memory_reads_an_empty_compound_as_the_default() {
        assert_eq!(
            PupilMemory::from_compound(&Compound::new()),
            Some(PupilMemory::default()),
        );
    }

    #[test]
    fn pupil_memory_from_another_version_is_not_readable() {
        let data = Compound::from([("version".into(), Tag::Int(2))]);
        assert_eq!(PupilMemory::from_compound(&data), None);
    }

    #[test]
    fn an_unreadable_sitting_ticks_leaves_the_other_fields_alive() {
        let data = Compound::from([
            ("version".into(), Tag::Int(1)),
            ("sittingTicks".into(), Tag::String("seven".into())),
            ("maxSittingTicks".into(), Tag::Int(90)),
            ("riding".into(), Tag::Byte(1)),
            ("studyPos".into(), crate::hut::position([3, 64, -1])),
        ]);
        let decoded = PupilMemory::from_compound(&data)
            .expect("un champ illisible ne refuse pas tout le compound");
        assert_eq!(
            decoded.sitting_ticks, 0,
            "le champ illisible repart au défaut"
        );
        assert_eq!(decoded.max_sitting_ticks, 90);
        assert!(decoded.riding);
        assert_eq!(decoded.study_pos, Some(Pos::new(3, 64, -1)));
    }

    #[test]
    fn an_unreadable_version_is_treated_as_an_absent_version() {
        let data = Compound::from([
            ("version".into(), Tag::String("one".into())),
            ("riding".into(), Tag::Byte(1)),
        ]);
        let decoded =
            PupilMemory::from_compound(&data).expect("une version illisible ne refuse pas");
        assert!(decoded.riding, "les autres champs vivent");
        assert_eq!(decoded.sitting_ticks, 0);
    }
}
