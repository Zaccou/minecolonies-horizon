//! The path-navigation registry: which navigator a body is given, and the five
//! tunings Java applies to whatever it is given.
//!
//! Java reference: `api/entity/pathfinding/registry/IPathNavigateRegistry.java`
//! (21 lines — `registerNewPathNavigate` `:18`, `getNavigateFor` `:20`),
//! `core/entity/pathfinding/registry/PathNavigateRegistry.java` (38 lines — the
//! producer `DEFAULT` `:18`, the `LinkedHashMap` `:20`, `register` `:23-29`,
//! `getNavigateFor` `:31-38`), the five `getNavigation()` bodies listed in
//! [`PROFILES`], and `PathingStuckHandler.java` (712) for the stuck numbers.
//!
//! **The registry is an extension point nobody extends.** `registerNewPathNavigate`
//! has one implementation and **zero** call sites in `minecolonies-src`
//! (measured: `grep registerNewPathNavigate` returns the interface `:18` and the
//! implementation `:23`; the five callers only ever call `getNavigateFor`). Every
//! body in the mod therefore walks the empty chain and lands on `DEFAULT`
//! (`PathNavigateRegistry.java:18`), which builds a plain
//! `MinecoloniesAdvancedPathNavigate` (`:146`) with `PathingOptions`' defaults.
//!
//! **So what distinguishes a citizen's navigator from a pirate's is the caller.**
//! Five `getNavigation()` methods each tune the navigator they were handed; the
//! difference between [`CITIZEN`] and [`DROWNED_PIRATE`] is in those five bodies
//! and nowhere else. This file carries both halves, `Registry` for the first and
//! `Profile` for the second, and [`plan`] runs them in Java's order — registry
//! first, tuning after, always both.
//!
//! **The key is a class of body, not an entity type.** Java's key is a
//! `Predicate<Mob>` (`IPathNavigateRegistry.java:18`), which cannot exist here:
//! a wasm mod is handed an entity handle, not a `Mob`, and it cannot run a
//! closure the engine defined. The port's key is therefore the **name of the
//! class whose `getNavigation()` is asking** — the one fact that decides the
//! tuning — and a `Registry` for a third-party mod to extend with its own.
//!
//! **Order is Java's, and it is backwards.** `getNavigateFor` copies the key set,
//! **reverses** it, and takes the first predicate that passes (`:33-37`), so the
//! **last** rule registered wins. [`Registry::selection`] scans from the end for
//! that reason, and [`Registry::register`] keeps insertion order.
//!
//! **Two costs and two flags have no home in [`Costs`].** `PathingOptions` has
//! `canOpenDoors` (`:106`, `:140`) and `setPassDanger` (`:214`), plus
//! `walkUnderWater` (`:346`) and `divingCost` (`:296`); [`Costs`] carries none of
//! the four. They live on [`Profile`] here and `MANQUANT.md` §2 says what adding
//! them to `crate::pathfinding` would touch — that module is not this agent's to
//! edit.

use crate::pathfinding::Costs;

/// The producer a body gets when no rule matches: a plain
/// `MinecoloniesAdvancedPathNavigate` (`PathNavigateRegistry.java:18`, its
/// constructor at `MinecoloniesAdvancedPathNavigate.java:146`).
///
/// It is also the *only* producer any body ever gets today, which is why the
/// module doc calls the registry an extension point.
pub const DEFAULT_PRODUCER: &str = "core/entity/pathfinding/registry/PathNavigateRegistry.java:18";

/// `MIN_TP_DELAY`: 120 seconds of being stuck before a teleport is considered,
/// in ticks (`PathingStuckHandler.java:45`).
pub const MIN_TP_DELAY_TICKS: u32 = 120 * 20;

/// The delay before any unstuck action at all: 5 seconds, in ticks
/// (`PathingStuckHandler.java:129`).
pub const UNSTUCK_DELAY_TICKS: u32 = 5 * 20;

/// `raidersbreakblocks`, whose shipped default is `true`
/// (`api/configuration/ServerConfiguration.java:175`).
///
/// It is the one config value the five tunings read
/// (`AbstractEntityMinecoloniesRaider.java:190`, and the same test in the three
/// other raider bodies), and it decides whether the stuck handler may break
/// blocks at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the one server value read here, as a value
pub struct Config {
    /// `raidersbreakblocks.get()`.
    pub raiders_break_blocks: bool,
}

