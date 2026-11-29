//! The listening set, and the ten `…Listeners` subclasses that feed it.
//!
//! Java reference: `CriterionListeners.java:18-67` — the base class every
//! trigger instantiates once per player — and the ten `…Listeners.java` files
//! under `api/advancements/<trigger>/` that extend it. Together with the 16
//! `…Trigger` and 16 `…CriterionInstance` classes, they are the 42 classes of
//! the 16 packages this module ports.
//!
//! **What a subclass adds, and what this file does with it.** Each one is a
//! five-line `trigger(...)` that forwards to the base with a predicate
//! (`BuildingAddRecipeListeners.java:18-21`); its whole content is the argument
//! list. That list is already [`Fired`], and [`Decl::argument`] says which shape
//! each trigger takes, so the ten forwarders are one [`Listeners::trigger`]
//! plus the names in [`ADAPTERS`]. Re-typing a `test` per trigger here would be
//! the duplicate implementation the brief forbids.
//!
//! **What the base class does.** Three things, kept apart as Java has them:
//!
//! | Java | Here |
//! | --- | --- |
//! | `add` / `remove` / `isEmpty` (`:33-50`) | [`Listeners::add`], [`Listeners::remove`], [`Listeners::is_empty`] |
//! | `trigger()` (`:53-58`): every listener runs, no test | [`Listeners::trigger_all`] |
//! | `trigger(Predicate)` (`:62-71`): test every listener, then grant the passing ones | [`Listeners::trigger`] |
//!
//! **The one thing that is not the game's.** Java keys the set by
//! `PlayerAdvancements` (`CriterionListeners.java:20`): one set per player, and
//! `AbstractCriterionTrigger.removePlayerListener` (`:62-74`) drops a listener
//! once its criterion is granted. A wasm mod has no player book, so a set here
//! is per colony and the caller grants from
//! [`crate::advancements::unlock::Progress`]; the difference is the one
//! `MANQUANT.md` §2 already names.
//!
//! **The one thing that is stricter than Java.** Java's predicate answers a
//! `boolean` and cannot fail; a [`Fired`] whose shape is not the trigger's is a
//! port bug, and [`Listeners::trigger`] returns it as
//! [`criterion::Refusal::WrongArgument`](super::criterion::Refusal) instead of
//! granting nothing quietly. Nothing is granted when it refuses: Java has no
//! state to leave half-granted in this case.

use super::criterion::{Argument, Fired, Instance, Refusal};
use super::trigger::Trigger;

/// One `…Listeners` subclass: its name, the `trigger(...)` it adds, and the
/// file:line that proves both.
#[derive(Clone, Copy, Debug)]
// exhaustive: this port's own table, one row per subclass
pub struct Adapter {
    /// The trigger whose set this subclass feeds.
    pub trigger: Trigger,
    /// The `…Listeners` class, named after the `trigger(...)` it adds.
    pub class: &'static str,
    /// Its `trigger(...)` method, which only forwards to [`Listeners::trigger`].
    pub line: &'static str,
    /// The shape that `trigger(...)` takes, checked against
    /// [`super::trigger::Decl::argument`].
    pub argument: Argument,
}

/// The ten subclasses, in `Trigger::ALL` order. The six triggers missing here
/// instantiate the base `CriterionListeners<…>` directly
/// (`MaxFieldsTrigger.java:15` and its five siblings), so they need no class of
/// their own.
pub static ADAPTERS: [Adapter; 10] = [
    Adapter {
        trigger: Trigger::SupplyPlaced,
        class: "PlaceSupplyListeners",
        line: "PlaceSupplyListeners.java:16-19",
        argument: Argument::None,
    },
    Adapter {
        trigger: Trigger::StructurePlaced,
        class: "PlaceStructureListeners",
        line: "PlaceStructureListeners.java:17-20",
        argument: Argument::Hut,
    },
    Adapter {
        trigger: Trigger::CreateBuildRequest,
        class: "CreateBuildRequestListeners",
        line: "CreateBuildRequestListeners.java:17-20",
        argument: Argument::HutAndLevel,
    },
    Adapter {
        trigger: Trigger::OpenGuiWindow,
        class: "OpenGuiWindowListeners",
        line: "OpenGuiWindowListeners.java:18-21",
        argument: Argument::Window,
    },
    Adapter {
        trigger: Trigger::ClickGuiButton,
        class: "ClickGuiButtonListeners",
        line: "ClickGuiButtonListeners.java:18-21",
        argument: Argument::ButtonAndWindow,
    },
    Adapter {
        trigger: Trigger::CitizenEatFood,
        class: "CitizenEatFoodListeners",
        line: "CitizenEatFoodListeners.java:18-21",
        argument: Argument::Item,
    },
    Adapter {
        trigger: Trigger::BuildingAddRecipe,
        class: "BuildingAddRecipeListeners",
        line: "BuildingAddRecipeListeners.java:18-21",
        argument: Argument::Recipe,
    },
    Adapter {
        trigger: Trigger::CompleteBuildRequest,
        class: "CompleteBuildRequestListeners",
        line: "CompleteBuildRequestListeners.java:17-20",
        argument: Argument::HutAndLevel,
    },
    Adapter {
        trigger: Trigger::ColonyPopulation,
        class: "ColonyPopulationListeners",
        line: "ColonyPopulationListeners.java:17-20",
        argument: Argument::Count,
    },
    Adapter {
        trigger: Trigger::ArmyPopulation,
        class: "ArmyPopulationListeners",
        line: "ArmyPopulationListeners.java:17-20",
        argument: Argument::Count,
    },
];

