//! The two views of one recipe, and the arithmetic between them.
//!
//! Java reference: `api/crafting/RecipeStorage.java` (909 lines, the colony's own
//! record of a recipe it has learned) and `api/crafting/GenericRecipe.java` (642
//! lines, the read-only view JEI and the teaching screens use).
//!
//! # Why there are two
//!
//! `IRecipeStorage` is what a colony **stored**: one chosen ingredient set, a
//! token, a grid size, the outputs it produces (`IRecipeStorage.java:25-209`). A
//! `GenericRecipe` is what a **candidate** looks like before anyone chose it —
//! `screen` lists alternative ingredients per slot, and it is what the validity
//! checks and the JEI page read (`IGenericRecipe.java:17-23`, *"not for actual
//! crafting"*). [`GenericRecipe::from_storage`] is the one conversion, and it is
//! also where the alternatives are lost: a storage has already made its choice.
//!
//! # The three lists a `RecipeStorage` keeps, and why they are three
//!
//! `processInputsAndTools` (`RecipeStorage.java:348-413`) sorts the inputs it is
//! given into three buckets, and each rule is one bucket:
//!
//! | Bucket | Rule | Line |
//! | --- | --- | --- |
//! | dropped | empty storages, and the Structurize build tool | `:356-371` |
//! | tools | an input that *is* one of the secondary outputs | `:381-390` |
//! | secondary outputs | what the recipe leaves behind, minus the build tool | `:356-363` |
//!
//! **The build tool is the one id from another mod.** `structurize:sceptergold`
//! (`ModItems.buildTool`, and `src/generation/recipes.rs:168` already names it for
//! this pack) is in every hut recipe and no colony crafter carries it, so Java
//! filters it out of the inputs (`:369`), out of the secondary outputs (`:358`)
//! and out of the generic inputs (`GenericRecipe.java:553-555`).
//!
//! # What is not here
//!
//! No token (`IToken` belongs to the request system, `MANQUANT.md` §5), no
//! fulfilling (that writes into item handlers, `crate::inventory`'s job), no loot
//! table roll (`:797-805`, `MANQUANT.md` §6), and no crafting-remaining-item
//! derivation (`:374-379`, §4). What is here is the arithmetic every caller needs
//! before any of those: which inputs remain, what one craft costs, and whether an
//! output is the classic one or one of several.

use crate::crafting::{CrafterRecipe, ItemId, StorageType};
use crate::jobs::ToolKind;
use crate::network::common::{self, ItemStack};
use crate::recipe_utils::{ResearchTree, Restriction};
use mod_api::{Compound, Identifier, Tag};

use super::grid::Requirement;
use super::storage::{Immutable, ItemStorage};
use super::Refusal;

/// The Structurize build tool (`ModItems.buildTool`), already named by this pack
/// in `src/generation/recipes.rs:168`.
pub use crate::generation::recipes::BUILD_TOOL;

/// A recipe a colony has learned, with its inputs already cleaned up.
#[derive(Clone, Debug)]
pub struct RecipeStorage {
    /// Where it came from — a recipe id, a player's name, an improvement
    /// (`RecipeStorage.java:47-50`).
    source: Option<Identifier>,
    /// The inputs as the caller gave them, empty lines included (`:55-56`). Java
    /// returns a copy of this list (`:415-419`) and nothing else reads it.
    input: Vec<ItemStorage>,
    /// The inputs that survive: no empties, no build tool, duplicates merged,
    /// tools moved out (`:348-413`).
    cleaned_input: Vec<Immutable>,
    /// What comes out, `None` for Java's `ItemStack.EMPTY` — which the class
    /// comment says means a loot-only recipe (`IGenericRecipe.java:47-53`).
    primary_output: Option<ItemStorage>,
    /// The other possible results, one of which is produced instead (`:67-72`).
    alternate_outputs: Vec<ItemStorage>,
    /// What comes out **with** the result: containers, byproducts (`:73-77`).
    secondary_outputs: Vec<ItemStorage>,
    /// Inputs that are not consumed, only damaged (`:79-83`).
    tools: Vec<ItemStorage>,
    /// 1 to 3 (`:90-93`, `IGenericRecipe.java:27-36`).
    grid_size: u8,
    /// The block the worker must stand at, `None` for air (`:85-88`).
    intermediate: Option<Identifier>,
    /// A tool needed on top of the recipe's own (`:105-108`).
    required_tool: ToolKind,
    /// The table optional outputs roll from (`:100-103`).
    loot_table: Option<Identifier>,
}

impl RecipeStorage {
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// `RecipeStorage.builder(recipe)` (`:311-319`): a builder seeded from an
    /// existing storage, which is how `getClassicForMultiOutput` works (`:825-833`).
    pub fn rebuild(&self) -> Builder {
        Builder::from_storage(self)
    }

    pub fn source(&self) -> Option<&Identifier> {
        self.source.as_ref()
    }

    pub fn input(&self) -> &[ItemStorage] {
        &self.input
    }

    pub fn cleaned_input(&self) -> &[Immutable] {
        &self.cleaned_input
    }

    pub fn primary_output(&self) -> Option<&ItemStorage> {
        self.primary_output.as_ref()
    }

    pub fn alternate_outputs(&self) -> &[ItemStorage] {
        &self.alternate_outputs
    }

    pub fn secondary_outputs(&self) -> &[ItemStorage] {
        &self.secondary_outputs
    }

    pub fn tools(&self) -> &[ItemStorage] {
        &self.tools
    }

    /// `getCraftingToolsAndSecondaryOutputs` (`:873-881`): tools first, then the
    /// secondary outputs — that order is what `GenericRecipe` shows (`:303`).
    pub fn kept_outputs(&self) -> Vec<&ItemStorage> {
        self.tools
            .iter()
            .chain(self.secondary_outputs.iter())
            .collect()
    }

    pub fn grid_size(&self) -> u8 {
        self.grid_size
    }

    pub fn intermediate(&self) -> Option<&Identifier> {
        self.intermediate.as_ref()
    }

    pub fn required_tool(&self) -> ToolKind {
        self.required_tool
    }

    pub fn loot_table(&self) -> Option<&Identifier> {
        self.loot_table.as_ref()
    }

    /// `RecipeStorageFactory.serialize` (`RecipeStorageFactory.java:100-149`):
    /// the recipe as one compound, written in Java's order.
    ///
    /// The token is a **parameter**, not a field: Java's storage carries its
    /// token (`:117` writes `TAG_TOKEN`, `"Token"` —
    /// `NbtTagConstants.java:236`), but this port's storage has none, token
    /// encoding belongs to the request system, and the caller hands in the
    /// already-serialized `Tag`. No field is added for it.
    ///
    /// One divergence, stated: the `tool` key. Java writes the registry name
    /// (`minecolonies:pickaxe`, `:147`), while [`ToolKind::name`] is the bare
    /// path (`pickaxe`), so the namespace is prefixed here.
    pub fn to_compound(&self, token: Tag) -> Compound {
        let mut compound = Compound::new();
        // `:104-109` — the raw input list, empty lines included.
        compound.insert(
            "input".into(),
            Tag::List(
                self.input
                    .iter()
                    .map(|input| Tag::Compound(super::factory::to_compound(input)))
                    .collect(),
            ),
        );
        // `:110` — the primary output saves **onto this compound**, with no
        // key of its own: its stack entries land flat beside the keys above.
        // `None` is Java's `ItemStack.EMPTY`, which saves nothing.
        if let Some(primary) = self.primary_output() {
            if let Tag::Compound(stack) = common::stack(&as_stack(primary)) {
                for (key, value) in stack {
                    compound.insert(key, value);
                }
            }
        }
        // `:112-115` — only when there is an intermediate. Java writes its
        // default block state (`{Name: "…"}`); this port keeps no properties
        // on an `Identifier`, so the name is all there is to write.
        if let Some(intermediate) = self.intermediate() {
            compound.insert(
                "block".into(),
                Tag::Compound(Compound::from([(
                    "Name".into(),
                    common::text(&intermediate.to_string()),
                )])),
            );
        }
        // `:116`.
        compound.insert("grid".into(), common::int(i32::from(self.grid_size())));
        // `:117` — the caller's token, under Java's `TAG_TOKEN`.
        compound.insert("Token".into(), token);
        // `:120-121` — only when there is a source.
        if let Some(source) = self.source() {
            compound.insert("source".into(), common::text(&source.to_string()));
        }
        // `:122` — always.
        compound.insert("type".into(), common::text(self.storage_type().id()));
        // `:124-131`.
        compound.insert(
            "alternate-output".into(),
            Tag::List(
                self.alternate_outputs
                    .iter()
                    .map(|output| Tag::Compound(super::factory::to_compound(output)))
                    .collect(),
            ),
        );
        // `:133-140` — tools first, then the secondary outputs
        // (`getCraftingToolsAndSecondaryOutputs`, `kept_outputs` above).
        compound.insert(
            "secondary-output".into(),
            Tag::List(
                self.kept_outputs()
                    .iter()
                    .map(|output| common::stack(&as_stack(output)))
                    .collect(),
            ),
        );
        // `:142-145` — only when there is a loot table.
        if let Some(loot_table) = self.loot_table() {
            compound.insert("loot-table".into(), common::text(&loot_table.to_string()));
        }
        // `:147` — always, namespace prefixed (see the doc above).
        compound.insert(
            "tool".into(),
            common::text(&format!("minecolonies:{}", self.required_tool().name())),
        );
        compound
    }