impl Config {
    /// The shipped default: raiders do break blocks (`ServerConfiguration.java:175`).
    pub const SHIPPED: Config = Config {
        raiders_break_blocks: true,
    };

    /// A server that turned it off.
    pub const OFF: Config = Config {
        raiders_break_blocks: false,
    };
}

impl Default for Config {
    fn default() -> Config {
        Config::SHIPPED
    }
}

/// What a body is, as far as a rule can test: the class whose `getNavigation()`
/// asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subject<'a> {
    /// The Java class name, e.g. `AbstractEntityCitizen`. It is the key of
    /// [`Profile::named`] and the thing a [`Rule`] matches on.
    pub class: &'a str,
}

impl<'a> Subject<'a> {
    /// A body of that class.
    pub const fn of(class: &'a str) -> Subject<'a> {
        Subject { class }
    }
}

/// How a body swims, which Java leaves to the subclass.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: a value, or a question for the body
pub enum Swim {
    /// `setSwimSpeedFactor(<constant>)`: the citizen's
    /// `CITIZEN_SWIM_BONUS = 2.0` (`AbstractEntityCitizen.java:69`, `:349`).
    Fixed(f64),
    /// `setSwimSpeedFactor(getSwimSpeedFactor())` — an **abstract** method on both
    /// `AbstractEntityMinecoloniesRaider` (`:179`, declared `:205` on the monster
    /// base) and its raider twin, answered by each family: see [`FAMILIES`].
    FromBody,
}

impl Swim {
    /// The factor, given what the body answers (ignored when the profile fixes it).
    pub fn factor(self, from_body: f64) -> f64 {
        match self {
            Swim::Fixed(value) => value,
            Swim::FromBody => from_body,
        }
    }
}

/// One raider family's `getSwimSpeedFactor()`: the five constants Java declares.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: five rows, one per constant
pub struct Family {
    /// The family, as a mod author would name it.
    pub name: &'static str,
    /// `*_SWIM_BONUS`.
    pub swim: f64,
    /// `fichier.java:ligne` of the constant.
    pub source: &'static str,
}

/// `AMAZON_SWIM_BONUS` … `PIRATE_SWIM_BONUS`, five constants for ten classes
/// (each family declares it twice, once on the monster base and once on its
/// raider twin; the pair always holds the same value).
pub const FAMILIES: [Family; 5] = [
    Family {
        name: "amazon",
        swim: 1.9,
        source: "amazons/AbstractEntityAmazon.java:22 (twin :22)",
    },
    Family {
        name: "barbarian",
        swim: 2.0,
        source: "barbarians/AbstractEntityBarbarian.java:20 (twin :20)",
    },
    Family {
        name: "pirate",
        swim: 2.3,
        source: "pirates/AbstractEntityPirate.java:24 (twin :24)",
    },
    Family {
        name: "norsemen",
        swim: 2.3,
        source: "vikings/AbstractEntityNorsemen.java:24 (twin :24)",
    },
    Family {
        name: "drownedpirate",
        swim: 3.0,
        source: "drownedpirate/AbstractDrownedEntityPirate.java:28 (twin :28)",
    },
];

/// What the stuck handler is allowed to do, per body (`PathingStuckHandler.java`).
///
/// Every field is a `with*` call on `createStuckHandler()`, and the default value
/// of the field is Java's default for that `with*` **never being called** — which
/// is how [`Profile::bare`] is a `Stuck` with everything off.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: one field per `with*` a body calls
pub struct Stuck {
    /// `withTakeDamageOnStuck(0.4f)` (`:664`): `Some(0.4)` — a fraction of max
    /// health, dealt when the body is completely stuck (`:301`).
    pub damage: Option<f32>,
    /// `withTeleportSteps(5)` (`:652`): how far along its own path the body is
    /// moved (`:391-393`). `0` is "never" (`teleportRange = 0`, `:61`).
    pub teleport_range: u32,
    /// `withTeleportOnFullStuck()` (`:658`): teleport to the goal. Only after
    /// [`MIN_TP_DELAY_TICKS`] (`:179`).
    pub teleport_goal: bool,
    /// `withBuildLeafBridges()` (`:634`).
    pub leaf_bridges: bool,
    /// `withPlaceLadders()` (`:628`).
    pub ladders: bool,
    /// `withChanceToByPassMovingAway(0.20)` (`:640`, drawn at `:369`).
    pub bypass: f64,
    /// `withBlockBreaks()` (`:622`) — called **only** when the server allows it
    /// (`Config::raiders_break_blocks`).
    pub block_breaks: bool,
    /// `withCompleteStuckBlockBreak(6)` (`:701`), the radius searched at `:304-310`.
    pub complete_break: u32,
}

impl Stuck {
    /// A handler created and never configured: nothing is enabled, and
    /// `damagePct` keeps its `0.2f` default (`:107`) only for the branch that
    /// never runs.
    pub const NONE: Stuck = Stuck {
        damage: None,
        teleport_range: 0,
        teleport_goal: false,
        leaf_bridges: false,
        ladders: false,
        bypass: 0.0,
        block_breaks: false,
        complete_break: 0,
    };

