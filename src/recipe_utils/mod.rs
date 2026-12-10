//! Three seams the recipe and request layers had left open: what turns a recipe
//! into a *generic* recipe, what a request factory accepts as context, and what a
//! request chain or a delivery list actually holds.
//!
//! Java reference: `core/colony/crafting/GenericRecipeUtils.java` (152 lines),
//! `api/colony/requestsystem/request/IRequestFactory.java` (92),
//! `api/colony/requestsystem/request/RequestUtils.java:30-55`, and
//! `core/colony/requestsystem/requests/AbstractRequest.java:402-414`.
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | `restriction` | which lines a custom recipe prints under its card, and how a research id becomes a name | `GenericRecipeUtils.java:32-59`, `:129-151` |
//! | `generic` | how a storage becomes a generic recipe, and how its inputs are filtered | `GenericRecipeUtils.java:61-127`, `GenericRecipe.java:294-309` |
//! | `factory` | what a request factory validates, what it refuses, what it returns | `IRequestFactory.java:19-91` |
//! | `chain` | whether a request chain needs the player | `RequestUtils.java:30-55` |
//! | `delivery` | what one delivery appends to the list | `AbstractRequest.java:402-414` |
//!
//! **Three of these five are not about recipes, and they live here anyway.**
//! `chain` and `delivery` belong to `crate::colony_requests`, and `factory` to
//! `crate::rs_factory`; both modules were read first and neither carries these
//! rules (`colony_requests/RAPPORT_AUDIT.md:189` states the first absence
//! itself). The folder is the write boundary this task was given, so the rules
//! sit here rather than being copied into a module whose files another agent may
//! be editing. The report says which file should receive each one when the
//! boundary lifts.
//!
//! **What was already ported, and is therefore reused rather than rewritten.**
//! `crate::compatibility::recipes` owns the JEI vocabulary this module needs:
//! `PARTIAL_JEI_INFO` (`TranslationConstants.java:746`), `MAX_BUILDING_LEVEL`,
//! and the `JobRecipe` card that carries `restrictions` and `level_sort`. No
//! constant of those is redefined here except the one whose *Java declaration is
//! a different one* ([`LEVEL_CEILING`], from `BuildingConstants.java:11`).
//! `crate::crafting::CrafterRecipe` is the port of `CustomRecipe`;
//! `crate::crafting_api::{GenericRecipe, RecipeStorage, ItemStorage}` are the ports
//! of `IGenericRecipe`, `IRecipeStorage` and `ItemStorage`, so `create` builds on
//! `GenericRecipe::from_storage` rather than restating the conversion. Likewise
//! `crate::inventory::{Stack, SlotLimits}` already own the stack arithmetic and
//! the per-item size table that `delivery` needs.
//!
//! **What this module decides rather than ports**, each restated where it
//! happens: a research effect's name is *one of a set* in Java and the port says
//! which one it picked (`restriction`), a filtered recipe reports whether it
//! changed instead of relying on object identity (`generic`), a cyclic chain
//! terminates instead of overflowing the stack (`chain`), and a count that would
//! overflow `int` saturates instead of wrapping (`delivery`).
//!
//! **No host, no game, no global.** The three questions Java answers by reaching
//! into a singleton (`IGlobalResearchTree.getInstance()`, the block registry, the
//! manager's maps) are traits here: [`ResearchTree`], [`TexturedBlocks`],
//! [`Tree`], plus [`SlotLimits`](crate::inventory::SlotLimits) which already
//! existed. That is what lets every rule below be tested on the host target with
//! a table instead of a game. One of the three has a host backing already
//! (`Host::item_block` answers half of the Domum question); `MANQUANT.md` §1-§2
//! names the other halves instead of pretending the traits are the end state.
//!
//! **No production caller yet (measured 10/12/2026, T-0153).** Outside this
//! folder only `src/lib.rs:195` names the module. Java's real callers and
//! what their Rust counterparts still lack: `create`/`filter_inputs` via
//! `RecipeAnalyzer.java:74,96` — no `RecipeAnalyzer` port, and
//! `GenericRecipe` has no `restrictions` field
//! (`crafting_api/recipes.rs:561`; `MANQUANT.md` §1-§2);
//! `calculate_restrictions`/`display_name` via
//! `GenericRecipeUtils.java:32-59,129-151`
//! — `JobRecipe.restrictions` carries no arguments
//! (`compatibility/recipes.rs:497`), `research::Tree` has no name
//! (`research/tree.rs:124`; §7); `chain_needs_player` via
//! `InteractionValidatorInitializer.java:140` and `RequestUtils.java:30-55`
//! — no children and no resolver (`manager_07/requestmanager.rs:616-617`; §5);
//! `add_delivery`/`merge_deliveries` via `AbstractRequest.java:403,410` and
//! `AbstractWarehouseRequestResolver.java:289` — `Request` has no delivery
//! list, `delivered: u32` only (`requests/request.rs:130,138`; §6);
//! `slots`/`RequestFactory::build` via `IRequestFactory.java:32-67` and
//! `StandardRequestFactories.java:117-121` — concrete factories absent,
//! 2 installed (`rs_factory/init.rs:45,121`; §3-§4). Wiring therefore
//! belongs in those caller modules once the perimeter lifts — not in a
//! test here, and not as a fabricated call.

mod chain;
mod delivery;
mod factory;
mod generic;
mod restriction;

