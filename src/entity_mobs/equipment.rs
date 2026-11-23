//! What `RaiderMobUtils.setEquipment` puts in a raider's slots, and the reason the
//! answer is not "one weapon per role".
//!
//! Java reference: `api/entity/mobs/RaiderMobUtils.java:150-202`. One method, six
//! branches, and **the order of the branches is the rule**: a class that satisfies
//! two of them gets the *first* one. That order is why an amazon chief carries a
//! bow, why a drowned captain carries a scimitar but no bow, and why a mummy
//! carries nothing at all.
//!
//! ```text
//! RaiderMobUtils.java:157-160   IMeleeBarbarianEntity | IMeleeNorsemenEntity | INorsemenChiefEntity  -> stone axe
//!                   :161-164   IPharaoEntity                                                        -> pharaoh's sceptre
//!                   :165-168   IArcherMobEntity                                                     -> bow
//!                   :169-172   ISpearmanMobEntity                                                   -> spear
//!                   :173-180   IChiefBarbarianEntity                                               -> chief's sword + chainmail
//!                   :181-201   IPirateEntity                                                       -> scimitar (+ 4 pirate pieces if a captain)
//! ```
//!
//! **Three of those six are read wrong by the obvious reading of the brief.** The
//! brief asks for an archer to always hold a bow and "un pirate jamais d'arc", and
//! for a chief to always carry five pieces. Measured against the file:
//!
//! - **a pirate archer holds a bow, not a scimitar** — `archerpirate` and
//!   `drownedarcherpirate` implement `IArcherMobEntity` *and* `IPirateEntity`
//!   (`pirates/IArcherPirateEntity.java:5`), and the archer branch (`:165`) sits
//!   above the pirate branch (`:181`). Two of the six pirate types carry a bow;
//! - **six of the twelve chiefs carry one piece, not five** — `amazonchief` and
//!   `campamazonchief` a bow (`:165`, they are archers), `pharao` and `camppharao`
//!   a sceptre (`:161`), `norsemenchief` and `campnorsemenchief` a stone axe
//!   (`:157`, the `INorsemenChiefEntity` half of the first branch). Only the six
//!   remaining ones — `chiefbarbarian` and the two pirate captains, with their
//!   three camp twins — reach five;
//! - **a melee mummy holds nothing.** `IMeleeMummyEntity extends IEgyptianEntity,
//!   IMeleeMobEntity` (`egyptians/IMeleeMummyEntity.java:8`) and **no** branch
//!   tests `IMeleeMobEntity` on its own: the first branch names two families
//!   explicitly. `mummy` and `campmummy` therefore leave every slot empty, which
//!   is also true of their armour.
//!
//! **Equipment is set at construction, for camp and raid alike**
//! (`AbstractEntityMinecoloniesMonster.java:102`, inside the constructor every one
//! of the 36 extends), so this function is total over the 36 types and does not
//! depend on the raid/camp side. It is also set **before** the mob's own
//! `initStatsFor`, and nothing here touches armour *attributes*: the chainmail and
//! pirate pieces are items in slots, and `Attributes.ARMOR` is
//! [`super::stats`]'s business. T1's `armor(difficulty)` and a chainmail helmet are
//! two different numbers and Java adds them in the attribute layer.
//!
//! **Why `(family, role)` and not the interface set.** Java tests interfaces; the
//! port tests the pair, and the pair is enough — measured over the 36 rows: every
//! `(family, role)` cell that exists maps to exactly one branch, because the only
//! marker that cuts across roles (`IArcherMobEntity`, true for four chiefs too) is
//! reached through [`Role::Chief`]'s family: the two archer chiefs belong to
//! families whose chief branch sits *below* the archer branch, and the pharaoh's
//! family has a sceptre branch *above* it. The five cells no type occupies
//! (`(Amazon, Melee)` and the four non-amazon spearmen) answer what Java's
//! interface chain would answer to a mob that had those markers: nothing, and a
//! spear. `tests::the_five_empty_cells_answer_what_the_interface_chain_would`
//! holds that, so a seventh family cannot land here by accident.
//!
//! **The one random draw.** A pirate captain rolls
//! `new Random().nextBoolean()` (`:186`) to pick one of the two four-piece sets;
//! [`equipment_for`] returns what does not depend on the draw and
//! [`pirate_armour`] is the draw, with [`equipment_with_roll`] and
//! [`equipment_of`] composing them. Nothing here rolls a die: the caller hands the
//! boolean in, so a test can hold both halves.
//!
//! **What this module deliberately does not hold: the colour markers.** The brief
//! asks for "les marqueurs de couleur" beside the equipment. There is no colour in
//! `RaiderMobUtils`: the only colour a raider carries is its radar dot, decided by
//! `entity instanceof AbstractEntityMinecoloniesRaider` and
//! `JourneymapOptions.RaiderColor` (`core/compatibility/journeymap/v6/
//! JourneymapPlugin.java:147-159`). Both halves already exist in this repo —
//! `crate::compatibility::markers::RaiderColor` for the six colours, and
//! [`super::types::Kind::walks_toward_colony`] for the predicate — so copying them
//! here would be the second copy the project rules forbid. The one thing this
//! module adds to that story is the fact that a **camp** type is not a raider dot:
//! Java's predicate names the *raid* abstract, and `camp*` extends the monster one.
//!
//! **Two pieces of the equipment do not exist in this repo, and one name the brief
//! thought was wrong is right.** `minecolonies:chiefsword` and
//! `minecolonies:pharaoscepter` have no `data/minecolonies/horizon/item/` file —
//! measured: the directory holds 112 items and neither is among them, while the
//! other ten `minecolonies:` ids this module names do (`spear`, `iron_scimitar`
//! and the eight `pirate_*` pieces). And Java
//! registers the scimitar as **`iron_scimitar`** (`ModItemsInitializer.java:260`),
//! which is exactly the name the port's `iron_scimitar.json` uses — so
//! `GAP_RAIDS.md:428-429`'s "le port nomme l'épée `iron_scimitar` là où Java
//! enregistre `scimitar`" is **false**, and there is no divergence to arbitrate.
//! [`MISSING_ITEMS`] is the list of two names a data file would close.

