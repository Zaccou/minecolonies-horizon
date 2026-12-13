//! The goals of three crafter trades: the carpenter (sawmill), the sifter and the
//! smelter — the states they walk, what they ask the world, the refusals they name,
//! and how long each step takes.
//!
//! Java reference: `core/entity/ai/workers/crafting/EntityAIWorkSawmill.java` (45
//! lines), `crafting/EntityAIWorkSifter.java` (223), `crafting/EntityAIWorkSmelter.java`
//! (239), plus the two parents those files really live in —
//! `crafting/AbstractEntityAICrafting.java` (785) and
//! `workers/AbstractEntityAIUsesFurnace.java` (507).
//!
//! ## The finding first: the sawmill has no state machine of its own
//!
//! `EntityAIWorkSawmill` is 45 lines — `package`, eight imports, one class javadoc — and
//! declares **not one** `static final` number, **not one** `AITarget`, and no override of
//! `decide`, `craft` or `getActionsDoneUntilDumping`. Its three additions (its
//! constructor only forwards to `super`, `:28-31`) are the expected building
//! (`:33-37`), a visible-status constant (`:20-21`) and an override that sets that
//! status before calling `super.craft()` (`:39-44`). Its whole table is
//! `AbstractEntityAICrafting`'s six targets, and **that table is already ported**:
//! `crate::ai_build::crafter` carries the six targets, the eight `getRecipe` exits, the
//! eight `craft` exits and 25 tests, and `ai_build::work_time::craft_hits` carries the
//! duration formula. Re-porting them here would be a second copy of a table that is
//! already proven, which the brief forbids. So [`sawmill`] adds only what the 45 lines
//! add, and says where the rest lives.
//!
//! What this module therefore **brings**, in lines of Java nobody had ported yet:
//!
//! | Trade | Table | Java |
//! | --- | --- | --- |
//! | Sifter | 4 reachable targets (`IDLE`×2, `START_WORKING`, `SIFT`) | `EntityAIWorkSifter.java:72-74` + `AbstractEntityAICrafting.java:164-166` |
//! | Smelter | 7 targets (`IDLE`, `START_WORKING`, `FILL_UP_FURNACES`, `RETRIEVING_END_PRODUCT_FROM_FURNACE`, `RETRIEVING_USED_FUEL_FROM_FURNACE`, `BREAK_ORES`, one `AI_BLOCKING`) | `AbstractEntityAIUsesFurnace.java:76-82` + `EntityAIWorkSmelter.java:69` |
//!
//! ## The two tables
//!
//! | # | Pass / state | Rule | Rate | Java |
//! | ---: | --- | --- | ---: | --- |
//! | 1 | `IDLE` | `hasWorkToDo` → `START_WORKING` (sifter's override) | 20 | `AbstractEntityAICrafting.java:164`, `EntityAIWorkSifter.java:97-100` |
//! | 2 | `IDLE` | `idle` (pastimes, `NO_CHANGE`) | 20 | `:165` |
//! | 3 | `START_WORKING` | `decide` → `SIFT` | 5 | `:166`, `EntityAIWorkSifter.java:91-94` |
//! | 4 | `SIFT` | `sift` | 10 | `EntityAIWorkSifter.java:73` |
//! | — | `INVENTORY_FULL` | base `dumpInventory` → `afterDump` → `IDLE` | 20 | `AbstractEntityAIBasic.java:226`, `:1213-1222` |
//!
//! | # | Pass / state | Rule | Rate | Java |
//! | ---: | --- | --- | ---: | --- |
//! | 1 | `IDLE` | → `START_WORKING`, unconditionally | 5 | `AbstractEntityAIUsesFurnace.java:77` |
//! | 2 | `START_WORKING` | `startWorking` | 60 | `:78` |
//! | 3 | `FILL_UP_FURNACES` | `fillUpFurnace` | 5 | `:79` |
//! | 4 | `AI_BLOCKING` | `accelerateFurnaces` (returns null: never stops the tick) | 20 | `:80` |
//! | 5 | `RETRIEVING_END_PRODUCT_FROM_FURNACE` | `retrieveSmeltableFromFurnace` | 5 | `:81` |
//! | 6 | `RETRIEVING_USED_FUEL_FROM_FURNACE` | `retrieveUsedFuel` | 5 | `:82` |
//! | 7 | `BREAK_ORES` | `breakOres` | 20 | `EntityAIWorkSmelter.java:69` |
//! | — | `INVENTORY_FULL`, `GATHERING_REQUIRED_MATERIALS` | base `dumpInventory` → `afterDump`, `getNeededItem` → `getStateAfterPickUp` | 20 / 20 | `AbstractEntityAIBasic.java:226`, `:1213-1222`, `:242`, `:323-326` |
//!
//! **The smelter's `IDLE` has no condition.** The sifter's first target is
//! `AITarget(IDLE, this::hasWorkToDo, () -> START_WORKING, TICKS_SECOND)` because a
//! crafter may have an empty queue; the furnace user's is
//! `AITarget(IDLE, START_WORKING, STANDARD_DELAY)` (`:77`), which fires whatever the
//! queue says — a smelter with nothing to smelt still walks to its hut and asks
//! `startWorking` what to do. That difference is one test on each side.
//!
//! ## What is reused, and from where
//!
//! - **The engine**: `crate::ai::state::{Machine, Transition, Action, Blocking}` — the
//!   four passes, the tick-rate countdowns, the trap rule. Not copied.
//! - **The AI's working memory**: `crate::ai::worker::Memory` (`delay`, `walk_to`, …) is
//!   taken whole by [`facts::Scene`], and `AbstractEntityAIBasic.STANDARD_DELAY` (5) is
//!   the rate of **four** of the seven furnace targets — `IDLE` (`:77`),
//!   `FILL_UP_FURNACES` (`:79`) and the two retrievals (`:81`, `:82`). The base table's
//!   own `Refusal` is **not** reused: none of the reasons below is one of its twenty
//!   (see [`states::Refusal`]).
//! - **The crafter's rules**: `crate::ai_build::crafter::{CraftFacts, CraftState,
//!   idle, has_work_to_do, decide, …}` — the sifter *composes* them
//!   ([`facts::SiftFacts::craft`]) instead of restating them.
//! - **The duration formulas already ported**: `crate::ai::worker::effective_skill_level`
//!   (the level curve `getEffectiveSkillLevel`), used by [`sifter::sift_hits`].
//!
//! ## What is deliberately absent
//!
//! Walking, item transfers, recipe execution, particles, sounds, statistics, the
//! furnace block entity tick: every one of those is an observation the caller writes
//! down ([`facts`]) or an effect it performs after reading a decision. Nothing here
//! imports `mod_api`, which is what makes 69 tests possible with no world.
//!
//! ## The two seams this module cannot close by itself
//!
//! 1. `crate::ai::facts::JobFacts` has three variants (`Composter`, `Builder`,
//!    `Unported`) and lives in a file this agent does not own, so the trade half of
//!    the facts is [`facts::SiftFacts`] / [`facts::SmelterFacts`], not a fourth
//!    variant. `crate::ai::worker::Scene` pairs `WorldFacts` with `Memory`; the
//!    scenes here pair the trade facts with the same `Memory` and a [`states::Refusal`].
//! 2. `crate::ai::worker::JobAi::for_job` answers `Err(Unported)` for these three
//!    jobs, so a caller cannot yet assemble "base table + this table" into one
//!    `JobAi`. [`states::SiftState::base`] and [`states::SmeltState::base`] map the
//!    four states the two tables share, which is the whole of the join. `MANQUANT.md`
//!    §1 carries the exact shape the fix needs.
//!
//! ## Where it stands on the Java
//!
//! Every rule below cites `fichier.java:ligne`; every constant carries its line in its
//! own doc and each of the two trade files exports a `SOURCE` naming the whole
//! provenance; every refusal names the `return` it stands for. Where Java's behaviour
//! looks like a bug it is copied and flagged, not repaired: the sifter's
//! `progress > MAX_LEVEL - (effective / 2)` fires on the **first** hit from skill 99
//! (`EntityAIWorkSifter.java:188` with `AbstractEntityAIBasic.java:682-685`), and the
//! smelter's `RETRIEVE_SMELTABLE_IF_MORE_THAN` harvests a furnace whose result slot
//! passed ten items even while it is lit (`AbstractEntityAIUsesFurnace.java:141`).