pub use chain::{Node, ResolverKind, Tree, chain_needs_player};
pub use delivery::{add_deliveries, add_delivery, merge_deliveries};
pub use factory::{Argument, NUMBER_OF_PROPERTIES, RequestFactory, Slots, slots};
pub use generic::{
    Filtered, Restricted, TexturedBlocks, create, filter_inputs, is_domum_recipe,
    normalise_recipe_id,
};
pub use restriction::{
    Arguments, EXCLUDED_RESEARCH_KEY, LEVEL_CEILING, LEVEL_RANGE_KEY, ONE_LEVEL_KEY,
    REQUIRED_RESEARCH_KEY, ResearchName, ResearchTree, Restriction, UNKNOWN_RESEARCH,
    calculate_restrictions, display_name,
};

/// Why this layer refused an operation, named.
///
/// The four `factory` variants are Java's own `IllegalArgumentException` cases,
/// and [`Refusal::java_message`] hands back Java's exact sentence: a caller that
/// logs the port's refusal and a caller that logs Java's throw say the same
/// thing. The two `delivery` variants have no Java counterpart — Java cannot
/// reach them — and return `None` there rather than inventing a sentence Java
/// never prints.
///
/// **A variant is not a `lang` key.** The player-facing sentences live in
/// `assets/minecolonies/lang/`, which this module does not own.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The context array is neither two nor three entries long
    /// (`IRequestFactory.java:34-37`).
    UnsupportedArity { got: usize },
    /// The first context entry is not a token (`:39-42`).
    NotAToken { found: &'static str },
    /// The second context entry is not a requester (`:44-47`).
    NotARequester { found: &'static str },
    /// The third context entry is not a request state (`:57-60`).
    NotAState { found: &'static str },
    /// The registry does not know how many of this item one slot holds, so the
    /// split into full stacks has no divisor. Java cannot be here: its stacks
    /// hold a registered `Item` whose `getMaxStackSize` always answers.
    UnknownStackLimit { item: String },
    /// The registry answered a capacity of zero, which no slot has and which
    /// would divide by zero in `splitMergedCountedStacksIntoMaxContentStacks`
    /// (`InventoryUtils.java:2837-2843`).
    ZeroStackLimit { item: String },
    /// A stack of nothing reached the splitter. Unreachable by construction —
    /// the splitter only emits positive counts — and returned rather than
    /// panicking because the count came from a save.
    CountNotPositive { item: String },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry so it
    /// can never be mistaken for a player-facing sentence.
    pub fn name(&self) -> &'static str {
        match self {
            Self::UnsupportedArity { .. } => "recipe_utils.refusal.arity",
            Self::NotAToken { .. } => "recipe_utils.refusal.token",
            Self::NotARequester { .. } => "recipe_utils.refusal.requester",
            Self::NotAState { .. } => "recipe_utils.refusal.state",
            Self::UnknownStackLimit { .. } => "recipe_utils.refusal.stack_limit",
            Self::ZeroStackLimit { .. } => "recipe_utils.refusal.zero_limit",
            Self::CountNotPositive { .. } => "recipe_utils.refusal.count",
        }
    }

    /// The `IllegalArgumentException` message Java throws for this case, for the
    /// cases Java has one. Verbatim, including Java's own oddity: the arity
    /// sentence says "Too many parameters" whether the array was too long **or
    /// too short** (`IRequestFactory.java:36`).
    pub fn java_message(&self) -> Option<&'static str> {
        match self {
            Self::UnsupportedArity { .. } => {
                Some("Unsupported context - Too many parameters.")
            }
            Self::NotAToken { .. } => {
                Some("Unsupported context - First context object is not a token")
            }
            Self::NotARequester { .. } => {
                Some("Unsupported context - Second context object should be a location")
            }
            Self::NotAState { .. } => {
                Some("Unsupported context - Third context object is not a request state")
            }
            Self::UnknownStackLimit { .. }
            | Self::ZeroStackLimit { .. }
            | Self::CountNotPositive { .. } => None,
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

    #[test]
    fn every_refusal_has_its_own_name() {
        let all = [
            Refusal::UnsupportedArity { got: 0 },
            Refusal::NotAToken { found: "state" },
            Refusal::NotARequester { found: "token" },
            Refusal::NotAState { found: "requester" },
            Refusal::UnknownStackLimit { item: "minecraft:stone".to_owned() },
            Refusal::ZeroStackLimit { item: "minecraft:stone".to_owned() },
            Refusal::CountNotPositive { item: "minecraft:stone".to_owned() },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("recipe_utils.refusal."));
        }
        assert_eq!(
            Refusal::NotAState { found: "requester" }.to_string(),
            "recipe_utils.refusal.state"
        );
    }

    #[test]
    fn the_four_factory_refusals_quote_java_and_the_rest_do_not_invent_one() {
        let with_message = [
            Refusal::UnsupportedArity { got: 4 },
            Refusal::NotAToken { found: "requester" },
            Refusal::NotARequester { found: "state" },
            Refusal::NotAState { found: "token" },
        ];
        for refusal in &with_message {
            let message = refusal.java_message().expect("Java throws for this case");
            assert!(message.starts_with("Unsupported context - "), "{message}");
        }
        assert_eq!(
            Refusal::UnsupportedArity { got: 1 }.java_message(),
            Some("Unsupported context - Too many parameters.")
        );
        assert!(Refusal::ZeroStackLimit { item: String::new() }.java_message().is_none());
    }
}
