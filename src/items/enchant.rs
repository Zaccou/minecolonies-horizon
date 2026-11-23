//! `RaiderDamageEnchant` and `ModEnchants`: the mod's **one** enchantment — its
//! registration name, its four literal answers, its level cap, and the one
//! factor the raider's `hurt` reads off it.
//!
//! Java reference: `core/enchants/RaiderDamageEnchant.java` (41 lines),
//! `api/enchants/ModEnchants.java` (25), and the single `register` call,
//! `apiimp/initializer/ModEnchantInitializer.java:17`. The two lines that *use*
//! the enchantment are `api/entity/mobs/AbstractEntityMinecoloniesRaider.java:467-472`,
//! quoted below because they are the only reason the class exists.
//!
//! **What the class is, and what it is not.** `RaiderDamageEnchant` carries **no
//! damage number**. It overrides four methods — `getMinCost`, `getMaxCost`,
//! `getMinLevel`, `getMaxLevel` — and every one of them returns a literal
//! (`:19-40`). The extra damage is not in this file at all: it is the raider's
//! own `hurt` override, which reads the enchantment's level off the attacker's
//! **main hand** and scales the blow by `1 + level / 5` (`:467-472`). So this
//! module keeps the four literals and that one factor, and leaves the
//! health-scaling of the blow (`MIN(damage, 7) × 0.03 × maxHealth`) to whichever
//! module owns the raider entity — it is a raider rule, not an enchantment rule,
//! and this file is not allowed to write outside `src/items`.
//!
//! **Why it lives beside the items.** An enchantment is not an item, but
//! everything Java says about this one is said in item terms: the category is
//! `WEAPON` (`:6`, `:15`), the slot array is `EquipmentSlot.MAINHAND`
//! (`ModEnchantInitializer.java:17`), and the only reader is the item in a
//! player's main hand (`:467`). It is the same layer as [`super::tools`]: numbers
//! an item carries.
//!
//! **The registration cannot be ported, and that is a fact about the SDK, not a
//! shortcut.** `ModEnchants` is a `DeferredRegister<Enchantment>` under
//! `Constants.MOD_ID` (`ModEnchants.java:14`) and the initialiser fills it with
//! one `RegistryObject` (`ModEnchantInitializer.java:17`). The SDK has **no
//! registrar for an enchantment definition**: `parts/` has `block_key` for a
//! block and no enchantment counterpart, `Registrar::declare_datapack_registry`
//! only opens a registry of the mod's *own* (`parts/datapack_registries.rs:43-64`),
//! and the enchantment calls that do exist are read-only (`Host::enchantments_compatible`,
//! `host/items.rs:43-45`; the `native_enchantments` trio of `hooks/notes.rs:2734`)
//! or act on an *effect node* inside a definition the game already loaded
//! (`Hooks::register_enchantment_damage_effects` and
//! `item/enchantment_damage.rs:35-43`). That last one registers a value
//! transformation named by an enchantment's `effects`, so it presupposes the
//! definition — it cannot create it. See `MANQUANT.md` §8 for the signature that
//! would close this.
//!
//! **One number the port refuses to invent.** `Rarity.VERY_RARE`
//! (`ModEnchantInitializer.java:17`) is the fourth of `Enchantment.Rarity`'s four
//! values, and `mod_api::Rarity` — the item rarity a content declaration takes —
//! is a **different** enum whose fourth value is `Epic` (`content/content_declarations.rs:227-241`).
//! The two are not the same list, so [`EnchantmentRarity::VeryRare`] has no SDK
//! counterpart and [`EnchantmentRarity::to_item_rarity`] answers `None` rather
//! than silently mapping it onto `Epic`.

use mod_api::EquipmentSlot;

// ---------------------------------------------------------------------------
// The registration: one path, one full name.
// ---------------------------------------------------------------------------

/// The registry **path**, the string the initialiser hands `register`
/// (`ModEnchantInitializer.java:17`).
pub const PATH: &str = "raider_damage_enchant";

/// The full registry name, `minecolonies:raider_damage_enchant`.
///
/// `ENCHANTMENTS` is a `DeferredRegister.create(ForgeRegistries.ENCHANTMENTS,
/// Constants.MOD_ID)` (`ModEnchants.java:14`) and `Constants.MOD_ID` is the
/// literal `"minecolonies"` (`api/util/constant/Constants.java:13`), so the
/// namespace is the mod's, not the package's.
/// [`tests::the_enchantment_is_named_with_the_item_namespace`] holds it against
/// [`super::NAMESPACE`].
pub const ID: &str = "minecolonies:raider_damage_enchant";