    /// `RecipeStorageFactory.deserialize` (`RecipeStorageFactory.java:154-215`):
    /// the eleven elements, read in Java's order, refused by name.
    ///
    /// The token comes back beside the recipe (see [`Self::to_compound`]): the
    /// `Token` tag as written (`:177`), never interpreted. Absent, it is an
    /// empty compound — `getCompound`'s empty, whose token Java reads as null.
    ///
    /// The input list has the two forms `:161` states: a compound carrying
    /// `Type`/`NType` is the factory controller's — `{NType, Data:{…}}`
    /// (`StandardFactoryController.java:267-268`, `:291-305`) — read through
    /// [`super::factory::from_compound`] on its `Data`; anything else is a
    /// bare stack (`ItemStack.of`, `:167-169`), read through
    /// [`common::stack_in`] then [`ItemStorage::new`]. **One divergence,
    /// stated:** this port's [`Self::to_compound`] writes the factory form
    /// flat (`stack`/`size`, no `NType` wrapper — the factory module owns no
    /// controller), so a flat `stack` key is read as the factory form too;
    /// without it this port's own compounds would not round-trip. Alternate
    /// outputs are read the same two ways, for the same reason: Java writes
    /// them bare (`:124-131`), this port's `to_compound` writes them through
    /// the factory.
    ///
    /// The rest, key by key: the primary output sits flat on this compound
    /// (`:172`) — no `item` key is `ItemStack.EMPTY`, hence `None`; `block`
    /// absent (or air) is `None` (`:174`); a `grid` outside 1..=3 is
    /// [`Refusal::GridSize`] (`:176`); `source`/`loot-table` absent are `None`
    /// (`:179`, `:201`); `type` absent is classic, present is read lowercased
    /// (`:181`) and checked against the type derived from the outputs
    /// (`StorageType::for_outputs`, `RecipeStorage.java:336-338`) — this port
    /// stores no type to set, so a present-and-contradictory one is
    /// [`Refusal::WrongType`] on `"type"`, never ignored; `tool` has its
    /// `minecolonies:` prefix stripped and is resolved by
    /// [`ToolKind::from_name`], unknown being refused by name (`:202`).
    /// Absent `input`/`alternate-output`/`secondary-output` lists read empty,
    /// as Java's `getList` does.
    pub fn from_compound(data: &Compound) -> Result<(RecipeStorage, Tag), Refusal> {
        // `:156-170`.
        let input = storage_list(data, "input")?;
        // `:172`.
        let primary_output = primary_output_of(data)?;
        // `:174`.
        let intermediate = block_of(data)?;
        // `:176`.
        let grid_size = grid_of(data)?;
        // `:177`.
        let token = data
            .get(&"Token".into())
            .cloned()
            .unwrap_or_else(|| Tag::Compound(Compound::new()));
        // `:179`.
        let source = identifier_of(data, "source")?;
        // `:181` — read now, checked against the alternates once they are in.
        let declared_type = declared_type_of(data)?;
        // `:183-190`.
        let alternate_outputs = storage_list(data, "alternate-output")?;
        // `:192-199` — the combined tools-and-secondaries list; `build`
        // re-derives the split, as `Builder.from_storage` relies on.
        let secondary_outputs = storage_list(data, "secondary-output")?;
        // `:201`.
        let loot_table = identifier_of(data, "loot-table")?;
        // `:202`.
        let required_tool = tool_of(data)?;
        if let Some(declared) = declared_type {
            if declared != StorageType::for_outputs(!alternate_outputs.is_empty()) {
                return Err(Refusal::WrongType { field: "type" });
            }
        }
        // `:204-215` — the port's builder has no token setter (returned
        // above) and no type setter (derived, checked above).
        let recipe = Self::builder()
            .with_source(source)
            .with_inputs(input)
            .with_primary_output(primary_output)
            .with_alternate_outputs(alternate_outputs)
            .with_secondary_outputs(secondary_outputs)
            .with_grid_size(grid_size)
            .with_intermediate(intermediate)
            .with_required_tool(required_tool)
            .with_loot_table(loot_table)
            .build()?;
        Ok((recipe, token))
    }

    /// What the recipe's item slot shows, in order.
    ///
    /// The two `AbstractRecipeType` subclasses answer this by overriding
    /// `getOutputDisplayStacks` and each one shows a different list:
    ///
    /// | Type | Shown | Line |
    /// | --- | --- | --- |
    /// | classic | the primary output, **unless** it is empty and there are secondary ones, then every secondary output | `ClassicRecipe.java:29-41` |
    /// | multi-output | the primary output when there is one, then every alternate output — never the secondary ones | `MultiOutputRecipe.java:28-40` |
    ///
    /// The `AbstractRecipeType` default it starts from is the primary output alone
    /// (`AbstractRecipeType.java:41-44`). **One divergence, stated:** Java's
    /// default list always holds exactly one stack, so a recipe with no result and
    /// no secondary output displays one *empty* stack; the port has no value for
    /// `ItemStack.EMPTY` here and shows nothing at all.
    pub fn display_outputs(&self) -> Vec<&ItemStorage> {
        let mut shown = Vec::new();
        if self.storage_type().shows_secondary() {
            if self.primary_output.is_some() || self.secondary_outputs.is_empty() {
                shown.extend(self.primary_output.iter());
            }
            shown.extend(self.secondary_outputs.iter());
        } else {
            shown.extend(self.primary_output.iter());
            shown.extend(self.alternate_outputs.iter());
        }
        shown
    }

    /// Which of the two display types this recipe is.
    ///
    /// Java picks it in the constructor and does not store a choice:
    /// `builder.alternateOutputs.isEmpty() ? CLASSIC_ID : MULTI_OUTPUT_ID`
    /// (`:336-338`). [`StorageType::for_outputs`] is that line, already ported
    /// with `src/crafting/kinds.rs`, so this is one call and not a second rule.
    pub fn storage_type(&self) -> StorageType {
        StorageType::for_outputs(!self.alternate_outputs.is_empty())
    }

    /// What this recipe asks of a grid.
    pub fn requirement(&self) -> Result<Requirement, Refusal> {
        Requirement::from_storage(&self.cleaned_input, self.grid_size)
    }

    /// The read-only view JEI and the teaching screen get
    /// (`GenericRecipe.java:294-309`), carrying the custom recipe's
    /// restrictions and sort level: `GenericRecipeUtils.create`
    /// (`:61-68`), the builder plus its two `with…` calls. The storage
    /// carries neither the custom recipe nor the research tree, so both
    /// are arguments — Java reads the tree from a global
    /// (`IGlobalResearchTree.getInstance()`), and no such global exists here.
    pub fn generic(&self, custom: &CrafterRecipe, tree: &dyn ResearchTree) -> GenericRecipe {
        crate::recipe_utils::create(custom, self, tree).recipe
    }

    /// Whether `output` is one of this recipe's results, primary included
    /// (`:836-852`).
    pub fn produces(&self, output: &ItemStorage) -> bool {
        self.primary_output
            .as_ref()
            .is_some_and(|primary| primary.same_item(output))
            || self
                .alternate_outputs
                .iter()
                .any(|alternate| alternate.same_item(output))
    }

    /// `getClassicForMultiOutput(ItemStack)` (`:825-833`): the same recipe,
    /// re-targeted at `output`, with the alternatives dropped.
    ///
    /// Java also passes `withRecipeType(CLASSIC_ID)` (`:831`); here the type is
    /// derived from the alternates being gone (`:336-338`), so there is nothing
    /// left to set.
    ///
    /// Java's rebuild goes through the constructor, which re-runs
    /// `processInputsAndTools`; this does too. That step cannot refuse here — the
    /// only thing `build` refuses is a grid size, and this one came from a storage
    /// that already passed it — so the `Err` arm is the same re-targeting done by
    /// copy rather than a panic in a library.
    pub fn classic_for_multi_output(&self, output: ItemStorage) -> RecipeStorage {
        let mut builder = self.rebuild();
        builder.primary_output = Some(output.clone());
        builder.alternate_outputs = Vec::new();
        match builder.build() {
            Ok(classic) => classic,
            Err(_) => {
                let mut classic = self.clone();
                classic.primary_output = Some(output);
                classic.alternate_outputs.clear();
                classic
            }
        }
    }

    /// `getClassicForMultiOutput(Predicate)` (`:835-852`): the primitive wins, and
    /// `None` when nothing matches — the Java returns `null` there.
    pub fn classic_for(
        &self,
        predicate: &dyn Fn(&ItemStorage) -> bool,
    ) -> Option<RecipeStorage> {
        if let Some(primary) = self.primary_output.as_ref() {
            if predicate(primary) {
                return Some(self.classic_for_multi_output(primary.clone()));
            }
        }
        self.alternate_outputs
            .iter()
            .find(|alternate| predicate(*alternate))
            .map(|alternate| self.classic_for_multi_output(alternate.clone()))
    }

    /// Whether one craft of `qty` recipes can be served with `available` of each
    /// input, counting what is already requested.
    ///
    /// The arithmetic is `canFulfillItemStorage` (`:497-526`) with the two rules
    /// that make it non-obvious:
    ///
    /// - **a kept item is not multiplied by `qty`** (`:501-511`): a container and a
    ///   tool come back, so two crafts need one, not two;
    /// - **everything else is** (`:505`, `:517`), and the pending requests are
    ///   added on top (`:525`).
    ///
    /// Java's third branch — "the input's crafting remainder is the input itself"
    /// (`:514-518`) — has no port: this engine's remaining-item hook is not
    /// exposed to the pure layer (`MANQUANT.md` §4), so every unkept input is
    /// multiplied. That is the conservative answer, and a caller with a
    /// self-returning container would be told one craft too many is impossible.
    pub fn can_fulfill(
        &self,
        qty: u32,
        pending: &[(ItemStorage, u32)],
        available: &dyn Fn(&ItemStorage) -> u32,
    ) -> bool {
        for storage in &self.cleaned_input {
            if storage.is_empty() {
                continue;
            }
            let need = if self.keeps(storage.storage()) {
                u64::from(storage.amount())
            } else {
                u64::from(storage.amount()) * u64::from(qty)
            };
            let already = pending
                .iter()
                .find(|(asked, _)| asked.same_item(storage.storage()))
                .map_or(0, |(_, count)| u64::from(*count));
            if u64::from(available(storage.storage())) < need + already {
                return false;
            }
        }
        true
    }

    /// Whether this storage is one of the kept outputs, so one craft needs one.
    fn keeps(&self, storage: &ItemStorage) -> bool {
        self.kept_outputs()
            .into_iter()
            .any(|kept| kept.same_item(storage))
    }

