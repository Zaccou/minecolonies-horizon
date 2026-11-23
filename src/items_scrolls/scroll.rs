//! La classe mère des parchemins : la durée, l'enregistrement sur une hutte, et les
//! deux refus d'un parchemin qu'on utilise.
//!
//! Référence Java : `AbstractItemScroll.java` (189 lignes). Six de ses méthodes sont des
//! branchements (`use`, `useOn`, `finishUsingItem`) et deux des constantes ; ce qui est
//! décidé tient en trois questions :
//!
//! | Question | Java |
//! | --- | --- |
//! | ce parchemin a-t-il besoin d'une colonie ? | `needsColony` (`:87-90`, `:147`) |
//! | quelles clés écrit-il sur la hutte cliquée ? | `useOn` (`:118-140`) |
//! | a-t-il le droit d'être utilisé ? | `finishUsingItem` (`:66-95`) |
//!
//! **L'ordre des questions de `finishUsingItem` est la règle.** Java demande d'abord si
//! le parchemin a besoin d'une colonie (`:76-79`) — `ItemScrollBuff` et
//! `ItemScrollHighlight` répondent non et passent directement, sans lire la pile) — puis
//! lit la colonie (`:81-86`), puis le droit (`:88-92`). Un parchemin sans colonie est
//! donc refusé **avant** qu'on parle de permission, et c'est ce qui rend le message utile
//! : « enregistre-moi d'abord » plutôt que « tu n'as pas le droit ».
//!
//! **`getColony` confond deux situations et le port les sépare.** Java rend `null` pour
//! une pile sans clé (`:166-169`) comme pour un identifiant de colonie qui ne résout plus
//! (`:171`), et les deux mènent au même `MESSAGE_SCROLL_NEED_COLONY` (`:84`). Le port
//! nomme « pas enregistré » et « colonie disparue » séparément, parce que le remède n'est
//! pas le même : reprendre le parchemin sur une hutte, ou retrouver la colonie.
//!
//! **Deux défauts mesurés dans la source, et ce que le port en fait.**
//!
//! 1. `useOn` déréférence `buildingTe.getColony().getName()` sans vérifier qu'une colonie
//!    soit là (`:135`) — un `TileEntityColonyBuilding` détaché de sa colonie fait planter
//!    l'item. `ItemColonySign` vérifie, lui (`:70`). Le port refuse :
//!    [`UseOn::NoColonyThere`].
//! 2. `finishUsingItem` ne rend pas la pile quand il refuse : elle n'est pas consommée,
//!    mais Java ne le dit nulle part — les trois `return itemStack` de `:72`, `:85` et
//!    `:91` sont muets. Le port répond `Err` et laisse l'appelant ne pas dépenser la pile ;
//!    c'est le seul contrat qui ne peut pas être oublié.

use crate::colony::permissions::{Action, Refusal as PermissionRefusal};
use crate::colony::Colony;
use mod_api::Compound;

use super::tag::{self, Registration};

/// `AbstractItemScroll.getUseDuration` (`:55-58`), thirty-two ticks — the time a bow is
/// drawn, which is what `getUseAnimation` answers (`:61-64`): the scroll is used by
/// holding the button, not by clicking.
///
/// `ItemScrollColonyAreaTP` overrides it to `64` (`:45-48`); the other three keep 32.
pub const USE_DURATION: i32 = 32;

/// `AbstractItemScroll.getUseAnimation` (`:61-64`): `UseAnim.BOW`.
pub const USE_ANIMATION: &str = "bow";

/// `MESSAGE_SCROLL_NEED_COLONY` (`api/util/constant/TranslationConstants.java:630`), sent
/// on the **action bar** (`displayClientMessage(..., true)`, `:84`).
pub const MSG_NEED_COLONY: &str = "minecolonies.scroll.needcolony";

