//! One criterion instance: what a row may narrow, what that narrowing means,
//! and the firing it accepts.
//!
//! Java reference: the 16 `…CriterionInstance` classes of
//! `api/advancements/<trigger>/`, each a `test(...)` over the arguments its
//! trigger passes, plus a `deserializeFromJson` / `serializeToJson` pair. This
//! file is that pair and that test, as data.
//!
//! **Why an instance and not just a condition.** `crate::advancements::condition`
//! answers "does this row's condition hold in the colony"; it is built from
//! `tree::TREE`'s static rows. A *content* row, on the other hand, arrives as a
//! `conditions` object that can narrow a trigger eleven different ways — with a
//! hut name, a level, a count, a button, a window, an item list, a grid size.
//! [`Instance`] is that object after reading, and [`Instance::test`] is Java's
//! `test(...)`. The two are different questions and both are needed: one asks
//! the colony, the other asks what just happened.
//!
//! **The comparison is not retyped.** Every case that narrows to a full event
//! builds the wanted [`Event`] and hands it to `Event::accepts`, which is where
//! `equalsIgnoreCase` and `required <= reached` already live
//! (`state.rs`, *The direction matters*). What this file adds is **which**
//! event a row describes — and the three ways a row describes none.
//!
//! **The three ways a row says "anything".** This is where a faithful port and
//! a tidy one part company, and the three are kept as Java has them:
//!
//! | what the file says | what Java does | where |
//! | --- | --- | --- |
//! | the key is absent | matching instance stays `null` → `test` returns `true` | every `test` |
//! | `"level": -1` | `-1` is the field's default, so the level is not compared | `CompleteBuildRequestCriterionInstance.java:19`, `:58` |
//! | `"crafting_size": -1` | same sentinel on the grid | `BuildingAddRecipeCriterionInstance.java:18`, `:71` |
//!
//! **Three asymmetries the data can hit, and the port keeps.**
//!
//! 1. `click_gui_button` reads `window_resource_location` **inside** the
//!    `button_id` branch (`ClickGuiButtonCriterionInstance.java:74-82`): a row
//!    with a window and no button is the *default* instance and matches every
//!    click, whatever the window.
//! 2. `building_add_recipe` reads `crafting_size` inside the `items` branch
//!    (`:86-95`): a grid size with no item list is never read.
//! 3. `open_gui_window` compares with `Objects.equals` (`:45`), not with a null
//!    test: the default instance (`windowResource == null`) matches **no** real
//!    window, because the trigger always passes one
//!    (`OpenGuiWindowTriggerMessage.java:58`). It is the exact opposite of the
//!    other eleven, and it is why an `open_gui_window` row without
//!    `window_resource_location` is dead data.
//!
//! `serializeToJson` is ported too ([`Instance::to_fields`]) because it is not
//! the inverse of the parse: `level` is written when it is `>= 0` regardless of
//! `hut_name` (`:97-100`), while the parse only reads it when `hut_name` is
//! there. A round trip therefore *keeps* a `level` with no `hut_name`, and
//! *drops* a `level: -1`.

use crate::advancements::state::Event;

use super::trigger::Trigger;

/// The `trigger(...)` parameter list, after the `ServerPlayer`.
///
/// Taken from the 16 `…Trigger` classes: `trigger(player)`,
/// `trigger(player, String)`, `trigger(player, String, int)`,
/// `trigger(player, ResourceLocation)`, `trigger(player, String, ResourceLocation)`,
/// `trigger(player, ItemStack)` and `trigger(player, IRecipeStorage)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Argument {
    /// `trigger(player)` — the seven condition-less triggers.
    None,
    /// `trigger(player, int)`: a population or an army (`test(int)`).
    Count,
    /// `trigger(player, String)`: a structure or hut type name.
    Hut,
    /// `trigger(player, String, int)`: a building type and a level.
    HutAndLevel,
    /// `trigger(player, String, ResourceLocation)`: `click_gui_button`.
    ButtonAndWindow,
    /// `trigger(player, ResourceLocation)`: `open_gui_window`.
    Window,
    /// `trigger(player, ItemStack)`: `citizen_eat_food`.
    Item,
    /// `trigger(player, IRecipeStorage)`: `building_add_recipe`.
    Recipe,
}

impl Argument {
    /// A stable name for logs and tests.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Count => "count",
            Self::Hut => "hut",
            Self::HutAndLevel => "hut_and_level",
            Self::ButtonAndWindow => "button_and_window",
            Self::Window => "window",
            Self::Item => "item",
            Self::Recipe => "recipe",
        }
    }
}

