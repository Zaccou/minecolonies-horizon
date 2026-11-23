//! The seat: which one the visitor occupies, which ones the tavern may still
//! offer, and the two ways sitting is refused.
//!
//! Java reference: `core/colony/VisitorData.java:34` (the field), `:60`, `:68` (the
//! `sit` key), `core/colony/buildings/modules/TavernBuildingModule.java:280-304`
//! (`getFreeSitPosition`) and `:122` (`!sittingPosition.equals(BlockPos.ZERO)`), and
//! `core/entity/other/SittingEntity.java:203-260` (`isSittingPosOccupied`, `sitDown`).
//!
//! **Sitting is a position, and "not sitting" is the origin.** `sittingPosition`
//! is a `BlockPos` initialised to `BlockPos.ZERO` (`:34`) and every reader compares
//! it against the origin rather than testing a flag (`TavernBuildingModule.java:122`).
//! So the record stores a position, [`Visitor::seat`] answers `None` for the origin,
//! and a seat of `{0, 0, 0}` in a save means "standing" — which is also what
//! `BlockPosUtil.read` produces when the key is absent (`BlockPosUtil.java:190-197`).
//!
//! **Two different guards, and only one of them is on the data.** `setSittingPosition`
//! validates nothing (`VisitorData.java:114-117`): a record can be written onto an
//! occupied seat, and the tavern relies on that — it removes the taken seats from its
//! own list first (`:289-296`). The refusal lives one layer down, in
//! `SittingEntity.sitDown`, which answers `false` for an occupied position
//! (`:216-219`) and `true` without moving a visitor that is already riding something
//! (`:212-215`). Both are ported, as [`Visitor::sit_at`] (unguarded) and
//! [`sit_down`] (guarded), because a port that put the guard on the data would refuse
//! saves Java accepts.
//!
//! **What is not here: the seat itself.** `sitDown` creates an invisible
//! `SittingEntity`, parks it at the block's lowest collision box and calls
//! `startRiding` (`:221-257`), and the set it checks is a static map keyed by
//! dimension (`:36`, `:203-206`). The SDK has no pose, no mount and no
//! per-dimension seat registry (`entity_ai/MANQUANT.md` §2 says the same for the AI
//! side), so this module decides **which** seat and stops there; the occupied set is
//! a value the caller passes in. `MANQUANT.md` §4 has the declarations.

use crate::entity::visitor::{Refusal, Visitor};

/// `SchematicTagConstants.TAG_SITTING` (`:11`), which `VisitorData` saves the seat
/// under (`:60`, `:68`). The tavern's blueprint tag list spells it the same way
/// (`TavernBuildingModule.java:377`), which is why the key lives here rather than in
/// a tag module: the two are one string in Java and two different things in the port
/// (a saved field, a schematic marker).
pub const KEY_SITTING: &str = "sit";
/// `BlockPos.ZERO` (`VisitorData.java:34`): the value that means "not sitting".
pub const NO_POSITION: [i32; 3] = [0, 0, 0];

impl Visitor {
    /// `getSittingPosition` (`:108-111`), with Java's own test applied: the origin is
    /// not a seat (`TavernBuildingModule.java:122`).
    pub fn seat(&self) -> Option<[i32; 3]> {
        (self.sitting != NO_POSITION).then_some(self.sitting)
    }

    /// The field as written, origin included — what `serializeNBT` saves
    /// (`VisitorData.java:60`) and what `updateEntityIfNecessary` compares against
    /// `BlockPos.ZERO` (`:134`).
    pub fn seat_field(&self) -> [i32; 3] {
        self.sitting
    }

    /// `setSittingPosition` (`:114-117`): **no guard**, exactly like Java. The seat
    /// may already be taken; [`sit_down`] is where that is refused.
    pub fn sit_at(&mut self, at: [i32; 3]) {
        self.sitting = at;
    }

    /// Leaving the seat: the field goes back to the origin, which is what a visitor
    /// that stands up leaves behind.
    pub fn stand_up(&mut self) {
        self.sitting = NO_POSITION;
    }
}

