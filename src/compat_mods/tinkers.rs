//! Tinkers' Construct: slime trees and modifiable tools.
//!
//! Java reference: `api/compatibility/tinkers/` — four classes, 396 lines:
//! [`SlimeTreeProxy`] (60, every absent answer), [`SlimeTreeCheck`] (129, five
//! statics that build one and ask it), [`TinkersToolProxy`] (64) and
//! [`TinkersToolHelper`] (143, five overrides plus four statics).
//!
//! [SlimeTreeProxy]: ../../../../minecolonies-src/src/main/java/com/minecolonies/api/compatibility/tinkers/SlimeTreeProxy.java
//! [SlimeTreeCheck]: ../../../../minecolonies-src/src/main/java/com/minecolonies/api/compatibility/tinkers/SlimeTreeCheck.java
//! [TinkersToolProxy]: ../../../../minecolonies-src/src/main/java/com/minecolonies/api/compatibility/tinkers/TinkersToolProxy.java
//! [TinkersToolHelper]: ../../../../minecolonies-src/src/main/java/com/minecolonies/api/compatibility/tinkers/TinkersToolHelper.java
//!
//! # The layer is inert in this snapshot, on both sides
//!
//! Every body that would read Tinkers' own classes is commented out:
//! `SlimeTreeCheck.java:32-84` holds the five real overrides as block comments,
//! `TinkersToolHelper.java:8-13` comments out six imports, and
//! `gradle/dependencies.gradle:86` and `:90` comment out the dependency itself.
//! So `SlimeTreeCheck` inherits `SlimeTreeProxy`'s bodies verbatim — the compat
//! class and the fallback are the same code — and the only difference the
//! installed side brings is `TinkersToolHelper.java:40`'s
//! `!ItemStackUtils.isEmpty(stack) && false`, which is still `false`.
//!
//! What is left is the **table**: five tags and four values. The port keeps the
//! tags (they are the sound detection), keeps the values as the neutral
//! constants below, and refuses the rest by name.
//!
//! # `-1` is a hole, not a damage
//!
//! `TinkersToolProxy.getAttackDamage` answers **`0`** when the mod is absent
//! (`TinkersToolProxy.java:43`) and `TinkersToolHelper.getAttackDamage` answers
//! **`-1`** (`TinkersToolHelper.java:52`). Two call sites use the *helper*
//! statically, so the proxy's `0` never reaches them:
//!
//! ```java
//! addDmg += TinkersToolHelper.getDamage(heldItem);          // MeleeCombatAI.java:332
//! damageToDo += TinkersToolHelper.getDamage(sword);         // EntityAIWorkNether.java:430
//! ```
//!
//! Both sit in the `else` of a `SwordItem` test, so a guard holding a pickaxe,
//! and a nether worker holding anything but a sword, lose one point of damage —
//! **whether or not Tinkers is installed**, since the static bypasses
//! `Compatibility`'s field. The field-based `Compatibility.getAttackDamage`
//! (`Compatibility.java:264-267`), the one the proxy/helper split was written
//! for, has no caller at all.
//!
//! The port therefore answers [`NO_DAMAGE`] (`0.0`), which is the *absent*
//! answer Java documents, and never `-1`: reproducing the leak would make the
//! port's guards weaker than a Horizon game with no Tinkers at all. The two
//! numbers are pinned by [`UNREAD_DAMAGE`] and a test.
//!
//! # What is answerable
//!
//! A **tag** answers completely — an item outside `tconstruct:sword` is not a
//! Tinkers sword, whatever else is true of it. A **class** (`ModifiableItem`,
//! `SlimeLeavesBlock`, `SlimeDirtBlock`) or the mod's own `ToolStack` does not:
//! those bodies are refusals, `MANQUANT.md` §2 and §3.

use super::{Installation, Presence, Refusal, ThirdParty};

/// This layer's mod.
pub const MOD: ThirdParty = ThirdParty::Tinkers;