    /// The same handler, with the one config-gated pair applied or withheld.
    ///
    /// Java calls the two `with*` inside `if (raidersbreakblocks.get())`
    /// (`AbstractEntityMinecoloniesRaider.java:190-194` and the three twins), so a
    /// server with the option off gets a handler that cannot break anything —
    /// including its `complete_break` radius, which is what makes the pair one
    /// decision and not two.
    pub fn with_config(self, config: Config) -> Stuck {
        if !self.block_breaks || config.raiders_break_blocks {
            return self;
        }
        Stuck {
            block_breaks: false,
            complete_break: 0,
            ..self
        }
    }
}

/// One `getNavigation()` body: what it sets on the navigator it was handed.
///
/// The sixteen fields are the whole of the difference between a citizen and a
/// drowned pirate, and each one names the call it copies in [`Profile::source`].
///
/// **Each profile below is a delta against [`Profile::BARE`].** The fields it
/// spells are the calls its body makes; the ones it leaves are the calls the body
/// never makes, and reading two profiles side by side is reading two
/// `getNavigation()` methods side by side.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: every setting the five bodies write
pub struct Profile {
    /// The Java class whose `getNavigation()` this is — the registry's key.
    pub class: &'static str,
    /// `setCanFloat(true)`.
    pub can_float: bool,
    /// `setSwimSpeedFactor(...)`.
    pub swim: Swim,
    /// `setSpeedModifier(0.5)`; `1.0` when the body never calls it.
    pub speed_modifier: f64,
    /// `PathingOptions.jumpCost` (`PathingOptions.java:18`), default `2`.
    pub jump: f64,
    /// `PathingOptions.dropCost` (`:23`), default `1`.
    pub drop: f64,
    /// `PathingOptions.swimCost` (`:43`), default `4`.
    pub swim_cost: f64,
    /// `PathingOptions.swimCostEnter` (`:53`), default `24`.
    pub swim_enter: f64,
    /// `PathingOptions.nonLadderClimbableCost` (`:63`), default `3`.
    pub climb: f64,
    /// `PathingOptions.canSwim` (`:92`), default `false`.
    pub can_swim: bool,
    /// `setEnterDoors` (`:96`), default `false` — `enterDoors` in [`Costs`].
    pub enter_doors: bool,
    /// `withCanEnterGates` (`:101`), default `true`.
    pub enter_gates: bool,
    /// `setCanOpenDoors` (`:106`, `:140`), default `false`. **No field in
    /// [`Costs`]** — [`Profile::costs`] cannot carry it.
    pub open_doors: bool,
    /// `setPassDanger(true)` (`:214`). **No field in [`Costs`]** either.
    pub pass_danger: bool,
    /// The stuck handler it installs.
    pub stuck: Stuck,
    /// `fichier.java:ligne` of the `getNavigation()` body.
    pub source: &'static str,
}

impl Profile {
    /// The navigator `DEFAULT` builds, tuned by nobody: `PathingOptions`' defaults
    /// and no stuck handler.
    pub const BARE: Profile = Profile {
        class: "MinecoloniesAdvancedPathNavigate",
        can_float: false,
        swim: Swim::FromBody,
        speed_modifier: 1.0,
        jump: 2.0,
        drop: 1.0,
        swim_cost: 4.0,
        swim_enter: 24.0,
        climb: 3.0,
        can_swim: false,
        enter_doors: false,
        enter_gates: true,
        open_doors: false,
        pass_danger: false,
        stuck: Stuck::NONE,
        source: DEFAULT_PRODUCER,
    };

