//! Vingt tests, et le plus important est celui du refus : **un refus dit ce qu'on
//! fait du bloc posé**. Le laisser debout serait une mairie fantôme — un bloc qui a
//! l'air d'une mairie, qui ouvre un écran de colonie, et derrière lequel il n'y a
//! aucune colonie.
//!
//! Deux familles :
//!
//! - **[`placed`] et [`commit`], sans moteur** — un [`PlacedFacts`] se construit à la
//!   main, donc la décision et les écritures se testent sans hôte du tout. C'est le
//!   but de la couche.
//! - **[`on_block_placed_by`], sur le faux hôte** (`crate::harness::FakeHost`) — trois
//!   chemins seulement : ceux qui rendent **avant** les lectures que le faux hôte
//!   n'implémente pas (`player_name`, `respawn_data`, `dimension_key_id`). Le chemin
//!   complet est couvert par les tests de `wire_founding`, qui a le vrai hôte ;
//!   `MANQUANT.md` §4 dit ce qui manque ici.

use super::*;

use crate::colony::Colony as Record;
use crate::founding::{Air, Founder, Ground, Registry};
use crate::harness::{FakeHost, block_key};
use crate::manager::Manager;
use crate::wire_founding::{Effect, Line, Placement, Refusal as WireRefusal, Writes};
use mod_api::__private::parts_installation;
use mod_api::prelude::ServicesServerHost;
use mod_api::{BlockState, BlockStateRecord, Compound, ItemStack, PlayerRef, Text};

const OWNER: u128 = 7;
const OTHER: u128 = 9;
const OVERWORLD: &str = "minecraft:overworld";
/// Le chunk `[6, 6]`, à 141 blocs d'un spawn à l'origine : dans les deux bornes.
const AT: [i32; 3] = [100, 70, 100];
const SPAWN: [i32; 3] = [0, 70, 0];

/// La pile d'où un bloc est posé. Le hook la donne avant consommation
/// (`hooks/on_block_placed_by.rs:35`) ; la décision ne la lit pas (voir
/// `PlacedFacts::stack`), donc n'importe quelle pile fait l'affaire.
fn stack() -> ItemStack {
    ItemStack::new(parts_installation::item_key(1), 1).expect("one item")
}

/// L'état final d'une pose de `name`, ordinal 0 (`hooks/on_block_placed_by.rs:37`).
fn state_of(name: &str) -> BlockState {
    BlockStateRecord::new(block_key(name), 0).into()
}

/// Un joueur qui existe, avec la poignée que le hook donne (`placer`).
fn owner() -> PlayerRef {
    let mut host = FakeHost::new();
    host.join(OWNER);
    host.players().acting_player().expect("the player joined")
}

/// Un sol qui tient la mairie partout : ce qu'une mairie fraîchement posée voit
/// d'elle-même (`CreateColonyMessage.java:118-126`).
struct Hall;

impl Ground for Hall {
    fn is_free(&self, _at: [i32; 3]) -> bool {
        true
    }

    fn holds_town_hall(&self, _at: [i32; 3]) -> bool {
        true
    }
}

const WITH_HALL: Hall = Hall;

/// Les faits d'une mairie posée par `OWNER`, sur un sol qui la tient, dans
/// l'overworld, avec un spawn mesurable et un nom.
fn facts<'a>(stack: &'a ItemStack, ground: &'a dyn Ground) -> PlacedFacts<'a> {
    PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .dimension(OVERWORLD)
        .named("Simon")
        .with_spawn(SPAWN)
        .ground(ground)
}

/// Les mêmes faits, sans le spawn (`level_respawn_data` a répondu `None`).
fn without_spawn<'a>(stack: &'a ItemStack) -> PlacedFacts<'a> {
    PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .dimension(OVERWORLD)
        .named("Simon")
        .ground(&WITH_HALL)
}

/// Les mêmes faits, sans le nom (`host.player_name` a répondu `None`).
fn without_name<'a>(stack: &'a ItemStack) -> PlacedFacts<'a> {
    PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .dimension(OVERWORLD)
        .with_spawn(SPAWN)
        .ground(&WITH_HALL)
}

/// Tout ce que le monde a été prié de faire, en ordre.
#[derive(Default)]
struct Recorder {
    names: Vec<&'static str>,
    broken: Vec<[i32; 3]>,
    told: Vec<String>,
}