    /// Java's `equals` (`:528-595`), named rather than `==`.
    ///
    /// It is **not** a value equality: it ignores `input` (the raw list), compares
    /// `cleaned_input` **positionally**, and treats a different amount as a
    /// different recipe (`:556-562`). The port keeps all three, because this is
    /// what `IRecipeManager.checkOrAddRecipe` uses to decide whether a recipe is
    /// already known. It is a method and not `PartialEq` so a caller cannot put it
    /// behind an `==` and be surprised that reordering two inputs changed nothing
    /// to the items and everything to the answer.
    pub fn same_recipe(&self, other: &RecipeStorage) -> bool {
        if self.grid_size != other.grid_size
            || self.cleaned_input.len() != other.cleaned_input.len()
            || self.alternate_outputs.len() != other.alternate_outputs.len()
            || self.secondary_outputs.len() != other.secondary_outputs.len()
            || self.required_tool != other.required_tool
            || self.tools.len() != other.tools.len()
            || self.source != other.source
            || self.loot_table != other.loot_table
            || self.storage_type() != other.storage_type()
            || !same_output(self.primary_output.as_ref(), other.primary_output.as_ref())
        {
            return false;
        }
        for (left, right) in self.cleaned_input.iter().zip(&other.cleaned_input) {
            if !left.storage().same_item(right.storage())
                || !left.storage().match_definition_equals(right.storage())
                || left.amount() != right.amount()
            {
                return false;
            }
        }
        same_list(&self.alternate_outputs, &other.alternate_outputs)
            && same_list(&self.secondary_outputs, &other.secondary_outputs)
            && same_list(&self.tools, &other.tools)
            && self.intermediate == other.intermediate
    }
}

/// Java compares every output list the same way: same item, same amount, in
/// order (`:564-592`).
fn same_list(left: &[ItemStorage], right: &[ItemStorage]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(left, right)| left.same_item(right) && left.amount() == right.amount())
}

/// A storage as the network stack its Java `ItemStack` twin saves as: the
/// item's name, the amount as the count. Past `i32::MAX` the count saturates
/// where Java's `int` count cannot hold the amount either.
fn as_stack(storage: &ItemStorage) -> ItemStack {
    ItemStack {
        item: storage.item().name().clone(),
        count: i32::try_from(storage.amount()).unwrap_or(i32::MAX),
        data: None,
    }
}

/// `getPrimaryOutput` compared with `ItemStackUtils.isEmpty` on both sides
/// (`:551`): two empty outputs are the same, an empty and a full one are not.
fn same_output(left: Option<&ItemStorage>, right: Option<&ItemStorage>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => left.same_item(right),
        _ => false,
    }
}

/// A compound reader's refusal under this module's names, keeping the field
/// it named (`item`, `count`, `size`, …).
fn named(found: common::Refusal) -> Refusal {
    match found {
        common::Refusal::Missing { key } => Refusal::MissingField { field: key },
        common::Refusal::Kind { key } | common::Refusal::Name { key } => {
            Refusal::WrongType { field: key }
        }
        common::Refusal::Size { key, .. } | common::Refusal::Number { key, .. } => {
            Refusal::WrongType { field: key }
        }
    }
}

/// The factory reader's refusal under this module's names. The context
/// variants never come out of `from_compound`; they fall back to the list
/// field being read.
fn named_factory(found: super::factory::Refusal, field: &'static str) -> Refusal {
    match found {
        super::factory::Refusal::Compound(inner) => named(inner),
        super::factory::Refusal::MissingStack => Refusal::MissingField { field: "stack" },
        super::factory::Refusal::NegativeSize { found } => {
            Refusal::AmountOutOfRange { field: "size", found }
        }
        super::factory::Refusal::TooFewParameters { .. }
        | super::factory::Refusal::WrongParameter { .. } => Refusal::WrongType { field },
    }
}

/// One entry of a stack list (`input`, `alternate-output`, `secondary-output`):
/// the factory form when the compound carries `Type`/`NType`, a flat `stack`
/// (this port's `to_compound`), or a `Data` wrapper (Java's controller);
/// otherwise a bare stack, whose absent `item` is Java's `ItemStack.EMPTY`.
fn storage_of(tag: &Tag, field: &'static str) -> Result<ItemStorage, Refusal> {
    let compound = match tag {
        Tag::Compound(compound) => compound,
        _ => return Err(Refusal::WrongType { field }),
    };
    let is_factory = compound.get(&"Type".into()).is_some()
        || compound.get(&"NType".into()).is_some()
        || compound.get(&"stack".into()).is_some()
        || matches!(compound.get(&"Data".into()), Some(Tag::Compound(_)));
    if is_factory {
        let inner = match compound.get(&"Data".into()) {
            Some(Tag::Compound(inner)) => inner,
            _ => compound,
        };
        return super::factory::from_compound(inner).map_err(|e| named_factory(e, field));
    }
    if compound.get(&"item".into()).is_none() {
        return Ok(ItemStorage::empty());
    }
    let stack = common::stack_in(tag).map_err(named)?;
    let amount = u32::try_from(stack.count).map_err(|_| Refusal::AmountOutOfRange {
        field: "count",
        found: i64::from(stack.count),
    })?;
    Ok(ItemStorage::new(ItemId::of(stack.item), amount))
}

/// A list of stacks under `field`; absent reads empty, as `getList` does.
fn storage_list(data: &Compound, field: &'static str) -> Result<Vec<ItemStorage>, Refusal> {
    match data.get(&field.into()) {
        None => Ok(Vec::new()),
        Some(Tag::List(entries)) => entries.iter().map(|e| storage_of(e, field)).collect(),
        Some(_) => Err(Refusal::WrongType { field }),
    }
}

/// The primary output, flat on the compound (`:172`): no `item` key is the
/// empty stack, hence `None`; a present-but-unreadable one is refused by name.
fn primary_output_of(data: &Compound) -> Result<Option<ItemStorage>, Refusal> {
    if data.get(&"item".into()).is_none() {
        return Ok(None);
    }
    let stack = common::stack_in(&Tag::Compound(data.clone())).map_err(named)?;
    let amount = u32::try_from(stack.count).map_err(|_| Refusal::AmountOutOfRange {
        field: "count",
        found: i64::from(stack.count),
    })?;
    Ok(Some(ItemStorage::new(ItemId::of(stack.item), amount)))
}

/// The `block` compound's `Name` (`:174`); absent, or air, is `None`.
fn block_of(data: &Compound) -> Result<Option<Identifier>, Refusal> {
    let Some(tag) = data.get(&"block".into()) else {
        return Ok(None);
    };
    if !matches!(tag, Tag::Compound(_)) {
        return Err(Refusal::WrongType { field: "block" });
    }
    let name = common::text_in(tag, "Name").map_err(named)?;
    let id = Identifier::parse(&name).map_err(|_| Refusal::WrongType { field: "block" })?;
    if id.to_string() == "minecraft:air" {
        Ok(None)
    } else {
        Ok(Some(id))
    }
}

/// The `grid` int (`:176`): absent is Java's `getInt` zero, hence refused as
/// a grid size like any other outside 1..=3.
fn grid_of(data: &Compound) -> Result<u8, Refusal> {
    let found = match data.get(&"grid".into()) {
        None => 0,
        Some(_) => i64::from(common::int_of(data, "grid").map_err(named)?),
    };
    if (1..=3).contains(&found) {
        // Checked just above: the value fits a `u8` by construction.
        return Ok(u8::try_from(found).expect("1..=3 fits a u8"));
    }
    match u8::try_from(found) {
        Ok(found) => Err(Refusal::GridSize { found }),
        Err(_) => Err(Refusal::AmountOutOfRange { field: "grid", found }),
    }
}

/// An optional identifier string (`source` `:179`, `loot-table` `:201`).
fn identifier_of(data: &Compound, field: &'static str) -> Result<Option<Identifier>, Refusal> {
    if data.get(&field.into()).is_none() {
        return Ok(None);
    }
    let text = common::text_of(data, field).map_err(named)?;
    Identifier::parse(&text)
        .map(Some)
        .map_err(|_| Refusal::WrongType { field })
}

/// The `type` string (`:181`), lowercased as Java lowercases it; only the two
/// registry ids (`ModRecipeTypes.java:11-12`) are admitted.
fn declared_type_of(data: &Compound) -> Result<Option<StorageType>, Refusal> {
    if data.get(&"type".into()).is_none() {
        return Ok(None);
    }
    let text = common::text_of(data, "type").map_err(named)?.to_lowercase();
    match text.as_str() {
        "minecolonies:classic" => Ok(Some(StorageType::Classic)),
        "minecolonies:multi_output" => Ok(Some(StorageType::MultiOutput)),
        _ => Err(Refusal::WrongType { field: "type" }),
    }
}

/// The `tool` string (`:202`): `minecolonies:pickaxe` in the file,
/// `pickaxe` for [`ToolKind::from_name`]; absent or unknown is refused.
fn tool_of(data: &Compound) -> Result<ToolKind, Refusal> {
    if data.get(&"tool".into()).is_none() {
        return Err(Refusal::MissingField { field: "tool" });
    }
    let text = common::text_of(data, "tool").map_err(named)?;
    let path = text.strip_prefix("minecolonies:").unwrap_or(&text);
    ToolKind::from_name(path).ok_or(Refusal::WrongType { field: "tool" })
}

/// `RecipeStorage.Builder` (`:132-300`), same field names, same defaults.
#[derive(Clone, Debug)]
pub struct Builder {
    source: Option<Identifier>,
    input: Vec<ItemStorage>,
    primary_output: Option<ItemStorage>,
    alternate_outputs: Vec<ItemStorage>,
    secondary_outputs: Vec<ItemStorage>,
    grid_size: u8,
    intermediate: Option<Identifier>,
    required_tool: ToolKind,
    loot_table: Option<Identifier>,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            source: None,
            input: Vec::new(),
            primary_output: None,
            alternate_outputs: Vec::new(),
            secondary_outputs: Vec::new(),
            // `:141` — a builder starts at 1, the custom-recipe size.
            grid_size: 1,
            intermediate: None,
            // `:144` — `ModEquipmentTypes.none`.
            required_tool: ToolKind::None,
            loot_table: None,
        }
    }
}