pub mod facts;
pub mod sawmill;
pub mod sifter;
pub mod smelter;
pub mod states;
pub mod trade_ai;

#[cfg(test)]
mod tests;

/// `Constants.TICKS_SECOND` (`api/util/constant/Constants.java:21`): one second of game
/// ticks, the rate of the sifter's `IDLE` targets (`AbstractEntityAICrafting.java:164-165`),
/// of the smelter's acceleration event (`AbstractEntityAIUsesFurnace.java:80`) and of
/// `BREAK_ORES` (`EntityAIWorkSmelter.java:69`).
pub const TICKS_SECOND: u32 = 20;

pub use facts::{Furnace, Ore, OreRecipe, Scene, SiftFacts, SiftRecipe, SmelterFacts};
pub use sawmill::{CRAFTING, SawmillDelta, VisibleStatus, craft_visible_status, delta};
pub use sifter::{Sift, max_daily_quantity, sift, sift_hits, sift_ticks};
pub use smelter::{
    AbleToSmelt, BreakOres, Demand, Fill, ImportantJob, Material, Retrieve, Start,
    acceleration_ticks, break_ores, check_for_important_jobs, check_if_able_to_smelt,
    fill_up_furnace, is_smeltable, oven_to_retrieve_from, oven_to_retrieve_fuel_from,
    reached_max_to_keep, request_smeltable, retrieve_product, retrieve_used_fuel,
    smelt_request_count, start_working,
};
pub use states::{Refusal, SiftState, SmeltState};
pub use trade_ai::TradeAi;