use super::types::{Family, Kind, Role};
use mod_api::{EquipmentSlot, Identifier};

/// `Items.STONE_AXE` (`RaiderMobUtils.java:159`).
pub const STONE_AXE: &str = "minecraft:stone_axe";

/// `ModItems.pharaoscepter` (`:163`), registered as `minecolonies:pharaoscepter`
/// (`ModItemsInitializer.java:262`). **No data file in this repo** —
/// [`MISSING_ITEMS`].
pub const PHARAO_SCEPTER: &str = "minecolonies:pharaoscepter";

/// `Items.BOW` (`:167`).
pub const BOW: &str = "minecraft:bow";

/// `ModItems.spear` (`:171`), `minecolonies:spear`
/// (`ModItemsInitializer.java:266`) — present as `spear.json`, which templates
/// `minecraft:trident`.
pub const SPEAR: &str = "minecolonies:spear";

/// `ModItems.chiefSword` (`:175`), registered as `minecolonies:chiefsword`
/// (`ModItemsInitializer.java:256`). **No data file in this repo** —
/// [`MISSING_ITEMS`].
pub const CHIEF_SWORD: &str = "minecolonies:chiefsword";

/// `ModItems.scimitar` (`:183`), registered as `minecolonies:iron_scimitar`
/// (`ModItemsInitializer.java:260`) — the port's `iron_scimitar.json`, same name.
pub const SCIMITAR: &str = "minecolonies:iron_scimitar";

/// ...and `Items.CHAINMAIL_*` (`:176-179`), one per armour slot, in the order Java
/// writes them.
pub const CHAINMAIL: [(&str, EquipmentSlot); 4] = [
    ("minecraft:chainmail_helmet", EquipmentSlot::Head),
    ("minecraft:chainmail_chestplate", EquipmentSlot::Chest),
    ("minecraft:chainmail_leggings", EquipmentSlot::Legs),
    ("minecraft:chainmail_boots", EquipmentSlot::Feet),
];

/// The first pirate set, `pirateHelmet_1`/`Chest_1`/`Legs_1`/`Boots_1`
/// (`RaiderMobUtils.java:188-191`), registered as `pirate_hat`, `pirate_top`,
/// `pirate_leggins`, `pirate_boots` (`ModItemsInitializer.java:282-285`).
pub const PIRATE_SET_ONE: [(&str, EquipmentSlot); 4] = [
    ("minecolonies:pirate_hat", EquipmentSlot::Head),
    ("minecolonies:pirate_top", EquipmentSlot::Chest),
    ("minecolonies:pirate_leggins", EquipmentSlot::Legs),
    ("minecolonies:pirate_boots", EquipmentSlot::Feet),
];

