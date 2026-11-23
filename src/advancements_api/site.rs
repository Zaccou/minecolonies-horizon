//! Where each trigger is fired, for whom, under what guard, and how often.
//!
//! Java reference: the 18 call sites found on `AdvancementTriggers.*.trigger(`
//! in `com/minecolonies/` (they are listed exhaustively in [`SITES`]), the
//! recipient rule of `core/util/AdvancementUtils.java:14-33`, and the two
//! network messages that let a client ask the server to fire a trigger.
//!
//! **The brief's premise, and the half of it that is false.** "Ce qui le
//! déclenche une seule fois" is true of one trigger and false of two. Of the 18
//! sites:
//!
//! | how often | count | which |
//! | --- | --- | --- |
//! | once in a player's life | **1** | `supply_placed` |
//! | once per game action | 13 | a build request, a completion, a click, a meal, a burial, a birth, a resurrection, a recipe |
//! | **at every check, while a standing fact holds** | 4 | `deep_mine` ×1, `max_fields` ×1, `undertaker_totem` ×1, `all_barracks_towers` ×1 |
//!
//! The four are not a defect: Java fires them at each evaluation of an AI
//! predicate ([`Repeats::PerEvaluation`]) and lets the **game** decide the row is
//! already granted — `PlayerAdvancements.award` is silent the second time, and
//! `AbstractCriterionTrigger.removePlayerListener`
//! (`AbstractCriterionTrigger.java:62-74`) drops the listener once the criterion
//! is done. A port that assumed "one firing per advancement" would have to
//! invent a dedup that the game already owns; this table says which is which
//! instead.
//!
//! **Who receives the advancement.** Fourteen of the 18 sites go through
//! `AdvancementUtils.TriggerAdvancementPlayersForColony` (`:14-33`), which walks
//! `colony.getPermissions().getFilteredPlayers(Rank::isColonyManager)` (`:18-19`)
//! and fires for **colony managers only** — an ordinary colonist sees nothing.
//! Three sites pass one player directly, and two of those are a network message:
//! a client that sends `ClickGuiButtonTriggerMessage` asked for the trigger by
//! name and the server runs it for the sender (`:63-67`). That is not a
//! vulnerability the port can fix (the worst a forged message buys is an
//! advancement), but it *is* the reason [`Audience::SenderOfMessage`] exists as
//! a third case instead of being folded into [`Audience::Placer`].
//!
//! **What is not here.** No player, no colony object, no packet: a [`Site`] is a
//! row of facts (`fichier.java:ligne`, a guard, a repetition) and three tiny
//! numeric predicates ([`first_use_allows`], [`below_depth`], [`at_full_level`])
//! that are the whole arithmetic of the module. The rest of each guard is a
//! condition on a world this port does not model, and it is written as text in
//! [`Site::argument`] rather than guessed at.

use super::trigger::Trigger;

/// How many call sites the Java tree holds. Measured by searching
/// `AdvancementTriggers\.[A-Z_]+` over `com/minecolonies/`: 16 trigger constants
/// reached from 18 places (two triggers are fired from two places each).
pub const SITE_COUNT: usize = 18;

/// Who the advancement is handed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Audience {
    /// The `player` argument of the call itself — the one who placed the block
    /// (`SurvivalHandler.java:192`, `SuppliesHandler.java:114`).
    Placer,
    /// `AdvancementUtils.TriggerAdvancementPlayersForColony`
    /// (`AdvancementUtils.java:14-33`): every colony manager online, and nobody
    /// else (`Rank::isColonyManager`, `:18-19`).
    ColonyManagers,
    /// A network message whose sender the server trusts for this one fact
    /// (`ClickGuiButtonTriggerMessage.java:66`,
    /// `OpenGuiWindowTriggerMessage.java:58`), both executed on
    /// `LogicalSide.SERVER` (`:52-55`, `:47-50`).
    SenderOfMessage,
}

impl Audience {
    /// A stable name for logs and tests.
    pub fn name(self) -> &'static str {
        match self {
            Self::Placer => "placer",
            Self::ColonyManagers => "colony_managers",
            Self::SenderOfMessage => "sender_of_message",
        }
    }

    /// Whether the trigger never reaches a player who is not a colony manager.
    pub fn managers_only(self) -> bool {
        self == Self::ColonyManagers
    }
}