/// One tag a Tinkers class names, with the constant it comes from.
///
/// **The id is derived, not measured.** `TinkerTags` builds each of its tags as
/// `<mod id>:<path>` with the path the constant's name spells in lower case
/// (`SLIMY_LOGS` → `slimy_logs`), which is the Forge convention every tag
/// constant in that mod follows; the mod's own source is not on this machine.
/// A wrong path therefore cannot pass silently as `true` — it can only fail to
/// contain a block that is in the real tag, and the caller sees `false` where
/// Java's proxy would have seen `false` too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The Java constant, as written in the ported source.
    pub constant: &'static str,
    /// The tag id, as the convention above spells it.
    pub id: &'static str,
    /// `file.java:line` of the `is(...)` call that reads it.
    pub source: &'static str,
}

/// `TinkerTags.Blocks.SLIMY_LOGS`: the logs of a slime tree
/// (`SlimeTreeCheck.java:35`).
pub const SLIMY_LOGS: Tag = Tag {
    constant: "TinkerTags.Blocks.SLIMY_LOGS",
    id: "tconstruct:slimy_logs",
    source: "SlimeTreeCheck.java:35",
};

/// `TinkerTags.Blocks.SLIMY_LEAVES` (`SlimeTreeCheck.java:44`).
pub const SLIMY_LEAVES: Tag = Tag {
    constant: "TinkerTags.Blocks.SLIMY_LEAVES",
    id: "tconstruct:slimy_leaves",
    source: "SlimeTreeCheck.java:44",
};

/// `TinkerTags.Blocks.SLIMY_SAPLINGS` (`SlimeTreeCheck.java:53`).
pub const SLIMY_SAPLINGS: Tag = Tag {
    constant: "TinkerTags.Blocks.SLIMY_SAPLINGS",
    id: "tconstruct:slimy_saplings",
    source: "SlimeTreeCheck.java:53",
};

/// `TinkerTags.Blocks.SLIMY_GRASS`: slime grass, the second half of the dirt test
/// (`SlimeTreeCheck.java:61`).
pub const SLIMY_GRASS: Tag = Tag {
    constant: "TinkerTags.Blocks.SLIMY_GRASS",
    id: "tconstruct:slimy_grass",
    source: "SlimeTreeCheck.java:61",
};

/// `TinkerTags.Items.SWORD`: what makes a stack a Tinkers weapon
/// (`TinkersToolHelper.java:40`).
pub const SWORD: Tag = Tag {
    constant: "TinkerTags.Items.SWORD",
    id: "tconstruct:sword",
    source: "TinkersToolHelper.java:40",
};

/// `TinkerTags.Items.HARVEST`: the fall-through of the tool test, reached only
/// for a `ModifiableItem` (`TinkersToolHelper.java:141`).
pub const HARVEST: Tag = Tag {
    constant: "TinkerTags.Items.HARVEST",
    id: "tconstruct:harvest",
    source: "TinkersToolHelper.java:141",
};

/// The leaf variant of a block that is not a slime leaf
/// (`SlimeTreeProxy.java:56-59`).
pub const NO_VARIANT: i32 = 0;

/// The attack damage Tinkers contributes when it is absent
/// (`TinkersToolProxy.java:41-44`) — **not** the helper's `-1`.
pub const NO_DAMAGE: f64 = 0.0;

/// The tool level of a stack the layer cannot rate
/// (`TinkersToolProxy.java:52-55`), which `EquipmentLevelConstants` calls the
/// hand's level (`EquipmentLevelConstants.java:14`), and which fails every
/// level-0 request (`src/jobs/tool.rs`, `ToolLevel::accepts`).
pub const NO_TOOL_LEVEL: i32 = -1;

/// What `TinkersToolHelper.getAttackDamage` answers instead of
/// [`NO_DAMAGE`] (`TinkersToolHelper.java:52`): kept as a constant only so a
/// test can pin the difference.
pub const UNREAD_DAMAGE: f64 = -1.0;