/// The second set (`:195-198`), registered as `pirate_cap`, `pirate_chest`,
/// `pirate_legs`, `pirate_shoes` (`:287-290`).
///
/// The **four pairs** that differ between the two sets are not typos: all eight
/// registry names differ (`hat`/`cap`, `top`/`chest`, `leggins`/`legs`,
/// `boots`/`shoes`), Java's field names are `pirateChest_2` and `pirateLegs_2`
/// while the registry names are `pirate_chest` and `pirate_legs`, and set one's
/// leggings are spelled `pirate_leggins` (`ModItemsInitializer.java:282-290`).
pub const PIRATE_SET_TWO: [(&str, EquipmentSlot); 4] = [
    ("minecolonies:pirate_cap", EquipmentSlot::Head),
    ("minecolonies:pirate_chest", EquipmentSlot::Chest),
    ("minecolonies:pirate_legs", EquipmentSlot::Legs),
    ("minecolonies:pirate_shoes", EquipmentSlot::Feet),
];

/// The two item ids `RaiderMobUtils.setEquipment` names and this repo has no data
/// file for, with the line each is registered on.
///
/// Measured 2026-11-17: `ls data/minecolonies/horizon/item/` has 112 files and
/// neither `chiefsword.json` nor `pharaoscepter.json`. Nothing in this module
/// invents a substitute: the ids stay Java's, and a mob given a missing item gets
/// what the game gives it (an empty slot, or a refusal from
/// `UnspawnedMobEdits::set_equipment`), which is a content gap and not a code one.
pub const MISSING_ITEMS: [(&str, &str); 2] = [
    (
        CHIEF_SWORD,
        "apiimp/initializer/ModItemsInitializer.java:256",
    ),
    (
        PHARAO_SCEPTER,
        "apiimp/initializer/ModItemsInitializer.java:262",
    ),
];

/// One slot, one item, and the line that decision is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Equipped {
    /// The slot Java's `setItemSlot` writes (`EquipmentSlot.MAINHAND`, `HEAD`, …).
    pub slot: EquipmentSlot,
    /// The item id, `minecraft:stone_axe` or `minecolonies:spear`.
    pub item: &'static str,
    /// `fichier.java:ligne` of the `setItemSlot` call.
    pub source: &'static str,
}

impl Equipped {
    /// The item id as a real [`Identifier`].
    ///
    /// `expect` and not `unwrap`: the twelve ids are literals validated by
    /// `tests::every_item_id_is_a_namespaced_identifier`.
    pub fn item_id(&self) -> Identifier {
        Identifier::parse(self.item).expect("the item ids below are namespaced literals")
    }
}

/// The equipment that does **not** depend on the pirate captain's coin flip
/// (`RaiderMobUtils.java:155-202`), in the order Java writes the slots.
///
/// Total over `(family, role)`, in Java's branch order — see the module note for
/// the five cells no type occupies. A captain's four armour pieces are **not**
/// here: they come from [`pirate_armour`], so a caller cannot forget that the set
/// is drawn.
pub fn equipment_for(family: Family, role: Role) -> Vec<Equipped> {
    match (family, role) {
        // `:157-160` — the first branch, and the only one that names two families
        // plus one chief: a barbarian melee, a norseman melee, and **any** norsemen
        // chief. `IMeleeBarbarianEntity || IMeleeNorsemenEntity || INorsemenChiefEntity`.
        (Family::Barbarian, Role::Melee) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: STONE_AXE,
            source: "api/entity/mobs/RaiderMobUtils.java:159",
        }],
        (Family::Norseman, Role::Melee) | (Family::Norseman, Role::Chief) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: STONE_AXE,
            source: "api/entity/mobs/RaiderMobUtils.java:159",
        }],
        // `:161-164` — above the archer branch, which is the only reason the
        // pharaoh holds a sceptre and not a bow: `IPharaoEntity` is an
        // `IArcherMummyEntity`.
        (Family::Egyptian, Role::Chief) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: PHARAO_SCEPTER,
            source: "api/entity/mobs/RaiderMobUtils.java:163",
        }],
        // `:165-168` — every archer, and the amazon chief, who is one. The pirate
        // archers land here too, before the pirate branch below.
        (_, Role::Archer) | (Family::Amazon, Role::Chief) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: BOW,
            source: "api/entity/mobs/RaiderMobUtils.java:167",
        }],
        // `:169-172` — above the chief and pirate branches, and family-free: the
        // only spearmen in the tree are amazons, but the branch tests the marker.
        (_, Role::Spearman) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: SPEAR,
            source: "api/entity/mobs/RaiderMobUtils.java:171",
        }],
        // `:173-180` — the chief's sword and the four chainmail pieces. Only the
        // barbarian chief: the norsemen chief was caught by `:157` and the amazon
        // chief by `:165`.
        (Family::Barbarian, Role::Chief) => {
            let mut pieces = vec![Equipped {
                slot: EquipmentSlot::MainHand,
                item: CHIEF_SWORD,
                source: "api/entity/mobs/RaiderMobUtils.java:175",
            }];
            for (item, slot) in CHAINMAIL {
                pieces.push(Equipped {
                    slot,
                    item,
                    source: "api/entity/mobs/RaiderMobUtils.java:176-179",
                });
            }
            pieces
        }
        // `:181-201` — the scimitar, for every pirate: melee, drowned, and the
        // captains, who add their drawn armour through `pirate_armour`.
        (Family::Pirate, Role::Melee) | (Family::Pirate, Role::Chief) => vec![Equipped {
            slot: EquipmentSlot::MainHand,
            item: SCIMITAR,
            source: "api/entity/mobs/RaiderMobUtils.java:183",
        }],
        // No branch tests a bare `IMeleeMobEntity`, so a mob that is only an
        // `IAmazonEntity` or `IEgyptianEntity` plus melee gets **nothing** — which
        // is exactly the mummy (`egyptians/IMeleeMummyEntity.java:8`). The amazon
        // melee cell has no type at all.
        (Family::Amazon, Role::Melee) | (Family::Egyptian, Role::Melee) => Vec::new(),
    }
}