/// How often the same site can reach the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Repeats {
    /// At most once in a player's life: a stat gates it (`SuppliesHandler.java:111`).
    OncePerPlayer,
    /// Once per action of the game: a click, a meal, a birth, a completion.
    PerAction,
    /// At every evaluation of a standing predicate, with no new action — the
    /// game dedupes the advancement, the site does not.
    PerEvaluation,
}

impl Repeats {
    /// A stable name for logs and tests.
    pub fn name(self) -> &'static str {
        match self {
            Self::OncePerPlayer => "once_per_player",
            Self::PerAction => "per_action",
            Self::PerEvaluation => "per_evaluation",
        }
    }
}

/// What the call site tests before it reaches the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub enum Guard {
    /// Nothing: the code path is already the condition.
    Unconditional,
    /// A vanilla usage stat below a threshold — the one guard that makes a
    /// trigger truly once (`SuppliesHandler.java:111`).
    FirstUse {
        stat: &'static str,
        item: &'static str,
        below: i32,
    },
    /// A building reached its own maximum level (`BuildingBarracksTower.java:112`).
    AtFullLevel,
    /// That level **and** every barracks tower at it (`:113-121`).
    AllTowersAtFullLevel,
    /// The module accepted the recipe (`AddRemoveRecipeMessage.java:175-184`).
    AddSucceeded,
    /// The order is not a removal (`WorkOrderBuilding.java:251`).
    OrderNotRemoval,
    /// The new job is a guard job (`CitizenJobHandler.java:112`).
    JobIsGuard,
    /// A colony research is active and the worker carries the item
    /// (`EntityAIWorkUndertaker.java:411-417`).
    TotemCarried { research: &'static str },
    /// The resurrection roll passed (`EntityAIWorkUndertaker.java:357`).
    RollSucceeded,
    /// `module.buryCitizenHere(...)` returned true (`:486`).
    BurialSucceeded,
    /// The meal routine finished (`ItemStackUtils.java:969-975`).
    MealFinished,
    /// The ladder bottom is under `min build height + depth`
    /// (`EntityAIStructureMiner.java:415`, `SHAFT_BASE_DEPTH` at `:111`).
    BelowDepth { depth: i32 },
    /// The farmer owns as many extensions as its maximum level
    /// (`EntityAIWorkFarmer.java:219-221`).
    AtMaxExtensions,
}

impl Guard {
    /// A stable name for logs and tests.
    pub fn name(self) -> &'static str {
        match self {
            Self::Unconditional => "unconditional",
            Self::FirstUse { .. } => "first_use",
            Self::AtFullLevel => "at_full_level",
            Self::AllTowersAtFullLevel => "all_towers_at_full_level",
            Self::AddSucceeded => "add_succeeded",
            Self::OrderNotRemoval => "order_not_removal",
            Self::JobIsGuard => "job_is_guard",
            Self::TotemCarried { .. } => "totem_carried",
            Self::RollSucceeded => "roll_succeeded",
            Self::BurialSucceeded => "burial_succeeded",
            Self::MealFinished => "meal_finished",
            Self::BelowDepth { .. } => "below_depth",
            Self::AtMaxExtensions => "at_max_extensions",
        }
    }

    /// The usage threshold of a [`Guard::FirstUse`], if this is one.
    pub fn first_use(&self) -> Option<(&'static str, &'static str, i32)> {
        match self {
            Self::FirstUse { stat, item, below } => Some((stat, item, *below)),
            _ => None,
        }
    }

    /// The depth of a [`Guard::BelowDepth`], if this is one.
    pub fn depth(&self) -> Option<i32> {
        match self {
            Self::BelowDepth { depth } => Some(*depth),
            _ => None,
        }
    }

    /// Whether reaching the trigger needs a building at its maximum level.
    pub fn needs_full_level(&self) -> bool {
        matches!(self, Self::AtFullLevel | Self::AllTowersAtFullLevel)
    }
}

/// One call site: the trigger, where it is fired, for whom, under what guard,
/// and what is passed.
#[derive(Clone, Copy, Debug)]
// exhaustive: this port's own table, one row per call site
pub struct Site {
    pub trigger: Trigger,
    /// `fichier.java:ligne`, the line that reaches `trigger(`.
    pub at: &'static str,
    pub audience: Audience,
    pub guard: Guard,
    pub repeats: Repeats,
    /// The argument passed, as Java writes it: a call, not a value.
    pub argument: &'static str,
}

