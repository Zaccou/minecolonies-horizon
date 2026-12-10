//! The cook's customer queue: who is waiting to eat, and where they may sit.
//!
//! Java reference: `core/colony/buildings/workerbuildings/BuildingCook.java`.
//! Two of its states live here — the `customers` set (`:77`) and the sitting
//! positions a customer is sent to (`getNextSittingPosition`, `:84-136`).
//! Nothing here calls the colony, the world or the random generator: the queue
//! is a value, and the sitting choice takes its three lists, the weather, the
//! occupation test and the draw as arguments.
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the waiting customers | `customers: IntSet` (`:77`) | [`CustomerQueue`] |
//! | a customer joins, once | `storeCustomer`'s `customers.add(...)` (`:252`) | [`CustomerQueue::store_customer`] |
//! | the queue on disk | `serializeNBT`/`deserializeNBT` (`:180-199`) | [`CustomerQueue::to_compound`], [`CustomerQueue::from_compound`] |
//! | where to sit next | `getNextSittingPosition` (`:84-136`) | [`CustomerQueue::next_sitting_position`] |
//!
//! **The compatibility scan is not ported.** When the queue is empty, Java's
//! `storeCustomer` first scans every building of the colony for the nearest
//! other cook and moves their assigned citizens into that cook's queue
//! (`:210-252`). That is a call to the colony, outside this ticket's scope:
//! [`CustomerQueue::store_customer`] only records the customer it is given,
//! and whoever wires the queue to a colony owes the scan.
//!
//! **Pure and ordered.** Java iterates its `IntArraySet` in insertion order
//! (`:77`), and this queue keeps that order in a `Vec`. One divergence is
//! admitted, on purpose: removing from a fastutil `IntArraySet` moves the
//! **last** element into the freed slot, so the survivors' iteration order
//! changes; removing from a `Vec` shifts the tail left and the survivors keep
//! their arrival order. The queue therefore answers "who arrived in which
//! order among those still waiting", which `IntArraySet` does not quite say
//! after a removal — the set of waiting customers is the same either way.

use mod_api::{Compound, Tag};

/// `TAG_CUSTOMER` (`api/util/constant/NbtTagConstants.java:106`): the key of
/// the customer list in the saved compound.
pub const TAG_CUSTOMER: &str = "customer";

/// The number of draws `getNextSittingPosition` makes before giving up
/// (`:99-101`, "Three attempts").
pub const SITTING_ATTEMPTS: usize = 3;

/// The cook's waiting customers (`customers`, `BuildingCook.java:77`), in
/// arrival order. A customer is held at most once: the Java set refuses a
/// second copy, and [`store_customer`](CustomerQueue::store_customer) does
/// the same check itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomerQueue {
    customers: Vec<i32>,
}

impl CustomerQueue {
    /// An empty queue: nobody waiting.
    pub fn new() -> CustomerQueue {
        CustomerQueue::default()
    }

    /// The waiting customers, in arrival order.
    pub fn customers(&self) -> &[i32] {
        &self.customers
    }

    /// Add `id` to the queue (`customers.add(...)` in `storeCustomer`,
    /// `:252`): a customer already waiting is not added twice, so storing the
    /// same customer again changes nothing.
    pub fn store_customer(&mut self, id: i32) {
        if !self.customers.contains(&id) {
            self.customers.push(id);
        }
    }

    /// Take `id` out of the queue, answering whether it was waiting.
    ///
    /// The survivors keep their arrival order — the admitted divergence from
    /// `IntArraySet` stated in the module doc (Java's removal moves the last
    /// element into the freed slot, `:77`).
    pub fn remove_customer(&mut self, id: i32) -> bool {
        let Some(at) = self.customers.iter().position(|held| *held == id) else {
            return false;
        };
        self.customers.remove(at);
        true
    }