/// The three trades whose tables live in this module.
///
/// Java gives each one a class of `core/entity/ai/workers/crafting/`, and two of the
/// three extend a different parent: the sawmill and the sifter extend
/// `AbstractEntityAICrafting` (785 lines), the smelter extends
/// `AbstractEntityAIUsesFurnace` (507 lines). What each class **adds** to its parent's
/// table is in [`Trade::adds`], line by line; the tables themselves are already written
/// and are reached through [`Trade::machine_transitions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trade {
    /// `EntityAIWorkSawmill` — 45 lines, no target of its own.
    Sawmill,
    /// `EntityAIWorkSifter` — 223 lines, one target and two overrides.
    Sifter,
    /// `EntityAIWorkSmelter` — 239 lines, one target on the furnace table.
    Smelter,
}

impl Trade {
    /// The three trades, in the order of the module's tests.
    pub const ALL: [Trade; 3] = [Trade::Sawmill, Trade::Sifter, Trade::Smelter];

    /// The job this trade is registered under (`ModJobsInitializer`).
    pub fn job(self) -> crate::jobs::Job {
        match self {
            Trade::Sawmill => crate::jobs::Job::Sawmill,
            Trade::Sifter => crate::jobs::Job::Sifter,
            Trade::Smelter => crate::jobs::Job::Smelter,
        }
    }