/// The four equipment kinds the tool test branches on
/// (`TinkersToolHelper.java:121-141`).
///
/// Java compares the `EquipmentTypeEntry` against `ToolType.AXE`, `SHOVEL`,
/// `PICKAXE` and `HOE`, and lets everything else fall through to the
/// `HARVEST` tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's four branches plus the fall-through
pub enum Equipment {
    /// `ToolType.AXE` + `ToolActions.AXE_DIG` (`:121`).
    Axe,
    /// `ToolType.SHOVEL` + `ToolActions.SHOVEL_DIG` (`:126`).
    Shovel,
    /// `ToolType.PICKAXE` + `ToolActions.PICKAXE_DIG` (`:131`).
    Pickaxe,
    /// `ToolType.HOE` + `ToolActions.HOE_DIG` (`:136`).
    Hoe,
    /// Any other equipment type: the `HARVEST` tag decides (`:141`).
    Other,
}

impl Equipment {
    /// The vanilla action Java tests the stack against, or `None` for
    /// [`Equipment::Other`].
    pub const fn action(self) -> Option<&'static str> {
        match self {
            Equipment::Axe => Some("ToolActions.AXE_DIG"),
            Equipment::Shovel => Some("ToolActions.SHOVEL_DIG"),
            Equipment::Pickaxe => Some("ToolActions.PICKAXE_DIG"),
            Equipment::Hoe => Some("ToolActions.HOE_DIG"),
            Equipment::Other => None,
        }
    }
}

/// The one read a slime-tree question needs.
pub trait BlockProbe {
    /// Whether the block is in `tag`.
    ///
    /// The SDK read behind it is `TagsHost::block_in_tag(BlockKey, &str)`
    /// (`crates/horizon-mod-vocab/src/host/tags.rs:17-21`): `None` when the
    /// merged tags are unavailable, `Some(false)` for a tag that is not there —
    /// which is why absence of the *tag* cannot be read as absence of the mod.
    fn block_in_tag(&self, tag: Tag) -> Option<bool>;
}

/// The two reads a tool question needs.
pub trait ToolProbe {
    /// Whether the stack is in `tag`, over `Tags::key` + `Tags::is_in_tag`
    /// (`crates/horizon-mod-vocab/src/world/tags.rs:27-42`).
    fn item_in_tag(&self, tag: Tag) -> Option<bool>;

    /// `ItemStack.isEmpty` (`ItemStackUtils.java:410`'s `!isEmpty` guard).
    fn stack_is_empty(&self) -> bool;
}

fn require(installation: Installation) -> Result<(), Refusal> {
    match installation.is(MOD) {
        Presence::Installed => Ok(()),
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
    }
}

fn tag_answer(found: Option<bool>, read: &'static str) -> Result<bool, Refusal> {
    found.ok_or(Refusal::ReadUnavailable {
        layer: MOD,
        read,
    })
}

/// `SlimeTreeCheck.isSlimeBlock` (`SlimeTreeCheck.java:21-24`):
/// `block.defaultBlockState().is(TinkerTags.Blocks.SLIMY_LOGS)` (`:35`).
pub fn slime_block(installation: Installation, probe: &impl BlockProbe) -> Result<bool, Refusal> {
    require(installation)?;
    tag_answer(probe.block_in_tag(SLIMY_LOGS), "block_in_tag")
}

/// `SlimeTreeCheck.isSlimeLeaf` (`SlimeTreeCheck.java:92-95`):
/// `is(TinkerTags.Blocks.SLIMY_LEAVES)` (`:44`). **No caller** in 1.20.1.
pub fn slime_leaves(installation: Installation, probe: &impl BlockProbe) -> Result<bool, Refusal> {
    require(installation)?;
    tag_answer(probe.block_in_tag(SLIMY_LEAVES), "block_in_tag")
}

/// `SlimeTreeCheck.isSlimeSapling` (`SlimeTreeCheck.java:103-106`):
/// `is(TinkerTags.Blocks.SLIMY_SAPLINGS)` (`:53`). **No caller** in 1.20.1.
pub fn slime_sapling(installation: Installation, probe: &impl BlockProbe) -> Result<bool, Refusal> {
    require(installation)?;
    tag_answer(probe.block_in_tag(SLIMY_SAPLINGS), "block_in_tag")
}