    /// The next sitting position to use for eating
    /// (`getNextSittingPosition`, `:84-136`): up to three draws, the first
    /// free position wins, and three occupied draws answer `None`.
    ///
    /// The positions come in three lists — indoors `sitting`, sheltered
    /// `sit_in`, outdoors `sit_out` — and, when it is `raining`, the outdoor
    /// list is out of the draw altogether (`totalSize`, `:97`): the draw is
    /// then in `[0, sitting.len() + sit_in.len())`. A draw below
    /// `sitting.len()` reads `sitting`, one below that plus `sit_in.len()`
    /// reads `sit_in`, and any other reads `sit_out` (`:103-122`).
    /// `occupied` is Java's `SittingEntity.isSittingPosOccupied` test
    /// (`:107`, `:115`, `:123`), handed in by the caller.
    ///
    /// `draw(n)` must answer in `[0, n)`, as `MathUtils.RANDOM.nextInt(n)`
    /// does (`:101`). When nothing can be drawn — the three lists empty
    /// (`:86-90`), or only `sit_out` left under rain — it answers `None`
    /// without drawing: Java would call `nextInt(0)` there, which no draw
    /// can satisfy.
    pub fn next_sitting_position(
        sitting: &[[i32; 3]],
        sit_in: &[[i32; 3]],
        sit_out: &[[i32; 3]],
        raining: bool,
        occupied: impl Fn([i32; 3]) -> bool,
        mut draw: impl FnMut(usize) -> usize,
    ) -> Option<[i32; 3]> {
        let total = sitting.len() + sit_in.len() + if raining { 0 } else { sit_out.len() };
        if total == 0 {
            return None;
        }
        for _ in 0..SITTING_ATTEMPTS {
            let rng = draw(total);
            let pos = if rng < sitting.len() {
                sitting[rng]
            } else if rng < sitting.len() + sit_in.len() {
                sit_in[rng - sitting.len()]
            } else {
                sit_out[rng - sitting.len() - sit_in.len()]
            };
            if !occupied(pos) {
                return Some(pos);
            }
        }
        None
    }

    /// The queue as Java writes it (`serializeNBT`, `:180-190`): `customer`
    /// (`TAG_CUSTOMER`, `NbtTagConstants.java:106`), a list of ints in queue
    /// order. The list is written even when the queue is empty.
    pub fn to_compound(&self) -> Compound {
        Compound::from([(
            TAG_CUSTOMER.into(),
            Tag::List(self.customers.iter().map(|id| Tag::Int(*id)).collect()),
        )])
    }