    /// The Java class and the line that declares it.
    pub fn java(self) -> &'static str {
        match self {
            Trade::Sawmill => "EntityAIWorkSawmill.java:15",
            Trade::Sifter => "EntityAIWorkSifter.java:37",
            Trade::Smelter => "EntityAIWorkSmelter.java:49",
        }
    }

    /// What the class adds to its parent's table — `rien` when it adds none.
    pub fn adds(self) -> &'static str {
        match self {
            // 45 lines: a `VisibleCitizenStatus` (`:20-21`), the expected building
            // (`:33-37`) and a `craft` override that sets the status (`:39-44`). No
            // constant, no target.
            Trade::Sawmill => "rien (45 lignes, aucun AITarget)",
            // The `SIFT` target (`:72-74`), `decide` answering `SIFT` (`:91-94`) and a
            // `hasWorkToDo` widened to the daily quota (`:97-100`).
            Trade::Sifter => "la cible SIFT (:72-74), decide (:91-94) et hasWorkToDo (:97-100)",
            // One target behind the furnace parent's seven:
            // `AbstractEntityAIUsesFurnace.java:76-82` + `BREAK_ORES` (`:69`).
            Trade::Smelter => "la cible BREAK_ORES (:69), derriere les sept du four",
        }
    }

    /// How many rules the trade's machine carries.
    ///
    /// The three machines have three different types — `Machine<CraftState, CraftFacts>`
    /// for the sawmill, `Machine<SiftState, Scene<SiftFacts>>` and
    /// `Machine<SmeltState, Scene<SmelterFacts>>` for the other two — so this is the
    /// one place that names them all. There is deliberately **no** unified type and no
    /// `Box<dyn …>`: this `match` compiles only because each trade's machine exists.
    pub fn machine_transitions(self) -> usize {
        match self {
            Trade::Sawmill => sawmill::machine().transitions().len(),
            Trade::Sifter => sifter::ai().transitions().len(),
            Trade::Smelter => smelter::ai().transitions().len(),
        }
    }

    /// Les faits du métier, avec la compétence réelle du colon lue dans ses onze
    /// niveaux (`&[i32; 11]` dans l'ordre de `crate::jobs::Skill::ALL`, indexé par
    /// `crate::entity::data::Skills::index`).
    ///
    /// Java : le crible lit `getSecondarySkillLevel()` dans la formule
    /// `progress > MAX_LEVEL - (getEffectiveSkillLevel(getSecondarySkillLevel()) / 2)`
    /// (`EntityAIWorkSifter.java:188`), et le fondeur lit le niveau primaire dans
    /// `(getPrimarySkillLevel() / 10) * 2`
    /// (`AbstractEntityAIRequestSmelter.java:122`). Les deux compétences sont relues
    /// dans la table des modules (`crate::jobs::kinds::skills_of`) : la secondaire
    /// du crible, la primaire du fondeur.
    ///
    /// Deux types différents, bornés avant conversion à `0..=99`
    /// (`crate::jobs::MAX_CITIZEN_LEVEL`) : le crible porte un `i32` que
    /// `sift_hits` refuse négatif, le fondeur un `u8`. Une feuille corrompue
    /// (négative ou au-dessus du plafond) retombe donc sur la borne, jamais sur
    /// un refus. Le sawmill n'a ni l'un ni l'autre champ : ses faits restent
    /// ceux par défaut.
    pub fn job_facts_with_levels(
        &self,
        levels: &[i32; 11],
    ) -> crate::ai::facts::JobFacts {
        let bounded = |skill: crate::jobs::Skill| {
            levels[crate::entity::data::Skills::index(skill)]
                .clamp(0, crate::jobs::MAX_CITIZEN_LEVEL)
        };
        match self {
            Trade::Sawmill => crate::ai::facts::JobFacts::Sawmill(
                crate::ai_build::crafter::CraftFacts::default(),
            ),
            Trade::Sifter => {
                let mut facts = SiftFacts::default();
                facts.secondary_skill_level = crate::jobs::kinds::skills_of(self.job())
                    .map(|(_, secondary)| bounded(secondary))
                    .unwrap_or(0);
                crate::ai::facts::JobFacts::Sifter(facts)
            }
            Trade::Smelter => {
                let mut facts = SmelterFacts::new();
                let level = crate::jobs::kinds::skills_of(self.job())
                    .map(|(primary, _)| bounded(primary))
                    .unwrap_or(0);
                // Déjà borné à 0..=99 ci-dessus : la conversion ne peut pas échouer.
                facts.primary_skill_level = u8::try_from(level).unwrap_or(u8::MAX);
                crate::ai::facts::JobFacts::Smelter(facts)
            }
        }
    }
}