impl Builder {
    /// `Builder(IRecipeStorage)` (`:157-170`).
    ///
    /// One detail is not an accident: the seed puts
    /// `getCraftingToolsAndSecondaryOutputs()` into `secondaryOutputs` (`:164`),
    /// **not** the two lists separately, so rebuilding a recipe re-runs the
    /// tool/secondary split from its combined answer. A copy therefore cannot
    /// lose a tool.
    pub fn from_storage(other: &RecipeStorage) -> Self {
        Self {
            source: other.source.clone(),
            input: other.input.clone(),
            primary_output: other.primary_output.clone(),
            alternate_outputs: other.alternate_outputs.clone(),
            secondary_outputs: other.kept_outputs().into_iter().cloned().collect(),
            grid_size: other.grid_size,
            intermediate: other.intermediate.clone(),
            required_tool: other.required_tool,
            loot_table: other.loot_table.clone(),
        }
    }

    pub fn with_source(mut self, source: Option<Identifier>) -> Self {
        self.source = source;
        self
    }

    pub fn with_inputs(mut self, inputs: Vec<ItemStorage>) -> Self {
        self.input = inputs;
        self
    }

    pub fn with_primary_output(mut self, output: Option<ItemStorage>) -> Self {
        self.primary_output = output;
        self
    }

    pub fn with_alternate_outputs(mut self, outputs: Vec<ItemStorage>) -> Self {
        self.alternate_outputs = outputs;
        self
    }

    pub fn with_secondary_outputs(mut self, outputs: Vec<ItemStorage>) -> Self {
        self.secondary_outputs = outputs;
        self
    }

    pub fn with_grid_size(mut self, grid_size: u8) -> Self {
        self.grid_size = grid_size;
        self
    }

    pub fn with_intermediate(mut self, intermediate: Option<Identifier>) -> Self {
        self.intermediate = intermediate;
        self
    }

    pub fn with_required_tool(mut self, tool: ToolKind) -> Self {
        self.required_tool = tool;
        self
    }

    pub fn with_loot_table(mut self, loot_table: Option<Identifier>) -> Self {
        self.loot_table = loot_table;
        self
    }

    /// `build()` (`:296-299`) and the constructor it calls (`:324-342`).
    ///
    /// Java validates nothing here; this refuses a grid size the matching code
    /// could not use ([`Refusal::GridSize`]) instead of carrying it to the first
    /// grid that asks.
    pub fn build(self) -> Result<RecipeStorage, Refusal> {
        if !(1..=3).contains(&self.grid_size) {
            return Err(Refusal::GridSize {
                found: self.grid_size,
            });
        }
        let (cleaned_input, tools, secondary_outputs) =
            process_inputs_and_tools(&self.input, &self.secondary_outputs);
        Ok(RecipeStorage {
            source: self.source,
            input: self.input,
            cleaned_input,
            primary_output: self.primary_output,
            alternate_outputs: self.alternate_outputs,
            secondary_outputs,
            tools,
            grid_size: self.grid_size,
            intermediate: self.intermediate,
            required_tool: self.required_tool,
            loot_table: self.loot_table,
        })
    }
}

/// `processInputsAndTools` (`:348-413`), in the order the source walks it.
///
/// Returned as `(cleaned input, tools, secondary outputs)`.
fn process_inputs_and_tools(
    input: &[ItemStorage],
    secondary: &[ItemStorage],
) -> (Vec<Immutable>, Vec<ItemStorage>, Vec<ItemStorage>) {
    // `:356-363` — the build tool and the empty lines never leave the recipe.
    let mut secondary: Vec<ItemStorage> = secondary
        .iter()
        .filter(|output| !output.is_empty() && output.item().name().as_str() != BUILD_TOOL)
        .cloned()
        .collect();

    let mut tools: Vec<ItemStorage> = Vec::new();
    let mut items: Vec<ItemStorage> = Vec::new();
    for input in input {
        // `:369-371`.
        if input.is_empty() || input.item().name().as_str() == BUILD_TOOL {
            continue;
        }
        let mut storage = input.clone();

        // `:381-390` — an input that is also one of the secondary outputs is not
        // consumed, it is used: it moves to `tools` and the input stops comparing
        // its damage, because the worker hands the same damaged tool back.
        if let Some(index) = secondary
            .iter()
            .position(|output| input.item().same_item(output.item(), false))
        {
            storage = ItemStorage::with_flags(
                storage.item().clone(),
                storage.amount(),
                true,
                storage.ignore_nbt(),
            );
            tools.push(secondary.remove(index));
        }

        // `:392-406` — a duplicate is merged into the earlier entry, the merged
        // entry moves to the end (`remove` then `add`), and the two comparison
        // rules become the union of both sides'.
        if let Some(index) = items
            .iter()
            .position(|known| known.same_item(&storage))
        {
            let previous = items.remove(index);
            storage = ItemStorage::with_flags(
                previous.item().clone(),
                previous.amount() + storage.amount(),
                previous.ignore_damage() || storage.ignore_damage(),
                previous.ignore_nbt() || storage.ignore_nbt(),
            );
        }
        items.push(storage);
    }

    (
        items.iter().map(ItemStorage::to_immutable).collect(),
        tools,
        secondary,
    )
}

/// The read-only view of one recipe (`GenericRecipe.java:38-642`).
///
/// **Nothing here chooses.** `inputs` is a list of slots, each a list of
/// alternatives, and `main_outputs` is every possible result — exactly what a
/// recipe can produce before a player picks one.
#[derive(Clone, Debug)]
pub struct GenericRecipe {
    /// `None` for a dynamic or taught recipe (`IGenericRecipe.java:38-45`).
    pub recipe_id: Option<Identifier>,
    /// Every possible result; empty for a loot-only recipe
    /// (`IGenericRecipe.java:47-63`, `:400-404`).
    pub main_outputs: Vec<ItemStorage>,
    /// What comes out with the result (`IGenericRecipe.java:65-74`).
    pub additional_outputs: Vec<ItemStorage>,
    /// One list of alternatives per slot (`IGenericRecipe.java:76-84`).
    pub inputs: Vec<Vec<ItemStorage>>,
    pub grid_size: u8,
    pub intermediate: Option<Identifier>,
    pub loot_table: Option<Identifier>,
    pub required_tool: ToolKind,
    /// Java's sort hint, `-1` when nothing set it (`GenericRecipe.java:53`).
    pub level_sort: i32,
    /// The lines printed under the card (`GenericRecipe.java:52`, `:422-426`):
    /// empty until a custom recipe's restrictions are attached, which is
    /// what `recipe_utils::create` does (`GenericRecipeUtils.java:61-68`).
    pub restrictions: Vec<Restriction>,
}

impl GenericRecipe {
    /// `GenericRecipe.builder(IRecipeStorage)` (`:294-309`).
    ///
    /// Each cleaned input becomes a **one-element** slot list (`:296-298`): the
    /// storage has already chosen, so there is no alternative left to show.
    pub fn from_storage(storage: &RecipeStorage) -> Self {
        let main_outputs: Vec<ItemStorage> = storage
            .primary_output
            .iter()
            .cloned()
            .chain(storage.alternate_outputs.iter().cloned())
            .collect();
        Self {
            recipe_id: storage.source.clone(),
            main_outputs,
            additional_outputs: storage.kept_outputs().into_iter().cloned().collect(),
            inputs: storage
                .cleaned_input
                .iter()
                .map(|input| vec![input.storage().clone()])
                .collect(),
            grid_size: storage.grid_size,
            intermediate: storage.intermediate.clone(),
            loot_table: storage.loot_table.clone(),
            required_tool: storage.required_tool,
            level_sort: -1,
            // `:52` — the supplier's default is the empty list; only
            // `withRestrictions` (`:226`, `:239`) replaces it.
            restrictions: Vec::new(),
        }
    }

    /// `getPrimaryOutput` (`:395-398`): the first of the possible results, and
    /// `None` — Java's `ItemStack.EMPTY` — for a loot-only recipe.
    pub fn primary_output(&self) -> Option<&ItemStorage> {
        self.main_outputs.first()
    }

    /// What the recipe asks of a grid, alternatives included.
    pub fn requirement(&self) -> Result<Requirement, Refusal> {
        Requirement::from_items(&self.inputs, self.grid_size)
    }

    /// `matchesOutput` (`:433-437`): the predicate's own answer about the primary
    /// result, and nothing else — the tri-state is the predicate's, not a
    /// convenience here.
    pub fn matches_output(
        &self,
        predicate: &dyn Fn(&ItemStorage) -> Option<bool>,
    ) -> Option<bool> {
        self.primary_output().and_then(predicate)
    }

    /// `matchesInput` (`:439-462`): **one explicit failure is enough**, and a pass
    /// only counts if nothing failed.
    ///
    /// Java's loop returns the failure the moment it sees one (`:451-454`) and
    /// otherwise remembers a pass (`:456-457`); so a recipe whose first slot passes
    /// and second slot the predicate cannot judge answers `true`, and one whose
    /// second slot fails answers `false` even though the first passed. That is the
    /// rule ([`IGenericRecipe.java:95-105`] says so in words: *"Explicitly failing
    /// the predicate is considered more important"*), not an artefact.
    pub fn matches_input(&self, predicate: &dyn Fn(&ItemStorage) -> Option<bool>) -> Option<bool> {
        let mut answer = None;
        for slot in &self.inputs {
            for stack in slot {
                match predicate(stack) {
                    Some(false) => return Some(false),
                    Some(true) => answer = Some(true),
                    None => {}
                }
            }
        }
        answer
    }

    /// The grid size `GenericRecipe.of` gives a vanilla recipe
    /// (`:351-358`).
    ///
    /// Smelting is forced to one cell **and** a furnace intermediate (`:353`);
    /// every other recipe asks `canCraftInDimensions(2, 2)` and takes 2 or 3
    /// (`:357`). The custom recipe is the exception that is not here: it always
    /// reports 1 whatever its inputs (`IGenericRecipe.java:30-34`).
    pub fn grid_size_for(fits_2x2: bool, smelting: bool) -> u8 {
        if smelting {
            1
        } else if fits_2x2 {
            2
        } else {
            3
        }
    }

