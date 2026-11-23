//! Chisels & Bits: the layer Java never installs.
//!
//! Java reference: `api/compatibility/candb/` — two classes, 113 lines:
//! `AbstractChiselAndBitsProxy` (47, three absent answers) and
//! `ChiselAndBitsCheck` (66, three statics that build one and ask it).
//!
//! # There is no detection, and that is the finding
//!
//! `CompatibilityManager.discoverModCompat()` (`CompatibilityManager.java:819-834`)
//! tests three mods — `resourcefulbees`, `tconstruct`, `dynamictrees` — and
//! **not** `chiselsandbits`. No compat class is installed for it, no proxy field
//! exists in `Compatibility.java:166-170`, and `GeneralBlockPlacementHandler`
//! calls the **concrete** `ChiselAndBitsCheck` statics
//! (`GeneralBlockPlacementHandler.java:105`), so what always runs is:
//!
//! ```java
//! public boolean checkForChiselAndBitsBlock(@NotNull final BlockState blockState) { return false; }   // :49-53
//! ```
//!
//! The class asks a mod that is never looked for. Two consequences, both real:
//!
//! - `isChiselAndBitsBlock` is `false` for every block, so
//!   `GeneralBlockPlacementHandler.getRequiredItems` (`:97-107`) always adds
//!   the block itself to the required items — a chiselled block is requested as
//!   a whole block, never as its bits;
//! - `isChiselAndBitsTileEntity` and `getBitStacks` have **no caller** anywhere
//!   in the 1.20.1 tree, so the bits path was never written at the call site
//!   either.
//!
//! # Unlike Tinkers, nothing survives to port
//!
//! The Tinkers layer at least keeps its intended bodies as comments
//! (`SlimeTreeCheck.java:32-84`). This one imports no `chiselsandbits` class at
//! all: the ported source does not say what a chiselled block is, so the port
//! cannot even name the id it would compare. [`Refusal::NoIdentifier`] carries
//! that, and `MANQUANT.md` §2 keeps the hole — with the two ids that would have
//! to be written down first.

use super::{Installation, Presence, Refusal, ThirdParty};

/// This layer's mod.
pub const MOD: ThirdParty = ThirdParty::ChiselAndBits;

/// One bit stack the block entity would hand back, before the item is named.
///
/// Java's `getChiseledStacks` answers `List<ItemStack>`
/// (`ChiselAndBitsCheck.java:61-65`) — one stack per material stored in the
/// chiselled block. The port keeps the shape, not the contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitStack {
    /// How many bits of one material (`ItemStack.getCount`).
    pub count: u32,
}

/// `ChiselAndBitsCheck.isChiselAndBitsBlock` (`ChiselAndBitsCheck.java:33-36`,
/// body at `:49-53`): **always `false`**.
///
/// Called once, at `GeneralBlockPlacementHandler.java:105`, to decide whether
/// the blueprint's block item itself is required. With the layer inert it
/// always is — which is Java's behaviour and the port's neutral.
pub fn is_chiselled_block(installation: Installation) -> Result<bool, Refusal> {
    refuse_bool(installation, "the chiselled block")
}

/// `ChiselAndBitsCheck.isChiselAndBitsTileEntity`
/// (`ChiselAndBitsCheck.java:22-25`, body at `:55-59`): **always `false`**, and
/// **no caller** in the 1.20.1 tree.
pub fn is_chiselled_entity(installation: Installation) -> Result<bool, Refusal> {
    refuse_bool(installation, "the chiselled block entity")
}

/// `ChiselAndBitsCheck.getBitStacks` (`ChiselAndBitsCheck.java:44-47`, body at
/// `:61-65`): **always an empty list**, and **no caller**.
///
/// The neutral a caller falls back to is the empty list, exactly what Java
/// returns for every block entity.
pub fn bit_stacks(installation: Installation) -> Result<Vec<BitStack>, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NoIdentifier {
            layer: MOD,
            java_class: "the block entity's bit inventory",
        }),
    }
}

/// The one refusal the two boolean questions share.
///
/// **Installed changes nothing.** A `chiselsandbits` package in the mod list
/// would not install a compat class (there is no row for it), and the port must
/// not invent one: the answer stays "no identifier", with the layer named.
fn refuse_bool(installation: Installation, what: &'static str) -> Result<bool, Refusal> {
    match installation.is(MOD) {
        Presence::Absent => Err(Refusal::ModAbsent(MOD)),
        Presence::Installed => Err(Refusal::NoIdentifier {
            layer: MOD,
            java_class: what,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed() -> Installation {
        Installation::scan([MOD.id()])
    }

    #[test]
    fn the_layer_is_named_it_has_no_install_row() {
        assert_eq!(MOD.id(), "chiselsandbits");
        // `mods.toml:86-92` names `dynamictrees` and none of the other three;
        // `discoverModCompat` names three, and this is not one of them.
        assert!(!super::super::DETECTIONS
            .iter()
            .any(|detection| detection.layer == MOD));
    }

    #[test]
    fn without_the_mod_all_three_answer_their_neutral() {
        assert_eq!(
            is_chiselled_block(Installation::NONE),
            Err(Refusal::ModAbsent(MOD))
        );
        assert_eq!(
            is_chiselled_entity(Installation::NONE),
            Err(Refusal::ModAbsent(MOD))
        );
        assert_eq!(
            bit_stacks(Installation::NONE),
            Err(Refusal::ModAbsent(MOD))
        );
        // Java's bodies: `false`, `false`, `Collections.emptyList()`.
        assert!(!is_chiselled_block(Installation::NONE).unwrap_or(false));
        assert!(!is_chiselled_entity(Installation::NONE).unwrap_or(false));
        assert!(bit_stacks(Installation::NONE).unwrap_or_default().is_empty());
    }

    #[test]
    fn with_the_mod_installed_the_answer_does_not_become_a_detection() {
        // The whole point of the layer: no row in `discoverModCompat` means a
        // chiselsandbits package changes nothing, and `false` is still not a
        // value the port may answer — the question was never asked in Java.
        for answer in [
            is_chiselled_block(installed()),
            is_chiselled_entity(installed()),
            bit_stacks(installed()).map(|stacks| !stacks.is_empty()),
        ] {
            assert!(matches!(
                answer,
                Err(Refusal::NoIdentifier {
                    layer: MOD,
                    ..
                })
            ));
            assert_ne!(answer, Ok(false));
        }
    }

    #[test]
    fn the_refusal_names_which_question_it_was() {
        assert!(matches!(
            is_chiselled_block(installed()),
            Err(Refusal::NoIdentifier {
                java_class: "the chiselled block",
                ..
            })
        ));
        assert!(matches!(
            is_chiselled_entity(installed()),
            Err(Refusal::NoIdentifier {
                java_class: "the chiselled block entity",
                ..
            })
        ));
        assert!(matches!(
            bit_stacks(installed()),
            Err(Refusal::NoIdentifier {
                java_class: "the block entity's bit inventory",
                ..
            })
        ));
    }

    #[test]
    fn a_bit_stack_keeps_a_count_and_nothing_else() {
        let one = BitStack { count: 4096 };
        assert_eq!(one.count, 4096);
        // 4 096 is one full block of bits: the unit a chiselled block stores.
        assert_eq!(one.count / 4096, 1);
        assert!(Vec::<BitStack>::new().is_empty());
    }
}