    /// The profile of a class, or [`Refusal::UnknownClass`].
    ///
    /// [`Profile::BARE`] answers under the producer's own name, because a
    /// dedicated caller may want the untuned navigator and nothing else.
    pub fn named(class: &str) -> Result<&'static Profile, Refusal> {
        if class.is_empty() {
            return Err(Refusal::EmptyClass);
        }
        if class == Profile::BARE.class {
            return Ok(&Profile::BARE);
        }
        PROFILES
            .iter()
            .copied()
            .find(|profile| profile.class == class)
            .ok_or_else(|| Refusal::UnknownClass {
                class: class.to_owned(),
            })
    }

    /// The [`Costs`] this tuning produces: `PathingOptions`' defaults, then the
    /// eight values this profile overlays (`jump`, `drop`, `swim`, `swim_enter`,
    /// `climb`, `can_swim`, `enter_doors`, `enter_gates`).
    ///
    /// Start from [`Costs::default`] and override, rather than respelling the
    /// defaults: `base`, `toggle`, `turn` and `can_drop` are never set by any of
    /// the five bodies, and copying them here would let the two drift.
    pub fn costs(&self) -> Costs {
        Costs {
            jump: self.jump,
            drop: self.drop,
            swim: self.swim_cost,
            swim_enter: self.swim_enter,
            climb: self.climb,
            can_swim: self.can_swim,
            enter_doors: self.enter_doors,
            enter_gates: self.enter_gates,
            ..Costs::default()
        }
    }

    /// The swim factor, given what the body answers to `getSwimSpeedFactor()`.
    pub fn swim_factor(&self, from_body: f64) -> f64 {
        self.swim.factor(from_body)
    }
}

/// The citizen's `getNavigation()` (`AbstractEntityCitizen.java:342-356`).
///
/// Doors are entered **and opened** — a citizen is the only body that opens one —
/// and the stuck handler is the only one that teleports: five steps along the
/// path, or to the goal, after two minutes (`:352`).
pub const CITIZEN: Profile = Profile {
    class: "AbstractEntityCitizen",
    can_float: true,
    swim: Swim::Fixed(2.0),
    enter_doors: true,
    open_doors: true,
    stuck: Stuck {
        teleport_range: 5,
        teleport_goal: true,
        ..Stuck::NONE
    },
    source: "api/entity/citizen/AbstractEntityCitizen.java:342-356",
    ..Profile::BARE
};

/// A raider's `getNavigation()` (`AbstractEntityMinecoloniesRaider.java:172-198`).
///
/// One price is cheaper than the default: a jump costs `1` instead of `2`
/// (`:182`), and the drop stays at its default `1` (`:181`). It will pass danger,
/// and its stuck handler is the aggressive one: damage, leaf bridges, ladders, a
/// 20 % chance to walk away — plus block breaking when the server allows it
/// (`:190-194`).
pub const RAIDER: Profile = Profile {
    class: "AbstractEntityMinecoloniesRaider",
    can_float: true,
    jump: 1.0,
    enter_doors: true,
    pass_danger: true,
    stuck: Stuck {
        damage: Some(0.4),
        leaf_bridges: true,
        ladders: true,
        bypass: 0.20,
        block_breaks: true,
        complete_break: 6,
        ..Stuck::NONE
    },
    source: "api/entity/mobs/AbstractEntityMinecoloniesRaider.java:172-198",
    ..Profile::BARE
};