/// The four pieces a pirate captain draws: set one or set two, one coin flip
/// (`RaiderMobUtils.java:184-200`).
///
/// `new Random().nextBoolean()` at `:186`; the false branch is the second set
/// (`:193-199`). The caller owns the draw so that a test, a replay or a seeded
/// roll can produce both.
pub fn pirate_armour(first: bool) -> [Equipped; 4] {
    let (set, source) = if first {
        (PIRATE_SET_ONE, "api/entity/mobs/RaiderMobUtils.java:188-191")
    } else {
        (PIRATE_SET_TWO, "api/entity/mobs/RaiderMobUtils.java:195-198")
    };
    set.map(|(item, slot)| Equipped { slot, item, source })
}

/// [`equipment_for`] plus the captain's drawn armour — the list a spawn actually
/// wears, given the coin.
///
/// The draw happens for a **captain only**:
/// `if (mob instanceof ICaptainPirateEntity)` (`:184`). A pirate melee or a pirate
/// archer never reaches it.
pub fn equipment_with_roll(family: Family, role: Role, pirate_first: bool) -> Vec<Equipped> {
    let mut pieces = equipment_for(family, role);
    if family == Family::Pirate && role == Role::Chief {
        pieces.extend(pirate_armour(pirate_first));
    }
    pieces
}