/// The 18 sites, in file order.
pub static SITES: [Site; SITE_COUNT] = [
    // A client message the sender is trusted for. `fromBytes` reads the window
    // then the button (`:57-58`); `onExecute` fires on the server (`:63-67`).
    Site {
        trigger: Trigger::ClickGuiButton,
        at: "ClickGuiButtonTriggerMessage.java:66",
        audience: Audience::SenderOfMessage,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "this.buttonId, this.resource — both read off the packet",
    },
    Site {
        trigger: Trigger::OpenGuiWindow,
        at: "OpenGuiWindowTriggerMessage.java:58",
        audience: Audience::SenderOfMessage,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "this.resource — read off the packet",
    },
    // The town hall has no colony yet: the placer is fired directly, everybody
    // else through the colony that already exists (`:192` then `:196`).
    Site {
        trigger: Trigger::StructurePlaced,
        at: "SurvivalHandler.java:192",
        audience: Audience::Placer,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "anchorBlock.getBlueprintName()",
    },
    Site {
        trigger: Trigger::StructurePlaced,
        at: "SurvivalHandler.java:196",
        audience: Audience::ColonyManagers,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "anchorBlock.getBlueprintName()",
    },
    // The only true "once": the supply chest's usage stat, below 1.
    Site {
        trigger: Trigger::SupplyPlaced,
        at: "SuppliesHandler.java:114",
        audience: Audience::Placer,
        guard: Guard::FirstUse {
            stat: "minecraft:used",
            item: "minecolonies:supplychest",
            below: 1,
        },
        repeats: Repeats::OncePerPlayer,
        argument: "(none)",
    },
    // `:208` reads the count, `:211` creates the citizen: the number the
    // advancement sees is the population **before** the birth.
    Site {
        trigger: Trigger::ColonyPopulation,
        at: "ReproductionManager.java:208",
        audience: Audience::ColonyManagers,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "colony.getCitizenManager().getCurrentCitizenCount()",
    },
    // `onUpgradeComplete`: the tower must be at the barracks' maximum level and
    // every other tower too (`:112-122`).
    Site {
        trigger: Trigger::AllBarracksTowers,
        at: "BuildingBarracksTower.java:123",
        audience: Audience::ColonyManagers,
        guard: Guard::AllTowersAtFullLevel,
        repeats: Repeats::PerEvaluation,
        argument: "(none)",
    },
    // Only the `else` of a failed `addRecipe` (`:175-184`).
    Site {
        trigger: Trigger::BuildingAddRecipe,
        at: "AddRemoveRecipeMessage.java:185",
        audience: Audience::ColonyManagers,
        guard: Guard::AddSucceeded,
        repeats: Repeats::PerAction,
        argument: "this.storage — the IRecipeStorage just accepted",
    },
    // `onCompleted`, and a removal order completes too: the type is the guard.
    Site {
        trigger: Trigger::CompleteBuildRequest,
        at: "WorkOrderBuilding.java:256",
        audience: Audience::ColonyManagers,
        guard: Guard::OrderNotRemoval,
        repeats: Repeats::PerAction,
        argument: "building.getBuildingType().getRegistryName().getPath(), this.getTargetLevel()",
    },
    // Two shapes of order, one trigger: a building, and a decoration whose file
    // name loses the level digits (`replace(String.valueOf(level), "")`).
    Site {
        trigger: Trigger::CreateBuildRequest,
        at: "WorkManager.java:323",
        audience: Audience::ColonyManagers,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "building.getBuildingType().getRegistryName().getPath(), level",
    },
    Site {
        trigger: Trigger::CreateBuildRequest,
        at: "WorkManager.java:329",
        audience: Audience::ColonyManagers,
        guard: Guard::Unconditional,
        repeats: Repeats::PerAction,
        argument: "order.getFileName().replace(String.valueOf(level), \"\"), level",
    },
    Site {
        trigger: Trigger::CitizenEatFood,
        at: "ItemStackUtils.java:974",
        audience: Audience::ColonyManagers,
        guard: Guard::MealFinished,
        repeats: Repeats::PerAction,
        argument: "foodStack — the stack the citizen just consumed",
    },
    // The count is taken over the colony's citizens whose job is a guard job.
    Site {
        trigger: Trigger::ArmyPopulation,
        at: "CitizenJobHandler.java:116",
        audience: Audience::ColonyManagers,
        guard: Guard::JobIsGuard,
        repeats: Repeats::PerAction,
        argument: "guards — count of `getJob() instanceof AbstractJobGuard`",
    },
    // Fired after the roll, not before: a failed resurrection fires nothing.
    Site {
        trigger: Trigger::CitizenResurrect,
        at: "EntityAIWorkUndertaker.java:371",
        audience: Audience::ColonyManagers,
        guard: Guard::RollSucceeded,
        repeats: Repeats::PerAction,
        argument: "(none)",
    },
    // Called from `getTotemResurrectChance()`, so it fires on **every** attempt
    // while a totem is carried, not when one is consumed.
    Site {
        trigger: Trigger::UndertakerTotem,
        at: "EntityAIWorkUndertaker.java:418",
        audience: Audience::ColonyManagers,
        guard: Guard::TotemCarried {
            research: "USE_TOTEM",
        },
        repeats: Repeats::PerEvaluation,
        argument: "(none)",
    },
    Site {
        trigger: Trigger::CitizenBury,
        at: "EntityAIWorkUndertaker.java:492",
        audience: Audience::ColonyManagers,
        guard: Guard::BurialSucceeded,
        repeats: Repeats::PerAction,
        argument: "(none)",
    },
    // `getLastLadder(...) < world.getMinBuildHeight() + SHAFT_BASE_DEPTH`, with
    // `SHAFT_BASE_DEPTH = 8` (`:111`) — re-fired at every `checkMineShaft`.
    Site {
        trigger: Trigger::DeepMine,
        at: "EntityAIStructureMiner.java:417",
        audience: Audience::ColonyManagers,
        guard: Guard::BelowDepth { depth: 8 },
        repeats: Repeats::PerEvaluation,
        argument: "(none)",
    },
    // `module.getOwnedExtensions().size() == building.getMaxBuildingLevel()`,
    // and the maximum building level is 5 (`BuildingConstants.java:11`).
    Site {
        trigger: Trigger::MaxFields,
        at: "EntityAIWorkFarmer.java:221",
        audience: Audience::ColonyManagers,
        guard: Guard::AtMaxExtensions,
        repeats: Repeats::PerEvaluation,
        argument: "(none)",
    },
];