/// What a call site passed when it fired the trigger: the arguments of
/// `Argument`, actually supplied.
///
/// Strings are `&'static str` because every name a call site passes is a static
/// of this mod — a building type path (`WorkOrderBuilding.java:256`), a window
/// resource (`ClickGuiButtonTriggerMessage.java:66`), an item id
/// (`ItemStackUtils.java:974`). [`Event`] holds `&'static str` for the same
/// reason, and [`Self::to_event`] is the conversion between the two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Fired {
    /// `trigger(player)`, for the seven condition-less triggers.
    Nothing,
    /// `trigger(player, int)` — a population or an army, in Java's own `int`.
    Count(i32),
    /// `trigger(player, String)`.
    Hut(&'static str),
    /// `trigger(player, String, int)`.
    HutAndLevel(&'static str, i32),
    /// `trigger(player, String, ResourceLocation)`.
    ButtonAndWindow(&'static str, &'static str),
    /// `trigger(player, ResourceLocation)`.
    Window(&'static str),
    /// `trigger(player, ItemStack)`, by the item's registry id.
    Item(&'static str),
    /// `trigger(player, IRecipeStorage)`: the primary output and the grid size.
    Recipe {
        output: &'static str,
        grid: i32,
    },
}

impl Fired {
    /// Which [`Argument`] shape this firing has.
    pub fn argument(&self) -> Argument {
        match self {
            Self::Nothing => Argument::None,
            Self::Count(_) => Argument::Count,
            Self::Hut(_) => Argument::Hut,
            Self::HutAndLevel(..) => Argument::HutAndLevel,
            Self::ButtonAndWindow(..) => Argument::ButtonAndWindow,
            Self::Window(_) => Argument::Window,
            Self::Item(_) => Argument::Item,
            Self::Recipe { .. } => Argument::Recipe,
        }
    }

    /// The engine's record of this firing, or `None` when the trigger measures
    /// rather than remembers.
    ///
    /// A count is not an event: `colony_population` and `army_population` are
    /// answered from [`crate::advancements::state::ColonyState`]
    /// (`citizens`, `army`), and recording "population 5 happened" would be a
    /// second copy of a number the state already holds.
    pub fn to_event(&self, trigger: Trigger) -> Option<Event> {
        match (trigger, self) {
            (Trigger::SupplyPlaced, Self::Nothing) => Some(Event::SupplyPlaced),
            (Trigger::MaxFields, Self::Nothing) => Some(Event::MaxFields),
            (Trigger::DeepMine, Self::Nothing) => Some(Event::DeepMine),
            (Trigger::AllBarracksTowers, Self::Nothing) => Some(Event::AllBarracksTowers),
            (Trigger::CitizenBury, Self::Nothing) => Some(Event::CitizenBuried),
            (Trigger::CitizenResurrect, Self::Nothing) => Some(Event::CitizenResurrected),
            (Trigger::UndertakerTotem, Self::Nothing) => Some(Event::UndertakerTotem),
            (Trigger::StructurePlaced, Self::Hut(hut)) => {
                Some(Event::StructurePlaced { hut: *hut })
            }
            (Trigger::CreateBuildRequest, Self::HutAndLevel(hut, level)) => {
                Some(Event::BuildRequested {
                    hut: *hut,
                    level: *level,
                })
            }
            (Trigger::CompleteBuildRequest, Self::HutAndLevel(hut, level)) => {
                Some(Event::BuildCompleted {
                    hut: *hut,
                    level: *level,
                })
            }
            (Trigger::ClickGuiButton, Self::ButtonAndWindow(button, window)) => {
                Some(Event::GuiClicked {
                    button: *button,
                    window: *window,
                })
            }
            (Trigger::OpenGuiWindow, Self::Window(window)) => {
                Some(Event::GuiOpened { window: *window })
            }
            (Trigger::CitizenEatFood, Self::Item(item)) => Some(Event::FoodEaten {
                item: Some(*item),
            }),
            (Trigger::BuildingAddRecipe, Self::Recipe { output, grid }) => {
                Some(Event::RecipeAdded {
                    output: *output,
                    grid: *grid,
                })
            }
            // The two measurements, and every shape a trigger does not take.
            _ => None,
        }
    }
}

/// A value of a row's `conditions` object, as the content loader read it.
///
/// Not a JSON parser: the loader has already turned `{"hut_name": "baker"}` into
/// a key and a value, and this is the value's type. `Texts` is what
/// `ItemPredicate.fromJsonArray` reads (`[{"items": ["minecraft:oak_door"]}]`)
/// flattened to the ids this port compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Field {
    Text(&'static str),
    Number(i32),
    Texts(&'static [&'static str]),
}

/// One criterion instance of the data: the trigger, and the narrowing a row
/// chose. Fields a trigger does not read stay at their constructor default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Instance {
    pub trigger: Trigger,
    /// `hut_name` (`structure_placed`, `create_build_request`,
    /// `complete_build_request`).
    pub hut: Option<&'static str>,
    /// `level`, and `-1` for "not compared" — the field's own default
    /// (`CompleteBuildRequestCriterionInstance.java:19`).
    pub level: i32,
    /// `population_count`, in Java's `int`: a negative count is accepted by the
    /// parse and matches everything, exactly as `int` does in Java.
    pub count: i32,
    /// `button_id`.
    pub button: Option<&'static str>,
    /// `window_resource_location`.
    pub window: Option<&'static str>,
    /// `items[].items`, the accepted outputs or foods.
    pub items: Option<&'static [&'static str]>,
    /// `crafting_size`, and `-1` for "not compared"
    /// (`BuildingAddRecipeCriterionInstance.java:18`).
    pub grid: i32,
}

impl Instance {
    /// The no-argument constructor, which every `…CriterionInstance` has: the
    /// instance a row gets when it narrows nothing.
    ///
    /// For `open_gui_window` this instance matches **nothing** (see the module
    /// doc): `null` only equals `null`, and the trigger never passes `null`.
    pub fn open(trigger: Trigger) -> Instance {
        Instance {
            trigger,
            hut: None,
            level: -1,
            count: 0,
            button: None,
            window: None,
            items: None,
            grid: -1,
        }
    }