/// The subclass that feeds `trigger`'s set, or `None` for the six that use the
/// base class directly.
pub fn adapter(trigger: Trigger) -> Option<&'static Adapter> {
    ADAPTERS.iter().find(|adapter| adapter.trigger == trigger)
}

/// `CriterionListeners<T>` (`CriterionListeners.java:18`): the criteria of one
/// trigger waiting for a firing.
///
/// The `T` of Java is [`Instance::trigger`] here: a set belongs to one trigger,
/// and [`Listeners::add`] refuses an instance of another. A `Vec` with `contains`
/// keeps Java's `Set` semantics (`:21`): the same criterion registered twice
/// fires once.
#[derive(Clone, Debug)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Listeners {
    trigger: Trigger,
    instances: Vec<Instance>,
}

impl Listeners {
    /// An empty set for `trigger`.
    pub fn new(trigger: Trigger) -> Listeners {
        Listeners {
            trigger,
            instances: Vec::new(),
        }
    }

    /// The trigger every instance of this set names.
    pub fn kind(&self) -> Trigger {
        self.trigger
    }

    /// `isEmpty` (`:33-36`).
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// How many criteria are waiting.
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    /// The registered criteria, in registration order.
    pub fn instances(&self) -> &[Instance] {
        &self.instances
    }

    /// `add` (`:39-42`), as a `Set` add: `true` when the set changed.
    ///
    /// An instance of another trigger is **not** added and answers `false`:
    /// Java cannot express it, because `CriterionListeners<U>` is typed.
    pub fn add(&mut self, instance: Instance) -> bool {
        if instance.trigger != self.trigger || self.instances.contains(&instance) {
            return false;
        }
        self.instances.push(instance);
        true
    }

    /// `remove` (`:45-48`); `true` when the set changed.
    pub fn remove(&mut self, instance: &Instance) -> bool {
        match self.instances.iter().position(|known| known == instance) {
            Some(index) => {
                self.instances.remove(index);
                true
            }
            None => false,
        }
    }

    /// `trigger()` (`:53-58`): every listener runs, **without** a test. It is
    /// what `PlaceSupplyListeners.trigger()` (`:16-19`) calls, the one no-argument
    /// subclass in the mod.
    pub fn trigger_all(&self) -> &[Instance] {
        &self.instances
    }

    /// `trigger(Predicate)` (`:62-71`): test every listener against the same
    /// firing, then hand back the ones that passed so the caller grants them.
    ///
    /// The base class collects first and grants afterwards (`:64-70`) so that a
    /// listener removed by another listener's grant cannot break the loop; this
    /// port keeps the collect-then-return shape for the same reason.
    pub fn trigger(&self, fired: &Fired) -> Result<Vec<Instance>, Refusal> {
        let mut granted = Vec::new();
        for instance in &self.instances {
            if instance.test(fired)? {
                granted.push(*instance);
            }
        }
        Ok(granted)
    }
}

#[cfg(test)]
mod tests {
    use super::super::criterion::Field;
    use super::*;

    fn population(count: i32) -> Instance {
        Instance::from_fields(
            Trigger::ColonyPopulation,
            &[("population_count", Field::Number(count))],
        )
        .expect("colony_population reads its count")
    }

    #[test]
    fn the_ten_subclasses_are_the_ten_triggers_with_an_argument_or_a_supply() {
        assert_eq!(ADAPTERS.len(), 10);
        // One row per trigger: no duplicate, no gap.
        for (index, adapter) in ADAPTERS.iter().enumerate() {
            assert_eq!(
                Trigger::ALL
                    .iter()
                    .filter(|t| **t == adapter.trigger)
                    .count(),
                1,
                "{} appears once",
                adapter.class
            );
            if index > 0 {
                assert!(
                    ADAPTERS[index - 1].trigger < adapter.trigger,
                    "ADAPTERS follows Trigger::ALL order"
                );
            }
            // The class is the trigger class's stem plus `Listeners`, which is
            // how the ten files are named.
            assert_eq!(
                adapter.class,
                format!(
                    "{}Listeners",
                    adapter.trigger.trigger_class().trim_end_matches("Trigger")
                )
            );
            // Its `trigger(...)` shape is the one the trigger declares.
            assert_eq!(
                adapter.argument,
                adapter.trigger.argument(),
                "{}",
                adapter.class
            );
            // And every one of them cites its file and line.
            assert!(
                adapter.line.ends_with(".java:17-20")
                    || adapter.line.ends_with(".java:16-19")
                    || adapter.line.ends_with(".java:18-21")
            );
        }
        // The six without a subclass instantiate the base directly.
        let without: Vec<&str> = Trigger::ALL
            .iter()
            .filter(|trigger| adapter(**trigger).is_none())
            .map(|trigger| trigger.bare())
            .collect();
        assert_eq!(
            without,
            vec![
                "max_fields",
                "deep_mine",
                "all_barracks_towers",
                "citizen_bury",
                "citizen_resurrect",
                "undertaker_totem",
            ]
        );
    }