// ---------------------------------------------------------------------------
// The four literals of `RaiderDamageEnchant`, each with its line.
// ---------------------------------------------------------------------------

/// `getMinCost(int enchantmentLevel)` → `return 10;` (`RaiderDamageEnchant.java:21`).
///
/// **The argument is ignored.** Java's signature takes the level and the body
/// does not read it, so a level-2 book needs the same enchanting-table power as
/// a level-1 one — the opposite of every vanilla enchantment. That is a rule of
/// this mod, not an accident of the port
/// ([`tests::the_cost_does_not_grow_with_the_level`]).
pub const MIN_COST: i32 = 10;

/// `getMaxCost(int enchantmentLevel)` → `return 50;` (`RaiderDamageEnchant.java:27`).
///
/// Ignored argument again, and `50` is the ceiling of the range `10..=50`.
pub const MAX_COST: i32 = 50;

/// `getMinLevel()` → `return 1;` (`RaiderDamageEnchant.java:33`).
///
/// It is the smallest **level of the enchantment**, not a table power: levels are
/// 1-based, and the table-power window is what `getMinCost`/`getMaxCost` answer
/// (`:21`, `:27`). [`Definition::accepts_level`] is this bound read as the test
/// Java never writes. The name `getMinLevel` is vanilla's; that it means a level
/// and not a power is vanilla's semantics too, and the two methods above are what
/// the rest of this file uses them for.
pub const MIN_LEVEL: u32 = 1;

/// `getMaxLevel()` → `return 2;` (`RaiderDamageEnchant.java:39`).
///
/// Two, and it is the only cap the mod states. It is what a level above 2
/// contradicts, and [`Definition::accepts_level`] is where the port says so.
pub const MAX_LEVEL: u32 = 2;

/// The literal `5` of `raiderDamageEnchantLevel / 5` (`AbstractEntityMinecoloniesRaider.java:472`),
/// named so a test can hold the factor against it.
pub const LEVELS_PER_STEP: f32 = 5.0;

// ---------------------------------------------------------------------------
// The two enums Java's constructor takes.
// ---------------------------------------------------------------------------

/// `Enchantment.Rarity`, the **enchantment** rarity — four values, and its
/// fourth is `VeryRare`.
///
/// Not `mod_api::Rarity`: that one is the **item** rarity a content declaration
/// takes, and its four values end in `Epic`
/// (`crates/horizon-mod-vocab/src/content/content_declarations.rs:227-241`).
/// Two enums, two vocabularies, and only three names in common.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
// exhaustive: `Enchantment.Rarity` has exactly these four values
pub enum EnchantmentRarity {
    /// `Rarity.COMMON`.
    Common,
    /// `Rarity.UNCOMMON`.
    Uncommon,
    /// `Rarity.RARE`.
    Rare,
    /// `Rarity.VERY_RARE`: the one `ModEnchantInitializer.java:17` passes.
    VeryRare,
}

impl EnchantmentRarity {
    /// All four, in Java's declaration order.
    pub const ALL: [EnchantmentRarity; 4] = [
        EnchantmentRarity::Common,
        EnchantmentRarity::Uncommon,
        EnchantmentRarity::Rare,
        EnchantmentRarity::VeryRare,
    ];

    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            EnchantmentRarity::Common => "common",
            EnchantmentRarity::Uncommon => "uncommon",
            EnchantmentRarity::Rare => "rare",
            EnchantmentRarity::VeryRare => "very_rare",
        }
    }

    /// The SDK's **item** rarity of the same name, where one exists.
    ///
    /// Three of the four match by name and `VeryRare` has no counterpart: the
    /// item enum offers `Epic` where this one offers `VeryRare`, and mapping one
    /// onto the other would claim an equivalence Java does not state. `None` is
    /// the honest answer, and `MANQUANT.md` §8 carries the gap.
    pub fn to_item_rarity(self) -> Option<super::Rarity> {
        match self {
            EnchantmentRarity::Common => Some(super::Rarity::Common),
            EnchantmentRarity::Uncommon => Some(super::Rarity::Uncommon),
            EnchantmentRarity::Rare => Some(super::Rarity::Rare),
            EnchantmentRarity::VeryRare => None,
        }
    }
}