/// A monster's `getNavigation()`
/// (`AbstractEntityMinecoloniesMonster.java:174-199`).
///
/// The raider's costs plus door opening, and **without** the raider's stuck
/// handler: `createStuckHandler()` is configured by the config gate alone
/// (`:187-193`), so a monster never damages itself, never builds a bridge, never
/// places a ladder and never walks away.
pub const MONSTER: Profile = Profile {
    class: "AbstractEntityMinecoloniesMonster",
    open_doors: true,
    stuck: Stuck {
        block_breaks: true,
        complete_break: 6,
        ..Stuck::NONE
    },
    ..RAIDER
};

/// A drowned pirate's `getNavigation()`
/// (`AbstractDrownedEntityPirate.java:70-97`).
///
/// The only body that swims: every water and climb cost is **zero** (`:78`), and
/// it walks at half speed (`:77`) with the raider's aggressive stuck handler
/// (`:79-90`). It also never opens a door, unlike the monster.
pub const DROWNED_PIRATE: Profile = Profile {
    class: "AbstractDrownedEntityPirate",
    can_float: true,
    speed_modifier: 0.5,
    jump: 0.0,
    drop: 0.0,
    swim_cost: 0.0,
    swim_enter: 0.0,
    climb: 0.0,
    can_swim: true,
    enter_doors: true,
    pass_danger: true,
    stuck: RAIDER.stuck,
    source: "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirate.java:70-97",
    ..Profile::BARE
};

/// A drowned pirate **raider**'s `getNavigation()`
/// (`AbstractDrownedEntityPirateRaider.java:74-100`): the drowned pirate's, line
/// for line, under its own name.
pub const DROWNED_PIRATE_RAIDER: Profile = Profile {
    class: "AbstractDrownedEntityPirateRaider",
    source: "api/entity/mobs/drownedpirate/AbstractDrownedEntityPirateRaider.java:74-100",
    ..DROWNED_PIRATE
};

/// Every body class that calls the registry.
///
/// **Five**, and the five are the whole of `getNavigateFor`'s usage (measured:
/// `grep getNavigateFor` over `minecolonies-src` gives these five files plus the
/// interface and the implementation). [`Profile::BARE`] is not here: it is the
/// `DEFAULT` producer, not a caller, and [`Profile::named`] answers for it by
/// name.
pub const PROFILES: [&Profile; 5] = [
    &CITIZEN,
    &RAIDER,
    &MONSTER,
    &DROWNED_PIRATE,
    &DROWNED_PIRATE_RAIDER,
];

/// A rule a mod registered: a class of body, and the profile it gets.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the predicate Java holds as a lambda, and the producer
pub struct Rule {
    /// What the rule is called in a report — `LinkedHashMap` keys are identity in
    /// Java, so a name is the port's addition and the only way to say which rule
    /// won.
    pub name: &'static str,
    /// The class it selects: the port's stand-in for `Predicate<Mob>`.
    pub class: &'static str,
    /// What `getNavigateFor` would produce.
    pub profile: &'static Profile,
    /// `fichier.java:ligne` of the registration, for a rule that has one.
    pub source: &'static str,
}

/// What `register` did with a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two outcomes of a `put`
pub enum Registration {
    /// A name no rule had.
    Added,
    /// A name already held: the new rule is in and the old one is out
    /// (`PathNavigateRegistry.java:26`, a `LinkedHashMap` `put`).
    Replaced {
        /// The rule that was there.
        previous: &'static str,
    },
}

/// The registry: rules in insertion order, the last match winning.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registry {
    rules: Vec<&'static Rule>,
}

impl Registry {
    /// The registry a fresh client has before any mod registers: empty, so every
    /// body gets [`DEFAULT_PRODUCER`].
    pub const fn new() -> Registry {
        Registry { rules: Vec::new() }
    }

    /// `registerNewPathNavigate` (`:23-29`): a `put` on the ordered map, and the
    /// return value the interface drops.
    ///
    /// **A replacement keeps the first insertion's position.** `LinkedHashMap.put`
    /// on an existing key does not move it (`:26`), so a mod that re-registers a
    /// predicate it already registered does not gain priority — the *name* is
    /// what the port compares, since two Java lambdas are never `equals`.
    pub fn register(&mut self, rule: &'static Rule) -> Registration {
        match self.rules.iter().position(|held| held.name == rule.name) {
            Some(at) => {
                let previous = self.rules[at].name;
                self.rules[at] = rule;
                Registration::Replaced { previous }
            }
            None => {
                self.rules.push(rule);
                Registration::Added
            }
        }
    }