/// `MESSAGE_SCROLL_NO_PERMISSION` (`:628`), sent in **chat** (`MessageUtils.format(...)`,
/// `:90`). Two channels for two refusals: the port keeps both keys apart because a
/// caller that mixes them sends the wrong line to the wrong place.
pub const MSG_NO_PERMISSION: &str = "minecolonies.scroll.nopermission";

/// `MESSAGE_SCROLL_REGISTERED` (`:626`), the confirmation of a successful `useOn`
/// (`:135`).
pub const MSG_REGISTERED: &str = "minecolonies.scroll.registered";

/// Whether a scroll needs a colony, i.e. Java's `needsColony()`.
///
/// `ItemScrollColonyAreaTP` answers yes (`:86-90`), `ItemScrollColonyTP` too, and the
/// three others answer no (`ItemScrollHighlight.java:240-244`, `ItemScrollBuff.java:355-359`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: a scroll either registers on a colony or does not
pub enum Needs {
    /// `needsColony() == true`: no colony, no use, and the hut it is clicked on is
    /// recorded.
    Colony,
    /// `needsColony() == false`: the stack is never read and never written.
    Nothing,
}

/// Why a scroll may not be used.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: three ways a scroll is spent badly, one of them Java's own bool
pub enum Refusal {
    /// The stack names no colony at all, with the tag's own reason.
    NotRegistered { reason: tag::Refusal },
    /// The stack names a colony that is no longer there: `getColony` answers `null`
    /// (`:171`) where the stack is perfectly readable.
    ColonyGone { colony: i32, dimension: String },
    /// The colony is there and the rank does not carry `RIGHTCLICK_BLOCK`
    /// (`:88`, `Action.RIGHTCLICK_BLOCK`). The colony module owns the rule; this
    /// module owns the consequence — the scroll is not spent.
    LacksPermission(PermissionRefusal),
}

impl Refusal {
    /// A stable name, for a log line or a test.
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NotRegistered { .. } => "scrolls.scroll.not_registered",
            Refusal::ColonyGone { .. } => "scrolls.scroll.colony_gone",
            Refusal::LacksPermission(_) => "scrolls.scroll.lacks_permission",
        }
    }

    /// The translation key the player is told, `None` for a refusal Java says nothing
    /// about. Every one of the three has a line.
    pub fn message(&self) -> Option<&'static str> {
        match self {
            Refusal::NotRegistered { .. } => Some(MSG_NEED_COLONY),
            Refusal::ColonyGone { .. } => Some(MSG_NEED_COLONY),
            Refusal::LacksPermission(_) => Some(MSG_NO_PERMISSION),
        }
    }
}

/// May this scroll be used, and on which colony? `finishUsingItem`
/// (`AbstractItemScroll.java:66-95`), in its own order.
///
/// `resolve` is the caller's lookup — `Manager::record_in(&dimension, id)`, which is
/// `IColonyManager.getColonyByDimension` (`:171`) — and it is asked **once**, so a caller
/// cannot resolve the colony with one rule and grant with another.
///
/// The three answers:
///
/// - `Ok(None)` for a scroll that needs no colony: nothing was read, which is what Java
///   does at `:76-79` and why a buff scroll works with no colony in sight;
/// - `Ok(Some(colony))` — the scroll may act, and this is the colony it acts on;
/// - `Err`, which is the whole point: the caller must not spend the stack.
pub fn may_use<'a>(
    needs: Needs,
    data: &Compound,
    player: u128,
    resolve: impl FnOnce(i32, &str) -> Option<&'a Colony>,
) -> Result<Option<&'a Colony>, Refusal> {
    if needs == Needs::Nothing {
        return Ok(None);
    }
    let registration = tag::registration(data).map_err(|reason| Refusal::NotRegistered { reason })?;
    let colony = resolve(registration.colony, &registration.dimension).ok_or_else(|| {
        Refusal::ColonyGone {
            colony: registration.colony,
            dimension: registration.dimension.clone(),
        }
    })?;
    // `colony.getPermissions().hasPermission(player, Action.RIGHTCLICK_BLOCK)` (`:88-92`).
    colony
        .may(player, Action::RightClickBlock)
        .map_err(Refusal::LacksPermission)?;
    Ok(Some(colony))
}