/// `EnchantmentCategory`, of which this mod uses exactly one value.
///
/// Java imports it statically as `WEAPON` and passes it to the superclass
/// constructor (`RaiderDamageEnchant.java:6`, `:15`). The category is a
/// **predicate over items** in vanilla (`EnchantmentCategory.WEAPON` answers
/// `item instanceof SwordItem` and so on), and that predicate is vanilla code
/// this tree does not carry — the port keeps the name, not the item test. See
/// `MANQUANT.md` §8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: one category, because one enchantment is ported
pub enum EnchantmentCategory {
    /// `EnchantmentCategory.WEAPON` (`:6`, `:15`).
    Weapon,
}

impl EnchantmentCategory {
    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            EnchantmentCategory::Weapon => "weapon",
        }
    }
}

// ---------------------------------------------------------------------------
// The definition, and the two pure rules Java states about it.
// ---------------------------------------------------------------------------

/// One enchantment of the mod, as the two Java files state it.
///
/// Ten fields, and every one of them is a literal of `RaiderDamageEnchant` or
/// its `register` call. Nothing here is derived except [`Definition::id`], which
/// is the namespace of `ModEnchants.java:14` on the path of
/// `ModEnchantInitializer.java:17`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Definition {
    /// The full registry name, `minecolonies:raider_damage_enchant`.
    pub id: &'static str,
    /// The registry path alone.
    pub path: &'static str,
    /// `Enchantment.Rarity`, as the constructor takes it (`:13`, `:15`).
    pub rarity: EnchantmentRarity,
    /// `EnchantmentCategory.WEAPON`, the superclass's middle argument (`:15`).
    pub category: EnchantmentCategory,
    /// The slot array `EquipmentSlot[]` the initialiser passes
    /// (`ModEnchantInitializer.java:17`): one entry, the main hand.
    pub slots: &'static [EquipmentSlot],
    /// `getMinLevel()` — the smallest level of the enchantment (`:33`).
    pub min_level: u32,
    /// `getMaxLevel()` — the largest level a stack may carry (`:39`).
    pub max_level: u32,
    /// `getMinCost(level)` — a **constant** 10 (`:21`).
    pub min_cost: i32,
    /// `getMaxCost(level)` — a **constant** 50 (`:27`).
    pub max_cost: i32,
    /// `fichier.java:ligne` of the `register` call that creates it.
    pub source: &'static str,
}

impl Definition {
    /// Whether `level` is a level of this enchantment: `1..=max_level`
    /// (`:33`, `:39`).
    ///
    /// Java states the two bounds in two methods and never writes the test
    /// itself; this is that test, and level `0` is not a level (`Enchantment`
    /// levels are 1-based — `getMinLevel` answering `1` is the same fact from
    /// the other side).
    pub fn accepts_level(&self, level: u32) -> bool {
        level >= self.min_level && level <= self.max_level
    }

    /// The factor the raider's `hurt` multiplies its health scaling by:
    /// `1 + level / 5` (`AbstractEntityMinecoloniesRaider.java:472`).
    ///
    /// Java computes `1 + (raiderDamageEnchantLevel / 5)` with
    /// `raiderDamageEnchantLevel` a `float` declared from
    /// `EnchantmentHelper.getItemEnchantmentLevel` (`:467`), so the division is
    /// **not** integer: level 1 gives `1.2`, not `1.0`. At the mod's two levels
    /// that is `1.2` and `1.4`, and [`tests::the_bonus_is_one_fifth_of_the_level`]
    /// holds both against the literal `5.0`.
    ///
    /// **The level is not clamped here, and Java's line is why.** `:467` reads
    /// whatever level the main-hand stack carries; `getMaxLevel` is what keeps a
    /// stack at 2 (the enchanting table and the anvil), not a check in this
    /// expression. Adding a clamp would be a rule the port invented, so
    /// [`Definition::accepts_level`] is the place a caller asks "is this a level
    /// of the enchantment" and this function is the arithmetic.
    pub fn damage_multiplier(&self, level: u32) -> f32 {
        1.0 + level as f32 / LEVELS_PER_STEP
    }