impl Writes for Recorder {
    fn break_block(&mut self, at: [i32; 3]) -> bool {
        self.names.push("break");
        self.broken.push(at);
        true
    }

    fn write_record(&mut self, _at: [i32; 3], colony: &crate::colony::Colony) -> bool {
        self.names.push("record");
        colony.id > 0
    }

    fn link(&mut self, _at: [i32; 3], colony: i32) -> bool {
        self.names.push("link");
        colony > 0
    }

    fn write_store(&mut self, _at: [i32; 3], _store: &Compound) -> bool {
        self.names.push("store");
        true
    }

    fn tell(&mut self, line: Text) -> bool {
        self.names.push("tell");
        self.told.push(format!("{line:?}"));
        true
    }
}

// --- Ce que la décision décide, sans moteur ------------------------------------

#[test]
fn a_block_that_is_not_the_town_hall_is_ignored_and_stays_where_it_was_put() {
    let stack = stack();
    let facts = PlacedFacts::new(AT, state_of("minecraft:stone"), Some(owner()), &stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .dimension(OVERWORLD)
        .named("Simon")
        .with_spawn(SPAWN)
        .ground(&WITH_HALL);

    let outcome = placed(&facts);
    assert_eq!(outcome, Outcome::Ignored(Ignore::OtherBlock));
    assert_eq!(
        outcome.block(),
        Disposition::Keep,
        "un bloc qui n'est pas la mairie ne se casse pas"
    );
    assert!(outcome.to_placement().is_none(), "il n'y a pas eu de décision");
}

#[test]
fn a_registry_that_has_no_town_hall_names_no_block_as_ours() {
    // `host.block_key("minecolonies:blockhuttownhall")` a répondu `None` : le contenu
    // n'est pas chargé, donc aucune pose ne peut être reconnue.
    let stack = stack();
    let facts = PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), &stack)
        .dimension(OVERWORLD)
        .named("Simon")
        .with_spawn(SPAWN)
        .ground(&WITH_HALL);

    assert_eq!(
        placed(&facts),
        Outcome::Ignored(Ignore::UnregisteredTownHall),
        "sans la clé de la mairie, il n'y a rien à comparer"
    );
}

#[test]
fn a_hall_no_player_placed_founds_nothing_and_stays_standing() {
    // Un distributeur (`hooks/on_block_placed_by.rs:10`) : pas de `ServerPlayer`,
    // donc pas de colonie (`CreateColonyMessage.java:107-110`), et pas de casse —
    // Java ne casse rien non plus.
    let stack = stack();
    let facts = PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), None, &stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .dimension(OVERWORLD)
        .named("Simon")
        .with_spawn(SPAWN)
        .ground(&WITH_HALL);

    let outcome = placed(&facts);
    assert_eq!(outcome, Outcome::Ignored(Ignore::NoPlacer));
    assert_eq!(outcome.block(), Disposition::Keep);
}

#[test]
fn a_hall_on_free_ground_founds_the_colony() {
    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL));

    assert_eq!(outcome.block(), Disposition::Keep, "la mairie reste");
    let colony = outcome.colony().expect("une colonie existe");
    assert_eq!((colony.id, colony.name.as_str()), (1, "Simon's Colony"));
    assert_eq!(colony.center, AT, "la mairie est le centre (`Colony.java:921`)");

    assert_eq!(
        outcome.to_placement().expect("une fondation a une décision").effects,
        vec![
            Effect::Record { at: AT },
            Effect::Link { at: AT, colony: 1 },
            Effect::Store { at: AT },
        ],
        "le record, puis le lien, puis le compound du manager"
    );
}

#[test]
fn a_neighbour_colony_too_close_breaks_the_hall_and_leaves_no_colony() {
    // La colonie du voisin est à 100 blocs, la règle en demande 128.
    let mut store = Manager::new();
    store
        .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
        .expect("a free id");

    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL).store(StoreFacts::Read(&store)));

    let Outcome::Refused(refusal) = &outcome else {
        panic!("une mairie à 100 blocs d'une autre doit être refusée, pas fondée");
    };
    assert_eq!(refusal.name(), "founding.refusal.too_close_to_colony");
    assert_eq!(
        refusal.block,
        Disposition::Break { at: AT },
        "la laisser debout serait une mairie fantôme : un bloc qui ouvre un écran de \
         colonie et aucune colonie derrière"
    );
    assert_eq!(refusal.broken(), Some(AT), "le bloc à retirer est nommé");
    assert_eq!(outcome.colony(), None, "le refus n'a enregistré aucune colonie");
    assert_eq!(
        outcome.to_placement().expect("un refus a une décision").effects,
        vec![Effect::Break { at: AT }],
        "un refus ne coûte que le bloc"
    );
}