    /// How many rules are registered — **0** for this mod, which is the finding
    /// worth a test.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether nothing is registered.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// The rules, in insertion order.
    pub fn rules(&self) -> impl Iterator<Item = &'static Rule> + '_ {
        self.rules.iter().copied()
    }

    /// `getNavigateFor` (`:31-38`): **reverse** the order, take the first
    /// predicate that passes, else `DEFAULT`.
    pub fn selection(&self, subject: &Subject<'_>) -> Selection {
        if subject.class.is_empty() {
            return Selection::Default;
        }
        match self
            .rules
            .iter()
            .rev()
            .copied()
            .find(|rule| rule.class == subject.class)
        {
            Some(rule) => Selection::Rule(rule),
            None => Selection::Default,
        }
    }
}

/// What the registry answered.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: a rule, or Java's `orElse(DEFAULT)`
pub enum Selection {
    /// A registered rule matched.
    Rule(&'static Rule),
    /// Nothing matched and the `DEFAULT` producer applies (`:37`). Today this is
    /// every body in the mod.
    Default,
}

/// What a body ends up with: the registry's answer and the body's own tuning.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the two halves Java applies in that order
pub struct Plan {
    /// The navigator producer the registry chose.
    pub selection: Selection,
    /// The `getNavigation()` body's tuning, applied after — always, whoever
    /// produced the navigator.
    pub profile: &'static Profile,
    /// The stuck handler that tuning installs, with the server's one option
    /// resolved.
    pub stuck: Stuck,
}

/// `getNavigation()` as one value: registry, then tuning, then the config gate.
///
/// The refusals are the ones Java answers with an exception or a silent default:
/// a body with no class ([`Refusal::EmptyClass`]) whose tuning nobody can know,
/// and a class that is not one of the five ([`Refusal::UnknownClass`]) — Java has
/// no such body today, but a mod's own `getNavigation()` is exactly what this
/// refusal is for.
pub fn plan(
    registry: &Registry,
    subject: &Subject<'_>,
    config: Config,
) -> Result<Plan, Refusal> {
    let profile = Profile::named(subject.class)?;
    Ok(Plan {
        selection: registry.selection(subject),
        profile,
        stuck: profile.stuck.with_config(config),
    })
}

/// Why a lookup or a plan refused.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two ways the key can be unusable
pub enum Refusal {
    /// The subject came with no class at all — a caller bug, named rather than
    /// planned for.
    EmptyClass,
    /// No `getNavigation()` body of that class is known, so there is no tuning to
    /// apply.
    UnknownClass {
        /// The class name, as given.
        class: String,
    },
}

impl Refusal {
    /// A stable key, in the port's `module.refusal.name` shape.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::EmptyClass => "registries.refusal.empty_class",
            Refusal::UnknownClass { .. } => "registries.refusal.unknown_class",
        }
    }

    /// The message a log line would carry.
    pub fn reason(&self) -> String {
        match self {
            Refusal::EmptyClass => "a path-navigation subject needs a class".to_owned(),
            Refusal::UnknownClass { class } => {
                format!("no getNavigation() body is known for {class}")
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    static RULE_A: Rule = Rule {
        name: "a-deadbeef",
        class: "AbstractEntityCitizen",
        profile: &DROWNED_PIRATE,
        source: "test:rule_a",
    };
    static RULE_B: Rule = Rule {
        name: "b-cafe0001",
        class: "AbstractEntityCitizen",
        profile: &MONSTER,
        source: "test:rule_b",
    };
    static RULE_C: Rule = Rule {
        name: "c-0ddb00b5",
        class: "AbstractEntityCitizen",
        profile: &CITIZEN,
        source: "test:rule_c",
    };

    fn registry_with(rules: &[&'static Rule]) -> Registry {
        let mut registry = Registry::new();
        for &rule in rules {
            registry.register(rule);
        }
        registry
    }

    #[test]
    fn the_mod_registers_no_rule_so_every_body_gets_the_default_producer() {
        let registry = Registry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        for profile in PROFILES {
            let plan = plan(&registry, &Subject::of(profile.class), Config::SHIPPED)
                .expect("every profile has a class");
            assert_eq!(plan.selection, Selection::Default, "{}", profile.class);
        }
    }

    #[test]
    fn the_last_rule_registered_wins_because_java_reverses_the_key_set() {
        let registry = registry_with(&[&RULE_A, &RULE_B, &RULE_C]);
        let subject = Subject::of("AbstractEntityCitizen");
        assert_eq!(registry.selection(&subject), Selection::Rule(&RULE_C));
        assert_eq!(RULE_C.profile, &CITIZEN);
    }

    #[test]
    fn a_rule_that_does_not_match_is_not_selected() {
        let registry = registry_with(&[&RULE_A]);
        assert_eq!(
            registry.selection(&Subject::of("AbstractEntityMinecoloniesRaider")),
            Selection::Default
        );
    }

    #[test]
    fn registering_the_same_name_replaces_in_place_and_keeps_its_priority() {
        let mut registry = registry_with(&[&RULE_A, &RULE_B]);
        // Same name as A, different class: it must not jump ahead of B, because
        // `LinkedHashMap.put` on an existing key keeps its position.
        assert_eq!(registry.register(&RULE_A), Registration::Replaced { previous: "a-deadbeef" });
        assert_eq!(registry.len(), 2);
        assert_eq!(
            registry.selection(&Subject::of("AbstractEntityCitizen")),
            Selection::Rule(&RULE_B)
        );
        // And a first registration is reported as such, where Java's `put` drops it.
        let mut fresh = Registry::new();
        assert_eq!(fresh.register(&RULE_A), Registration::Added);
        assert_eq!(fresh.rules().count(), 1);
    }

    #[test]
    fn the_citizen_opens_doors_swims_at_two_and_teleports_five_steps() {
        let plan = plan(&Registry::new(), &Subject::of("AbstractEntityCitizen"), Config::OFF)
            .expect("the citizen is a profile");
        assert!(plan.profile.can_float);
        assert!(plan.profile.open_doors);
        assert!(plan.profile.enter_doors);
        assert_eq!(plan.profile.swim_factor(9.0), 2.0);
        assert_eq!(plan.profile.costs().swim, 4.0);
        assert!(!plan.profile.costs().can_swim);
        assert_eq!(plan.stuck.teleport_range, 5);
        assert!(plan.stuck.teleport_goal);
        assert_eq!(plan.stuck.damage, None);
        assert!(!plan.stuck.leaf_bridges);
        assert_eq!(plan.profile.source, "api/entity/citizen/AbstractEntityCitizen.java:342-356");
    }

    #[test]
    fn a_raider_jumps_cheaper_passes_danger_and_bites_when_stuck() {
        let profile = Profile::named("AbstractEntityMinecoloniesRaider").expect("a profile");
        let costs = profile.costs();
        assert_eq!((costs.jump, costs.drop), (1.0, 1.0));
        assert!(profile.pass_danger);
        assert!(!profile.open_doors);
        assert_eq!(profile.stuck.damage, Some(0.4));
        assert_eq!(profile.stuck.bypass, 0.20);
        assert!(profile.stuck.leaf_bridges && profile.stuck.ladders);
        // The body decides the swim factor, and the raider never fixes one.
        assert_eq!(profile.swim, Swim::FromBody);
        assert_eq!(profile.swim_factor(1.9), 1.9);
    }

    #[test]
    fn a_monster_is_a_raider_that_opens_doors_but_never_gets_unstuck_violently() {
        let monster = Profile::named("AbstractEntityMinecoloniesMonster").expect("a profile");
        let raider = Profile::named("AbstractEntityMinecoloniesRaider").expect("a profile");
        assert!(monster.open_doors && !raider.open_doors);
        assert_eq!(monster.costs(), raider.costs());
        // `createStuckHandler()` with nothing but the config gate behind it.
        assert_eq!(monster.stuck.damage, None);
        assert!(!monster.stuck.leaf_bridges);
        assert!(!monster.stuck.ladders);
        assert_eq!(monster.stuck.bypass, 0.0);
    }

    #[test]
    fn a_drowned_pirate_pays_nothing_for_water_or_climbing_and_walks_half_speed() {
        let drowned = Profile::named("AbstractDrownedEntityPirate").expect("a profile");
        let costs = drowned.costs();
        assert_eq!(
            (costs.swim, costs.swim_enter, costs.climb, costs.jump, costs.drop),
            (0.0, 0.0, 0.0, 0.0, 0.0)
        );
        assert!(costs.can_swim);
        assert!(costs.enter_doors && costs.enter_gates);
        assert_eq!(drowned.speed_modifier, 0.5);
        assert_eq!(drowned.swim_factor(3.0), 3.0);
        assert_eq!(drowned.stuck.damage, Some(0.4));
    }

    #[test]
    fn the_drowned_pirate_raider_is_its_plain_twin_under_its_own_name() {
        let raider = Profile::named("AbstractDrownedEntityPirateRaider").expect("a profile");
        assert_eq!(raider.costs(), DROWNED_PIRATE.costs());
        assert_eq!(raider.stuck, DROWNED_PIRATE.stuck);
        assert_ne!(raider.class, DROWNED_PIRATE.class);
        assert!(raider.source.contains("AbstractDrownedEntityPirateRaider.java:74-100"));
    }

    #[test]
    fn block_breaking_is_one_config_decision_and_the_shipped_default_is_on() {
        let raider = Profile::named("AbstractEntityMinecoloniesRaider").expect("a profile");
        let on = raider.stuck.with_config(Config::SHIPPED);
        assert!(on.block_breaks);
        assert_eq!(on.complete_break, 6);
        let off = raider.stuck.with_config(Config::OFF);
        assert!(!off.block_breaks);
        // The radius goes with the flag: Java calls them inside the same `if`.
        assert_eq!(off.complete_break, 0);
        // A body that never asked is unaffected by the option.
        assert_eq!(CITIZEN.stuck.with_config(Config::OFF), CITIZEN.stuck);
        assert!(Config::default().raiders_break_blocks);
    }

    #[test]
    fn the_five_raider_families_hold_the_five_constants_java_declares() {
        let swims: Vec<f64> = FAMILIES.iter().map(|family| family.swim).collect();
        assert_eq!(swims, vec![1.9, 2.0, 2.3, 2.3, 3.0]);
        for family in FAMILIES {
            assert!(family.source.contains(".java:"), "{}", family.name);
        }
    }

    #[test]
    fn the_bare_profile_is_pathing_options_untouched() {
        let bare = Profile::BARE;
        let defaults = Costs::default();
        assert_eq!(bare.costs(), defaults);
        assert!(!bare.can_float);
        assert_eq!(bare.stuck, Stuck::NONE);
        assert_eq!(bare.source, DEFAULT_PRODUCER);
        assert_eq!(UNSTUCK_DELAY_TICKS, 100, "5 s at 20 ticks");
        assert_eq!(MIN_TP_DELAY_TICKS, 2400, "120 s at 20 ticks");
    }

    #[test]
    fn an_unknown_or_empty_class_is_refused_by_name() {
        let empty = plan(&Registry::new(), &Subject::of(""), Config::SHIPPED)
            .expect_err("no class, no tuning");
        assert_eq!(empty, Refusal::EmptyClass);
        assert_eq!(empty.name(), "registries.refusal.empty_class");

        let unknown = Profile::named("AbstractEntityCitizenFromAnotherMod")
            .expect_err("no body of that class");
        assert_eq!(unknown.name(), "registries.refusal.unknown_class");
        assert!(unknown.reason().contains("AbstractEntityCitizenFromAnotherMod"));
        assert_eq!(
            plan(
                &Registry::new(),
                &Subject::of("AbstractEntityCitizenFromAnotherMod"),
                Config::SHIPPED
            )
            .expect_err("refused before the registry is consulted"),
            unknown
        );
    }

    #[test]
    fn a_subject_with_no_class_falls_back_rather_than_matching_the_first_rule() {
        let registry = registry_with(&[&RULE_A]);
        assert_eq!(
            registry.selection(&Subject::of("")),
            Selection::Default
        );
    }
}