    /// The delivery range for `level`: `(MIN_COST, MAX_COST)`, the same pair at
    /// every level because the override ignores its argument (`:19-28`).
    ///
    /// `Err(LevelOutOfRange)` for a level this enchantment does not have, so a
    /// caller cannot read a cost for a level the definition refuses.
    pub fn cost_range(&self, level: u32) -> Result<(i32, i32), EnchantRefusal> {
        if !self.accepts_level(level) {
            return Err(EnchantRefusal::LevelOutOfRange {
                level,
                max: self.max_level,
            });
        }
        Ok((self.min_cost, self.max_cost))
    }

    /// Whether the enchantment may sit on `slot`: membership in the array the
    /// initialiser passes (`ModEnchantInitializer.java:17`).
    pub fn supports_slot(&self, slot: EquipmentSlot) -> bool {
        self.slots.contains(&slot)
    }
}

/// The mod's enchantments, in the order `ModEnchants` declares its fields: one
/// field, `raiderDamage` (`ModEnchants.java:24`), one `register` call
/// (`ModEnchantInitializer.java:17`).
///
/// Named after the register itself — `ModEnchants.ENCHANTMENTS`, the
/// `DeferredRegister<Enchantment>` of `ModEnchants.java:14` — because this table
/// is that register's contents, spelled as a table instead of a forge registry.
pub const ENCHANTMENTS: &[Definition] = &[RAIDER_DAMAGE];

/// The one enchantment, every field traced to a line.
///
/// `slots` is `new EquipmentSlot[] {EquipmentSlot.MAINHAND}`
/// (`ModEnchantInitializer.java:17`) — an array of one, and the off hand is
/// **not** in it, so a sword in the off hand never raises the blow.
pub const RAIDER_DAMAGE: Definition = Definition {
    id: ID,
    path: PATH,
    rarity: EnchantmentRarity::VeryRare, // ModEnchantInitializer.java:17
    category: EnchantmentCategory::Weapon, // RaiderDamageEnchant.java:6, :15
    slots: &[EquipmentSlot::MainHand],   // ModEnchantInitializer.java:17
    min_level: MIN_LEVEL,                // RaiderDamageEnchant.java:33
    max_level: MAX_LEVEL,                // RaiderDamageEnchant.java:39
    min_cost: MIN_COST,                  // RaiderDamageEnchant.java:21
    max_cost: MAX_COST,                  // RaiderDamageEnchant.java:27
    source: "ModEnchantInitializer.java:17",
};

/// The definition named `id`, or `None` if the mod has no such enchantment.
///
/// The lookup is by **name** and not by key, because that is what a caller has:
/// an item's `minecraft:enchantments` component names its enchantments as ids,
/// and `EnchantmentHelper.getItemEnchantmentLevel` (`:467`) is asked with the
/// registry object, i.e. with the same identity.
pub fn get(id: &str) -> Option<&'static Definition> {
    ENCHANTMENTS.iter().find(|definition| definition.id == id)
}