/// What a shift-right-click on a block does to the stack: `useOn`
/// (`AbstractItemScroll.java:118-140`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: PASS, SUCCESS with nothing, the Java crash, or the write
pub enum UseOn {
    /// Not the scroll's business: Java answers `PASS` when the click is not sneaking or
    /// when the scroll needs no colony (`:122-125`). The block then does its own thing.
    Pass,
    /// The click is ours and the block is not a colony building: Java answers `SUCCESS`
    /// (`:139`) having written nothing. The click is swallowed — a hut block whose block
    /// entity is not a `TileEntityColonyBuilding` cannot be registered on, and the player
    /// is not told.
    NotAColonyBuilding { at: [i32; 3] },
    /// A colony building with **no colony**: Java crashes on `buildingTe.getColony()
    /// .getName()` (`:135`). The port names it and writes nothing.
    NoColonyThere { at: [i32; 3] },
    /// The four keys are written (`:132-136`).
    Registered(Registration),
}

/// Register a scroll on the hut that was clicked.
///
/// The keys and their order are Java's: colony, dimension, building position, cached
/// name. The dimension is the **colony's**, not the player's — Java reads it off the
/// block entity's colony (`:133`), which is what lets a scroll registered in the Nether
/// still work in the Overworld.
pub fn use_on(needs: Needs, sneaking: bool, clicked: Option<&Colony>, at: [i32; 3]) -> UseOn {
    if !sneaking || needs == Needs::Nothing {
        return UseOn::Pass;
    }
    let Some(colony) = clicked else {
        return UseOn::NotAColonyBuilding { at };
    };
    if colony.id == 0 {
        // A block entity whose colony id is zero is one whose colony is gone; Java has
        // no such test because it holds a live object, and the port's records are ids.
        return UseOn::NoColonyThere { at };
    }
    UseOn::Registered(Registration {
        colony: colony.id,
        dimension: colony.dimension.clone(),
        building: Some(at),
        name: Some(colony.name.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::permissions::Rank;
    use mod_api::Tag;

    fn colony() -> Colony {
        Colony::new(3, "Auberge", "minecraft:overworld", [0, 64, 0], 1)
    }

    fn registered() -> Compound {
        let mut data = Compound::new();
        tag::write(
            &mut data,
            &Registration {
                colony: 3,
                dimension: "minecraft:overworld".to_owned(),
                building: Some([10, 64, 10]),
                name: Some("Auberge".to_owned()),
            },
        );
        data
    }

    #[test]
    fn the_scroll_is_held_like_a_bow_for_thirty_two_ticks() {
        assert_eq!(USE_DURATION, 32);
        assert_eq!(USE_ANIMATION, "bow");
        // `ItemScrollColonyAreaTP` draws twice as long; the other three do not.
        assert_eq!(super::super::area_tp::USE_DURATION, 64);
    }

    #[test]
    fn a_scroll_that_needs_no_colony_reads_nothing_at_all() {
        // A stack that would be refused as "not registered" proves the read never ran.
        let empty = Compound::new();
        let answer = may_use(Needs::Nothing, &empty, 1, |_, _| None);
        assert_eq!(answer.err(), None);
        assert_eq!(may_use(Needs::Nothing, &empty, 1, |_, _| None).ok(), Some(None));
    }

    #[test]
    fn an_unregistered_scroll_is_refused_with_its_tag_reason() {
        let empty = Compound::from([("colony".into(), Tag::Int(3))]);
        let answer = may_use(Needs::Colony, &empty, 1, |_, _| None);
        assert_eq!(
            answer.err(),
            Some(Refusal::NotRegistered { reason: tag::Refusal::NoDimension { colony: 3 } })
        );
        // And the player is told to register first, not that they lack a right.
        assert_eq!(Refusal::NotRegistered { reason: tag::Refusal::NoColony }.message(), Some(MSG_NEED_COLONY));
    }

    #[test]
    fn a_scroll_naming_a_colony_that_is_gone_is_refused_apart_from_a_blank_one() {
        let data = registered();
        let answer = may_use(Needs::Colony, &data, 1, |_, _| None);
        assert_eq!(
            answer.err(),
            Some(Refusal::ColonyGone {
                colony: 3,
                dimension: "minecraft:overworld".to_owned()
            })
        );
        assert_eq!(Refusal::ColonyGone { colony: 3, dimension: String::new() }.name(), "scrolls.scroll.colony_gone");
    }

    #[test]
    fn a_stranger_is_refused_and_a_friend_is_not() {
        let mut village = colony();
        let data = registered();
        village.members.set(2, Rank::Friend);
        // Player 9 is not a member: the effective rank is Neutral, which has no
        // RIGHTCLICK_BLOCK (`Permissions.java:173-219`).
        let refused = may_use(Needs::Colony, &data, 9, |_, _| Some(&village));
        match refused {
            Err(Refusal::LacksPermission(PermissionRefusal::LacksAction { rank, action })) => {
                assert_eq!(rank, Rank::Neutral);
                assert_eq!(action, Action::RightClickBlock);
            }
            other => panic!("expected a named permission refusal, got {other:?}"),
        }
        // A friend carries the bit (`own_bits`, `Rank::Friend`).
        assert_eq!(
            may_use(Needs::Colony, &data, 2, |_, _| Some(&village)).map(|found| found.map(|c| c.id)),
            Ok(Some(3))
        );
    }

    #[test]
    fn the_lookup_is_asked_once_and_with_the_dimension_the_stack_names() {
        let data = registered();
        let mut asked = None;
        let answer = may_use(Needs::Colony, &data, 1, |id, dimension| {
            asked = Some((id, dimension.to_owned()));
            None
        });
        assert!(answer.is_err());
        assert_eq!(asked, Some((3, "minecraft:overworld".to_owned())));
    }

    #[test]
    fn a_click_that_is_not_sneaking_or_not_ours_is_let_through() {
        let village = colony();
        assert_eq!(use_on(Needs::Colony, false, Some(&village), [1, 2, 3]), UseOn::Pass);
        assert_eq!(use_on(Needs::Nothing, true, Some(&village), [1, 2, 3]), UseOn::Pass);
    }

    #[test]
    fn a_sneaking_click_on_a_block_that_is_not_a_hut_writes_nothing() {
        assert_eq!(
            use_on(Needs::Colony, true, None, [1, 2, 3]),
            UseOn::NotAColonyBuilding { at: [1, 2, 3] }
        );
    }

    #[test]
    fn a_hut_with_no_colony_is_named_instead_of_crashing() {
        // Java dereferences `buildingTe.getColony().getName()` without a test (`:135`).
        let mut detached = colony();
        detached.id = 0;
        assert_eq!(
            use_on(Needs::Colony, true, Some(&detached), [4, 5, 6]),
            UseOn::NoColonyThere { at: [4, 5, 6] }
        );
    }

    #[test]
    fn registering_writes_the_four_keys_on_the_stack() {
        let village = colony();
        let UseOn::Registered(registration) = use_on(Needs::Colony, true, Some(&village), [7, 64, -2])
        else {
            panic!("a sneaking click on a colony building registers");
        };
        assert_eq!(
            registration,
            Registration {
                colony: 3,
                dimension: "minecraft:overworld".to_owned(),
                building: Some([7, 64, -2]),
                name: Some("Auberge".to_owned()),
            }
        );
        let mut data = Compound::new();
        tag::write(&mut data, &registration);
        // The registered stack is then accepted by the gate, on the same colony.
        assert_eq!(
            may_use(Needs::Colony, &data, 1, |_, _| Some(&village)).map(|found| found.map(|c| c.id)),
            Ok(Some(3))
        );
    }
}