/// The positions still on offer: the tavern's own list, minus every seat a visitor
/// currently holds (`TavernBuildingModule.java:282-296`).
///
/// **Three rules, all Java's.** A seat listed twice is offered twice — Java copies
/// the tag positions into an `ArrayList` and only removes the *taken* ones (`:282`,
/// `:294`), so this function does not deduplicate either. The order is preserved:
/// the caller picks by index, and a list this function reordered would answer a
/// different seat for the same roll. And the removal is `List.remove(Object)`, which
/// takes **one** occurrence per guest: two guests on a seat the blueprint lists
/// twice leave the seat free, one guest on it leaves one copy. A `filter` would have
/// removed every copy at once and told the tavern its last stool was taken.
pub fn free_seats(seats: &[[i32; 3]], taken: &[[i32; 3]]) -> Vec<[i32; 3]> {
    let mut free = seats.to_vec();
    for held in taken {
        if let Some(index) = free.iter().position(|seat| seat == held) {
            free.remove(index);
        }
    }
    free
}

/// `getFreeSitPosition`'s decision (`:298-303`): one of the free seats, drawn by a
/// roll the caller supplies, or a named refusal.
///
/// Java returns `null` in two cases — an empty tag list (`:284-286`) and a list whose
/// every seat is taken (`:303`) — and the caller (`EntityAIVisitor.java:174`) turns
/// that null into "stay idle". The port names the case instead of handing back a
/// silent `None`: an empty tavern and a full one are different problems.
pub fn pick_seat(
    seats: &[[i32; 3]],
    taken: &[[i32; 3]],
    roll: i32,
) -> Result<[i32; 3], Refusal> {
    let free = free_seats(seats, taken);
    if free.is_empty() {
        return Err(Refusal::NoFreeSeat { seats: seats.len() });
    }
    // `positions.get(random.nextInt(positions.size()))` (`:300`): the bound is the
    // free list's size, so a roll outside it is folded back rather than indexing out.
    let bound = i32::try_from(free.len()).unwrap_or(i32::MAX);
    let index = usize::try_from(roll.rem_euclid(bound)).unwrap_or(0).min(free.len() - 1);
    Ok(free[index])
}

/// What `SittingEntity.sitDown` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two answers Java's `true` carries, the refusal is the third
pub enum Seating {
    /// The visitor is now on the seat.
    Seated,
    /// The visitor already rides something, so `sitDown` answers `true` without
    /// moving it (`SittingEntity.java:212-215`).
    AlreadySeated,
}