/// Le plafond journalier du crible pour une hutte de niveau `hut_level`
/// (`Saved.hut_level`, lu dans `wire_tick/citizen.rs`) : la formule de la hutte
/// ([`max_daily_quantity`], `BuildingSifter.java:80-90` — niveau² × 64,
/// `Integer.MAX_VALUE` dès le niveau 5, lu par `hasWorkToDo`
/// (`EntityAIWorkSifter.java:99`) et par `sift` (`:110`, `:192`)).
///
/// Sans niveau connu (`None`, ou niveau non positif d'un compound ancien ou
/// retouché à la main), le plancher documenté des faits reste en place : la
/// valeur de [`SiftFacts::default()`] (64, le quota d'une hutte de niveau 1),
/// pas un zéro qui arrêterait net un crible dont la hutte n'a pas été lue.
pub fn sifter_max_daily_quantity(hut_level: Option<i32>) -> u32 {
    match hut_level {
        Some(level) if level > 0 => {
            max_daily_quantity(u32::try_from(level).unwrap_or(u32::MAX))
        }
        _ => SiftFacts::default().max_daily_quantity,
    }
}

#[cfg(test)]
mod hut_quota_tests {
    use super::sifter::{Sift, has_work_to_do, sift};
    use super::{Trade, sifter_max_daily_quantity};
    use crate::ai::facts::JobFacts;
    use crate::ai_work_04::facts::{SiftFacts, SiftRecipe};

    /// Les faits du crible tels que le poste de `wire_tick/citizen.rs` les
    /// synchronise : ceux de [`Trade::job_facts_with_levels`] (compétences à
    /// zéro, donc 51 frappes par sortie), l'arrivée à la hutte, une recette
    /// complète et le quota lu sur le niveau de la hutte.
    fn sifter_facts(hut_level: Option<i32>) -> SiftFacts {
        let mut facts = match Trade::Sifter.job_facts_with_levels(&[0; 11]) {
            JobFacts::Sifter(facts) => facts,
            other => panic!("le crible rend ses faits, pas {other:?}"),
        };
        facts.craft.at_building = true;
        facts.recipe = Some(SiftRecipe::complete());
        // Compétence secondaire 0 : la 51e frappe produit (`:188`), comme
        // `progress: 50` dans les tests de `sifter.rs`.
        facts.progress = 50;
        facts.max_daily_quantity = sifter_max_daily_quantity(hut_level);
        facts
    }

    #[test]
    fn sifter_of_level_3_hut_quotas_576_and_stops_after_576() {
        // `BuildingSifter.java:80-90` : 3² × 64 = 576 (`EntityAIWorkSifter.java:99,110,192`).
        let mut facts = sifter_facts(Some(3));
        assert_eq!(facts.max_daily_quantity, 576);
        facts.daily_quantity = 575;
        assert!(has_work_to_do(&facts), "il reste une sortie dans le quota");
        assert_eq!(
            sift(&facts),
            Sift::Produced {
                dump: true,
                failed: false
            },
            "la 576e sortie vide l'inventaire (`:192`)"
        );
        facts.daily_quantity = 576;
        assert_eq!(sift(&facts), Sift::QuotaReached, "quota épuisé (`:110`)");
        assert!(
            !has_work_to_do(&facts),
            "file vide et quota épuisé : plus de travail (`:97-100`)"
        );
    }

    #[test]
    fn sifter_of_level_5_hut_quotas_i32_max() {
        // `BuildingSifter.java:82-85` : `Integer.MAX_VALUE` dès le niveau 5.
        assert_eq!(sifter_max_daily_quantity(Some(5)), i32::MAX as u32);
        let mut facts = sifter_facts(Some(5));
        facts.daily_quantity = 576;
        assert_ne!(sift(&facts), Sift::QuotaReached);
        assert!(has_work_to_do(&facts));
    }

    #[test]
    fn sifter_without_known_hut_level_keeps_the_documented_floor() {
        // Le plancher documenté : sans niveau connu, le défaut des faits (64).
        assert_eq!(
            sifter_max_daily_quantity(None),
            SiftFacts::default().max_daily_quantity
        );
        assert_eq!(sifter_max_daily_quantity(None), 64);
        assert_eq!(sifter_max_daily_quantity(Some(0)), 64);
        assert_eq!(sifter_facts(None).max_daily_quantity, 64);
    }
}
