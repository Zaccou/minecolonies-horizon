//! The decision, and then the writes: `found` on facts, and the effects it costs.
//!
//! Java reference: `core/network/messages/server/CreateColonyMessage.java:104-201`
//! — the method a town hall click runs — plus `core/colony/ColonyManager.java:91-120`
//! (`createColony`) for the order of the writes. The rules themselves are not
//! repeated here: [`place`] builds a `founding::Founding` out of [`Facts`] and
//! asks `founding::found`, which already runs every check before it produces a
//! single write.
//!
//! **A refusal costs exactly one thing, and it is the block.** [`Placement`] is
//! the whole outcome: the line to show, the effects in order, and the colony —
//! which is `None` for every refusal *by construction*, so "a refusal leaves no
//! colony behind" is not a discipline, it is the shape of the value. [`apply`]
//! cannot register a colony that is not there.
//!
//! **The order of the effects is the order of Java's writes**
//! (`ColonyManager.java:101-118`, then `CreateColonyMessage.java:176`): the
//! record a click reads, the link on the town hall, then the manager's own
//! compound. The manager itself is registered **first**, before any world write,
//! as `createColony` does (`:101`).
//!
//! **Two things happen here that Java does not do**, both named as this port's:
//! the block is broken on a refusal (Java returns and leaves it standing), and a
//! founding with no measurable spawn is refused instead of measured against a
//! guess (`level_respawn_data` answers `None` before the world chose one).
//!
//! **The founding is also the `StructurePlaced` firing.** Java fires it from
//! `SurvivalHandler.java:192` (the placer) and `:196` (the colony's managers);
//! at this point the colony does not exist yet, so only the placer's firing is
//! made, with the town hall's blueprint name. [`Placement::criteria`] carries the
//! registered criteria that firing satisfies, attributed to the founder
//! `founding::found` recorded — a refused founding carries **none**, because
//! [`Placement::founded`] is the only constructor that can attach any.

use crate::advancements::condition::Condition;
use crate::advancements::state::Event;
use crate::advancements::tree::TREE;
use crate::advancements_api::criterion::{Field, Fired, Instance};
use crate::advancements_api::listener::Listeners;
use crate::advancements_api::site::{Audience, sites_of};
use crate::advancements_api::trigger::Trigger;
use crate::colony::Colony;
use crate::founding::{self, Founded, Founding};
use crate::manager::LookupRefusal;

use super::messages;
use super::world::{Facts, Store, Writes};

use super::Refusal;

/// What one placement came to: what to say, what to write, and the colony.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, closed on purpose
pub struct Placement {
    /// What the player is told. [`Line::Silent`] for a block that is not a town
    /// hall, and for one nobody placed.
    pub line: Line,
    /// The world writes, in the order [`apply`] makes them.
    pub effects: Vec<Effect>,
    /// The colony, when one was founded. **`None` on every refusal.**
    pub founded: Option<Founded>,
    /// The engine id of the player the criteria belong to: the founder the
    /// founding recorded (`Founding::founder`, `Write::OwnerSet`), never a
    /// player made up at the call site. `None` exactly when nothing was founded.
    pub founder: Option<u128>,
    /// The `StructurePlaced` criteria that founding satisfies, in registration
    /// order. **Empty on every refusal**, because `founded` is `None` there.
    pub criteria: Vec<Instance>,
}

impl Placement {
    /// Nothing happened, and nothing is said: the block was not ours to answer.
    pub fn silent() -> Placement {
        Placement {
            line: Line::Silent,
            effects: Vec::new(),
            founded: None,
            founder: None,
            criteria: Vec::new(),
        }
    }

    /// A refusal: the block goes back out of the world, and that is all.
    pub fn refused(at: [i32; 3], line: Line) -> Placement {
        Placement {
            line,
            effects: vec![Effect::Break { at }],
            founded: None,
            founder: None,
            criteria: Vec::new(),
        }
    }