/// `SlimeTreeCheck.isSlimeDirtOrGrass` (`SlimeTreeCheck.java:114-117`).
///
/// Java is two answers in one (`:61`):
/// `block instanceof SlimeDirtBlock || block.defaultBlockState().is(SLIMY_GRASS)`.
/// The tag half is readable, the class half is not, so this function has
/// **three** outcomes where Java has two:
///
/// - the tag answers `true` → `Ok(true)`, and the `instanceof` cannot take it
///   back;
/// - the tag answers `false` → `Err(NoIdentifier)`: the block may still be a
///   `SlimeDirtBlock`, so `false` is not a conclusion the port may draw;
/// - the tag is unavailable → `Err(ReadUnavailable)`.
///
/// A caller that wants Java's `false` on `Err` gets "not slime grass", which is
/// what the proxy's `false` means when Tinkers is absent — but *not* what it
/// means when the mod is installed with a `SlimeDirtBlock` in hand.
pub fn slime_dirt_or_grass(
    installation: Installation,
    probe: &impl BlockProbe,
) -> Result<bool, Refusal> {
    require(installation)?;
    if tag_answer(probe.block_in_tag(SLIMY_GRASS), "block_in_tag")? {
        return Ok(true);
    }
    Err(Refusal::NoIdentifier {
        layer: MOD,
        java_class: "SlimeDirtBlock",
    })
}

/// `SlimeTreeCheck.getLeafVariant` (`SlimeTreeCheck.java:125-128`):
/// `((SlimeLeavesBlock) leaf.getBlock()).getFoliageType().ordinal()` (`:69-72`).
///
/// A Java cast and an enum ordinal: neither survives into a registry id, so the
/// port answers [`NO_VARIANT`] only when the mod is absent and refuses otherwise.
pub fn leaf_variant(installation: Installation) -> Result<i32, Refusal> {
    require(installation)?;
    Err(Refusal::NoIdentifier {
        layer: MOD,
        java_class: "SlimeLeavesBlock",
    })
}

/// `TinkersToolHelper.isTinkersSword` (`TinkersToolHelper.java:26-29`):
/// `!ItemStackUtils.isEmpty(stack) && stack.is(TinkerTags.Items.SWORD)`
/// (`:40`).
///
/// The one **fully answerable** tool question: it is a tag, and an item outside
/// `tconstruct:sword` is not a Tinkers sword whatever class it is.
pub fn is_weapon(installation: Installation, probe: &impl ToolProbe) -> Result<bool, Refusal> {
    require(installation)?;
    if probe.stack_is_empty() {
        return Ok(false);
    }
    tag_answer(probe.item_in_tag(SWORD), "is_in_tag")
}

/// `TinkersToolHelper.isTinkersTool` (`TinkersToolHelper.java:112-142`).
///
/// Java's intended body is a class test then an action test (`:116-141`):
///
/// ```text
/// if (isEmpty || !(getItem() instanceof ModifiableItem)) return false;
/// if (AXE     && canPerformAction(AXE_DIG))     return true;
/// if (SHOVEL  && canPerformAction(SHOVEL_DIG))  return true;
/// if (PICKAXE && canPerformAction(PICKAXE_DIG)) return true;
/// if (HOE) return canPerformAction(HOE_DIG);
/// return stack.is(TinkerTags.Items.HARVEST);
/// ```
///
/// Both halves are out of reach: `ModifiableItem` is a class, and
/// `ItemStack.canPerformAction` has no Horizon counterpart (`MANQUANT.md` §3).
/// Note that the `HARVEST` tag alone is **not** the answer even for
/// [`Equipment::Other`] — Java reaches it only for a `ModifiableItem`, so a
/// vanilla shovel that happened to be in that tag would still be `false`.
pub fn is_tool(installation: Installation, equipment: Equipment) -> Result<bool, Refusal> {
    require(installation)?;
    Err(Refusal::NeedsModCode {
        layer: MOD,
        java: match equipment.action() {
            Some(action) => action,
            None => "stack.is(TinkerTags.Items.HARVEST) after a ModifiableItem test",
        },
    })
}