/// `SittingEntity.sitDown` (`:211-260`), without the entity it creates.
///
/// `occupied` is `isSittingPosOccupied(at, level)` (`:203-206`), which Java answers
/// from a static per-dimension set; `seated` is `entity.getVehicle() != null`
/// (`:212`). The order is Java's: **already riding wins over an occupied seat**,
/// which is why a visitor sitting somewhere is not told its target is taken.
pub fn sit_down(at: [i32; 3], seated: bool, occupied: bool) -> Result<Seating, Refusal> {
    if seated {
        return Ok(Seating::AlreadySeated);
    }
    if occupied {
        return Err(Refusal::SeatTaken { at });
    }
    Ok(Seating::Seated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::common;

    const LOUNGE: [i32; 3] = [4, 70, 4];
    const STOOL: [i32; 3] = [5, 70, 4];
    const BENCH: [i32; 3] = [6, 70, 4];

    #[test]
    fn the_origin_is_not_a_seat_and_a_written_one_is() {
        let mut visitor = Visitor::new(-2, "Bram");
        assert_eq!(visitor.seat(), None, "VisitorData.java:34");
        assert_eq!(visitor.seat_field(), NO_POSITION);
        visitor.sit_at(LOUNGE);
        assert_eq!(visitor.seat(), Some(LOUNGE));
        assert_eq!(
            visitor.to_compound().get(&KEY_SITTING.into()),
            Some(&common::position(LOUNGE)),
            "VisitorData.java:60 writes the field, origin or not"
        );
    }

    #[test]
    fn the_field_accepts_an_occupied_seat_because_the_data_has_no_guard() {
        // `setSittingPosition` writes whatever it is given (`VisitorData.java:114-117`):
        // the guard is one layer down, so this must not refuse.
        let mut first = Visitor::new(-2, "Bram");
        let mut second = Visitor::new(-3, "Cato");
        first.sit_at(LOUNGE);
        second.sit_at(LOUNGE);
        assert_eq!(second.seat(), Some(LOUNGE), "the tavern removes taken seats itself");
        assert_ne!(first.id(), second.id());
    }

    #[test]
    fn standing_up_puts_the_origin_back_and_the_key_is_still_written() {
        let mut visitor = Visitor::new(-2, "Bram");
        visitor.sit_at(STOOL);
        visitor.stand_up();
        assert_eq!(visitor.seat(), None);
        assert_eq!(
            visitor.to_compound().get(&KEY_SITTING.into()),
            Some(&common::position(NO_POSITION))
        );
    }

    #[test]
    fn the_taken_seats_leave_the_list_and_the_order_of_the_rest_is_kept() {
        let seats = [LOUNGE, STOOL, BENCH];
        assert_eq!(
            free_seats(&seats, &[STOOL]),
            vec![LOUNGE, BENCH],
            "TavernBuildingModule.java:289-296 removes, it does not sort"
        );
        assert_eq!(
            free_seats(&[LOUNGE, LOUNGE], &[]),
            vec![LOUNGE, LOUNGE],
            ":282 copies the tag list, duplicates and all"
        );
        assert_eq!(
            free_seats(&seats, &[LOUNGE, STOOL, BENCH]),
            Vec::<[i32; 3]>::new()
        );
        assert_eq!(free_seats(&seats, &[BENCH, LOUNGE]), vec![STOOL], "any order of taken");
    }

    #[test]
    fn one_guest_on_a_seat_listed_twice_leaves_the_other_copy_free() {
        // `positions.remove(data.getSittingPosition())` (`:294`) is `List.remove
        // (Object)`: one occurrence per guest, not every occurrence of that value.
        assert_eq!(
            free_seats(&[LOUNGE, LOUNGE], &[LOUNGE]),
            vec![LOUNGE],
            "one guest takes one stool"
        );
        assert_eq!(
            free_seats(&[LOUNGE, LOUNGE], &[LOUNGE, LOUNGE]),
            Vec::<[i32; 3]>::new(),
            "two guests take both"
        );
        // A guest recorded at the origin (standing, not sitting) removes nothing
        // unless the blueprint really lists an origin seat: `remove` finds no equal.
        assert_eq!(free_seats(&[LOUNGE], &[NO_POSITION]), vec![LOUNGE]);
    }

    #[test]
    fn a_seat_is_drawn_from_the_free_list_by_the_callers_roll() {
        let seats = [LOUNGE, STOOL];
        assert_eq!(pick_seat(&seats, &[], 0), Ok(LOUNGE), ":300");
        assert_eq!(pick_seat(&seats, &[], 1), Ok(STOOL));
        // The bound is the *free* list's size, so with one seat left every roll lands
        // on it.
        assert_eq!(pick_seat(&seats, &[LOUNGE], 0), Ok(STOOL));
        assert_eq!(pick_seat(&seats, &[LOUNGE], 1), Ok(STOOL));
        assert_eq!(pick_seat(&seats, &[LOUNGE], 99), Ok(STOOL));
    }

    #[test]
    fn no_seat_left_is_a_named_refusal_and_carries_the_lists_size() {
        let seats = [LOUNGE, STOOL];
        assert_eq!(
            pick_seat(&seats, &[LOUNGE, STOOL], 0),
            Err(Refusal::NoFreeSeat { seats: 2 }),
            ":303 answers null and the AI stays idle"
        );
        assert_eq!(
            pick_seat(&[], &[], 0),
            Err(Refusal::NoFreeSeat { seats: 0 }),
            "an empty tag list is the same null (:284-286)"
        );
        assert_eq!(Refusal::NoFreeSeat { seats: 2 }.name(), "entity.refusal.no_free_seat");
    }

    #[test]
    fn a_visitor_already_riding_is_told_nothing_even_on_a_taken_seat() {
        assert_eq!(sit_down(LOUNGE, true, true), Ok(Seating::AlreadySeated), ":212-215");
        assert_eq!(sit_down(LOUNGE, true, false), Ok(Seating::AlreadySeated));
        assert_eq!(
            sit_down(LOUNGE, false, true),
            Err(Refusal::SeatTaken { at: LOUNGE }),
            ":216-219 refuses, and the refusal names the chair"
        );
        assert_eq!(sit_down(LOUNGE, false, false), Ok(Seating::Seated));
        assert_eq!(Refusal::SeatTaken { at: LOUNGE }.name(), "entity.refusal.seat_taken");
    }
}