    /// A colony that exists, and the three writes that anchor it.
    ///
    /// `founder` is read from the founding's own journal (`Write::OwnerSet`),
    /// which `founding::found` filled from its `Founder`: the criteria are
    /// attributed to the player who actually founded, not to one supplied here.
    pub fn founded(founded: Founded) -> Placement {
        let at = founded.colony.center;
        let id = founded.colony.id;
        let founder = founded.writes.iter().find_map(|write| match write {
            founding::Write::OwnerSet { player } => Some(*player),
            _ => None,
        });
        let line = Line::Founded {
            id,
            name: founded.colony.name.clone(),
        };
        Placement {
            line,
            effects: vec![
                Effect::Record { at },
                Effect::Link { at, colony: id },
                Effect::Store { at },
            ],
            founded: Some(founded),
            founder,
            criteria: Vec::new(),
        }
    }

    /// The criteria this founding satisfies. Private: a refusal cannot be given
    /// any, since [`Placement::founded`] is the only constructor with a colony
    /// to fire for.
    fn granting(mut self, criteria: Vec<Instance>) -> Placement {
        self.criteria = criteria;
        self
    }

    /// The colony this placement created, when it created one.
    pub fn colony(&self) -> Option<&Colony> {
        self.founded.as_ref().map(|founded| &founded.colony)
    }
}

/// One thing the world is asked to do. Named so a test can hold the whole plan
/// without a world: `vec![Effect::Break { at }]` is a refusal, and there is
/// nothing else it can be.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, closed on purpose
pub enum Effect {
    /// The placed block goes back out of the world.
    Break { at: [i32; 3] },
    /// The colony record a click reads (`crate::wiring::write_colony`).
    Record { at: [i32; 3] },
    /// The town hall's own link to its colony (`crate::hut::with_colony`).
    Link { at: [i32; 3], colony: i32 },
    /// The manager's compound (`crate::manager::persist::write`).
    Store { at: [i32; 3] },
}

impl Effect {
    /// A stable name, namespaced like the refusals, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Break { .. } => "wire_founding.effect.break",
            Self::Record { .. } => "wire_founding.effect.record",
            Self::Link { .. } => "wire_founding.effect.link",
            Self::Store { .. } => "wire_founding.effect.store",
        }
    }
}

/// Which message the player gets. Naming the message instead of building it here
/// keeps the decision comparable in a test — [`messages::line`] owns the words.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, closed on purpose
pub enum Line {
    /// Nobody is told: the block was not a town hall, or nobody placed it.
    Silent,
    /// The founding did not happen, and this says which rule said no.
    Refused(Refusal),
    /// The colony exists.
    Founded { id: i32, name: String },
}

/// Decides what a placement comes to, and writes nothing.
///
/// Java's order of questions is `founding::found`'s; what this adds is the three
/// that come *before* it and are the hook's own — the block must be the town
/// hall (`BlockHutTownHall.java:157-160`), a player must have placed it
/// (`CreateColonyMessage.java:107-110`), and the world must have said where its
/// spawn is (`:147`).
pub fn place(facts: &Facts<'_>) -> Placement {
    place_with(facts, &registered_structure_placed())
}

/// [`place`] with the waiting criteria supplied by the caller.
///
/// [`place`] is the hook's entry point and reads them from the port's own book
/// ([`TREE`]); this is the seam a content loader uses when one exists, and what
/// a test uses to hand over an arbitrary list. The firing itself is unchanged:
/// it is the same decision, with the same founder.
pub fn place_with(facts: &Facts<'_>, criteria: &[Instance]) -> Placement {
    // 1. The town hall is the only block Java founds a colony from: the placement
    //    of `minecolonies:blockhuttownhall` is where `CreateColonyMessage` is
    //    sent from (`BlockHutTownHall.onBlockPlacedBy`).
    if !facts.town_hall {
        return Placement::silent();
    }

    // 2. A sender is required: `sender == null` returns before anything else
    //    (`CreateColonyMessage.java:107-110`). A dispenser has nobody to answer,
    //    so it founds nothing here either.
    let Some(founder) = facts.founder else {
        return Placement::silent();
    };

    // 3. The spawn the two distances are measured from. **A rule of this port**:
    //    `getSharedSpawnPos()` always answers, `level_respawn_data` does not, and
    //    a founding measured from a guessed origin would be worse than a refusal.
    let Some(spawn) = facts.spawn else {
        return Placement::refused(facts.at, Line::Refused(Refusal::NoSpawn { at: facts.at }));
    };

    // 4. Every rule `founding` owns, in its order, on the facts it is given.
    let founding = Founding::new(
        founder,
        facts.at,
        facts.dimension,
        spawn,
        facts.ground,
        facts.colonies,
    )
    .with_rules(facts.rules);

    match founding::found(&founding) {
        Ok(founded) => {
            Placement::founded(founded).granting(structure_placed(criteria))
        }
        Err(refusal) => Placement::refused(facts.at, Line::Refused(Refusal::Founding(refusal))),
    }
}