#[test]
fn every_refusal_this_layer_can_answer_costs_the_block() {
    let stack = stack();
    let open_air = Air;

    let mut neighbour = Manager::new();
    neighbour
        .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
        .expect("a free id");

    let cases: Vec<(PlacedFacts<'_>, &'static str)> = vec![
        (
            facts(&stack, &WITH_HALL).store(StoreFacts::Read(&neighbour)),
            "founding.refusal.too_close_to_colony",
        ),
        (without_spawn(&stack), "wire_founding.refusal.no_spawn"),
        (without_name(&stack), "wire_founding.refusal.no_player_name"),
        (
            facts(&stack, &WITH_HALL)
                .store(StoreFacts::Unreadable(LoadRefusal::ColoniesNotList)),
            "wire_founding.refusal.store_unreadable",
        ),
        (facts(&stack, &open_air), "founding.refusal.no_town_hall"),
    ];

    for (facts, name) in cases {
        let outcome = placed(&facts);
        let Outcome::Refused(refusal) = &outcome else {
            panic!("{name} aurait dû être un refus");
        };
        assert_eq!(refusal.name(), name);
        assert_eq!(
            refusal.block,
            Disposition::Break { at: AT },
            "{name} : un refus qui laisse le bloc debout laisse une mairie fantôme"
        );
        assert_eq!(
            outcome.to_placement().expect("un refus a une décision").effects,
            vec![Effect::Break { at: AT }],
            "{name} : le bloc, et rien d'autre"
        );
        assert!(outcome.colony().is_none(), "{name} n'a fondé aucune colonie");
    }
}

#[test]
fn a_player_who_already_owns_a_colony_is_refused_whatever_the_distance() {
    let mut store = Manager::new();
    store
        .insert(Record::new(1, "Elsewhere", OVERWORLD, [5_000, 70, 5_000], OWNER))
        .expect("a free id");

    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL).store(StoreFacts::Read(&store)));
    let Outcome::Refused(refusal) = &outcome else {
        panic!("un joueur qui a déjà une colonie ne peut pas en fonder une seconde");
    };
    assert_eq!(
        refusal.name(),
        "founding.refusal.already_owns",
        "la distance ne compte pas : c'est le propriétaire qui tranche"
    );
    assert_eq!(refusal.block, Disposition::Break { at: AT });
}

#[test]
fn a_world_with_no_spawn_is_refused_rather_than_measured_from_a_guess() {
    // Règle 2 de `wire_founding` : `level_respawn_data` répond `None` avant que le
    // monde ait choisi son spawn, et une distance mesurée depuis une origine devinée
    // serait pire qu'un refus (`wire_founding/mod.rs:37-41`).
    let stack = stack();
    let outcome = placed(&without_spawn(&stack));
    let Outcome::Refused(refusal) = &outcome else {
        panic!("sans spawn, il n'y a pas de distance à mesurer");
    };
    assert_eq!(refusal.name(), "wire_founding.refusal.no_spawn");
    assert_eq!(refusal.block, Disposition::Break { at: AT });
}

#[test]
fn a_player_the_host_cannot_name_is_refused_because_the_colony_would_be_called_apostrophe_s() {
    let stack = stack();
    let outcome = placed(&without_name(&stack));
    let Outcome::Refused(refusal) = &outcome else {
        panic!("sans nom, la colonie s'appellerait `'s Colony`");
    };
    assert_eq!(refusal.reason, WireRefusal::NoPlayerName { player: OWNER });
    assert_eq!(refusal.block, Disposition::Break { at: AT });
}