/// `TinkersToolHelper.getDamage` (`TinkersToolHelper.java:77-80`) →
/// `getAttackDamage` (`:50-53`), which intends
/// `ToolStack.from(stack).getStats().get(ToolStats.ATTACK_DAMAGE)` (`:52`).
///
/// See the module note: the port answers [`NO_DAMAGE`], never
/// [`UNREAD_DAMAGE`].
pub fn attack_damage(installation: Installation) -> Result<f64, Refusal> {
    require(installation)?;
    Err(Refusal::NeedsModCode {
        layer: MOD,
        java: "ToolStack.from(stack).getStats().get(ToolStats.ATTACK_DAMAGE)",
    })
}

/// `TinkersToolHelper.getToolLvl` (`TinkersToolHelper.java:88-91`) →
/// `getToolLevel` (`:62-69`), which intends
/// `ToolStack.from(stack).getStats().get(ToolStats.HARVEST_TIER).getLevel()`
/// (`:68`) after a `checkTinkersBroken` guard (`:64-67`).
///
/// Absent, the level is [`NO_TOOL_LEVEL`], which the equipment check reads as
/// "the hand's level" and refuses to match a level-0 request
/// (`ModEquipmentTypes.java:205-207` → `src/jobs/tool.rs`).
pub fn tool_level(installation: Installation) -> Result<i32, Refusal> {
    require(installation)?;
    Err(Refusal::NeedsModCode {
        layer: MOD,
        java: "ToolStack.from(stack).getStats().get(ToolStats.HARVEST_TIER).getLevel()",
    })
}