/// The `StructurePlaced` criteria the port's own book waits for.
///
/// Java reads the registered criteria from the advancement data the game loads.
/// The port's book is [`TREE`], the 62 rows that data holds
/// (`crate::advancements::tree`), so the waiting criteria are the rows whose
/// condition is a `StructurePlaced` event, narrowed by the `hut_name` that row
/// carries — not a hut name written here.
fn registered_structure_placed() -> Vec<Instance> {
    let mut registered = Vec::new();
    for advancement in TREE {
        let mut huts: Vec<&'static str> = Vec::new();
        match advancement.condition {
            Condition::Happened(Event::StructurePlaced { hut }) => huts.push(hut),
            Condition::HappenedAll(events) | Condition::HappenedAny(events) => {
                huts.extend(events.iter().filter_map(|event| match event {
                    Event::StructurePlaced { hut } => Some(*hut),
                    _ => None,
                }));
            }
            _ => {}
        }
        for hut in huts {
            // The trigger reads `hut_name` and nothing else
            // (`PlaceStructureCriterionInstance.java:52-62`), so `Text` is the
            // one field it cannot refuse.
            if let Ok(instance) = Instance::from_fields(
                Trigger::StructurePlaced,
                &[("hut_name", Field::Text(hut))],
            ) {
                registered.push(instance);
            }
        }
    }
    registered
}

/// The `StructurePlaced` criteria a founding satisfies.
///
/// The firing is the one the site table declares for the placer
/// (`SurvivalHandler.java:192`), with the town hall's **blueprint** name — the
/// building's name, not the block's (`AbstractBlockHut.getBlueprintName`,
/// `:344-347`; `crate::building::Kind::TownHall.name()` is `townhall`). The
/// managers' row (`:196`) goes through a colony that does not exist yet at this
/// point, so it is not this firing.
fn structure_placed(registered: &[Instance]) -> Vec<Instance> {
    let placer_site =
        sites_of(Trigger::StructurePlaced).any(|site| site.audience == Audience::Placer);
    if !placer_site {
        return Vec::new();
    }
    let mut listeners = Listeners::new(Trigger::StructurePlaced);
    for instance in registered {
        listeners.add(*instance);
    }
    // `Fired::Hut` is exactly the shape the site's `argument` names, so this
    // cannot be a `WrongArgument`; a value is returned rather than a panic so a
    // hook never takes the server down.
    listeners
        .trigger(&Fired::Hut(crate::building::Kind::TownHall.name()))
        .unwrap_or_default()
}

/// What [`apply`] managed to do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, closed on purpose
pub struct Applied {
    /// The colony that was registered, `None` when the placement created none.
    pub colony: Option<i32>,
    /// How many chunks the store claimed for it.
    pub chunks: usize,
    /// The effects the world refused, in order. Empty is "it all happened"; the
    /// caller is the one that can tell the player what a gap costs.
    pub missing: Vec<Effect>,
}