    /// **The resolution.** Reads a row's `conditions` object, following each
    /// `deserializeFromJson` branch for branch.
    ///
    /// A key the trigger does not read is **ignored**, which is what Java does:
    /// the parse asks for the keys it knows and never scans the object. That
    /// silent tolerance is tested (`a_key_the_trigger_does_not_read_is_ignored`)
    /// rather than tightened, because a stricter port would refuse rows the game
    /// loads happily.
    pub fn from_fields(
        trigger: Trigger,
        fields: &[(&'static str, Field)],
    ) -> Result<Instance, Refusal> {
        let mut instance = Instance::open(trigger);
        match trigger {
            // The seven with no conditions at all: the whole object is ignored.
            Trigger::SupplyPlaced
            | Trigger::MaxFields
            | Trigger::DeepMine
            | Trigger::AllBarracksTowers
            | Trigger::CitizenBury
            | Trigger::CitizenResurrect
            | Trigger::UndertakerTotem => {}
            // `PlaceStructureCriterionInstance.java:52-62`.
            Trigger::StructurePlaced => {
                instance.hut = text(fields, "hut_name", trigger)?;
            }
            // `CreateBuildRequestCriterionInstance.java:71-87` and
            // `CompleteBuildRequestCriterionInstance.java:70-86`: `level` is read
            // **inside** the `hut_name` branch.
            Trigger::CreateBuildRequest | Trigger::CompleteBuildRequest => {
                instance.hut = text(fields, "hut_name", trigger)?;
                if instance.hut.is_some() {
                    if let Some(level) = number(fields, "level", trigger)? {
                        instance.level = level;
                    }
                }
            }
            // `ClickGuiButtonCriterionInstance.java:70-85`: the window is read
            // inside the button branch, so it is not read at all without one.
            Trigger::ClickGuiButton => {
                instance.button = text(fields, "button_id", trigger)?;
                if instance.button.is_some() {
                    instance.window = text(fields, "window_resource_location", trigger)?;
                }
            }
            // `OpenGuiWindowCriterionInstance.java:48-58`.
            Trigger::OpenGuiWindow => {
                instance.window = text(fields, "window_resource_location", trigger)?;
            }
            // `CitizenEatFoodCriterionInstance.java:56-66`.
            Trigger::CitizenEatFood => {
                instance.items = texts(fields, "items", trigger)?;
            }
            // `BuildingAddRecipeCriterionInstance.java:82-97`: the grid size is
            // read inside the `items` branch.
            Trigger::BuildingAddRecipe => {
                instance.items = texts(fields, "items", trigger)?;
                if instance.items.is_some() {
                    if let Some(grid) = number(fields, "crafting_size", trigger)? {
                        instance.grid = grid;
                    }
                }
            }
            // `ColonyPopulationCriterionInstance.java:42-48` and
            // `ArmyPopulationCriterionInstance.java:42-48`: `getAsInt` on a key
            // that must be there — Java throws, so the port refuses by name.
            Trigger::ColonyPopulation | Trigger::ArmyPopulation => {
                let count = number(fields, "population_count", trigger)?
                    .ok_or(Refusal::MissingCount { trigger })?;
                instance.count = count;
            }
        }
        Ok(instance)
    }

    /// **The resolution.** `serializeToJson`, ported with its own asymmetries.
    ///
    /// Written in the order Java writes the properties, so a diff of two rows
    /// reads the same on both sides.
    pub fn to_fields(&self) -> Vec<(&'static str, Field)> {
        let mut out: Vec<(&'static str, Field)> = Vec::new();
        match self.trigger {
            Trigger::SupplyPlaced
            | Trigger::MaxFields
            | Trigger::DeepMine
            | Trigger::AllBarracksTowers
            | Trigger::CitizenBury
            | Trigger::CitizenResurrect
            | Trigger::UndertakerTotem => {}
            // `PlaceStructureCriterionInstance.java:64-74`.
            Trigger::StructurePlaced => {
                if let Some(hut) = self.hut {
                    out.push(("hut_name", Field::Text(hut)));
                }
            }
            // `:89-103` / `:88-102`: two **independent** `if`s, so a level with
            // no hut name is written even though the parse would not read it.
            Trigger::CreateBuildRequest | Trigger::CompleteBuildRequest => {
                if let Some(hut) = self.hut {
                    out.push(("hut_name", Field::Text(hut)));
                }
                if self.level >= 0 {
                    out.push(("level", Field::Number(self.level)));
                }
            }
            // `ClickGuiButtonCriterionInstance.java:87-101`: the window is nested.
            Trigger::ClickGuiButton => {
                if let Some(button) = self.button {
                    out.push(("button_id", Field::Text(button)));
                    if let Some(window) = self.window {
                        out.push(("window_resource_location", Field::Text(window)));
                    }
                }
            }
            // `OpenGuiWindowCriterionInstance.java:60-70`.
            Trigger::OpenGuiWindow => {
                if let Some(window) = self.window {
                    out.push(("window_resource_location", Field::Text(window)));
                }
            }
            // `CitizenEatFoodCriterionInstance.java:68-83`: an empty list is not
            // written, so `items: []` is the same as no key at all.
            Trigger::CitizenEatFood => {
                if let Some(items) = self.items {
                    if !items.is_empty() {
                        out.push(("items", Field::Texts(items)));
                    }
                }
            }
            // `BuildingAddRecipeCriterionInstance.java:99-118`.
            Trigger::BuildingAddRecipe => {
                if let Some(items) = self.items {
                    if !items.is_empty() {
                        out.push(("items", Field::Texts(items)));
                    }
                }
                if self.grid >= 0 {
                    out.push(("crafting_size", Field::Number(self.grid)));
                }
            }
            // `:50-57` / `:50-57`: the count is always written.
            Trigger::ColonyPopulation | Trigger::ArmyPopulation => {
                out.push(("population_count", Field::Number(self.count)));
            }
        }
        out
    }

    /// **The resolution.** Java's `test(...)`, with the refusal a mismatched
    /// argument deserves instead of a `false` that would look like a measurement.
    ///
    /// The comparison itself is `Event::accepts`'s: this method decides which
    /// wanted event the row describes, then asks the engine. The four cases that
    /// describe no single event are the ones written out here — no hut name, no
    /// item list, a window compared with `Option` equality, and the two counts.
    pub fn test(&self, fired: &Fired) -> Result<bool, Refusal> {
        if fired.argument() != self.trigger.argument() {
            return Err(Refusal::WrongArgument {
                trigger: self.trigger,
                expected: self.trigger.argument(),
                got: fired.argument(),
            });
        }
        Ok(match (self.trigger, fired) {
            // The seven with no argument: the trigger fired, the row is
            // satisfied (`PlaceSupplyListeners.java:16-19`, `instance -> true`).
            (_, Fired::Nothing) => true,
            // `ColonyPopulationCriterionInstance.java:36-40`, and the same line
            // for the army: `this.populationCount <= populationCount`.
            (Trigger::ColonyPopulation | Trigger::ArmyPopulation, Fired::Count(reached)) => {
                self.count <= *reached
            }
            // `PlaceStructureCriterionInstance.java:42-50`.
            (Trigger::StructurePlaced, Fired::Hut(name)) => self.hut.is_none_or(|hut| {
                Event::StructurePlaced { hut }
                    .accepts(&Event::StructurePlaced { hut: *name })
            }),
            // `CreateBuildRequestCriterionInstance.java:56-69`.
            (Trigger::CreateBuildRequest, Fired::HutAndLevel(name, level)) => {
                self.hut.is_none_or(|hut| {
                    Event::BuildRequested {
                        hut,
                        level: self.level,
                    }
                    .accepts(&Event::BuildRequested {
                        hut: *name,
                        level: *level,
                    })
                })
            }
            // `CompleteBuildRequestCriterionInstance.java:56-68`.
            (Trigger::CompleteBuildRequest, Fired::HutAndLevel(name, level)) => {
                self.hut.is_none_or(|hut| {
                    Event::BuildCompleted {
                        hut,
                        level: self.level,
                    }
                    .accepts(&Event::BuildCompleted {
                        hut: *name,
                        level: *level,
                    })
                })
            }
            // `ClickGuiButtonCriterionInstance.java:56-68`: a button without a
            // window compares the button only — the wanted event is built with
            // the window that was passed, so `accepts` sees an exact match on it.
            (Trigger::ClickGuiButton, Fired::ButtonAndWindow(button, window)) => {
                self.button.is_none_or(|wanted_button| {
                    Event::GuiClicked {
                        button: wanted_button,
                        window: self.window.unwrap_or(*window),
                    }
                    .accepts(&Event::GuiClicked {
                        button: *button,
                        window: *window,
                    })
                })
            }
            // `OpenGuiWindowCriterionInstance.java:43-46`: `Objects.equals`, so
            // `None` matches only `None` — and a firing always names a window.
            (Trigger::OpenGuiWindow, Fired::Window(window)) => self.window == Some(*window),
            // `CitizenEatFoodCriterionInstance.java:39-54`: any of the listed
            // predicates, or everything when the list is absent.
            (Trigger::CitizenEatFood, Fired::Item(item)) => {
                self.items.is_none_or(|items| items.contains(item))
            }
            // `BuildingAddRecipeCriterionInstance.java:57-80`: the output must
            // match one predicate and the grid must be equal when it is set.
            (Trigger::BuildingAddRecipe, Fired::Recipe { output, grid }) => {
                self.items.is_none_or(|items| {
                    items.iter().any(|&wanted| {
                        Event::RecipeAdded {
                            output: wanted,
                            grid: self.grid,
                        }
                        .accepts(&Event::RecipeAdded {
                            output: *output,
                            grid: *grid,
                        })
                    })
                })
            }
            // A firing whose shape the trigger does not take; unreachable after
            // the argument check above, and `false` rather than a panic.
            _ => false,
        })
    }
}

/// The value under `key`, the first one if a loader hands the key twice.
fn find<'a>(fields: &'a [(&'static str, Field)], key: &str) -> Option<Field> {
    fields
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

/// A text value, or the refusal Java turns into a thrown `JsonSyntaxException`.
fn text(
    fields: &[(&'static str, Field)],
    key: &'static str,
    trigger: Trigger,
) -> Result<Option<&'static str>, Refusal> {
    match find(fields, key) {
        None => Ok(None),
        Some(Field::Text(value)) => Ok(Some(value)),
        Some(_) => Err(Refusal::WrongType { trigger, key }),
    }
}

/// An integer value, in either of the two shapes a loader can hand it.
fn number(
    fields: &[(&'static str, Field)],
    key: &'static str,
    trigger: Trigger,
) -> Result<Option<i32>, Refusal> {
    match find(fields, key) {
        None => Ok(None),
        Some(Field::Number(value)) => Ok(Some(value)),
        Some(_) => Err(Refusal::WrongType { trigger, key }),
    }
}

/// A list of ids, which is all this port reads out of `ItemPredicate`.
fn texts(
    fields: &[(&'static str, Field)],
    key: &'static str,
    trigger: Trigger,
) -> Result<Option<&'static [&'static str]>, Refusal> {
    match find(fields, key) {
        None => Ok(None),
        Some(Field::Texts(values)) => Ok(Some(values)),
        Some(_) => Err(Refusal::WrongType { trigger, key }),
    }
}

/// Why a row's `conditions` object was refused, or a firing did not fit.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `population_count` is absent. Java's `GsonHelper.getAsInt` throws here,
    /// which fails the whole advancement data load: the port names the row.
    MissingCount { trigger: Trigger },
    /// A key is there with the wrong type: a string where a number belongs, or
    /// the reverse. Java throws the same class of failure.
    WrongType {
        trigger: Trigger,
        key: &'static str,
    },
    /// A firing whose argument list is not the trigger's — a port bug, not a
    /// data bug, and never answered with a quiet `false`.
    WrongArgument {
        trigger: Trigger,
        expected: Argument,
        got: Argument,
    },
}

impl Refusal {
    /// A stable name for logs and tests.
    pub fn name(&self) -> &'static str {
        match self {
            Self::MissingCount { .. } => "criterion.refusal.missing_count",
            Self::WrongType { .. } => "criterion.refusal.wrong_type",
            Self::WrongArgument { .. } => "criterion.refusal.wrong_argument",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------ the seven
    // condition-less triggers, and the three kernels of a level.

    #[test]
    fn supply_placed_ignores_every_key_and_answers_its_single_firing() {
        let instance = Instance::from_fields(
            Trigger::SupplyPlaced,
            &[
                ("hut_name", Field::Text("townhall")),
                ("population_count", Field::Number(99)),
            ],
        )
        .expect("no key is read, so none can be wrong");
        assert_eq!(instance, Instance::open(Trigger::SupplyPlaced));
        assert_eq!(instance.test(&Fired::Nothing), Ok(true));
    }

    #[test]
    fn structure_placed_matches_its_hut_in_any_case_and_anything_when_open() {
        let named = Instance::from_fields(
            Trigger::StructurePlaced,
            &[("hut_name", Field::Text("townhall"))],
        )
        .expect("a hut name");
        // Java: `this.structureName.equalsIgnoreCase(hutName)` (`:44-47`).
        assert_eq!(named.test(&Fired::Hut("TownHall")), Ok(true));
        assert_eq!(named.test(&Fired::Hut("tavern")), Ok(false));
        let open = Instance::open(Trigger::StructurePlaced);
        assert_eq!(open.test(&Fired::Hut("tavern")), Ok(true));
        assert!(open.to_fields().is_empty());
    }

    #[test]
    fn create_build_request_narrows_the_level_the_request_will_reach() {
        let instance = Instance::from_fields(
            Trigger::CreateBuildRequest,
            &[
                ("hut_name", Field::Text("builder")),
                ("level", Field::Number(1)),
            ],
        )
        .expect("a builder at level 1");
        // `this.level <= level`: a request for 2 satisfies a row asking 1.
        assert_eq!(
            instance.test(&Fired::HutAndLevel("builder", 2)),
            Ok(true)
        );
        assert_eq!(
            instance.test(&Fired::HutAndLevel("builder", 1)),
            Ok(true)
        );
        assert_eq!(
            instance.test(&Fired::HutAndLevel("tavern", 1)),
            Ok(false)
        );
    }

    #[test]
    fn complete_build_request_is_the_same_rule_on_a_finished_build() {
        let instance = Instance::from_fields(
            Trigger::CompleteBuildRequest,
            &[
                ("hut_name", Field::Text("smeltery")),
                ("level", Field::Number(3)),
            ],
        )
        .expect("a smeltery at level 3");
        assert_eq!(
            instance.test(&Fired::HutAndLevel("smeltery", 5)),
            Ok(true)
        );
        assert_eq!(
            instance.test(&Fired::HutAndLevel("smeltery", 2)),
            Ok(false)
        );
        // The event it records is the completion, not a request.
        assert_eq!(
            Fired::HutAndLevel("smeltery", 5).to_event(Trigger::CompleteBuildRequest),
            Some(Event::BuildCompleted {
                hut: "smeltery",
                level: 5
            })
        );
        assert_eq!(
            Fired::HutAndLevel("smeltery", 5).to_event(Trigger::CreateBuildRequest),
            Some(Event::BuildRequested {
                hut: "smeltery",
                level: 5
            })
        );
    }

    #[test]
    fn a_level_of_minus_one_is_the_sentinel_and_compares_nothing() {
        // `-1` is the field's default (`:19`), and `test` gates on `!= -1`.
        let instance = Instance::from_fields(
            Trigger::CompleteBuildRequest,
            &[
                ("hut_name", Field::Text("townhall")),
                ("level", Field::Number(-1)),
            ],
        )
        .expect("a sentinel is a number");
        assert_eq!(instance.level, -1);
        // Level 0 of a hut — an odd argument, and accepted: `-1 <= 0`.
        assert_eq!(
            instance.test(&Fired::HutAndLevel("townhall", 0)),
            Ok(true)
        );
        // And it is not written back: `serializeToJson` wants `>= 0`.
        assert_eq!(
            instance.to_fields(),
            vec![("hut_name", Field::Text("townhall"))]
        );
    }

    #[test]
    fn a_level_of_zero_is_one_and_is_written_back() {
        let instance = Instance::from_fields(
            Trigger::CompleteBuildRequest,
            &[
                ("hut_name", Field::Text("townhall")),
                ("level", Field::Number(0)),
            ],
        )
        .expect("level 0");
        assert_eq!(instance.level, 0);
        // `if (this.level >= 0)` (`:97-100`): 0 survives the round trip.
        assert_eq!(
            instance.to_fields(),
            vec![
                ("hut_name", Field::Text("townhall")),
                ("level", Field::Number(0))
            ]
        );
    }

    #[test]
    fn a_level_without_a_hut_name_is_written_but_never_read() {
        // Java writes the two properties with two independent `if`s (`:93-100`)
        // and reads the level inside the hut branch (`:74-82`).
        let instance = Instance::from_fields(
            Trigger::CompleteBuildRequest,
            &[("level", Field::Number(4))],
        )
        .expect("a level alone");
        assert_eq!(instance.hut, None);
        assert_eq!(instance.level, -1, "the level is not read without a hut");
        assert_eq!(instance.test(&Fired::HutAndLevel("anything", 1)), Ok(true));
        // A hand-built instance shows what the serialize would carry.
        let hand_built = Instance {
            level: 4,
            ..Instance::open(Trigger::CompleteBuildRequest)
        };
        assert_eq!(
            hand_built.to_fields(),
            vec![("level", Field::Number(4))]
        );
        assert_eq!(hand_built.test(&Fired::HutAndLevel("anything", 1)), Ok(true));
    }

    // ------------------------------------------------------- the two counts

    #[test]
    fn colony_population_needs_its_count_and_then_compares_at_least() {
        // `getAsInt` on an absent key throws in Java, so the port names the row.
        assert_eq!(
            Instance::from_fields(Trigger::ColonyPopulation, &[]),
            Err(Refusal::MissingCount {
                trigger: Trigger::ColonyPopulation
            })
        );
        let instance = Instance::from_fields(
            Trigger::ColonyPopulation,
            &[("population_count", Field::Number(25))],
        )
        .expect("a threshold of 25");
        assert_eq!(instance.test(&Fired::Count(24)), Ok(false));
        assert_eq!(instance.test(&Fired::Count(25)), Ok(true));
        assert_eq!(instance.test(&Fired::Count(75)), Ok(true));
    }

    #[test]
    fn army_population_is_the_same_rule_on_guards() {
        let instance = Instance::from_fields(
            Trigger::ArmyPopulation,
            &[("population_count", Field::Number(8))],
        )
        .expect("a threshold of 8");
        assert_eq!(instance.test(&Fired::Count(7)), Ok(false));
        assert_eq!(instance.test(&Fired::Count(8)), Ok(true));
        // A count is a measurement, not an event: nothing is recorded.
        assert_eq!(Fired::Count(8).to_event(Trigger::ArmyPopulation), None);
        assert_eq!(Fired::Count(8).to_event(Trigger::ColonyPopulation), None);
    }

    // ------------------------------------------------------- the two windows

    #[test]
    fn click_gui_button_narrows_on_both_and_on_the_button_alone() {
        let both = Instance::from_fields(
            Trigger::ClickGuiButton,
            &[
                ("button_id", Field::Text("fulfill")),
                (
                    "window_resource_location",
                    Field::Text("minecolonies:gui/citizen/requests.xml"),
                ),
            ],
        )
        .expect("a button in a window");
        // `equalsIgnoreCase` on the button (`:60`).
        assert_eq!(
            both.test(&Fired::ButtonAndWindow(
                "FULFILL",
                "minecolonies:gui/citizen/requests.xml"
            )),
            Ok(true)
        );
        // Exact on the window (`:60`, `this.windowResource.equals`), so the same
        // button in the other window is a different row: `fulfill_request` has
        // one criterion per window.
        assert_eq!(
            both.test(&Fired::ButtonAndWindow(
                "fulfill",
                "minecolonies:gui/windowrequestdetail.xml"
            )),
            Ok(false)
        );
        let button_only = Instance::from_fields(
            Trigger::ClickGuiButton,
            &[("button_id", Field::Text("confirm"))],
        )
        .expect("a button");
        assert_eq!(
            button_only.test(&Fired::ButtonAndWindow(
                "confirm",
                "minecolonies:gui/windowhutguide.xml"
            )),
            Ok(true)
        );
        assert_eq!(
            button_only.test(&Fired::ButtonAndWindow("cancel", "any:window.xml")),
            Ok(false)
        );
    }

    #[test]
    fn a_window_key_without_a_button_is_never_read() {
        // `ClickGuiButtonCriterionInstance.java:74-82`: the window is read inside
        // the button branch, so this object is the default instance.
        let instance = Instance::from_fields(
            Trigger::ClickGuiButton,
            &[(
                "window_resource_location",
                Field::Text("minecolonies:gui/citizen/requests.xml"),
            )],
        )
        .expect("no key is read");
        assert_eq!(instance, Instance::open(Trigger::ClickGuiButton));
        assert_eq!(
            instance.test(&Fired::ButtonAndWindow("anything", "other:window.xml")),
            Ok(true)
        );
    }

    #[test]
    fn open_gui_window_matches_only_the_window_it_names() {
        let named = Instance::from_fields(
            Trigger::OpenGuiWindow,
            &[(
                "window_resource_location",
                Field::Text("minecolonies:gui/windowhutbuilder.xml"),
            )],
        )
        .expect("a window");
        assert_eq!(
            named.test(&Fired::Window("minecolonies:gui/windowhutbuilder.xml")),
            Ok(true)
        );
        assert_eq!(
            named.test(&Fired::Window("minecolonies:gui/windowhutguide.xml")),
            Ok(false)
        );
        // `Objects.equals(null, window)` is false: the open instance is dead data.
        let open = Instance::open(Trigger::OpenGuiWindow);
        assert_eq!(
            open.test(&Fired::Window("minecolonies:gui/windowhutbuilder.xml")),
            Ok(false)
        );
        assert!(open.to_fields().is_empty());
    }

    // ---------------------------------------------------------- food, recipe

    #[test]
    fn citizen_eat_food_accepts_any_item_or_the_listed_ones() {
        let any = Instance::open(Trigger::CitizenEatFood);
        assert_eq!(any.test(&Fired::Item("minecraft:bread")), Ok(true));
        let flesh = Instance::from_fields(
            Trigger::CitizenEatFood,
            &[("items", Field::Texts(&["minecraft:rotten_flesh"]))],
        )
        .expect("one item");
        assert_eq!(flesh.test(&Fired::Item("minecraft:rotten_flesh")), Ok(true));
        assert_eq!(flesh.test(&Fired::Item("minecraft:bread")), Ok(false));
        // The recorded event carries the item that was eaten, not the filter.
        assert_eq!(
            Fired::Item("minecraft:rotten_flesh").to_event(Trigger::CitizenEatFood),
            Some(Event::FoodEaten {
                item: Some("minecraft:rotten_flesh")
            })
        );
    }

    #[test]
    fn building_add_recipe_narrows_the_output_and_the_grid() {
        let torch = Instance::from_fields(
            Trigger::BuildingAddRecipe,
            &[
                ("items", Field::Texts(&["minecraft:torch"])),
                ("crafting_size", Field::Number(2)),
            ],
        )
        .expect("a torch on a 2x2 grid");
        assert_eq!(
            torch.test(&Fired::Recipe {
                output: "minecraft:torch",
                grid: 2
            }),
            Ok(true)
        );
        // Same output, different grid: not this row (`this.craftingSize == …`).
        assert_eq!(
            torch.test(&Fired::Recipe {
                output: "minecraft:torch",
                grid: 3
            }),
            Ok(false)
        );
        // Another output on the right grid: not this row either.
        assert_eq!(
            torch.test(&Fired::Recipe {
                output: "minecraft:stick",
                grid: 2
            }),
            Ok(false)
        );
    }

    #[test]
    fn any_of_several_listed_outputs_is_enough_and_no_list_is_everything() {
        let doors = Instance::from_fields(
            Trigger::BuildingAddRecipe,
            &[
                (
                    "items",
                    Field::Texts(&["minecraft:oak_door", "minecraft:birch_door"]),
                ),
                ("crafting_size", Field::Number(3)),
            ],
        )
        .expect("two doors");
        for output in ["minecraft:oak_door", "minecraft:birch_door"] {
            assert_eq!(
                doors.test(&Fired::Recipe { output, grid: 3 }),
                Ok(true),
                "{output}"
            );
        }
        let any = Instance::open(Trigger::BuildingAddRecipe);
        assert_eq!(
            any.test(&Fired::Recipe {
                output: "minecraft:bread",
                grid: 3
            }),
            Ok(true)
        );
    }

    #[test]
    fn a_crafting_size_without_items_is_never_read_and_is_written_anyway() {
        // `BuildingAddRecipeCriterionInstance.java:86-95` reads the grid inside
        // the items branch; `:113-116` writes it outside.
        let instance = Instance::from_fields(
            Trigger::BuildingAddRecipe,
            &[("crafting_size", Field::Number(3))],
        )
        .expect("a grid alone");
        assert_eq!(instance.grid, -1, "not read without items");
        assert_eq!(instance.test(&Fired::Recipe { output: "x:y", grid: 2 }), Ok(true));
        let hand_built = Instance {
            grid: 3,
            ..Instance::open(Trigger::BuildingAddRecipe)
        };
        assert_eq!(
            hand_built.to_fields(),
            vec![("crafting_size", Field::Number(3))]
        );
    }

    #[test]
    fn a_grid_of_minus_one_is_the_sentinel_and_matches_every_size() {
        let instance = Instance::from_fields(
            Trigger::BuildingAddRecipe,
            &[
                ("items", Field::Texts(&["minecraft:torch"])),
                ("crafting_size", Field::Number(-1)),
            ],
        )
        .expect("a sentinel");
        for grid in [2, 3] {
            assert_eq!(
                instance.test(&Fired::Recipe {
                    output: "minecraft:torch",
                    grid
                }),
                Ok(true),
                "grid {grid}"
            );
        }
        // And it is dropped by the serialize (`>= 0`).
        assert_eq!(
            instance.to_fields(),
            vec![("items", Field::Texts(&["minecraft:torch"]))]
        );
    }

    // --------------------------------------------- the six no-argument ones

    #[test]
    fn the_six_remaining_open_triggers_answer_their_firing_and_record_it() {
        let cases = [
            (Trigger::DeepMine, Event::DeepMine),
            (Trigger::MaxFields, Event::MaxFields),
            (Trigger::AllBarracksTowers, Event::AllBarracksTowers),
            (Trigger::CitizenBury, Event::CitizenBuried),
            (Trigger::CitizenResurrect, Event::CitizenResurrected),
            (Trigger::UndertakerTotem, Event::UndertakerTotem),
        ];
        for (trigger, event) in cases {
            let instance = Instance::open(trigger);
            assert!(instance.trigger.keys().is_empty(), "{trigger:?}");
            assert_eq!(instance.test(&Fired::Nothing), Ok(true), "{trigger:?}");
            assert_eq!(Fired::Nothing.to_event(trigger), Some(event), "{trigger:?}");
            // Their criterion class has no `test` argument at all: the listener's
            // `trigger()` runs every listener (`CriterionListeners.java:53-56`).
            assert!(instance.to_fields().is_empty(), "{trigger:?}");
        }
    }

    // ------------------------------------------------ the three refusals, and
    // the round trip.

    #[test]
    fn a_key_the_trigger_does_not_read_is_ignored_not_refused() {
        // Java asks for the keys it knows and never scans the object.
        let instance = Instance::from_fields(
            Trigger::ColonyPopulation,
            &[
                ("population_count", Field::Number(10)),
                ("hut_name", Field::Text("townhall")),
                ("crafting_size", Field::Number(3)),
            ],
        )
        .expect("only population_count is read");
        assert_eq!(instance.count, 10);
        assert_eq!(instance.hut, None);
        assert_eq!(instance.grid, -1);
    }

    #[test]
    fn a_wrong_type_names_the_trigger_and_the_key() {
        assert_eq!(
            Instance::from_fields(
                Trigger::ColonyPopulation,
                &[("population_count", Field::Text("ten"))]
            ),
            Err(Refusal::WrongType {
                trigger: Trigger::ColonyPopulation,
                key: "population_count"
            })
        );
        assert_eq!(
            Instance::from_fields(
                Trigger::CompleteBuildRequest,
                &[
                    ("hut_name", Field::Text("townhall")),
                    ("level", Field::Text("five"))
                ]
            ),
            Err(Refusal::WrongType {
                trigger: Trigger::CompleteBuildRequest,
                key: "level"
            })
        );
    }

    #[test]
    fn a_firing_with_the_wrong_argument_is_refused_not_answered() {
        let instance = Instance::from_fields(
            Trigger::ColonyPopulation,
            &[("population_count", Field::Number(5))],
        )
        .expect("a threshold");
        assert_eq!(
            instance.test(&Fired::Hut("townhall")),
            Err(Refusal::WrongArgument {
                trigger: Trigger::ColonyPopulation,
                expected: Argument::Count,
                got: Argument::Hut
            })
        );
        // The same firing against the trigger that does take it.
        let placement = Instance::open(Trigger::StructurePlaced);
        assert_eq!(placement.test(&Fired::Hut("townhall")), Ok(true));
        assert_eq!(
            placement.test(&Fired::Count(5)),
            Err(Refusal::WrongArgument {
                trigger: Trigger::StructurePlaced,
                expected: Argument::Hut,
                got: Argument::Count
            })
        );
        // And no argument at all, on a trigger that takes one.
        assert_eq!(Refusal::WrongArgument { trigger: Trigger::DeepMine, expected: Argument::None, got: Argument::Count }.name(), "criterion.refusal.wrong_argument");
    }

    #[test]
    fn every_narrowed_instance_survives_its_own_round_trip() {
        let doors: &'static [&'static str] = &["minecraft:oak_door", "minecraft:birch_door"];
        let cases = [
            Instance::open(Trigger::SupplyPlaced),
            Instance {
                hut: Some("townhall"),
                ..Instance::open(Trigger::StructurePlaced)
            },
            Instance {
                hut: Some("builder"),
                level: 2,
                ..Instance::open(Trigger::CreateBuildRequest)
            },
            Instance {
                hut: Some("smeltery"),
                level: 5,
                ..Instance::open(Trigger::CompleteBuildRequest)
            },
            Instance {
                button: Some("fulfill"),
                window: Some("minecolonies:gui/citizen/requests.xml"),
                ..Instance::open(Trigger::ClickGuiButton)
            },
            Instance {
                window: Some("minecolonies:gui/windowhutguide.xml"),
                ..Instance::open(Trigger::OpenGuiWindow)
            },
            Instance {
                items: Some(&["minecraft:rotten_flesh"]),
                ..Instance::open(Trigger::CitizenEatFood)
            },
            Instance {
                items: Some(doors),
                grid: 3,
                ..Instance::open(Trigger::BuildingAddRecipe)
            },
            Instance {
                count: 75,
                ..Instance::open(Trigger::ColonyPopulation)
            },
            Instance {
                count: 80,
                ..Instance::open(Trigger::ArmyPopulation)
            },
            Instance::open(Trigger::DeepMine),
            Instance::open(Trigger::AllBarracksTowers),
        ];
        for instance in cases {
            let fields = instance.to_fields();
            let read = Instance::from_fields(instance.trigger, &fields)
                .unwrap_or_else(|refusal| panic!("{:?}: {refusal}", instance.trigger));
            assert_eq!(read, instance, "{:?}", instance.trigger);
        }
    }
}