    /// Read a queue back (`deserializeNBT`, `:193-199`).
    ///
    /// An absent `customer` key is an empty queue — Java's
    /// `getList(TAG_CUSTOMER, TAG_INT)` answers an empty list there
    /// (`:197`) — and a customer already read is not queued twice, as the
    /// set refuses the second copy (`:199`). Entries that are not ints are
    /// skipped (the port's own: Java's typed `getList` would not hand them
    /// back as ints either).
    pub fn from_compound(data: &Compound) -> CustomerQueue {
        let mut queue = CustomerQueue::new();
        let Some(Tag::List(records)) = data.get(&TAG_CUSTOMER.into()) else {
            return queue;
        };
        for record in records {
            if let Tag::Int(id) = record {
                queue.store_customer(*id);
            }
        }
        queue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITTING_A: [i32; 3] = [1, 64, 1];
    const SITTING_B: [i32; 3] = [2, 64, 1];
    const SIT_IN: [i32; 3] = [3, 64, 1];
    const SIT_OUT: [i32; 3] = [4, 64, 1];

    #[test]
    fn a_customer_stored_twice_waits_once() {
        // `customers.add(...)` into a set (`:77`, `:252`): the second add of
        // the same id changes nothing.
        let mut queue = CustomerQueue::new();
        queue.store_customer(7);
        queue.store_customer(7);
        assert_eq!(queue.customers(), &[7]);
    }

    #[test]
    fn removing_a_customer_leaves_the_others_in_arrival_order() {
        let mut queue = CustomerQueue::new();
        for id in [1, 2, 3, 4] {
            queue.store_customer(id);
        }
        assert!(queue.remove_customer(2));
        assert_eq!(queue.customers(), &[1, 3, 4]);
        // Removing a customer who is not waiting changes nothing.
        assert!(!queue.remove_customer(2));
        assert!(!queue.remove_customer(99));
        assert_eq!(queue.customers(), &[1, 3, 4]);
    }

    #[test]
    fn the_queue_keeps_its_order_over_an_nbt_round_trip() {
        let mut queue = CustomerQueue::new();
        for id in [5, 9, 3] {
            queue.store_customer(id);
        }
        let data = queue.to_compound();
        // The Java key and shape exactly: `customer`
        // (`NbtTagConstants.java:106`), a list of `IntTag` (`:184-188`).
        assert_eq!(
            data.get(&TAG_CUSTOMER.into()),
            Some(&Tag::List(vec![Tag::Int(5), Tag::Int(9), Tag::Int(3)]))
        );
        let read = CustomerQueue::from_compound(&data);
        assert_eq!(read, queue);
        assert_eq!(read.customers(), &[5, 9, 3]);
    }

    #[test]
    fn an_empty_queue_writes_an_empty_list_and_reads_back_empty() {
        // `serializeNBT` puts the list whatever its size (`:183-188`).
        let queue = CustomerQueue::new();
        let data = queue.to_compound();
        assert_eq!(data.get(&TAG_CUSTOMER.into()), Some(&Tag::List(Vec::new())));
        assert_eq!(CustomerQueue::from_compound(&data), queue);
        // A save with no `customer` key at all reads as the same empty
        // queue (`getList` answers an empty list, `:197`).
        assert_eq!(CustomerQueue::from_compound(&Compound::new()), queue);
    }

    #[test]
    fn a_customer_read_twice_from_nbt_waits_once() {
        // The set refuses the second copy on read too (`:197-199`).
        let data = Compound::from([(
            TAG_CUSTOMER.into(),
            Tag::List(vec![Tag::Int(4), Tag::Int(4), Tag::Int(6)]),
        )]);
        assert_eq!(CustomerQueue::from_compound(&data).customers(), &[4, 6]);
    }

    #[test]
    fn a_draw_on_an_occupied_position_is_skipped_for_a_free_one() {
        // Three attempts (`:99-101`): the first draw lands on the occupied
        // `SITTING_A`, the second on the free `SIT_IN`.
        let mut draws = [0usize, 2].into_iter();
        let pos = CustomerQueue::next_sitting_position(
            &[SITTING_A, SITTING_B],
            &[SIT_IN],
            &[SIT_OUT],
            false,
            |pos| pos == SITTING_A,
            |_| draws.next().expect("a draw within the three attempts"),
        );
        assert_eq!(pos, Some(SIT_IN));
    }

    #[test]
    fn rain_never_draws_into_the_outdoor_positions() {
        // `totalSize` drops `sitOutSize` when it rains (`:97`): with one
        // indoor position the draw's bound must be 1, never 1 + the outdoors.
        let mut bounds = Vec::new();
        let pos = CustomerQueue::next_sitting_position(
            &[SITTING_A],
            &[],
            &[SIT_OUT, SITTING_B],
            true,
            |_| false,
            |n| {
                bounds.push(n);
                0
            },
        );
        assert_eq!(pos, Some(SITTING_A));
        assert_eq!(bounds, vec![1]);
    }

    #[test]
    fn three_occupied_draws_answer_none() {
        // Three attempts, three occupied positions: `null` (`:99-126`).
        let mut draws = [0usize, 1, 2].into_iter();
        let mut tried = 0;
        let pos = CustomerQueue::next_sitting_position(
            &[SITTING_A],
            &[SIT_IN],
            &[SIT_OUT],
            false,
            |_| true,
            |_| {
                tried += 1;
                draws.next().expect("a draw within the three attempts")
            },
        );
        assert_eq!(pos, None);
        assert_eq!(tried, SITTING_ATTEMPTS);
    }

    #[test]
    fn no_position_at_all_answers_none_without_drawing() {
        // The three lists empty: `null` before any draw (`:86-90`).
        let pos = CustomerQueue::next_sitting_position(
            &[],
            &[],
            &[],
            false,
            |_| false,
            |_| panic!("nothing to draw from, so no draw"),
        );
        assert_eq!(pos, None);
    }

    #[test]
    fn a_draw_past_the_sheltered_positions_reads_the_outdoors() {
        // The third arm of the draw mapping (`:118-124`): index
        // `sitting + sit_in` is the first outdoor position.
        let pos = CustomerQueue::next_sitting_position(
            &[SITTING_A],
            &[SIT_IN],
            &[SIT_OUT],
            false,
            |_| false,
            |n| {
                assert_eq!(n, 3);
                2
            },
        );
        assert_eq!(pos, Some(SIT_OUT));
    }
}