#[test]
fn a_store_the_port_cannot_read_is_refused_not_overwritten() {
    let stack = stack();
    let outcome = placed(
        &facts(&stack, &WITH_HALL).store(StoreFacts::Unreadable(LoadRefusal::ColoniesNotList)),
    );
    let Outcome::Refused(refusal) = &outcome else {
        panic!("fonder par-dessus une sauvegarde illisible réclamerait deux fois les mêmes chunks");
    };
    assert_eq!(
        refusal.reason,
        WireRefusal::StoreUnreadable {
            refusal: LoadRefusal::ColoniesNotList
        }
    );
    // La raison de la raison : laquelle des trois lectures a échoué.
    assert!(
        refusal.to_string().contains("manager.load.colonies_not_list"),
        "un refus de magasin non lisible doit dire laquelle : {refusal}"
    );
    assert_eq!(refusal.block, Disposition::Break { at: AT });
}

#[test]
fn a_level_whose_dimension_cannot_be_named_is_ignored_and_says_which_fact_was_missing() {
    // `Colony.java:917` enregistre la dimension : sans son nom il n'y a pas de
    // colonie à écrire. Ce n'est pas un refus, c'est une décision qui n'a pas pu
    // courir — et le bloc reste, ce que `MANQUANT.md` §5 nomme comme coût.
    let stack = stack();
    let facts = PlacedFacts::new(AT, state_of(TOWN_HALL_BLOCK), Some(owner()), &stack)
        .town_hall(block_key(TOWN_HALL_BLOCK))
        .named("Simon")
        .with_spawn(SPAWN)
        .ground(&WITH_HALL);

    let outcome = placed(&facts);
    assert_eq!(outcome, Outcome::Ignored(Ignore::NoDimension));
    assert_eq!(outcome.block(), Disposition::Keep);
}

#[test]
fn no_ignore_touches_the_block() {
    // Un ignoré n'est pas un refus déguisé : rien n'a été décidé, donc rien n'est
    // cassé. Les trois cas atteignables par `placed` sont tenus plus haut ; ceci
    // tient les six variantes comme un contrat de type.
    for ignore in [
        Ignore::NoPlacer,
        Ignore::UnregisteredTownHall,
        Ignore::OtherBlock,
        Ignore::NoDimension,
        Ignore::NoLevel,
        Ignore::NothingDecided,
    ] {
        let outcome = Outcome::Ignored(ignore);
        assert_eq!(outcome.block(), Disposition::Keep, "{}", ignore.name());
        assert!(
            outcome.to_placement().is_none(),
            "{} n'a pas de décision à écrire",
            ignore.name()
        );
    }
}

#[test]
fn the_disposition_is_read_from_the_decision_and_not_assumed() {
    // La question que ce test tranche : `Disposition::Break` est-il écrit en dur ici,
    // ou lu sur ce que `wire_founding` a décidé ? Si `place` gardait un jour le bloc
    // sur un refus, `Disposition::of` répondrait `Keep` sans qu'une ligne change.
    let founded = crate::founding::found(&crate::founding::Founding::new(
        Founder::new(OWNER, "Simon"),
        AT,
        OVERWORLD,
        SPAWN,
        &WITH_HALL,
        &Registry::new(),
    ))
    .expect("un sol qui tient la mairie fonde");

    assert_eq!(Disposition::of(&Placement::founded(founded)), Disposition::Keep);
    assert_eq!(
        Disposition::of(&Placement::refused(AT, Line::Silent)),
        Disposition::Break { at: AT },
        "et c'est `Placement::refused` qui le dit, pas ce module"
    );
}

#[test]
fn a_refusal_names_the_rule_that_fired_and_what_it_costs() {
    let mut store = Manager::new();
    store
        .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
        .expect("a free id");

    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL).store(StoreFacts::Read(&store)));
    let Outcome::Refused(refusal) = &outcome else {
        panic!("un voisin à 100 blocs refuse la fondation");
    };

    assert!(refusal.name().starts_with("founding.refusal."));
    assert!(refusal.to_string().starts_with(refusal.name()), "{refusal}");
    assert!(refusal.to_string().contains("Break"), "le sort du bloc est dans la ligne");
}

// --- Ce que l'écriture fait, sans moteur ---------------------------------------

#[test]
fn committing_a_founding_registers_the_colony_and_writes_the_three_things() {
    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL));
    let mut store = Manager::new();
    let mut world = Recorder::default();

    let applied = commit(&outcome, &mut store, &mut world).expect("un id libre");
    assert_eq!(applied.colony, Some(1));
    assert_eq!(applied.chunks, 81, "une revendication de rayon 4 fait 9 × 9 chunks");
    assert!(applied.missing.is_empty(), "le monde a tout accepté");
    assert_eq!(world.names, vec!["record", "link", "store", "tell"]);
    assert!(!world.broken.contains(&AT), "une fondation ne casse pas sa mairie");
    assert_eq!(store.len(), 1);
    assert_eq!(
        store.record(1).expect("enregistrée").center,
        AT,
        "la mairie est le centre de la colonie"
    );
}