/// [`get`] as a `Result`, with a named refusal.
pub fn require(id: &'static str) -> Result<&'static Definition, EnchantRefusal> {
    get(id).ok_or(EnchantRefusal::UnknownEnchantment { id })
}

// ---------------------------------------------------------------------------
// The condition of application, which is the only thing that makes the factor
// matter.
// ---------------------------------------------------------------------------

/// Which side of the game is running the hit.
///
/// The raider's `hurt` guards the whole player branch with
/// `else if (!level().isClientSide())`
/// (`AbstractEntityMinecoloniesRaider.java:451`), so a client-side hit never
/// consults the enchantment — the enchantment is a server rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: two sides, and Java asks the question with one negation
pub enum Side {
    /// `level().isClientSide()`: the branch does not run.
    Client,
    /// The server: the branch runs.
    Server,
}

/// Who dealt the hit, as far as `hurt` can tell.
///
/// The two `if`s that decide it are `:428` and `:460`:
///
/// ```java
/// if (!(damageSource.getEntity() instanceof LivingEntity) || damageSource.getEntity() instanceof FakePlayer) {
///     ... environmental damage ...
/// } else if (!level().isClientSide()) {
///     ...
///     if (source instanceof Player) { ... the enchantment ... }
/// }
/// ```
///
/// So a **fake player** — a block or a machine swinging — takes the
/// environmental path and never reaches the enchantment, even though a
/// `FakePlayer` *is* a `Player`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// exhaustive: four cases, and the two `if`s of `hurt` split them exactly
pub enum Attacker {
    /// A real player. The enchantment's level is read from their **main hand**
    /// (`:467`), so the caller carries it: `None` for an unenchanted weapon,
    /// `Some(level)` for one that carries this enchantment.
    Player {
        /// The level on the main-hand item, or `None` when that item does not
        /// have the enchantment (`EnchantmentHelper.getItemEnchantmentLevel`
        /// answers 0 for an absent enchantment, `:467`).
        level: Option<u32>,
    },
    /// `FakePlayer`: a machine, a dispenser, a block. Environmental path (`:428`).
    FakePlayer,
    /// Any other `LivingEntity`: a citizen, a mob, an iron golem (`:460`).
    OtherLiving,
    /// No living entity at all: fire, a fall, a potion, `/kill` (`:428`).
    NoLivingEntity,
}

impl Attacker {
    /// Whether the raider even asks the question: a **real** player is the one
    /// case that reaches `if (source instanceof Player)` (`:460`), and a
    /// `FakePlayer` never gets there because `:428` sent it down the
    /// environmental path.
    pub fn is_player(self) -> bool {
        matches!(self, Attacker::Player { .. })
    }

    /// The level the raider would read off the main hand: `Some(level)` only for
    /// a real player whose weapon carries the enchantment (`:428`, `:460`, `:467`).
    pub fn main_hand_level(self) -> Option<u32> {
        match self {
            Attacker::Player { level } => level,
            Attacker::FakePlayer | Attacker::OtherLiving | Attacker::NoLivingEntity => None,
        }
    }

    /// `EnchantmentHelper.getItemEnchantmentLevel`'s answer (`:467`): the
    /// main-hand level, or **0** — what Java gets for a weapon that does not
    /// carry the enchantment, and what makes [`Definition::damage_multiplier`]
    /// evaluate to `1.0`.
    pub fn level_read(self) -> u32 {
        self.main_hand_level().unwrap_or(0)
    }
}

/// Whether `hurt` reads the enchantment for this hit at all: server side
/// (`:451`) and a real player (`:460`).
///
/// Java reads it for **every** real player's hit, enchantment or not — the read
/// at `:467` has no condition of its own, and `0` is its answer for an
/// unenchanted weapon. So this answers "is the question asked", and the *level*
/// read decides the factor.
pub fn applies(side: Side, attacker: Attacker) -> bool {
    side == Side::Server && attacker.is_player()
}

/// The factor `hurt` multiplies its health scaling by, for this hit:
/// `1 + level / 5` when [`applies`] holds (`:472`), `1.0` otherwise.
///
/// `1.0` is not "no rule": it is what the expression evaluates to at level 0,
/// which is what `EnchantmentHelper.getItemEnchantmentLevel` answers for a
/// weapon without the enchantment.
pub fn damage_multiplier(side: Side, attacker: Attacker) -> f32 {
    if !applies(side, attacker) {
        return RAIDER_DAMAGE.damage_multiplier(0);
    }
    RAIDER_DAMAGE.damage_multiplier(attacker.level_read())
}

// ---------------------------------------------------------------------------
// The refusal.
// ---------------------------------------------------------------------------

/// Why an enchantment question has no answer — never an `unwrap`, always a named
/// value.
///
/// Separate from [`super::Refusal`], which answers *which item is this*: a
/// caller asking about an enchantment would get `NotATool` for a correct
/// question, and that is a worse answer than a name of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: two ways to have no answer here
pub enum EnchantRefusal {
    /// No row of [`ENCHANTMENTS`] names this id. Also what a typo answers.
    UnknownEnchantment { id: &'static str },
    /// A level the definition does not have: outside `1..=2`
    /// (`RaiderDamageEnchant.java:33`, `:39`).
    LevelOutOfRange { level: u32, max: u32 },
}

impl EnchantRefusal {
    /// A stable name, for a log line or a test.
    pub fn name(self) -> &'static str {
        match self {
            EnchantRefusal::UnknownEnchantment { .. } => "unknown_enchantment",
            EnchantRefusal::LevelOutOfRange { .. } => "level_out_of_range",
        }
    }
}

// ---------------------------------------------------------------------------
// Tests: one per rule, each failing if the rule is taken out.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// The one definition, by reference to the table rather than by copy.
    fn raider() -> &'static Definition {
        require(ID).expect("the table holds the one enchantment")
    }

    #[test]
    fn the_enchantment_is_named_with_the_item_namespace() {
        // `ModEnchants.java:14` builds the register on `Constants.MOD_ID`
        // (`Constants.java:13`), so the namespace is the mod's — the same
        // `minecolonies` the item table declares.
        assert_eq!(ID, format!("{}:{}", super::super::NAMESPACE, PATH));
        assert_eq!(raider().id, "minecolonies:raider_damage_enchant");
        assert_eq!(raider().path, "raider_damage_enchant");
        assert_eq!(ENCHANTMENTS.len(), 1, "one field, one register call");
        assert_eq!(get("minecolonies:raider_damage_enchant"), Some(raider()));
        assert_eq!(get("minecraft:sharpness"), None);
    }

    #[test]
    fn it_is_very_rare_on_the_main_hand_and_counts_as_a_weapon() {
        let definition = raider();
        // `ModEnchantInitializer.java:17`: VERY_RARE, `new EquipmentSlot[] {MAINHAND}`
        assert_eq!(definition.rarity, EnchantmentRarity::VeryRare);
        assert_eq!(definition.rarity.name(), "very_rare");
        // `RaiderDamageEnchant.java:6`, `:15`: `static import` of WEAPON
        assert_eq!(definition.category, EnchantmentCategory::Weapon);
        assert_eq!(definition.slots, &[EquipmentSlot::MainHand]);
        assert!(definition.supports_slot(EquipmentSlot::MainHand));
        // the array is one slot: an off-hand sword never raises the blow
        assert!(!definition.supports_slot(EquipmentSlot::OffHand));
        assert_eq!(definition.slots.len(), 1);
    }

    #[test]
    fn the_cost_does_not_grow_with_the_level() {
        // `RaiderDamageEnchant.java:21` and `:27` ignore their argument.
        assert_eq!(MIN_COST, 10);
        assert_eq!(MAX_COST, 50);
        assert_eq!(raider().cost_range(1), Ok((10, 50)));
        assert_eq!(raider().cost_range(2), Ok((10, 50)));
        assert_eq!(raider().cost_range(1), raider().cost_range(2));
        // and the range is ordered, with the maximum above the minimum
        assert!(MIN_COST < MAX_COST);
        assert!(MIN_LEVEL < MAX_LEVEL);
    }

    #[test]
    fn the_enchanting_level_starts_at_one_and_stops_at_two() {
        // `RaiderDamageEnchant.java:33` answers `getMinLevel()`, `:39` `getMaxLevel()`.
        assert_eq!(MIN_LEVEL, 1);
        assert_eq!(MAX_LEVEL, 2);
        assert_eq!(raider().min_level, 1);
        assert_eq!(raider().max_level, 2);
        assert!(!raider().accepts_level(0), "levels are 1-based");
        assert!(raider().accepts_level(1));
        assert!(raider().accepts_level(2));
        assert!(!raider().accepts_level(3), "the definition stops at 2");
        // and a level it refuses has no cost, by name
        assert_eq!(
            raider().cost_range(0),
            Err(EnchantRefusal::LevelOutOfRange { level: 0, max: 2 })
        );
        assert_eq!(
            raider().cost_range(3),
            Err(EnchantRefusal::LevelOutOfRange { level: 3, max: 2 })
        );
    }

    #[test]
    fn the_bonus_is_one_fifth_of_the_level() {
        // `AbstractEntityMinecoloniesRaider.java:472`: `1 + (level / 5)`, in float.
        assert_eq!(LEVELS_PER_STEP, 5.0);
        assert_eq!(raider().damage_multiplier(0), 1.0);
        // 1/5 is not exact in binary, so the two values are held to a tolerance
        assert!((raider().damage_multiplier(1) - 1.2).abs() < 1e-6);
        assert!((raider().damage_multiplier(2) - 1.4).abs() < 1e-6);
        // level 5 would double the scaling, which is what "one fifth" means
        assert_eq!(raider().damage_multiplier(5), 2.0);
        // the division is float, not integer: level 1 is not a no-op
        assert!(raider().damage_multiplier(1) > 1.0);
        assert!(raider().damage_multiplier(1) < raider().damage_multiplier(2));
    }

    #[test]
    fn only_a_real_player_raises_the_blow() {
        // `:428` sends a FakePlayer down the environmental path; `:460` asks
        // `instanceof Player` before reading the enchantment.
        assert_eq!(
            Attacker::Player { level: Some(2) }.main_hand_level(),
            Some(2)
        );
        assert_eq!(Attacker::Player { level: None }.main_hand_level(), None);
        assert_eq!(Attacker::FakePlayer.main_hand_level(), None);
        assert_eq!(Attacker::OtherLiving.main_hand_level(), None);
        assert_eq!(Attacker::NoLivingEntity.main_hand_level(), None);
        // `is_player`: the `instanceof` of `:460`, and a FakePlayer is not it
        assert!(Attacker::Player { level: Some(1) }.is_player());
        assert!(Attacker::Player { level: None }.is_player());
        assert!(
            !Attacker::FakePlayer.is_player(),
            "a FakePlayer is a Player and is not one here"
        );
        assert!(!Attacker::OtherLiving.is_player());
        assert!(!Attacker::NoLivingEntity.is_player());
        // `getItemEnchantmentLevel` answers 0 for a weapon without the enchantment
        assert_eq!(Attacker::Player { level: Some(2) }.level_read(), 2);
        assert_eq!(Attacker::Player { level: None }.level_read(), 0);
        assert_eq!(Attacker::FakePlayer.level_read(), 0);
    }

    #[test]
    fn the_enchantment_is_never_read_on_the_client() {
        // `:451`: `else if (!level().isClientSide())` wraps the whole branch.
        let armed = Attacker::Player { level: Some(2) };
        assert!(applies(Side::Server, armed));
        assert!(!applies(Side::Client, armed));
        assert_eq!(
            damage_multiplier(Side::Server, armed),
            raider().damage_multiplier(2)
        );
        assert_eq!(damage_multiplier(Side::Client, armed), 1.0);
        // a server-side blow with no enchantment is the same `1.0`
        assert_eq!(
            damage_multiplier(Side::Server, Attacker::Player { level: None }),
            1.0
        );
        assert!(!applies(Side::Server, Attacker::FakePlayer));
        assert!(!applies(Side::Server, Attacker::OtherLiving));
        assert!(!applies(Side::Server, Attacker::NoLivingEntity));
    }

    #[test]
    fn the_four_enchantment_rarities_are_not_the_sdk_item_rarities() {
        // `Enchantment.Rarity` has a `VeryRare`, the content-declaration rarity
        // has an `Epic` and no `VeryRare` — so exactly one maps to nothing.
        assert_eq!(EnchantmentRarity::ALL.len(), 4);
        assert_eq!(
            EnchantmentRarity::ALL.map(EnchantmentRarity::name),
            ["common", "uncommon", "rare", "very_rare"]
        );
        assert_eq!(
            EnchantmentRarity::Common.to_item_rarity(),
            Some(super::super::Rarity::Common)
        );
        assert_eq!(
            EnchantmentRarity::Rare.to_item_rarity(),
            Some(super::super::Rarity::Rare)
        );
        assert_eq!(EnchantmentRarity::VeryRare.to_item_rarity(), None);
        // the item rarities the four do reach, in order
        assert_eq!(
            EnchantmentRarity::ALL
                .iter()
                .filter(|rarity| rarity.to_item_rarity().is_some())
                .count(),
            3
        );
    }

    #[test]
    fn an_unknown_enchantment_is_refused_by_name() {
        assert_eq!(
            require("minecolonies:raider_damage"),
            Err(EnchantRefusal::UnknownEnchantment {
                id: "minecolonies:raider_damage"
            })
        );
        assert_eq!(
            EnchantRefusal::UnknownEnchantment { id: "x" }.name(),
            "unknown_enchantment"
        );
        assert_eq!(
            EnchantRefusal::LevelOutOfRange { level: 3, max: 2 }.name(),
            "level_out_of_range"
        );
        assert!(require(PATH).is_err(), "the path alone is not the id");
    }

    #[test]
    fn every_row_cites_a_java_line_and_names_itself() {
        for definition in ENCHANTMENTS {
            assert!(definition.source.contains(".java:"), "{}", definition.id);
            assert_eq!(
                definition.id,
                format!("{}:{}", super::super::NAMESPACE, definition.path)
            );
            assert!(!definition.slots.is_empty(), "{}", definition.id);
            assert!(definition.min_level >= 1, "{}", definition.id);
            assert!(definition.max_level >= definition.min_level);
            assert!(definition.min_cost <= definition.max_cost);
            // the table is what `get` reads, not a second copy
            assert_eq!(get(definition.id), Some(definition));
        }
    }
}