    /// `compactInputs` (`:544-572`): slots with the same set of items become one
    /// slot, and their counts add up.
    ///
    /// The key is the **set of item names** (`:586-589`, `:597-604`), so two slots
    /// holding the same two alternatives in a different order are one group, and
    /// two potions of different NBT are one group too, as they are in Java. Java
    /// then pairs the stacks **by position** (`:624-631`), which is only correct
    /// while the order happens to agree; this port adds the count to the entry
    /// that names the same item instead, and `MANQUANT.md` §7 records the
    /// difference. The order is by count, then by number of alternatives
    /// (`:568-571`, `:612-621`); Java's last tiebreak is a `hashCode`, which is
    /// per-JVM, so the item ids take its place and the order is reproducible.
    pub fn compact(inputs: &[Vec<ItemStorage>]) -> Vec<Vec<ItemStorage>> {
        let mut groups: Vec<(Vec<String>, Vec<ItemStorage>)> = Vec::new();
        for slot in inputs {
            let mut kept: Vec<ItemStorage> = slot
                .iter()
                .filter(|stack| {
                    !stack.is_empty() && stack.item().name().as_str() != BUILD_TOOL
                })
                .cloned()
                .collect();
            if kept.is_empty() {
                continue;
            }
            let mut key: Vec<String> = kept
                .iter()
                .map(|stack| stack.item().name().to_string())
                .collect();
            key.sort();
            key.dedup();
            match groups.iter().position(|(known, _)| *known == key) {
                Some(index) => {
                    let existing = &mut groups[index].1;
                    for stack in kept.drain(..) {
                        merge_into(existing, stack);
                    }
                }
                None => groups.push((key, kept)),
            }
        }
        groups.sort_by(|(_, left), (_, right)| {
            let left_count = left.first().map_or(0, ItemStorage::amount);
            let right_count = right.first().map_or(0, ItemStorage::amount);
            right_count
                .cmp(&left_count)
                .then(right.len().cmp(&left.len()))
                .then_with(|| {
                    let left = left.first().map(|stack| stack.item().to_string());
                    let right = right.first().map(|stack| stack.item().to_string());
                    left.cmp(&right)
                })
        });
        groups.into_iter().map(|(_, slot)| slot).collect()
    }
}