/// The equipment of one row of [`super::types::KINDS`] — the front door T3 calls
/// from `finalize_spawn`, with the coin passed in.
///
/// Camps included: `setEquipment` runs in the constructor every one of the 36
/// extends (`AbstractEntityMinecoloniesMonster.java:102`).
pub fn equipment_of(kind: &Kind, pirate_first: bool) -> Vec<Equipped> {
    equipment_with_roll(kind.family(), kind.role, pirate_first)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity_mobs::types::{KINDS, from_path};

    /// The ten `minecolonies:` items this module names that **do** have a data
    /// file, read at compile time: if the directory ever renames one of them
    /// (`scimitar.json` for `iron_scimitar.json`, say), the build fails here
    /// instead of a mob spawning bare-handed.
    const PRESENT_MOD_ITEMS: [&str; 10] = [
        include_str!("../../data/minecolonies/horizon/item/spear.json"),
        include_str!("../../data/minecolonies/horizon/item/iron_scimitar.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_hat.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_top.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_leggins.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_boots.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_cap.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_chest.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_legs.json"),
        include_str!("../../data/minecolonies/horizon/item/pirate_shoes.json"),
    ];

    fn kind(path: &str) -> &'static Kind {
        from_path(path).unwrap_or_else(|| panic!("{path} is in the table"))
    }

    fn main_hand(family: Family, role: Role) -> Option<&'static str> {
        equipment_for(family, role)
            .into_iter()
            .find(|piece| piece.slot == EquipmentSlot::MainHand)
            .map(|piece| piece.item)
    }

    fn slots(pieces: &[Equipped]) -> Vec<EquipmentSlot> {
        pieces.iter().map(|piece| piece.slot).collect()
    }

    #[test]
    fn the_first_branch_is_the_stone_axe_and_it_names_three_markers() {
        // `:157-160`: a barbarian melee, a norseman melee, **and any norsemen
        // chief** — the branch is `IMeleeBarbarianEntity || IMeleeNorsemenEntity ||
        // INorsemenChiefEntity`.
        assert_eq!(main_hand(Family::Barbarian, Role::Melee), Some(STONE_AXE));
        assert_eq!(main_hand(Family::Norseman, Role::Melee), Some(STONE_AXE));
        assert_eq!(main_hand(Family::Norseman, Role::Chief), Some(STONE_AXE));
        // The axe is the whole equipment: no armour travels with it.
        assert_eq!(equipment_for(Family::Norseman, Role::Chief).len(), 1);
        // Concretely, the two norsemen types that carry it.
        assert_eq!(
            equipment_of(kind("shieldmaiden"), true),
            equipment_of(kind("norsemenchief"), true)
        );
    }

    #[test]
    fn the_pharaoh_holds_a_sceptre_because_its_branch_is_above_the_archer() {
        // `:161-164` before `:165-168`; `IPharaoEntity extends IChiefMobEntity,
        // IArcherMummyEntity`, so without the order it would be a bow.
        assert_eq!(main_hand(Family::Egyptian, Role::Chief), Some(PHARAO_SCEPTER));
        assert!(kind("pharao").archer, "the test is only meaningful if it is one");
        assert_eq!(
            equipment_of(kind("pharao"), true),
            equipment_of(kind("camppharao"), true)
        );
        assert_eq!(equipment_of(kind("pharao"), true).len(), 1);
    }

    #[test]
    fn every_archer_holds_a_ranged_weapon_and_the_pharaohs_hold_the_sceptre() {
        // `:165-168`. Sixteen rows carry the `IArcherMobEntity` marker, but only
        // **fourteen** reach the archer branch: the two pharaohs are archers and are
        // caught one branch earlier by the sceptre (`:161-164`).
        //
        // The brief says "un archer toujours un arc", and it is true in the only
        // sense that matters: the pharaoh's sceptre *is* a bow —
        // `ItemPharaoScepter extends BowItem` with `.durability(384)`
        // (`core/items/ItemPharaoScepter.java:27-36`). What is false is the item id.
        let mut archers = 0;
        let mut bows = 0;
        let mut sceptres = 0;
        for one in KINDS.iter().filter(|kind| kind.archer) {
            archers += 1;
            let pieces = equipment_of(one, true);
            let expected = if one.family() == Family::Egyptian && one.role == Role::Chief {
                sceptres += 1;
                PHARAO_SCEPTER
            } else {
                bows += 1;
                BOW
            };
            assert_eq!(
                pieces.first().map(|piece| piece.item),
                Some(expected),
                "{} is an archer",
                one.path
            );
            assert_eq!(slots(&pieces), [EquipmentSlot::MainHand], "{}", one.path);
        }
        assert_eq!(archers, 16);
        assert_eq!(bows, 14);
        assert_eq!(sceptres, 2);
        // The two archer chiefs, which the archer branch catches: `IAmazonChief
        // extends IChiefMobEntity, IArcherAmazon`.
        assert_eq!(main_hand(Family::Amazon, Role::Chief), Some(BOW));
        assert_eq!(equipment_of(kind("amazonchief"), true), equipment_of(kind("amazon"), true));
        assert_eq!(
            equipment_of(kind("campamazonchief"), true),
            equipment_of(kind("campamazon"), true)
        );
    }

    #[test]
    fn a_pirate_archer_holds_a_bow_and_never_a_scimitar() {
        // The brief says "un pirate jamais d'arc"; the file says otherwise.
        // `IArcherPirateEntity extends IPirateEntity, IArcherMobEntity`
        // (`pirates/IArcherPirateEntity.java:5`), and `:165` is above `:181`.
        for path in ["archerpirate", "camparcherpirate", "drownedarcherpirate", "campdrownedarcherpirate"] {
            let pieces = equipment_of(kind(path), true);
            assert_eq!(pieces.len(), 1, "{path}");
            assert_eq!(pieces[0].item, BOW, "{path}");
            assert!(
                !pieces.iter().any(|piece| piece.item == SCIMITAR),
                "{path} has a scimitar"
            );
        }
        // And the four melee/captain pirates do hold one.
        for path in ["pirate", "camppirate", "chiefpirate", "drownedpirate"] {
            assert_eq!(main_hand(kind(path).family(), kind(path).role), Some(SCIMITAR), "{path}");
        }
    }

    #[test]
    fn the_five_piece_chiefs_are_the_barbarian_and_the_two_captains() {
        // The brief says "un chef porte toujours 5 pièces". Six rows do:
        // `chiefbarbarian` (`:173-180`) and the pirate captains (`:181-201`), with
        // their camps. The other six chiefs carry one.
        let mut five = Vec::new();
        let mut one = Vec::new();
        for one_kind in KINDS.iter().filter(|kind| kind.role == Role::Chief) {
            let pieces = equipment_of(one_kind, true);
            match pieces.len() {
                5 => five.push(one_kind.path),
                1 => one.push(one_kind.path),
                other => panic!("{} carries {} pieces", one_kind.path, other),
            }
        }
        assert_eq!(
            five,
            [
                "chiefbarbarian",
                "chiefpirate",
                "drownedchiefpirate",
                "campchiefbarbarian",
                "campchiefpirate",
                "campdrownedchiefpirate",
            ]
        );
        assert_eq!(
            one,
            [
                "amazonchief",
                "pharao",
                "norsemenchief",
                "campamazonchief",
                "camppharao",
                "campnorsemenchief",
            ]
        );
    }

    #[test]
    fn the_barbarian_chief_is_the_one_that_wears_chainmail() {
        // `:173-180`: the sword plus the four chainmail pieces, and no other armour
        // anywhere in the branch chain.
        let pieces = equipment_with_roll(Family::Barbarian, Role::Chief, true);
        assert_eq!(
            slots(&pieces),
            [
                EquipmentSlot::MainHand,
                EquipmentSlot::Head,
                EquipmentSlot::Chest,
                EquipmentSlot::Legs,
                EquipmentSlot::Feet,
            ]
        );
        assert_eq!(pieces[0].item, CHIEF_SWORD);
        for (piece, (item, slot)) in pieces[1..].iter().zip(CHAINMAIL) {
            assert_eq!(piece.item, item);
            assert_eq!(piece.slot, slot);
        }
        // Nothing else in the table wears chainmail.
        for one in KINDS {
            let has_mail = equipment_of(one, true)
                .iter()
                .any(|piece| piece.item.starts_with("minecraft:chainmail_"));
            assert_eq!(has_mail, one.path == "chiefbarbarian" || one.path == "campchiefbarbarian", "{}", one.path);
        }
    }

    #[test]
    fn the_pirate_captain_draws_one_of_two_sets_and_only_he_does() {
        // `:184-200`. The coin picks the set; a captain wears all four pieces of
        // one and none of the other.
        let first = pirate_armour(true);
        let second = pirate_armour(false);
        assert_eq!(
            first.map(|piece| piece.item),
            [
                "minecolonies:pirate_hat",
                "minecolonies:pirate_top",
                "minecolonies:pirate_leggins",
                "minecolonies:pirate_boots",
            ]
        );
        assert_eq!(
            second.map(|piece| piece.item),
            [
                "minecolonies:pirate_cap",
                "minecolonies:pirate_chest",
                "minecolonies:pirate_legs",
                "minecolonies:pirate_shoes",
            ]
        );
        // Same four slots, no overlap of ids.
        assert_eq!(slots(&first), slots(&second));
        for (a, b) in first.iter().zip(second.iter()) {
            assert_ne!(a.item, b.item);
            assert_eq!(a.slot, b.slot);
        }
        // Only a pirate chief adds them.
        for one in KINDS {
            let with_first = equipment_with_roll(one.family(), one.role, true);
            let with_second = equipment_with_roll(one.family(), one.role, false);
            let is_captain = one.family() == Family::Pirate && one.role == Role::Chief;
            assert_eq!(
                with_first != with_second,
                is_captain,
                "{} reacts to the coin only if it is a pirate chief",
                one.path
            );
        }
    }

    #[test]
    fn the_mummy_holds_nothing_on_either_side() {
        // No branch tests `IMeleeMobEntity` alone (`egyptians/IMeleeMummyEntity.java:8`).
        assert_eq!(equipment_for(Family::Egyptian, Role::Melee), Vec::new());
        for path in ["mummy", "campmummy"] {
            assert!(equipment_of(kind(path), true).is_empty(), "{path}");
        }
        // And it is the only Egyptian melee there is.
        let egyptian_melee: Vec<&str> = KINDS
            .iter()
            .filter(|one| one.family() == Family::Egyptian && one.role == Role::Melee)
            .map(|one| one.path)
            .collect();
        assert_eq!(egyptian_melee, ["mummy", "campmummy"]);
    }

    #[test]
    fn the_two_spearmen_hold_a_spear() {
        // `:169-172`, above the chief and pirate branches.
        for path in ["amazonspearman", "campamazonspearman"] {
            let pieces = equipment_of(kind(path), true);
            assert_eq!(pieces.len(), 1, "{path}");
            assert_eq!(pieces[0].item, SPEAR, "{path}");
            assert_eq!(pieces[0].slot, EquipmentSlot::MainHand);
        }
        assert_eq!(main_hand(Family::Amazon, Role::Spearman), Some(SPEAR));
    }

    #[test]
    fn the_five_empty_cells_answer_what_the_interface_chain_would() {
        // Four of the twenty (family, role) cells have no type; a fifth
        // (Amazon, Melee) does not either. Java's chain answers "nothing" to any
        // melee that is not one of the two named families, and "spear" to any
        // spearman at all — so a seventh family cannot silently invent equipment.
        assert_eq!(equipment_for(Family::Amazon, Role::Melee), Vec::new());
        for family in [
            Family::Amazon,
            Family::Barbarian,
            Family::Egyptian,
            Family::Norseman,
            Family::Pirate,
        ] {
            // Only the amazon has spearmen in the tree, but the branch is the
            // marker and not the family.
            if family != Family::Amazon {
                assert_eq!(main_hand(family, Role::Spearman), Some(SPEAR), "{family:?}");
            }
        }
        // And every one of the twenty cells is decided: no panic, no duplicate
        // main hand.
        for family in Family::ALL {
            for role in Role::ALL {
                let pieces = equipment_for(family, role);
                let main_hands = pieces
                    .iter()
                    .filter(|piece| piece.slot == EquipmentSlot::MainHand)
                    .count();
                assert!(main_hands <= 1, "{family:?}/{role:?}");
            }
        }
    }

    #[test]
    fn no_raider_of_the_table_has_two_main_hands_or_an_off_hand() {
        for one in KINDS {
            for first in [true, false] {
                let pieces = equipment_of(one, first);
                let mains = pieces
                    .iter()
                    .filter(|piece| piece.slot == EquipmentSlot::MainHand)
                    .count();
                assert!(mains <= 1, "{} has {} main hands", one.path, mains);
                assert!(
                    !pieces.iter().any(|piece| piece.slot == EquipmentSlot::OffHand),
                    "{} has an off-hand item, which no branch writes",
                    one.path
                );
                // Armour is all four or none: no branch writes a partial set.
                let armour = pieces
                    .iter()
                    .filter(|piece| {
                        matches!(
                            piece.slot,
                            EquipmentSlot::Head
                                | EquipmentSlot::Chest
                                | EquipmentSlot::Legs
                                | EquipmentSlot::Feet
                        )
                    })
                    .count();
                assert!(armour == 0 || armour == 4, "{} wears {} pieces", one.path, armour);
            }
        }
    }

    #[test]
    fn every_item_id_is_a_namespaced_identifier() {
        let mut seen = Vec::new();
        for family in Family::ALL {
            for role in Role::ALL {
                for piece in equipment_for(family, role) {
                    assert!(piece.item.contains(':'), "{}", piece.item);
                    assert_eq!(piece.item_id().to_string(), piece.item);
                    assert!(piece.source.starts_with("api/entity/mobs/RaiderMobUtils.java:"));
                    seen.push(piece.item);
                }
            }
        }
        for piece in pirate_armour(true) {
            assert_eq!(piece.item_id().to_string(), piece.item);
            seen.push(piece.item);
        }
        for (item, _) in MISSING_ITEMS {
            assert!(seen.contains(&item), "{item} is not handed out at all");
        }
        // Three namespaces only: the game's, and MineColonies'.
        for item in seen {
            let id = Identifier::parse(item).expect("a literal id parses");
            assert!(
                id.namespace() == "minecraft" || id.namespace() == "minecolonies",
                "{item}"
            );
        }
    }

    #[test]
    fn the_ten_mod_items_this_module_names_have_their_data_file() {
        // Compile-time proof that the ids above are the files on disk; the other
        // two are `MISSING_ITEMS` and would fail the build if `include_str!`ed.
        assert_eq!(PRESENT_MOD_ITEMS.len(), 10);
        for file in PRESENT_MOD_ITEMS {
            assert!(!file.trim().is_empty());
            assert!(file.contains("\"template\""), "an item file names its template");
        }
        assert_eq!(MISSING_ITEMS.len(), 2);
        assert_eq!(MISSING_ITEMS[0].0, CHIEF_SWORD);
        assert_eq!(MISSING_ITEMS[1].0, PHARAO_SCEPTER);
        // The eight pirate ids and the scimitar are *not* in the missing list.
        let missing: Vec<&str> = MISSING_ITEMS.iter().map(|(item, _)| *item).collect();
        assert_eq!(
            missing,
            ["minecolonies:chiefsword", "minecolonies:pharaoscepter"]
        );
        for (item, _) in PIRATE_SET_ONE.iter().chain(PIRATE_SET_TWO.iter()) {
            assert!(!missing.contains(item), "{item} exists");
        }
        assert!(!missing.contains(&SCIMITAR), "the scimitar is `iron_scimitar`");
        assert!(!missing.contains(&SPEAR));
    }

    #[test]
    fn the_scimitar_is_registered_as_iron_scimitar_in_the_java_too() {
        // `ModItemsInitializer.java:260`:
        // `new ResourceLocation(Constants.MOD_ID, "iron_scimitar")`. The brief's
        // "le port nomme l'épée iron_scimitar là où Java enregistre scimitar" is
        // false, and this test is the record of the measurement.
        assert_eq!(SCIMITAR, "minecolonies:iron_scimitar");
        assert!(!SCIMITAR.ends_with(":scimitar"));
    }

    #[test]
    fn a_camp_and_its_raid_twin_wear_the_same_thing() {
        // What makes a row a **camp** row is the class, not the name: a camp type
        // is registered with a class extending `AbstractEntityMinecoloniesMonster`
        // (`api/entity/mobs/barbarians/AbstractEntityBarbarian.java:15`) where its
        // raid twin extends `AbstractEntityMinecoloniesRaider`
        // (`api/entity/mobs/barbarians/AbstractEntityBarbarianRaider.java:15`, and
        // `drownedpirate/…:23` for both). The two blocks are separated by the
        // `// Camp Raiders` comment in `api/entity/ModEntities.java:87` and in
        // `apiimp/initializer/EntityInitializer.java:253`; the operational
        // consequence is `MobAIRegistry.java:56-57`. The `camp` prefix is a naming
        // convention that follows the split, it does not decide it.
        //
        // Equipment is per (family, role), and the two norsemen rows that differ in
        // **statistics** (§2.5) differ in nothing here: the shieldmaiden holds an
        // axe and the archer a bow on both sides. Stated so nobody "fixes" the
        // equipment of a camp to differ because its stats do.
        for one in KINDS {
            // The other side's path. Camp rows are named `<raid>` with the prefix
            // `camp`; a raid row's twin therefore has to be built, and that String
            // is the only allocation in this test. Using `one.path` on both sides
            // was this test's own bug — it compared a raid row with itself and then
            // demanded that it be a camp.
            let raid_path: &str = if one.camp {
                one.path.strip_prefix("camp").unwrap_or(one.path)
            } else {
                one.path
            };
            let camp_path = if one.camp {
                one.path.to_owned()
            } else {
                untwin(one.path)
            };
            // The twin really exists on the other side, and wears the same list.
            let raid_row = from_path(raid_path).unwrap_or_else(|| panic!("{raid_path} exists"));
            let camp_row = from_path(&camp_path).unwrap_or_else(|| panic!("{camp_path} exists"));
            assert_eq!(raid_row.path, raid_path, "no prefix on a raid path");
            assert!(!raid_row.camp, "{raid_path} is registered as a raid type");
            assert!(camp_row.camp, "{camp_path} is registered as a camp type");
            assert_eq!(
                equipment_of(raid_row, true),
                equipment_of(camp_row, true),
                "{raid_path} and {camp_path}"
            );
        }
    }

    /// `barbarian` → `campbarbarian`.
    ///
    /// A `String` and not a `&'static str`: the camp path is a *derivation* used by
    /// the test above, not a value the table stores — the table stores both rows
    /// separately, each with its own registration line.
    fn untwin(raid: &str) -> String {
        format!("camp{raid}")
    }
}