/// Applies a decision: the store first, then the world, then the line.
///
/// `store.register` is `createColony`'s first two writes (`:101-105`); a store
/// that refuses an id is a named [`LookupRefusal`], and **nothing** is written to
/// the world in that case: the effects are not even reached.
pub fn apply(
    store: &mut dyn Store,
    writes: &mut dyn Writes,
    placement: &Placement,
) -> Result<Applied, LookupRefusal> {
    let mut applied = Applied::default();

    // 1. The colony exists before anything in the world names it, as in Java.
    if let Some(founded) = &placement.founded {
        applied.chunks = store.register(founded)?;
        applied.colony = Some(founded.colony.id);
    }

    // 2. The world, in the order the journal names (`:104-118`, then `:176`).
    for effect in &placement.effects {
        let done = match effect {
            Effect::Break { at } => writes.break_block(*at),
            Effect::Record { at } => placement
                .founded
                .as_ref()
                .is_some_and(|founded| writes.write_record(*at, &founded.colony)),
            Effect::Link { at, colony } => writes.link(*at, *colony),
            Effect::Store { at } => writes.write_store(*at, &store.compound()),
        };
        if !done {
            applied.missing.push(effect.clone());
        }
    }

    // 3. The player last: a line that says "founded" must not arrive before the
    //    record it names exists.
    if let Some(text) = messages::line(&placement.line, store.existing()) {
        writes.tell(text);
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advancements_api::criterion::Field;
    use crate::colony::Colony as Record;
    use crate::founding::{
        Air, Colonies, Founder, Refusal as FoundingRefusal, Registry, Rules,
    };
    use crate::manager::Manager;
    use mod_api::{Compound, Text};

    const OWNER: u128 = 7;
    const OTHER: u128 = 9;
    const OVERWORLD: &str = "minecraft:overworld";
    /// Chunk [6, 6]: past the 128-block range from a spawn at the origin.
    const AT: [i32; 3] = [100, 70, 100];
    const SPAWN: [i32; 3] = [0, 70, 0];

    /// A ground that holds the town hall and nothing else: what the block entity
    /// this very placement created looks like to `founding::Ground`.
    struct Hall;

    impl crate::founding::Ground for Hall {
        fn is_free(&self, _at: [i32; 3]) -> bool {
            true
        }

        fn holds_town_hall(&self, _at: [i32; 3]) -> bool {
            true
        }
    }

    const WITH_HALL: Hall = Hall;
    /// As a `const`, so the `Facts` a test case builds can borrow it.
    const AIR: Air = Air;

    /// The facts of a town hall placed by `owner`, on free ground.
    fn facts<'a>(ground: &'a dyn crate::founding::Ground, colonies: &'a dyn Colonies) -> Facts<'a> {
        Facts::new(OVERWORLD, AT, ground, colonies)
            .town_hall()
            .placed_by(Founder::new(OWNER, "Simon"))
            .with_spawn(SPAWN)
    }

    /// Every write the world was asked for, in order, and what it answered.
    #[derive(Default)]
    struct Recorder {
        names: Vec<&'static str>,
        broken: Vec<[i32; 3]>,
        records: Vec<(i32, i32)>,
        links: Vec<(i32, [i32; 3])>,
        stores: Vec<[i32; 3]>,
        told: Vec<String>,
        refuse: bool,
    }

    impl Writes for Recorder {
        fn break_block(&mut self, at: [i32; 3]) -> bool {
            self.names.push("break");
            self.broken.push(at);
            !self.refuse
        }

        fn write_record(&mut self, _at: [i32; 3], colony: &Record) -> bool {
            self.names.push("record");
            self.records.push((colony.id, colony.center[0]));
            !self.refuse
        }

        fn link(&mut self, at: [i32; 3], colony: i32) -> bool {
            self.names.push("link");
            self.links.push((colony, at));
            !self.refuse
        }

        fn write_store(&mut self, at: [i32; 3], _store: &Compound) -> bool {
            self.names.push("store");
            self.stores.push(at);
            !self.refuse
        }

        fn tell(&mut self, line: Text) -> bool {
            self.names.push("tell");
            self.told.push(format!("{line:?}"));
            true
        }
    }

    #[test]
    fn a_town_hall_on_free_ground_founds_the_colony_and_writes_three_things() {
        let colonies = Registry::new();
        let placement = place(&facts(&WITH_HALL, &colonies));
        assert_eq!(
            placement.effects,
            vec![
                Effect::Record { at: AT },
                Effect::Link { at: AT, colony: 1 },
                Effect::Store { at: AT },
            ],
            "the record, then the link, then the manager's compound"
        );
        let colony = placement.colony().expect("the colony exists");
        assert_eq!((colony.id, colony.name.as_str()), (1, "Simon's Colony"));
        assert_eq!(colony.center, AT);
        assert_eq!(
            placement.line,
            Line::Founded { id: 1, name: "Simon's Colony".to_owned() }
        );
    }

    #[test]
    fn founding_fires_structure_placed() {
        // The row the book holds is narrowed to the town hall; a builder row is
        // a different hut and must not pass the same firing.
        let town_hall = Instance::from_fields(
            Trigger::StructurePlaced,
            &[("hut_name", Field::Text("townhall"))],
        )
        .expect("structure_placed reads its hut");
        let builder = Instance::from_fields(
            Trigger::StructurePlaced,
            &[("hut_name", Field::Text("builder"))],
        )
        .expect("structure_placed reads its hut");

        // The in-game path: `place` is what the hook calls, and it takes the
        // waiting criteria from the port's own book (`advancements::tree`).
        let colonies = Registry::new();
        let founding = facts(&WITH_HALL, &colonies);
        let placement = place(&founding);
        assert_eq!(
            placement.founder,
            founding.founder.map(|founder| founder.player),
            "the criteria are the placer's, not a player invented here"
        );
        assert_eq!(placement.criteria, vec![town_hall]);

        // A registered criterion the firing does not satisfy is not granted.
        let filtered = place_with(&facts(&WITH_HALL, &colonies), &[town_hall, builder]);
        assert_eq!(filtered.criteria, vec![town_hall]);

        // The same book, a refused founding: nothing fires, and the refusal is
        // the distance rule and not just "no colony".
        let mut store = Manager::new();
        store
            .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
            .expect("a free id");
        let refused = place(&facts(&WITH_HALL, &store));
        assert_eq!(
            refused.line,
            Line::Refused(Refusal::Founding(FoundingRefusal::TooCloseToColony {
                id: 1,
                distance: 100,
                required: 128,
            }))
        );
        assert_eq!(refused.founder, None);
        assert!(refused.criteria.is_empty(), "a refusal grants no criterion");
    }

    #[test]
    fn a_refused_founding_breaks_the_block_and_leaves_no_colony_behind_it() {
        // The store already holds one colony, of another player, 100 blocks away:
        // nearer than the 128 the rules demand.
        let mut store = Manager::new();
        store
            .insert(Record::new(1, "Neighbour", OVERWORLD, [200, 70, 100], OTHER))
            .expect("a free id");
        let colonies_before = store.existing().ids();

        let placement = place(&facts(&WITH_HALL, &store));
        assert_eq!(
            placement.line,
            Line::Refused(Refusal::Founding(FoundingRefusal::TooCloseToColony {
                id: 1,
                distance: 100,
                required: 128,
            }))
        );
        assert_eq!(
            placement.effects,
            vec![Effect::Break { at: AT }],
            "a refusal costs the block and nothing else"
        );
        assert!(placement.colony().is_none(), "by construction, not by care");

        // And applying it changes nothing but the world's block.
        let mut world = Recorder::default();
        let applied = apply(&mut store, &mut world, &placement).expect("the store is asked nothing");
        assert_eq!(applied.colony, None);
        assert_eq!(applied.missing, Vec::new());
        assert_eq!(world.names, vec!["break", "tell"], "no record, no link, no store");
        assert_eq!(world.broken, vec![AT]);
        assert_eq!(
            store.existing().ids(),
            colonies_before,
            "the refusal left the store exactly as it was"
        );
    }

    #[test]
    fn a_block_that_is_not_the_town_hall_is_left_alone() {
        let colonies = Registry::new();
        let facts = Facts::new(OVERWORLD, AT, &WITH_HALL, &colonies)
            .placed_by(Founder::new(OWNER, "Simon"))
            .with_spawn(SPAWN);
        let placement = place(&facts);
        assert_eq!(placement, Placement::silent());
        assert!(placement.effects.is_empty(), "not even the block is touched");
    }

    #[test]
    fn a_dispenser_founds_nothing_and_is_told_nothing() {
        let colonies = Registry::new();
        let facts = Facts::new(OVERWORLD, AT, &WITH_HALL, &colonies)
            .town_hall()
            .with_spawn(SPAWN);
        assert_eq!(place(&facts), Placement::silent(), "nobody to answer");
    }

    #[test]
    fn a_world_that_has_not_chosen_its_spawn_refuses_and_costs_the_block() {
        let colonies = Registry::new();
        let facts = Facts::new(OVERWORLD, AT, &WITH_HALL, &colonies)
            .town_hall()
            .placed_by(Founder::new(OWNER, "Simon"));
        let placement = place(&facts);
        assert_eq!(
            placement.line,
            Line::Refused(Refusal::NoSpawn { at: AT }),
            "a rule of this port: a distance from a guessed spawn is worse than none"
        );
        assert_eq!(placement.effects, vec![Effect::Break { at: AT }]);
        assert!(placement.colony().is_none());
    }

    #[test]
    fn every_refusal_names_the_rule_and_costs_the_block_only() {
        // Four different rule families, each with its own facts.
        let empty = Registry::new();
        let mut neighbour = Registry::new();
        neighbour.insert(Record::new(1, "Neighbour", OVERWORLD, AT, OTHER));

        let cases: Vec<(Facts<'_>, &'static str)> = vec![
            (
                Facts::new(OVERWORLD, AT, &AIR, &empty)
                    .town_hall()
                    .placed_by(Founder::new(OWNER, "Simon"))
                    .with_spawn(SPAWN),
                "founding.refusal.no_town_hall",
            ),
            (
                facts(&WITH_HALL, &empty)
                    .with_spawn([AT[0] + 50, AT[1], AT[2]])
                    .with_rules(Rules { min_from_spawn: 500, ..Rules::DEFAULT }),
                "founding.refusal.too_close_to_spawn",
            ),
            (
                facts(&WITH_HALL, &empty)
                    .with_spawn([AT[0] + 5_000, AT[1], AT[2]])
                    .with_rules(Rules { max_from_spawn: 1_000, ..Rules::DEFAULT }),
                "founding.refusal.too_far_from_spawn",
            ),
            (facts(&WITH_HALL, &neighbour), "founding.refusal.too_close_to_colony"),
        ];

        for (facts, name) in cases {
            let placement = place(&facts);
            assert_eq!(
                placement.effects,
                vec![Effect::Break { at: AT }],
                "{name} should cost the block and nothing else"
            );
            assert!(placement.colony().is_none(), "{name} founded no colony");
            let Line::Refused(refusal) = &placement.line else {
                panic!("{name} was not refused");
            };
            assert_eq!(refusal.name(), name);
        }
    }

    #[test]
    fn a_player_who_already_owns_a_colony_is_refused_whatever_the_distance() {
        let mut far = Registry::new();
        far.insert(Record::new(1, "Elsewhere", OVERWORLD, [5_000, 70, 5_000], OWNER));
        let placement = place(&facts(&WITH_HALL, &far));
        assert_eq!(
            placement.line,
            Line::Refused(Refusal::Founding(FoundingRefusal::AlreadyOwns { id: 1 })),
            "another colony of the same player, however far, is the rule that fires"
        );
    }

    #[test]
    fn the_store_registers_the_colony_and_claims_its_ground() {
        let mut store = Manager::new();
        let colonies = Registry::new();
        let placement = place(&facts(&WITH_HALL, &colonies));
        let mut world = Recorder::default();
        let applied = apply(&mut store, &mut world, &placement).expect("a free id");

        assert_eq!(applied.colony, Some(1));
        assert_eq!(applied.chunks, 81, "a claim of radius 4 is 9 by 9 chunks");
        assert_eq!(store.len(), 1);
        let colony = store.record(1).expect("registered");
        assert_eq!(colony.name, "Simon's Colony");
        assert_eq!(colony.center, AT);
        assert_eq!(
            store.owner_at(OVERWORLD, AT),
            Some(1),
            "the town hall's own chunk belongs to the new colony"
        );
    }

    #[test]
    fn the_world_writes_happen_in_the_journal_order_and_the_line_comes_last() {
        let mut store = Manager::new();
        let colonies = Registry::new();
        let placement = place(&facts(&WITH_HALL, &colonies));
        let mut world = Recorder::default();
        apply(&mut store, &mut world, &placement).expect("a free id");

        assert_eq!(world.names, vec!["record", "link", "store", "tell"]);
        assert_eq!(world.records, vec![(1, AT[0])], "the colony's own record");
        assert_eq!(world.links, vec![(1, AT)], "the town hall points at itself");
        assert_eq!(world.stores, vec![AT], "the manager's compound, on the town hall");
        assert_eq!(world.told.len(), 1, "one line, on the action bar");
    }

    #[test]
    fn a_second_founding_by_the_same_player_leaves_the_store_at_one_colony() {
        let mut store = Manager::new();
        let placement = place(&facts(&WITH_HALL, &Registry::new()));
        apply(&mut store, &mut Recorder::default(), &placement).expect("a free id");
        assert_eq!(store.len(), 1);

        // The same player, a second town hall 4 000 blocks away: still one colony.
        let second = Placement {
            line: Line::Refused(Refusal::Founding(FoundingRefusal::AlreadyOwns { id: 1 })),
            effects: vec![Effect::Break { at: [4_000, 70, 4_000] }],
            founded: None,
            founder: None,
            criteria: Vec::new(),
        };
        let mut world = Recorder::default();
        apply(&mut store, &mut world, &second).expect("nothing to register");
        assert_eq!(store.len(), 1, "a refusal registers nothing");
        assert_eq!(world.names, vec!["break", "tell"]);
    }

    #[test]
    fn a_store_that_refuses_the_id_writes_nothing_to_the_world() {
        #[derive(Default)]
        struct Full(Manager);

        impl Store for Full {
            fn existing(&self) -> &dyn Colonies {
                &self.0
            }

            fn register(&mut self, _: &Founded) -> Result<usize, LookupRefusal> {
                Err(LookupRefusal::IdTaken { id: 1 })
            }

            fn compound(&self) -> Compound {
                Compound::new()
            }
        }

        let placement = place(&facts(&WITH_HALL, &Registry::new()));
        let mut store = Full::default();
        let mut world = Recorder::default();
        assert_eq!(
            apply(&mut store, &mut world, &placement),
            Err(LookupRefusal::IdTaken { id: 1 })
        );
        assert!(world.names.is_empty(), "the effects are not even reached");
    }

    #[test]
    fn a_world_that_refuses_a_write_says_which_effects_it_lost() {
        let mut store = Manager::new();
        let placement = place(&facts(&WITH_HALL, &Registry::new()));
        let mut world = Recorder {
            refuse: true,
            ..Recorder::default()
        };
        let applied = apply(&mut store, &mut world, &placement).expect("a free id");
        assert_eq!(applied.colony, Some(1), "the store did register it");
        assert_eq!(
            applied.missing,
            placement.effects,
            "every effect the world said no to is reported, in order"
        );
    }

    #[test]
    fn an_effect_names_itself_for_a_log_line() {
        for effect in [
            Effect::Break { at: AT },
            Effect::Record { at: AT },
            Effect::Link { at: AT, colony: 1 },
            Effect::Store { at: AT },
        ] {
            assert!(effect.name().starts_with("wire_founding.effect."));
        }
    }
}