    #[test]
    fn the_five_packages_that_were_partial_name_all_three_of_their_classes() {
        // The five packages ETAT.md reported at 1/3: each now has its
        // `…Trigger`, `…CriterionInstance` and `…Listeners` on the table.
        let trios = [
            (
                Trigger::BuildingAddRecipe,
                "BuildingAddRecipeTrigger",
                "BuildingAddRecipeCriterionInstance",
                "BuildingAddRecipeListeners",
            ),
            (
                Trigger::CreateBuildRequest,
                "CreateBuildRequestTrigger",
                "CreateBuildRequestCriterionInstance",
                "CreateBuildRequestListeners",
            ),
            (
                Trigger::CompleteBuildRequest,
                "CompleteBuildRequestTrigger",
                "CompleteBuildRequestCriterionInstance",
                "CompleteBuildRequestListeners",
            ),
            (
                Trigger::CitizenEatFood,
                "CitizenEatFoodTrigger",
                "CitizenEatFoodCriterionInstance",
                "CitizenEatFoodListeners",
            ),
            (
                Trigger::ColonyPopulation,
                "ColonyPopulationTrigger",
                "ColonyPopulationCriterionInstance",
                "ColonyPopulationListeners",
            ),
        ];
        for (trigger, trigger_class, instance_class, listeners_class) in trios {
            assert_eq!(trigger.trigger_class(), trigger_class);
            assert_eq!(trigger.class(), instance_class);
            assert_eq!(adapter(trigger).map(|row| row.class), Some(listeners_class));
        }
    }

    #[test]
    fn a_registered_criterion_fires_once_when_its_test_passes() {
        let mut listeners = Listeners::new(Trigger::ColonyPopulation);
        assert!(listeners.is_empty());
        assert!(listeners.add(population(5)));
        // A duplicate is the same criterion: `Set` semantics, not a second fire.
        assert!(!listeners.add(population(5)));
        assert_eq!(listeners.len(), 1);
        assert_eq!(listeners.kind(), Trigger::ColonyPopulation);

        assert!(listeners.trigger(&Fired::Count(4)).unwrap().is_empty());
        assert_eq!(listeners.trigger(&Fired::Count(5)).unwrap().len(), 1);
        assert_eq!(listeners.trigger(&Fired::Count(9)).unwrap().len(), 1);
    }

    #[test]
    fn trigger_all_runs_the_listeners_java_tests_with_nothing() {
        let mut listeners = Listeners::new(Trigger::SupplyPlaced);
        // The subclass's `trigger()` forwards with `instance -> true`
        // (`PlaceSupplyListeners.java:16-19`): no test, every listener runs.
        assert!(listeners.add(Instance::open(Trigger::SupplyPlaced)));
        assert_eq!(listeners.trigger_all().len(), 1);
        // A supply firing carries no argument, so it also passes `trigger`.
        assert_eq!(listeners.trigger(&Fired::Nothing).unwrap().len(), 1);
    }

    #[test]
    fn removing_a_listener_takes_it_out_and_an_absent_one_changes_nothing() {
        let mut listeners = Listeners::new(Trigger::ColonyPopulation);
        let five = population(5);
        assert!(listeners.add(five));
        assert!(listeners.remove(&five));
        assert!(listeners.is_empty());
        assert!(!listeners.remove(&five));
        assert!(listeners.trigger(&Fired::Count(5)).unwrap().is_empty());
    }

    #[test]
    fn an_instance_of_another_trigger_is_not_added() {
        let mut listeners = Listeners::new(Trigger::ColonyPopulation);
        // Java's `CriterionListeners<U>` makes this a compile error.
        assert!(!listeners.add(Instance::open(Trigger::DeepMine)));
        assert!(listeners.is_empty());
    }

    #[test]
    fn a_wrong_argument_refuses_the_firing_instead_of_granting_nothing() {
        let mut listeners = Listeners::new(Trigger::ColonyPopulation);
        assert!(listeners.add(population(5)));
        let refusal = listeners.trigger(&Fired::Hut("baker")).unwrap_err();
        assert_eq!(refusal.name(), "criterion.refusal.wrong_argument");
        assert!(matches!(
            refusal,
            Refusal::WrongArgument {
                trigger: Trigger::ColonyPopulation,
                expected: Argument::Count,
                got: Argument::Hut,
            }
        ));
    }
}