/// `TinkersToolHelper.checkTinkersBroken` (`TinkersToolHelper.java:100-103`):
/// `!isEmpty && ToolDamageUtil.isBroken(stack)` (`:102`).
///
/// The only consumer Java wrote for it is
/// `Compatibility.getMiningLevelCompatibility` (`Compatibility.java:179-182`),
/// which nothing calls. Absent, the answer is `false` — "not broken", so
/// mining is allowed.
pub fn broken(installation: Installation) -> Result<bool, Refusal> {
    require(installation)?;
    Err(Refusal::NeedsModCode {
        layer: MOD,
        java: "ToolDamageUtil.isBroken(stack)",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Blocks {
        logs: Option<bool>,
        leaves: Option<bool>,
        saplings: Option<bool>,
        grass: Option<bool>,
    }

    impl Blocks {
        fn all(answer: Option<bool>) -> Self {
            Blocks {
                logs: answer,
                leaves: answer,
                saplings: answer,
                grass: answer,
            }
        }
    }

    impl BlockProbe for Blocks {
        fn block_in_tag(&self, tag: Tag) -> Option<bool> {
            match tag {
                SLIMY_LOGS => self.logs,
                SLIMY_LEAVES => self.leaves,
                SLIMY_SAPLINGS => self.saplings,
                SLIMY_GRASS => self.grass,
                _ => None,
            }
        }
    }

    struct Stack {
        in_sword: Option<bool>,
        empty: bool,
    }

    impl ToolProbe for Stack {
        fn item_in_tag(&self, _tag: Tag) -> Option<bool> {
            self.in_sword
        }
        fn stack_is_empty(&self) -> bool {
            self.empty
        }
    }

    fn installed() -> Installation {
        Installation::scan([MOD.id()])
    }

    #[test]
    fn the_ids_follow_the_tag_convention_they_claim() {
        for tag in [SLIMY_LOGS, SLIMY_LEAVES, SLIMY_SAPLINGS, SLIMY_GRASS, SWORD, HARVEST] {
            let path = tag.constant.rsplit('.').next().expect("a constant has a name");
            let expected = format!("tconstruct:{}", path.to_lowercase());
            assert_eq!(tag.id, expected, "{}", tag.constant);
            assert!(tag.source.contains(".java:"), "{}", tag.constant);
        }
        // The mod id is the one `discoverModCompat` tests.
        assert!(SLIMY_LOGS.id.starts_with("tconstruct:"));
        assert_eq!(MOD.id(), "tconstruct");
    }

    #[test]
    fn the_two_damage_numbers_are_pinned() {
        // The proxy's answer, and the helper's, which is a gutted body.
        assert_eq!(NO_DAMAGE, 0.0);
        assert_eq!(UNREAD_DAMAGE, -1.0);
        assert_ne!(NO_DAMAGE, UNREAD_DAMAGE);
        // The hand's tool level, which `jobs::tool::TOOL_LEVEL_HAND` also is.
        assert_eq!(NO_TOOL_LEVEL, -1);
        assert_eq!(NO_VARIANT, 0);
    }

    #[test]
    fn without_tinkers_every_slime_question_answers_its_neutral() {
        let blocks = Blocks::all(Some(true));
        let absent = Installation::NONE;
        for answer in [
            slime_block(absent, &blocks),
            slime_leaves(absent, &blocks),
            slime_sapling(absent, &blocks),
        ] {
            assert_eq!(answer, Err(Refusal::ModAbsent(MOD)));
        }
        // Java's proxy answers `false` for all of them.
        assert!(!slime_block(absent, &blocks).unwrap_or(false));
        assert_eq!(leaf_variant(absent), Err(Refusal::ModAbsent(MOD)));
        assert_eq!(leaf_variant(absent).unwrap_or(NO_VARIANT), 0);
    }

    #[test]
    fn a_slime_log_answers_from_the_tag() {
        let blocks = Blocks {
            logs: Some(true),
            ..Blocks::all(Some(false))
        };
        assert_eq!(slime_block(installed(), &blocks), Ok(true));
        assert_eq!(slime_leaves(installed(), &blocks), Ok(false));
        assert_eq!(slime_sapling(installed(), &blocks), Ok(false));
    }

    #[test]
    fn an_unavailable_tag_is_not_a_no() {
        let blocks = Blocks::all(None);
        for answer in [
            slime_block(installed(), &blocks),
            slime_leaves(installed(), &blocks),
            slime_sapling(installed(), &blocks),
        ] {
            assert_eq!(
                answer,
                Err(Refusal::ReadUnavailable {
                    layer: MOD,
                    read: "block_in_tag"
                })
            );
        }
    }

    #[test]
    fn slime_grass_settles_the_dirt_question_but_its_absence_does_not() {
        let grass = Blocks {
            grass: Some(true),
            ..Blocks::all(Some(false))
        };
        assert_eq!(slime_dirt_or_grass(installed(), &grass), Ok(true));

        let not_grass = Blocks::all(Some(false));
        // A `SlimeDirtBlock` is not in `SLIMY_GRASS`, so `false` is not an answer.
        assert_eq!(
            slime_dirt_or_grass(installed(), &not_grass),
            Err(Refusal::NoIdentifier {
                layer: MOD,
                java_class: "SlimeDirtBlock"
            })
        );

        let unreadable = Blocks::all(None);
        assert_eq!(
            slime_dirt_or_grass(installed(), &unreadable),
            Err(Refusal::ReadUnavailable {
                layer: MOD,
                read: "block_in_tag"
            })
        );
        assert_eq!(
            slime_dirt_or_grass(Installation::NONE, &not_grass),
            Err(Refusal::ModAbsent(MOD))
        );
    }

    #[test]
    fn a_leaf_variant_is_never_invented() {
        assert_eq!(
            leaf_variant(installed()),
            Err(Refusal::NoIdentifier {
                layer: MOD,
                java_class: "SlimeLeavesBlock"
            })
        );
    }

    #[test]
    fn a_sword_is_a_tag_and_an_empty_stack_is_never_one() {
        let sword = Stack {
            in_sword: Some(true),
            empty: false,
        };
        assert_eq!(is_weapon(installed(), &sword), Ok(true));

        let pick = Stack {
            in_sword: Some(false),
            empty: false,
        };
        assert_eq!(is_weapon(installed(), &pick), Ok(false));

        // `!ItemStackUtils.isEmpty(stack) && ...` — the empty stack short-circuits.
        let empty = Stack {
            in_sword: Some(true),
            empty: true,
        };
        assert_eq!(is_weapon(installed(), &empty), Ok(false));

        assert_eq!(
            is_weapon(Installation::NONE, &sword),
            Err(Refusal::ModAbsent(MOD))
        );
    }

    #[test]
    fn an_unavailable_item_tag_is_not_a_no_either() {
        let stack = Stack {
            in_sword: None,
            empty: false,
        };
        assert_eq!(
            is_weapon(installed(), &stack),
            Err(Refusal::ReadUnavailable {
                layer: MOD,
                read: "is_in_tag"
            })
        );
    }

    #[test]
    fn the_four_equipment_kinds_name_their_vanilla_action() {
        assert_eq!(Equipment::Axe.action(), Some("ToolActions.AXE_DIG"));
        assert_eq!(Equipment::Shovel.action(), Some("ToolActions.SHOVEL_DIG"));
        assert_eq!(
            Equipment::Pickaxe.action(),
            Some("ToolActions.PICKAXE_DIG")
        );
        assert_eq!(Equipment::Hoe.action(), Some("ToolActions.HOE_DIG"));
        assert_eq!(Equipment::Other.action(), None);
    }

    #[test]
    fn a_tinkers_tool_is_refused_for_every_kind() {
        for equipment in [
            Equipment::Axe,
            Equipment::Shovel,
            Equipment::Pickaxe,
            Equipment::Hoe,
            Equipment::Other,
        ] {
            match is_tool(installed(), equipment) {
                Err(Refusal::NeedsModCode { layer, java }) => {
                    assert_eq!(layer, MOD);
                    assert!(!java.is_empty());
                }
                other => panic!("{equipment:?} should be refused, got {other:?}"),
            }
        }
        // Even the tag fall-through is not enough on its own.
        assert_eq!(
            is_tool(installed(), Equipment::Other),
            Err(Refusal::NeedsModCode {
                layer: MOD,
                java: "stack.is(TinkerTags.Items.HARVEST) after a ModifiableItem test"
            })
        );
        assert_eq!(
            is_tool(Installation::NONE, Equipment::Pickaxe),
            Err(Refusal::ModAbsent(MOD))
        );
    }

    #[test]
    fn damage_and_level_are_refused_when_the_mod_is_there() {
        assert!(matches!(
            attack_damage(installed()),
            Err(Refusal::NeedsModCode { .. })
        ));
        assert!(matches!(
            tool_level(installed()),
            Err(Refusal::NeedsModCode { .. })
        ));
        assert!(matches!(
            broken(installed()),
            Err(Refusal::NeedsModCode { .. })
        ));
        assert_eq!(attack_damage(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        assert_eq!(tool_level(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
        assert_eq!(broken(Installation::NONE), Err(Refusal::ModAbsent(MOD)));
    }

    #[test]
    fn the_port_never_contributes_the_helper_leak() {
        // With the mod there is no answer, and the neutral a caller falls back to
        // is the proxy's 0 — never the helper's -1 that `MeleeCombatAI.java:332`
        // adds to a guard's damage.
        let with_mod = attack_damage(installed());
        assert!(matches!(with_mod, Err(Refusal::NeedsModCode { .. })));
        assert_eq!(with_mod.unwrap_or(NO_DAMAGE), 0.0);
        assert_ne!(with_mod.unwrap_or(NO_DAMAGE), UNREAD_DAMAGE);
        // Following the neutral on both installs gives the same number, which is
        // what the two `+=` sites do not do.
        assert_eq!(
            attack_damage(Installation::NONE).unwrap_or(NO_DAMAGE),
            with_mod.unwrap_or(NO_DAMAGE)
        );
    }
}