/// Add `stack`'s count to the entry of `slot` that names the same item, or append
/// it: the intent of `IngredientStacks.merge` (`:624-631`) without its positional
/// assumption.
fn merge_into(slot: &mut Vec<ItemStorage>, stack: ItemStorage) {
    match slot.iter_mut().find(|known| known.same_item(&stack)) {
        Some(known) => known.set_amount(known.amount() + stack.amount()),
        None => slot.push(stack),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crafting::ItemId;
    use crate::inventory::ItemName;

    fn item(name: &str) -> ItemId {
        ItemId::of(ItemName::new(name).expect("a valid name"))
    }

    fn stack(name: &str, count: u32) -> ItemStorage {
        ItemStorage::new(item(name), count)
    }

    fn one(name: &str) -> ItemStorage {
        stack(name, 1)
    }

    fn id(text: &str) -> Identifier {
        Identifier::parse(text).expect("a valid identifier")
    }

    fn planks() -> ItemStorage {
        one("minecraft:oak_planks")
    }

    fn stick() -> ItemStorage {
        one("minecraft:stick")
    }

    fn wooden_pickaxe() -> RecipeStorage {
        RecipeStorage::builder()
            .with_inputs(vec![planks(), stick()])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_grid_size(2)
            .build()
            .expect("a valid recipe")
    }

    /// A tree that knows nothing: every research id stays unresolved.
    struct NoResearch;

    impl ResearchTree for NoResearch {
        fn by_id(&self, _id: &Identifier) -> Option<String> {
            None
        }

        fn by_effect(&self, _id: &Identifier) -> Vec<String> {
            Vec::new()
        }
    }

    fn custom(min_level: i32, max_level: i32) -> CrafterRecipe {
        CrafterRecipe {
            id: None,
            crafter: "baker".to_owned(),
            inputs: Vec::new(),
            result: Some(item("minecraft:bread")),
            count: 1,
            loot_table: None,
            tool: ToolKind::None,
            additional_output: Vec::new(),
            alternate_output: Vec::new(),
            intermediate: id("minecraft:air"),
            research_ids: Vec::new(),
            excluded_research_ids: Vec::new(),
            min_level,
            max_level,
            must_exist: false,
            show_tooltip: true,
        }
    }

    #[test]
    fn a_builder_starts_where_the_source_says() {
        // `RecipeStorage.java:136-144`.
        let recipe = RecipeStorage::builder().build().expect("an empty recipe is valid");
        assert_eq!(recipe.grid_size(), 1);
        assert_eq!(recipe.required_tool(), ToolKind::None);
        assert!(recipe.primary_output().is_none());
        assert!(recipe.cleaned_input().is_empty());
        assert_eq!(recipe.storage_type(), StorageType::Classic);
        assert!(recipe.intermediate().is_none());
    }

    #[test]
    fn a_grid_size_the_matcher_cannot_use_is_refused_at_build() {
        assert_eq!(
            RecipeStorage::builder().with_grid_size(4).build().err(),
            Some(Refusal::GridSize { found: 4 })
        );
        assert_eq!(
            RecipeStorage::builder().with_grid_size(0).build().err(),
            Some(Refusal::GridSize { found: 0 })
        );
    }

    #[test]
    fn duplicate_inputs_merge_and_the_merged_entry_moves_to_the_end() {
        // `:392-406`: remove, add the amounts, push at the end.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![
                stack("minecraft:oak_planks", 3),
                stick(),
                stack("minecraft:oak_planks", 4),
            ])
            .build()
            .expect("a valid recipe");
        let cleaned = recipe.cleaned_input();
        assert_eq!(cleaned.len(), 2);
        assert_eq!(cleaned[0].item().name().as_str(), "minecraft:stick");
        assert_eq!(cleaned[1].item().name().as_str(), "minecraft:oak_planks");
        assert_eq!(cleaned[1].amount(), 7);
    }

    #[test]
    fn a_merge_widens_the_comparison_to_the_union_of_both_sides() {
        // `:398-404` — ignore flags are ORed when two inputs merge.
        let blind = ItemStorage::with_flags(item("minecraft:potion"), 1, false, true);
        let exact = ItemStorage::with_flags(item("minecraft:potion"), 1, false, false);
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![blind, exact])
            .build()
            .expect("a valid recipe");
        assert_eq!(recipe.cleaned_input().len(), 1);
        assert!(recipe.cleaned_input()[0].storage().ignore_nbt());
        assert_eq!(recipe.cleaned_input()[0].amount(), 2);
    }

    #[test]
    fn the_build_tool_and_the_empty_lines_never_reach_the_recipe() {
        // `:356-371` — dropped from the inputs, from the secondary outputs and
        // from a merged input list alike.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![
                one(BUILD_TOOL),
                ItemStorage::empty(),
                planks(),
            ])
            .with_secondary_outputs(vec![one(BUILD_TOOL), ItemStorage::empty(), one("minecraft:bucket")])
            .build()
            .expect("a valid recipe");
        assert_eq!(recipe.cleaned_input().len(), 1);
        assert_eq!(recipe.cleaned_input()[0].item().name().as_str(), "minecraft:oak_planks");
        assert_eq!(recipe.secondary_outputs().len(), 1);
        assert_eq!(recipe.secondary_outputs()[0].item().name().as_str(), "minecraft:bucket");
    }

    #[test]
    fn an_input_that_is_one_of_the_secondary_outputs_becomes_a_tool() {
        // `:381-390`: a bucket goes in, the same bucket comes out — it is a tool,
        // not an ingredient, and the input stops comparing damage.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![one("minecraft:bucket"), one("minecraft:milk_bucket")])
            .with_secondary_outputs(vec![one("minecraft:bucket")])
            .build()
            .expect("a valid recipe");
        assert_eq!(recipe.tools().len(), 1);
        assert_eq!(recipe.tools()[0].item().name().as_str(), "minecraft:bucket");
        // Removed from the secondary list, so it is not shown twice.
        assert!(recipe.secondary_outputs().is_empty());
        let bucket = recipe
            .cleaned_input()
            .iter()
            .find(|input| input.item().name().as_str() == "minecraft:bucket")
            .expect("the bucket is still an input");
        assert!(bucket.storage().ignore_damage());
    }

    #[test]
    fn alternate_outputs_are_what_makes_a_recipe_multi_output() {
        // `:336-338`.
        let single = wooden_pickaxe();
        assert_eq!(single.storage_type(), StorageType::Classic);
        let several = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_alternate_outputs(vec![one("minecraft:oak_stairs")])
            .build()
            .expect("a valid recipe");
        assert_eq!(several.storage_type(), StorageType::MultiOutput);
    }

    #[test]
    fn classic_for_multi_output_retargets_and_drops_the_alternates() {
        // `:825-833`.
        let several = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_alternate_outputs(vec![one("minecraft:oak_stairs")])
            .build()
            .expect("a valid recipe");
        let classic = several.classic_for_multi_output(one("minecraft:oak_stairs"));
        assert!(classic.alternate_outputs().is_empty());
        assert_eq!(
            classic.primary_output().map(|output| output.item().name().as_str()),
            Some("minecraft:oak_stairs")
        );
        assert_eq!(classic.storage_type(), StorageType::Classic);
        // The inputs survived the rebuild (`:157-170`).
        assert_eq!(classic.cleaned_input().len(), 1);
    }

    #[test]
    fn classic_for_the_predicate_prefers_the_primary_and_answers_none_on_a_miss() {
        // `:835-852`.
        let several = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_alternate_outputs(vec![one("minecraft:oak_stairs")])
            .build()
            .expect("a valid recipe");
        let anything = |_: &ItemStorage| true;
        assert_eq!(
            several
                .classic_for(&anything)
                .and_then(|classic| classic.primary_output().cloned())
                .map(|output| output.item().name().as_str().to_owned()),
            Some("minecraft:oak_slab".to_owned())
        );
        let stairs = |storage: &ItemStorage| storage.item().name().as_str() == "minecraft:oak_stairs";
        assert!(several.classic_for(&stairs).is_some());
        assert!(several.classic_for(&|_: &ItemStorage| false).is_none());
    }

    #[test]
    fn same_recipe_compares_the_cleaned_input_in_order_and_the_amounts() {
        // `:528-595`.
        let base = wooden_pickaxe();
        assert!(base.same_recipe(&wooden_pickaxe()));

        // The same two inputs in the other order are **not** the same recipe.
        let swapped = RecipeStorage::builder()
            .with_inputs(vec![stick(), planks()])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_grid_size(2)
            .build()
            .expect("a valid recipe");
        assert!(!base.same_recipe(&swapped));

        // One more plank is a different recipe.
        let more = RecipeStorage::builder()
            .with_inputs(vec![stack("minecraft:oak_planks", 2), stick()])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_grid_size(2)
            .build()
            .expect("a valid recipe");
        assert!(!base.same_recipe(&more));

        // A different grid size too.
        let wider = RecipeStorage::builder()
            .with_inputs(vec![planks(), stick()])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_grid_size(3)
            .build()
            .expect("a valid recipe");
        assert!(!base.same_recipe(&wider));

        // The source alone is enough to separate two otherwise identical ones.
        let sourced = wooden_pickaxe().rebuild().with_source(Some(id("minecraft:wooden_pickaxe"))).build().expect("valid");
        assert!(!base.same_recipe(&sourced));
    }

    #[test]
    fn can_fulfill_multiplies_by_the_quantity_and_adds_what_is_already_asked() {
        // `:497-526`.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![stack("minecraft:oak_planks", 2)])
            .build()
            .expect("a valid recipe");
        let pantry = |storage: &ItemStorage| -> u32 {
            if storage.item().name().as_str() == "minecraft:oak_planks" {
                4
            } else {
                0
            }
        };
        assert!(recipe.can_fulfill(1, &[], &pantry));
        assert!(recipe.can_fulfill(2, &[], &pantry), "2 x 2 = 4");
        assert!(!recipe.can_fulfill(3, &[], &pantry), "3 x 2 = 6");
        // A pending request eats the stock first (`:525`): 2 needed + 3 already
        // asked is more than the 4 in the pantry.
        assert!(!recipe.can_fulfill(1, &[(stack("minecraft:oak_planks", 3), 3)], &pantry));
    }

    #[test]
    fn a_kept_output_is_not_multiplied_by_the_quantity() {
        // `:501-511` — a bucket comes back, so two crafts still need one.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![one("minecraft:bucket"), stack("minecraft:milk_bucket", 2)])
            .with_secondary_outputs(vec![one("minecraft:bucket")])
            .with_primary_output(Some(one("minecraft:cake")))
            .build()
            .expect("a valid recipe");
        let pantry = |storage: &ItemStorage| -> u32 {
            if storage.item().name().as_str() == "minecraft:bucket" {
                1
            } else {
                8
            }
        };
        assert!(recipe.can_fulfill(4, &[], &pantry), "one bucket serves four crafts");
    }

    #[test]
    fn the_generic_view_keeps_every_alternative_and_the_primary_first() {
        // `:294-309`.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_alternate_outputs(vec![one("minecraft:oak_stairs")])
            .with_secondary_outputs(vec![one("minecraft:bucket")])
            .with_grid_size(2)
            .with_source(Some(id("minecraft:oak_slab")))
            .build()
            .expect("a valid recipe");
        let generic = recipe.generic(&custom(0, 5), &NoResearch);
        assert_eq!(
            generic.primary_output().map(|output| output.item().name().as_str()),
            Some("minecraft:oak_slab")
        );
        assert_eq!(generic.main_outputs.len(), 2, "primary and alternate");
        // One slot, one alternative: the storage had already chosen.
        assert_eq!(generic.inputs.len(), 1);
        assert_eq!(generic.inputs[0].len(), 1);
        assert_eq!(generic.additional_outputs.len(), 1);
        assert_eq!(generic.grid_size, 2);
        // Not `-1` any more: `generic()` routes through `create`, which sets the
        // sort hint to the custom recipe's minimum level
        // (`GenericRecipeUtils.java:66`); 0 is this test's minimum.
        assert_eq!(generic.level_sort, 0, "the custom minimum, through `create`");
    }

    #[test]
    fn a_restricted_custom_recipe_needs_its_level_range_on_the_generic_view() {
        // `GenericRecipeUtils.java:61-68` : `create` pose les restrictions sur la
        // recette ; la vue générique les porte désormais en champ.
        let generic = wooden_pickaxe().generic(&custom(4, 5), &NoResearch);
        assert_eq!(
            generic.restrictions,
            vec![Restriction::LevelRange { min: 4, max: 5 }]
        );
        assert_eq!(generic.level_sort, 4, "the custom minimum sets the sort hint");
    }

    #[test]
    fn a_free_custom_recipe_leaves_the_generic_view_without_restrictions() {
        // `GenericRecipeUtils.java:36-45` : 0..5 est l'exception qui ne produit
        // aucune ligne ; `from_storage` seul laisse aussi le champ vide (le
        // défaut du supplier, `GenericRecipe.java:52`).
        let generic = wooden_pickaxe().generic(&custom(0, 5), &NoResearch);
        assert!(generic.restrictions.is_empty(), "0..5 needs no line");
        assert!(GenericRecipe::from_storage(&wooden_pickaxe()).restrictions.is_empty());
    }

    #[test]
    fn matching_the_output_is_the_predicates_own_answer_and_nothing_more() {
        // `:433-437`.
        let generic = wooden_pickaxe().generic(&custom(0, 5), &NoResearch);
        assert_eq!(generic.matches_output(&|_: &ItemStorage| Some(true)), Some(true));
        assert_eq!(generic.matches_output(&|_: &ItemStorage| Some(false)), Some(false));
        assert_eq!(generic.matches_output(&|_: &ItemStorage| None), None);
        // A loot-only recipe has no output to ask about.
        let loot = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_loot_table(Some(id("minecolonies:adventure")))
            .build()
            .expect("a valid recipe")
            .generic(&custom(0, 5), &NoResearch);
        assert!(loot.primary_output().is_none());
        assert_eq!(loot.matches_output(&|_| Some(true)), None);
    }

    #[test]
    fn one_failing_input_fails_the_whole_match_and_a_pass_alone_does_not_win() {
        // `:439-462`.
        let generic = RecipeStorage::builder()
            .with_inputs(vec![planks(), stick()])
            .build()
            .expect("a valid recipe")
            .generic(&custom(0, 5), &NoResearch);
        let planks_fail = |storage: &ItemStorage| -> Option<bool> {
            if storage.item().name().as_str() == "minecraft:oak_planks" {
                Some(false)
            } else {
                Some(true)
            }
        };
        assert_eq!(generic.matches_input(&planks_fail), Some(false), "the failure wins");

        let sticks_only = |storage: &ItemStorage| -> Option<bool> {
            if storage.item().name().as_str() == "minecraft:stick" {
                Some(true)
            } else {
                None
            }
        };
        assert_eq!(generic.matches_input(&sticks_only), Some(true), "a pass with no failure");
        assert_eq!(generic.matches_input(&|_: &ItemStorage| None), None, "no opinion either way");
    }

    #[test]
    fn the_grid_size_of_a_vanilla_recipe_is_one_two_or_three() {
        // `:351-358`.
        assert_eq!(GenericRecipe::grid_size_for(false, true), 1, "a furnace is one cell");
        assert_eq!(GenericRecipe::grid_size_for(true, false), 2);
        assert_eq!(GenericRecipe::grid_size_for(false, false), 3);
    }

    #[test]
    fn compact_merges_slots_holding_the_same_alternatives() {
        // `:544-572`.
        let inputs = vec![
            vec![planks()],
            vec![stick(), stick()],
            vec![planks()],
            vec![],
            vec![one(BUILD_TOOL)],
        ];
        let compacted = GenericRecipe::compact(&inputs);
        assert_eq!(compacted.len(), 2, "the empty slot and the build tool are gone");
        // The order is by the **first stack's** count, descending (`:568-571`,
        // `:594`) — so the two planks, one cell of two, come before the stick
        // cell that holds two separate stacks of one.
        assert_eq!(compacted[0].len(), 1);
        assert_eq!(compacted[0][0].item().name().as_str(), "minecraft:oak_planks");
        assert_eq!(compacted[0][0].amount(), 2);
        assert_eq!(compacted[1].len(), 2);
        assert_eq!(compacted[1][0].item().name().as_str(), "minecraft:stick");
    }

    #[test]
    fn a_recipe_with_a_loot_table_has_no_primary_output_and_says_so() {
        // `IGenericRecipe.java:47-53` and `:62-64`.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_loot_table(Some(id("minecolonies:adventure")))
            .build()
            .expect("a valid recipe");
        assert!(recipe.primary_output().is_none());
        assert_eq!(
            recipe.loot_table().map(Identifier::to_string),
            Some("minecolonies:adventure".to_owned())
        );
    }

    #[test]
    fn a_classic_recipe_shows_its_secondary_outputs_and_a_multi_output_its_alternates() {
        // `ClassicRecipe.java:29-41`, `MultiOutputRecipe.java:28-40`.
        let classic = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_secondary_outputs(vec![one("minecraft:bucket")])
            .build()
            .expect("a valid recipe");
        let shown = classic.display_outputs();
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].item().name().as_str(), "minecraft:oak_slab");
        assert_eq!(shown[1].item().name().as_str(), "minecraft:bucket");

        let multi = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .with_alternate_outputs(vec![one("minecraft:oak_stairs")])
            .with_secondary_outputs(vec![one("minecraft:bucket")])
            .build()
            .expect("a valid recipe");
        let shown = multi.display_outputs();
        assert_eq!(shown.len(), 2, "the secondary output is not shown here");
        assert_eq!(shown[1].item().name().as_str(), "minecraft:oak_stairs");
    }

    #[test]
    fn a_classic_recipe_without_a_primary_output_shows_only_its_secondaries() {
        // `ClassicRecipe.java:34-38`: the empty primary is skipped *because* there
        // is something else to show.
        let loot = RecipeStorage::builder()
            .with_secondary_outputs(vec![one("minecraft:bone")])
            .build()
            .expect("a valid recipe");
        let shown = loot.display_outputs();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].item().name().as_str(), "minecraft:bone");
    }

    #[test]
    fn the_requirement_of_a_stored_recipe_is_its_cleaned_input() {
        let recipe = wooden_pickaxe();
        let requirement = recipe.requirement().expect("a valid requirement");
        assert_eq!(requirement.grid_size, 2);
        assert_eq!(requirement.slots.len(), 2);
        assert_eq!(requirement.slots[0].count, 1);
    }

    #[test]
    fn to_compound_writes_every_key_of_a_complete_recipe() {
        // `RecipeStorageFactory.java:100-149`, key by key, in order.
        let token = Tag::compound([("NType", Tag::Short(0))]);
        let alternate_a = one("minecraft:stone_pickaxe");
        let alternate_b = stack("minecraft:iron_pickaxe", 2);
        let recipe = RecipeStorage::builder()
            .with_source(Some(id("minecolonies:handmade_pickaxe")))
            .with_inputs(vec![
                planks(),
                one("minecraft:bucket"),
                ItemStorage::empty()
            ])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_alternate_outputs(vec![alternate_a.clone(), alternate_b.clone()])
            .with_secondary_outputs(vec![
                one("minecraft:bucket"),
                one("minecraft:bone"),
                stack("minecraft:stick", 2),
            ])
            .with_grid_size(2)
            .with_intermediate(Some(id("minecraft:crafting_table")))
            .with_required_tool(ToolKind::Pickaxe)
            .with_loot_table(Some(id("minecolonies:treasure")))
            .build()
            .expect("a valid recipe");
        // The bucket is an input that is also a secondary output: a tool
        // (`:381-390`), so it leads `secondary-output` ahead of the bone and
        // the sticks (`getCraftingToolsAndSecondaryOutputs`, `:875-881`).
        assert_eq!(recipe.tools().len(), 1);
        assert_eq!(recipe.secondary_outputs().len(), 2);

        let compound = recipe.to_compound(token.clone());

        // 12 keys: the 11 written elements, the primary output counting for
        // two flat keys instead of one named key.
        assert_eq!(compound.len(), 12);
        // `:104-109` — the raw input list, the empty line included.
        let Some(Tag::List(input)) = compound.get(&"input".into()) else {
            panic!("input is a list");
        };
        assert_eq!(input.len(), 3);
        assert_eq!(
            input[0],
            Tag::Compound(crate::crafting_api::factory::to_compound(&planks()))
        );
        assert_eq!(
            input[2],
            Tag::Compound(crate::crafting_api::factory::to_compound(
                &ItemStorage::empty()
            ))
        );
        // `:110` — the primary output, flat on the compound, under no key.
        assert_eq!(
            compound.get(&"item".into()),
            Some(&Tag::String("minecraft:wooden_pickaxe".into()))
        );
        assert_eq!(compound.get(&"count".into()), Some(&Tag::Int(1)));
        assert_eq!(compound.get(&"primary-output".into()), None);
        // `:112-115` — the intermediate's default block state.
        assert_eq!(
            compound.get(&"block".into()),
            Some(&Tag::Compound(Compound::from([(
                "Name".into(),
                Tag::String("minecraft:crafting_table".into())
            )])))
        );
        // `:116`.
        assert_eq!(compound.get(&"grid".into()), Some(&Tag::Int(2)));
        // `:117` — the caller's tag, under `TAG_TOKEN` (`NbtTagConstants:236`).
        assert_eq!(compound.get(&"Token".into()), Some(&token));
        // `:120-121`.
        assert_eq!(
            compound.get(&"source".into()),
            Some(&Tag::String("minecolonies:handmade_pickaxe".into()))
        );
        // `:122` — alternates present, so multi-output.
        assert_eq!(
            compound.get(&"type".into()),
            Some(&Tag::String("minecolonies:multi_output".into()))
        );
        // `:124-131`.
        let Some(Tag::List(alternates)) = compound.get(&"alternate-output".into()) else {
            panic!("alternate-output is a list");
        };
        assert_eq!(alternates.len(), 2);
        assert_eq!(
            alternates[0],
            Tag::Compound(crate::crafting_api::factory::to_compound(&alternate_a))
        );
        assert_eq!(
            alternates[1],
            Tag::Compound(crate::crafting_api::factory::to_compound(&alternate_b))
        );
        // `:133-140` — tool first, then the two secondary outputs, as stacks.
        let Some(Tag::List(kept)) = compound.get(&"secondary-output".into()) else {
            panic!("secondary-output is a list");
        };
        assert_eq!(kept.len(), 3);
        for (entry, expected) in kept.iter().zip([
            ("minecraft:bucket", 1),
            ("minecraft:bone", 1),
            ("minecraft:stick", 2),
        ]) {
            let Tag::Compound(stack) = entry else {
                panic!("a kept output is a stack compound");
            };
            assert_eq!(
                stack.get(&"item".into()),
                Some(&Tag::String(expected.0.into()))
            );
            assert_eq!(stack.get(&"count".into()), Some(&Tag::Int(expected.1)));
        }
        // `:142-145`.
        assert_eq!(
            compound.get(&"loot-table".into()),
            Some(&Tag::String("minecolonies:treasure".into()))
        );
        // `:147` — prefixed, where `ToolKind::name()` alone is bare.
        assert_eq!(
            compound.get(&"tool".into()),
            Some(&Tag::String("minecolonies:pickaxe".into()))
        );
    }

    #[test]
    fn to_compound_omits_the_optional_keys_but_always_writes_type_and_tool() {
        // `:112-115`, `:120-121`, `:142-145` skip nulls; `:122` and `:147`
        // never skip.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_primary_output(Some(one("minecraft:oak_slab")))
            .build()
            .expect("a valid recipe");
        let compound = recipe.to_compound(Tag::Int(7));

        assert_eq!(compound.get(&"block".into()), None);
        assert_eq!(compound.get(&"loot-table".into()), None);
        assert_eq!(compound.get(&"source".into()), None);
        assert_eq!(
            compound.get(&"type".into()),
            Some(&Tag::String("minecolonies:classic".into()))
        );
        assert_eq!(
            compound.get(&"tool".into()),
            Some(&Tag::String("minecolonies:none".into()))
        );
        assert_eq!(compound.get(&"Token".into()), Some(&Tag::Int(7)));
        assert_eq!(compound.get(&"grid".into()), Some(&Tag::Int(1)));
        assert_eq!(
            compound.get(&"alternate-output".into()),
            Some(&Tag::List(Vec::new()))
        );
        assert_eq!(
            compound.get(&"secondary-output".into()),
            Some(&Tag::List(Vec::new()))
        );
        assert_eq!(
            compound.get(&"item".into()),
            Some(&Tag::String("minecraft:oak_slab".into()))
        );
        // input, item, count, grid, Token, type, alternate-output,
        // secondary-output, tool — nothing else.
        assert_eq!(compound.len(), 9);
    }

    /// A recipe compound written by hand at Java's keys
    /// (`RecipeStorageFactory.java:40-90`, `:100-149`), in neither this port's
    /// `to_compound` shape nor through any helper of it.
    fn java_recipe_compound() -> Compound {
        Compound::from([
            (
                "input".into(),
                Tag::List(vec![
                    // `:161-164` — the controller's factory form; `size` (3),
                    // not the stack's count (1), is the amount.
                    Tag::Compound(Compound::from([
                        ("NType".into(), Tag::Short(7)),
                        (
                            "Data".into(),
                            Tag::Compound(Compound::from([
                                (
                                    "stack".into(),
                                    Tag::Compound(Compound::from([
                                        (
                                            "item".into(),
                                            Tag::String("minecraft:oak_planks".into()),
                                        ),
                                        ("count".into(), Tag::Int(1)),
                                    ])),
                                ),
                                ("size".into(), Tag::Int(3)),
                                ("ignoreDamage".into(), Tag::Byte(0)),
                                ("ignoreNBT".into(), Tag::Byte(1)),
                            ])),
                        ),
                    ])),
                    // `:167-169` — the bare-stack form.
                    Tag::Compound(Compound::from([
                        ("item".into(), Tag::String("minecraft:stick".into())),
                        ("count".into(), Tag::Int(2)),
                    ])),
                ]),
            ),
            // `:172` — the primary output, flat on the compound.
            ("item".into(), Tag::String("minecraft:wooden_pickaxe".into())),
            ("count".into(), Tag::Int(1)),
            // `:174`.
            (
                "block".into(),
                Tag::Compound(Compound::from([(
                    "Name".into(),
                    Tag::String("minecraft:crafting_table".into()),
                )])),
            ),
            ("grid".into(), Tag::Int(2)),
            (
                "Token".into(),
                Tag::compound([
                    ("NType", Tag::Short(0)),
                    (
                        "Data",
                        Tag::compound([
                            ("Id_LSB", Tag::Long(11)),
                            ("Id_MSB", Tag::Long(22)),
                        ]),
                    ),
                ]),
            ),
            (
                "source".into(),
                Tag::String("minecolonies:handmade_pickaxe".into()),
            ),
            // `:181` — uppercased on purpose: Java lowercases before reading.
            ("type".into(), Tag::String("MINECOLONIES:MULTI_OUTPUT".into())),
            (
                "alternate-output".into(),
                Tag::List(vec![Tag::Compound(Compound::from([
                    ("item".into(), Tag::String("minecraft:stone_pickaxe".into())),
                    ("count".into(), Tag::Int(1)),
                ]))]),
            ),
            (
                "secondary-output".into(),
                Tag::List(vec![Tag::Compound(Compound::from([
                    ("item".into(), Tag::String("minecraft:bucket".into())),
                    ("count".into(), Tag::Int(1)),
                ]))]),
            ),
            (
                "loot-table".into(),
                Tag::String("minecolonies:treasure".into()),
            ),
            ("tool".into(), Tag::String("minecolonies:pickaxe".into())),
        ])
    }

    #[test]
    fn from_compound_reads_a_hand_written_java_compound() {
        // `RecipeStorageFactory.java:154-215`, the eleven elements in order.
        let compound = java_recipe_compound();
        let (recipe, token) = RecipeStorage::from_compound(&compound).expect("a java compound");

        // `:161-169` — both input forms.
        assert_eq!(recipe.input().len(), 2);
        let factory_input = &recipe.input()[0];
        assert_eq!(factory_input.item().name().as_str(), "minecraft:oak_planks");
        assert_eq!(factory_input.amount(), 3, "size, not the stack count");
        assert!(factory_input.ignore_nbt());
        assert!(!factory_input.ignore_damage());
        let bare_input = &recipe.input()[1];
        assert_eq!(bare_input.item().name().as_str(), "minecraft:stick");
        assert_eq!(bare_input.amount(), 2);
        assert!(!bare_input.ignore_damage() && !bare_input.ignore_nbt());
        // `build()` derives the cleaned input from the raw list.
        assert_eq!(recipe.cleaned_input().len(), 2);
        assert_eq!(recipe.cleaned_input()[0].storage().amount(), 3);
        assert_eq!(recipe.cleaned_input()[1].storage().amount(), 2);

        // `:172`, `:174`, `:176`, `:177`, `:179`, `:181`.
        let primary = recipe.primary_output().expect("a primary output");
        assert_eq!(primary.item().name().as_str(), "minecraft:wooden_pickaxe");
        assert_eq!(primary.amount(), 1);
        assert_eq!(
            recipe.intermediate().map(Identifier::to_string),
            Some("minecraft:crafting_table".to_owned())
        );
        assert_eq!(recipe.grid_size(), 2);
        assert_eq!(
            token,
            Tag::compound([
                ("NType", Tag::Short(0)),
                (
                    "Data",
                    Tag::compound([("Id_LSB", Tag::Long(11)), ("Id_MSB", Tag::Long(22))]),
                ),
            ]),
            "the token comes back as written, uninterpreted"
        );
        assert_eq!(
            recipe.source().map(Identifier::to_string),
            Some("minecolonies:handmade_pickaxe".to_owned())
        );
        assert_eq!(recipe.storage_type(), StorageType::MultiOutput);

        // `:183-190`, `:192-199`, `:201`, `:202`.
        assert_eq!(recipe.alternate_outputs().len(), 1);
        assert_eq!(
            recipe.alternate_outputs()[0].item().name().as_str(),
            "minecraft:stone_pickaxe"
        );
        assert_eq!(recipe.secondary_outputs().len(), 1);
        assert_eq!(
            recipe.secondary_outputs()[0].item().name().as_str(),
            "minecraft:bucket"
        );
        assert!(
            recipe.tools().is_empty(),
            "no input is the bucket, so nothing became a tool"
        );
        assert_eq!(
            recipe.loot_table().map(Identifier::to_string),
            Some("minecolonies:treasure".to_owned())
        );
        assert_eq!(recipe.required_tool(), ToolKind::Pickaxe);
    }

    #[test]
    fn from_compound_round_trips_to_compound_field_by_field() {
        // All eleven elements, written then read back identical.
        let token = Tag::compound([
            ("NType", Tag::Short(0)),
            ("Data", Tag::compound([("Id_LSB", Tag::Long(11))])),
        ]);
        let recipe = RecipeStorage::builder()
            .with_source(Some(id("minecolonies:handmade_pickaxe")))
            .with_inputs(vec![planks(), one("minecraft:bucket"), ItemStorage::empty()])
            .with_primary_output(Some(one("minecraft:wooden_pickaxe")))
            .with_alternate_outputs(vec![
                one("minecraft:stone_pickaxe"),
                stack("minecraft:iron_pickaxe", 2),
            ])
            .with_secondary_outputs(vec![
                one("minecraft:bucket"),
                one("minecraft:bone"),
                stack("minecraft:stick", 2),
            ])
            .with_grid_size(2)
            .with_intermediate(Some(id("minecraft:crafting_table")))
            .with_required_tool(ToolKind::Pickaxe)
            .with_loot_table(Some(id("minecolonies:treasure")))
            .build()
            .expect("a valid recipe");

        let (reread, reread_token) =
            RecipeStorage::from_compound(&recipe.to_compound(token.clone()))
                .expect("our own compound reads back");
        assert_eq!(reread_token, token);

        let fields = |storage: &ItemStorage| {
            (
                storage.item().name().to_string(),
                storage.amount(),
                storage.ignore_damage(),
                storage.ignore_nbt(),
            )
        };
        let list = |storages: &[ItemStorage]| {
            storages.iter().map(fields).collect::<Vec<_>>()
        };
        assert_eq!(reread.source(), recipe.source());
        assert_eq!(list(reread.input()), list(recipe.input()));
        assert_eq!(
            reread
                .cleaned_input()
                .iter()
                .map(|input| fields(input.storage()))
                .collect::<Vec<_>>(),
            recipe
                .cleaned_input()
                .iter()
                .map(|input| fields(input.storage()))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            reread.primary_output().map(fields),
            recipe.primary_output().map(fields)
        );
        assert_eq!(list(reread.alternate_outputs()), list(recipe.alternate_outputs()));
        assert_eq!(list(reread.secondary_outputs()), list(recipe.secondary_outputs()));
        assert_eq!(list(reread.tools()), list(recipe.tools()));
        assert_eq!(reread.grid_size(), recipe.grid_size());
        assert_eq!(reread.intermediate(), recipe.intermediate());
        assert_eq!(reread.required_tool(), recipe.required_tool());
        assert_eq!(reread.loot_table(), recipe.loot_table());
        assert_eq!(reread.storage_type(), recipe.storage_type());
    }

    #[test]
    fn from_compound_refuses_an_unreadable_input_by_name() {
        // A bare entry whose `item` is an int: a named refusal, no recipe.
        let mut compound = java_recipe_compound();
        compound.insert(
            "input".into(),
            Tag::List(vec![Tag::Compound(Compound::from([
                ("item".into(), Tag::Int(42)),
                ("count".into(), Tag::Int(1)),
            ]))]),
        );
        let err = RecipeStorage::from_compound(&compound).err();
        assert_eq!(err, Some(Refusal::WrongType { field: "item" }));
        assert_eq!(
            err.map(|e| e.name()),
            Some("crafting.api.refusal.wrong_type")
        );

        // A factory-form entry with no stack: the factory reader's refusal,
        // kept by name.
        let mut compound = java_recipe_compound();
        compound.insert(
            "input".into(),
            Tag::List(vec![Tag::Compound(Compound::from([
                ("NType".into(), Tag::Short(7)),
                (
                    "Data".into(),
                    Tag::Compound(Compound::from([("size".into(), Tag::Int(1))])),
                ),
            ]))]),
        );
        assert_eq!(
            RecipeStorage::from_compound(&compound).err(),
            Some(Refusal::MissingField { field: "stack" })
        );
    }

    #[test]
    fn from_compound_refuses_a_contradictory_type_a_bad_grid_and_an_unknown_tool() {
        // `classic` declared over alternates present: never silently ignored.
        let mut compound = java_recipe_compound();
        compound.insert(
            "type".into(),
            Tag::String("minecolonies:classic".into()),
        );
        assert_eq!(
            RecipeStorage::from_compound(&compound).err(),
            Some(Refusal::WrongType { field: "type" })
        );

        let mut compound = java_recipe_compound();
        compound.insert("grid".into(), Tag::Int(4));
        assert_eq!(
            RecipeStorage::from_compound(&compound).err(),
            Some(Refusal::GridSize { found: 4 })
        );

        let mut compound = java_recipe_compound();
        compound.insert("tool".into(), Tag::String("minecolonies:laser".into()));
        assert_eq!(
            RecipeStorage::from_compound(&compound).err(),
            Some(Refusal::WrongType { field: "tool" })
        );

        // A primary `item` that is not a string is present but unreadable.
        let mut compound = java_recipe_compound();
        compound.insert("item".into(), Tag::Int(7));
        assert_eq!(
            RecipeStorage::from_compound(&compound).err(),
            Some(Refusal::WrongType { field: "item" })
        );
    }

    #[test]
    fn from_compound_defaults_absent_keys_as_java_does() {
        // No lists, no primary, no block/source/loot/type: empty lists, the
        // empty primary (`None`), classic by derivation, and the tool's
        // `none` kind — never a refusal.
        let compound = Compound::from([
            ("grid".into(), Tag::Int(1)),
            ("Token".into(), Tag::Int(9)),
            ("tool".into(), Tag::String("minecolonies:none".into())),
        ]);
        let (recipe, token) = RecipeStorage::from_compound(&compound).expect("a minimal compound");
        assert!(recipe.input().is_empty());
        assert!(recipe.primary_output().is_none());
        assert!(recipe.intermediate().is_none());
        assert!(recipe.source().is_none());
        assert!(recipe.alternate_outputs().is_empty());
        assert!(recipe.secondary_outputs().is_empty());
        assert!(recipe.loot_table().is_none());
        assert_eq!(recipe.storage_type(), StorageType::Classic);
        assert_eq!(recipe.required_tool(), ToolKind::None);
        assert_eq!(token, Tag::Int(9));
    }

    #[test]
    fn from_compound_reads_a_loot_only_recipe_with_no_primary_output() {
        // `:172` — no flat stack on the compound is `None`, not a refusal.
        let recipe = RecipeStorage::builder()
            .with_inputs(vec![planks()])
            .with_loot_table(Some(id("minecolonies:adventure")))
            .build()
            .expect("a valid recipe");
        let (reread, token) =
            RecipeStorage::from_compound(&recipe.to_compound(Tag::Int(3)))
                .expect("a loot-only compound");
        assert!(reread.primary_output().is_none());
        assert_eq!(
            reread.loot_table().map(Identifier::to_string),
            Some("minecolonies:adventure".to_owned())
        );
        assert_eq!(token, Tag::Int(3));
    }
}