/// The sites that fire `trigger`, in table order. Empty for a trigger of the
/// registration list that nothing fires — which is none of the 16.
pub fn sites_of(trigger: Trigger) -> impl Iterator<Item = &'static Site> {
    SITES.iter().filter(move |site| site.trigger == trigger)
}

/// `player.getStats().getValue(Stats.ITEM_USED.get(ModItems.supplyChest)) < 1`.
pub fn first_use_allows(prior_uses: i32, below: i32) -> bool {
    prior_uses < below
}

/// `getLastLadder(...) < world.getMinBuildHeight() + depth`
/// (`EntityAIStructureMiner.java:415`). An open world's `getMinBuildHeight` is
/// `-64`, which is why the comparison is against `min + depth` and not `0`.
pub fn below_depth(ladder_bottom: i32, min_build_height: i32, depth: i32) -> bool {
    ladder_bottom < min_build_height + depth
}

/// `newLevel == barrack.getMaxBuildingLevel()` (`BuildingBarracksTower.java:112`),
/// and the same equality per tower at `:117`.
pub fn at_full_level(level: i32, max_level: i32) -> bool {
    level == max_level
}

/// `module.getOwnedExtensions().size() == building.getMaxBuildingLevel()`
/// (`EntityAIWorkFarmer.java:219`), where `getMaxBuildingLevel` is
/// `CONST_DEFAULT_MAX_BUILDING_LEVEL` (`AbstractBuilding.java:1154-1157`,
/// `BuildingConstants.java:11`).
pub fn at_max_extensions(owned: usize, max_level: usize) -> bool {
    owned == max_level
}