#[test]
fn committing_a_refusal_breaks_the_block_and_leaves_the_store_alone() {
    let mut neighbour = Manager::new();
    neighbour
        .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
        .expect("a free id");
    let stack = stack();
    let outcome = placed(&facts(&stack, &WITH_HALL).store(StoreFacts::Read(&neighbour)));

    let mut store = Manager::new();
    let mut world = Recorder::default();
    let applied = commit(&outcome, &mut store, &mut world).expect("rien à enregistrer");

    assert_eq!(applied.colony, None);
    assert!(applied.missing.is_empty());
    assert_eq!(
        world.names,
        vec!["break", "tell"],
        "le bloc sort du monde, le joueur lit pourquoi, et rien d'autre n'est écrit"
    );
    assert_eq!(world.broken, vec![AT]);
    assert!(store.is_empty(), "un refus n'enregistre aucune colonie");
}

#[test]
fn committing_an_ignored_placement_writes_nothing() {
    let stack = stack();
    let facts = PlacedFacts::new(AT, state_of("minecraft:stone"), Some(owner()), &stack)
        .town_hall(block_key(TOWN_HALL_BLOCK));
    let outcome = placed(&facts);

    let mut store = Manager::new();
    let mut world = Recorder::default();
    let applied = commit(&outcome, &mut store, &mut world).expect("il n'y a rien à refuser");

    assert_eq!(applied.colony, None);
    assert!(applied.missing.is_empty());
    assert_eq!(applied.chunks, 0);
    assert!(world.names.is_empty(), "aucun effet n'a été demandé : {:?}", world.names);
    assert!(store.is_empty());
}

// --- Le pont depuis le hook libre, sur le faux hôte ----------------------------

#[test]
fn a_dispenser_is_answered_with_no_host_call_at_all() {
    let mut host = FakeHost::new();
    let stack = stack();

    let outcome = on_block_placed_by(
        &mut host,
        StoreFacts::empty(),
        &stack,
        None,
        AT,
        state_of(TOWN_HALL_BLOCK),
    );

    assert_eq!(outcome, Outcome::Ignored(Ignore::NoPlacer));
    assert!(
        host.calls().is_empty(),
        "un distributeur ne fonde rien, donc rien n'est demandé : {:?}",
        host.tags()
    );
}

#[test]
fn a_placement_that_is_not_the_town_hall_costs_one_key_lookup_and_nothing_else() {
    let mut host = FakeHost::new();
    host.join(OWNER);
    let placer = host.players().acting_player().expect("the player joined");
    let before = host.calls().len();

    let stack = stack();
    let outcome = on_block_placed_by(
        &mut host,
        StoreFacts::empty(),
        &stack,
        Some(placer),
        AT,
        state_of("minecraft:stone"),
    );

    assert_eq!(outcome, Outcome::Ignored(Ignore::OtherBlock));
    assert_eq!(
        host.tags()[before..].to_vec(),
        vec!["block_key"],
        "le bloc est reconnu d'une lecture de clé, puis laissé tranquille"
    );
}

#[test]
fn a_player_the_world_does_not_hold_is_ignored_before_the_block_itself_is_read() {
    let mut host = FakeHost::new();
    host.join(OWNER);
    let stale = host.players().acting_player().expect("the player joined");
    // Le joueur n'est plus celui du monde : sa poignée ne rend plus de niveau.
    host.join(OTHER);
    let before = host.calls().len();

    let stack = stack();
    let outcome = on_block_placed_by(
        &mut host,
        StoreFacts::empty(),
        &stack,
        Some(stale),
        AT,
        state_of(TOWN_HALL_BLOCK),
    );

    assert_eq!(outcome, Outcome::Ignored(Ignore::NoLevel));
    assert_eq!(
        host.tags()[before..].to_vec(),
        vec!["block_key", "player_level"],
        "la clé du bloc, le niveau, et rien de plus : aucun bloc, aucune entité"
    );
}