/// `getEffectStrength(USE_TOTEM) > 0 && getItemCountInItemHandler(..., TOTEM_OF_UNDYING) > 0`
/// (`EntityAIWorkUndertaker.java:411-417`).
pub fn totem_carried(research_strength: f64, totems: i32) -> bool {
    research_strength > 0.0 && totems > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advancements_api::trigger::Trigger;

    /// `"SurvivalHandler.java:192"` — a class file, a `.java`, a colon, a line.
    fn is_a_java_line(text: &str) -> bool {
        let Some((file, rest)) = text.rsplit_once(".java:") else {
            return false;
        };
        !file.is_empty()
            && !rest.is_empty()
            && rest.chars().all(|c| c.is_ascii_digit())
    }

    #[test]
    fn the_table_holds_eighteen_sites_and_every_one_names_a_real_line() {
        assert_eq!(SITES.len(), SITE_COUNT);
        for site in &SITES {
            assert!(
                is_a_java_line(site.at),
                "{:?} at `{}`",
                site.trigger,
                site.at
            );
            assert!(!site.argument.is_empty(), "{}", site.at);
        }
    }

    #[test]
    fn every_one_of_the_sixteen_triggers_is_fired_somewhere() {
        let mut missing: Vec<&str> = Vec::new();
        for trigger in Trigger::ALL {
            if sites_of(trigger).next().is_none() {
                missing.push(trigger.bare());
            }
        }
        assert_eq!(missing, Vec::<&str>::new());
        // Two triggers are fired from two places; the rest from one.
        let doubled: Vec<&str> = Trigger::ALL
            .iter()
            .filter(|trigger| sites_of(**trigger).count() == 2)
            .map(|trigger| trigger.bare())
            .collect();
        assert_eq!(doubled, ["structure_placed", "create_build_request"]);
        let total: usize = Trigger::ALL
            .iter()
            .map(|trigger| sites_of(*trigger).count())
            .sum();
        assert_eq!(total, SITE_COUNT);
    }

    #[test]
    fn the_supply_ship_is_the_one_trigger_a_player_can_only_ever_fire_once() {
        let once: Vec<&Site> = SITES
            .iter()
            .filter(|site| site.repeats == Repeats::OncePerPlayer)
            .collect();
        assert_eq!(once.len(), 1);
        assert_eq!(once[0].trigger, Trigger::SupplyPlaced);
        assert_eq!(once[0].audience, Audience::Placer);
        let (_, _, below) = once[0]
            .guard
            .first_use()
            .expect("the supply row is a FirstUse");
        assert_eq!(below, 1);
        // `prior_uses < 1`: the first placement passes, the second does not.
        assert!(first_use_allows(0, below));
        assert!(!first_use_allows(1, below));
        assert_eq!(once[0].guard.name(), "first_use");
    }

    #[test]
    fn the_mine_is_deep_at_eight_blocks_under_the_world_floor() {
        let site = sites_of(Trigger::DeepMine).next().expect("one site");
        assert_eq!(site.guard.depth(), Some(8));
        // `getLastLadder(...) < minBuildHeight + 8`, with an open world's -64.
        assert!(!below_depth(-55, -64, 8), "seven blocks down is not deep");
        assert!(below_depth(-57, -64, 8), "eight blocks down is");
        // The nether's floor is 0, and the rule moves with it.
        assert!(below_depth(7, 0, 8));
        assert!(!below_depth(8, 0, 8));
        // It is an evaluation, not an action.
        assert_eq!(site.repeats, Repeats::PerEvaluation);
    }

    #[test]
    fn all_barracks_towers_needs_the_barracks_at_its_maximum_and_the_towers_too() {
        let site = sites_of(Trigger::AllBarracksTowers).next().expect("one site");
        assert_eq!(site.guard, Guard::AllTowersAtFullLevel);
        assert!(site.guard.needs_full_level());
        // `newLevel == barrack.getMaxBuildingLevel()`, 5 at `BuildingConstants.java:11`.
        assert!(at_full_level(5, 5));
        assert!(!at_full_level(4, 5));
        // The second half of the guard is a loop over the towers (`:113-121`);
        // its refusal branch is why this is a Goal and not a Task.
        assert_eq!(site.repeats, Repeats::PerEvaluation);
        assert_eq!(site.audience, Audience::ColonyManagers);
    }

    #[test]
    fn the_farmer_needs_five_extensions_because_five_is_the_maximum_level() {
        let site = sites_of(Trigger::MaxFields).next().expect("one site");
        assert_eq!(site.guard, Guard::AtMaxExtensions);
        assert!(at_max_extensions(5, 5));
        assert!(!at_max_extensions(4, 5));
        // Not a `Guard::AtFullLevel`: no `newLevel` is passed to the trigger, the
        // farmer compares a count it owns (`EntityAIWorkFarmer.java:219`).
        assert!(!site.guard.needs_full_level());
    }

    #[test]
    fn the_totem_fires_while_carried_and_only_under_its_research() {
        let site = sites_of(Trigger::UndertakerTotem).next().expect("one site");
        assert_eq!(
            site.guard,
            Guard::TotemCarried {
                research: "USE_TOTEM"
            }
        );
        assert!(totem_carried(1.0, 1));
        assert!(!totem_carried(0.0, 1), "no research, no trigger");
        assert!(!totem_carried(1.0, 0), "no totem, no trigger");
        // Built inside `getTotemResurrectChance()`, so an attempt re-fires it.
        assert_eq!(site.repeats, Repeats::PerEvaluation);
    }

    #[test]
    fn a_resurrection_that_fails_fires_nothing_and_a_burial_that_fails_too() {
        for (trigger, guard) in [
            (Trigger::CitizenResurrect, Guard::RollSucceeded),
            (Trigger::CitizenBury, Guard::BurialSucceeded),
        ] {
            let site = sites_of(trigger).next().expect("one site");
            assert_eq!(site.guard, guard);
            assert_eq!(site.repeats, Repeats::PerAction);
            // Both are after the fact, never before: `:357` rolls, `:371` fires;
            // `:486` buries, `:492` fires.
            assert!(site.at.ends_with("371") || site.at.ends_with("492"));
        }
    }

    #[test]
    fn the_two_orders_of_a_build_are_two_shapes_of_the_same_trigger() {
        let sites: Vec<&Site> = sites_of(Trigger::CreateBuildRequest).collect();
        assert_eq!(sites.len(), 2);
        // `WorkOrderBuilding` passes a type path, `WorkOrderDecoration` a file
        // name whose level digits were removed (`:329`).
        assert!(sites[0].argument.contains("getRegistryName().getPath()"));
        assert!(sites[1].argument.contains("replace("));
        // Both pass a level, which is what makes the trigger `HutAndLevel`.
        for site in sites {
            assert_eq!(site.trigger.argument(), super::super::criterion::Argument::HutAndLevel);
        }
        // And the completion trigger guards the type, the request does not.
        let completion = sites_of(Trigger::CompleteBuildRequest).next().expect("one site");
        assert_eq!(completion.guard, Guard::OrderNotRemoval);
    }

    #[test]
    fn the_population_is_counted_before_the_birth_it_fires_for() {
        let site = sites_of(Trigger::ColonyPopulation).next().expect("one site");
        assert_eq!(site.at, "ReproductionManager.java:208");
        // `:207` reads `getCurrentCitizenCount()`, `:211` creates the citizen.
        // The trigger's own line is before the spawn, so the number is pre-birth.
        assert!(site.argument.contains("getCurrentCitizenCount()"));
        assert_eq!(site.repeats, Repeats::PerAction);
        // No trigger has a `ColonyState` to ask: the measurement is the argument.
        assert_eq!(site.trigger.argument(), super::super::criterion::Argument::Count);
    }

    #[test]
    fn fourteen_sites_reach_colony_managers_and_four_do_not() {
        let managers = SITES.iter().filter(|site| site.audience.managers_only()).count();
        assert_eq!(managers, 14);
        assert_eq!(SITE_COUNT - managers, 4);
        let others: Vec<(&str, &str)> = SITES
            .iter()
            .filter(|site| !site.audience.managers_only())
            .map(|site| (site.at, site.audience.name()))
            .collect();
        assert_eq!(
            others,
            vec![
                ("ClickGuiButtonTriggerMessage.java:66", "sender_of_message"),
                ("OpenGuiWindowTriggerMessage.java:58", "sender_of_message"),
                ("SurvivalHandler.java:192", "placer"),
                ("SuppliesHandler.java:114", "placer"),
            ]
        );
        // The recipient rule itself: `getFilteredPlayers(Rank::isColonyManager)`.
        assert_eq!(Audience::ColonyManagers.name(), "colony_managers");
        assert!(!Audience::Placer.managers_only());
    }

    #[test]
    fn four_sites_re_fire_while_a_standing_fact_lasts() {
        let repeated: Vec<&str> = SITES
            .iter()
            .filter(|site| site.repeats == Repeats::PerEvaluation)
            .map(|site| site.trigger.bare())
            .collect();
        assert_eq!(
            repeated,
            vec![
                "all_barracks_towers",
                "undertaker_totem",
                "deep_mine",
                "max_fields"
            ]
        );
        // And the defaults are the other two, so a row cannot be accidental.
        let per_action = SITES
            .iter()
            .filter(|site| site.repeats == Repeats::PerAction)
            .count();
        assert_eq!(per_action + repeated.len() + 1, SITE_COUNT);
    }
}
