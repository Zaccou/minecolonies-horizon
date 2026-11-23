//! The task tab: which queues of which citizens it lists, and in what order.
//!
//! Java reference: `RequestTaskModuleView.java` (52, the abstract base),
//! `CrafterRequestTaskModuleView.java` (33), `CourierRequestTaskModuleView.java`
//! (33) and `WarehouseRequestTaskModuleView.java` (38).
//!
//! **`RequestTaskModuleView` holds nothing at all.** Its `deserialize` is empty
//! (`:23-26`), it declares one abstract method (`:47-51`), and what the window
//! shows is computed **on every call** by the two subclasses. So the tab is not a
//! copy of a server list: it is a walk over the hut's citizens, and the walk is the
//! rule this file ports.
//!
//! **The walk does not filter by the module's own job.** Both gathering subclasses
//! loop over `buildingView.getModuleViews(WorkerBuildingModuleView.class)` — **every**
//! worker module of the hut (`CrafterRequestTaskModuleView.java:19-22`,
//! `CourierRequestTaskModuleView.java:19-22`) — and then over every citizen of each.
//! The test is on the **citizen's job view class**: `instanceof CrafterJobView`
//! (`:24`) or `instanceof DmanJobView` (`:24`). A hut that carries two worker
//! modules therefore lists both queues on the same tab, and a citizen sitting in two
//! modules is walked twice. Java does not deduplicate, and neither does [`gather`].
//!
//! **The warehouse's tab is the exception, and it is a list.** `WarehouseRequestTaskModuleView`
//! deserialises `IToken`s (`:30-37`) and hands them back as they came (`:21-25`):
//! no walk, no filter. The courier's and the crafter's tabs are *derived*; this one
//! is *synced*.
//!
//! **Which job carries which view class is `crate::jobs`' business, not a table
//! here.** `DmanJobView` is set by exactly one entry, the deliveryman's
//! (`ModJobsInitializer.java:40-42`); `CrafterJobView` is set by 21 entries between
//! `:54` and `:330`. The caller supplies [`ViewClass`] — the crate's job record
//! already knows the producer, and a second copy of 21 ids would be the place where
//! the two disagree.

use crate::colony_requests::Token;
use crate::jobs::Job;

/// The class of a citizen's job view, which is the only thing the two gathering
/// tabs test.
///
/// Three, because Java's `instanceof` chain has three answers: the two classes the
/// views look for, and everything else — `DefaultJobView` and the rest, which the
/// tab ignores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: `DmanJobView`, `CrafterJobView`, and the 49 other view classes
pub enum ViewClass {
    /// `CrafterJobView`: a citizen that crafts, with a queue in its data store.
    Crafter,
    /// `DmanJobView`: a courier, whose data store is its delivery queue.
    Dman,
    /// Any other job view, including the default one: the tab lists nothing of it.
    Plain,
}

/// One worker module of the hut, as the tab walks it: the job it hires and the
/// citizens it holds.
///
/// The job is carried for the order the record keeps, **not** for a test: neither
/// gathering body reads it (see the module note). A caller that expected a filter
/// would be wrong, and the test below says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worker {
    pub job: Job,
    pub citizens: Vec<i32>,
}

/// One citizen's job view, reduced to what the tab reads: whose it is, which class
/// it is, and the queue it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobView {
    pub citizen: i32,
    pub class: ViewClass,
    /// `getDataStore().getQueue()`, the same list for both classes.
    pub queue: Vec<Token>,
}

/// Which tab is asking.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: three subclasses in Java, and a fourth would need its own class
pub enum Feed {
    /// `WarehouseRequestTaskModuleView`: the tokens the packet carried.
    Warehouse(Vec<Token>),
    /// `CrafterRequestTaskModuleView`: every `CrafterJobView` queue of the hut.
    Crafters,
    /// `CourierRequestTaskModuleView`: every `DmanJobView` queue of the hut.
    Couriers,
}

impl Feed {
    /// The class this tab looks for, or `None` for the synced one.
    pub fn wanted(&self) -> Option<ViewClass> {
        match self {
            Feed::Warehouse(_) => None,
            Feed::Crafters => Some(ViewClass::Crafter),
            Feed::Couriers => Some(ViewClass::Dman),
        }
    }
}

/// `getTasks()`: the token list the tab shows.
///
/// The order is Java's, and it is observable: module by module in the hut's order,
/// citizen by citizen in the module's order, queue in the store's order. A citizen
/// with no job view contributes nothing — Java's `citizen != null && ... instanceof`
/// (`:24`) is the lookup in `views` here, and a missing view is the same silence.
pub fn gather(feed: &Feed, workers: &[Worker], views: &[JobView]) -> Vec<Token> {
    let synced = match feed {
        Feed::Warehouse(tokens) => return tokens.clone(),
        Feed::Crafters => ViewClass::Crafter,
        Feed::Couriers => ViewClass::Dman,
    };
    let mut tasks = Vec::new();
    for worker in workers {
        for citizen in &worker.citizens {
            for view in views.iter().filter(|view| view.citizen == *citizen) {
                if view.class == synced {
                    tasks.extend(view.queue.iter().copied());
                }
            }
        }
    }
    tasks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(id: u128) -> Token {
        Token::new(id)
    }

    fn worker(job: Job, citizens: &[i32]) -> Worker {
        Worker { job, citizens: citizens.to_vec() }
    }

    fn view(citizen: i32, class: ViewClass, queue: &[u128]) -> JobView {
        JobView {
            citizen,
            class,
            queue: queue.iter().copied().map(token).collect(),
        }
    }

    #[test]
    fn the_warehouse_tab_is_what_the_packet_carried() {
        // `WarehouseRequestTaskModuleView.java:21-25`, `:30-37`.
        let feed = Feed::Warehouse(vec![token(3), token(1), token(2)]);
        // The synced list is shown in its own order, and no walk touches it: the
        // workers below are ignored on purpose.
        let workers = vec![worker(Job::Deliveryman, &[1])];
        let views = vec![view(1, ViewClass::Dman, &[9, 9, 9])];
        assert_eq!(gather(&feed, &workers, &views), vec![token(3), token(1), token(2)]);
        assert_eq!(feed.wanted(), None);
    }

    #[test]
    fn the_crafter_tab_lists_every_crafter_queue_of_the_hut() {
        // `CrafterRequestTaskModuleView.java:19-29`.
        let workers = vec![worker(Job::Baker, &[1, 2]), worker(Job::Blacksmith, &[3])];
        let views = vec![
            view(2, ViewClass::Crafter, &[20]),
            view(1, ViewClass::Crafter, &[10, 11]),
            view(3, ViewClass::Crafter, &[30]),
        ];
        assert_eq!(
            gather(&Feed::Crafters, &workers, &views),
            vec![token(10), token(11), token(20), token(30)],
            "module order, then citizen order, then queue order"
        );
    }

    #[test]
    fn the_crafter_tab_ignores_a_courier_and_a_plain_view() {
        // `instanceof CrafterJobView` (`:24`): the class, not the module's job.
        let workers = vec![worker(Job::Deliveryman, &[1]), worker(Job::Farmer, &[2])];
        let views = vec![
            view(1, ViewClass::Dman, &[100]),
            view(2, ViewClass::Plain, &[200]),
        ];
        assert!(gather(&Feed::Crafters, &workers, &views).is_empty());
        assert_eq!(gather(&Feed::Couriers, &workers, &views), vec![token(100)]);
    }

    #[test]
    fn the_courier_tab_lists_dman_queues_and_only_those() {
        // `CourierRequestTaskModuleView.java:19-29`.
        let workers = vec![worker(Job::Deliveryman, &[4])];
        let views = vec![view(4, ViewClass::Dman, &[40, 41])];
        assert_eq!(gather(&Feed::Couriers, &workers, &views), vec![token(40), token(41)]);
        assert_eq!(Feed::Couriers.wanted(), Some(ViewClass::Dman));
        assert_eq!(Feed::Crafters.wanted(), Some(ViewClass::Crafter));
    }

    #[test]
    fn a_citizen_in_two_worker_modules_is_walked_twice() {
        // Java loops the modules and never deduplicates the ids; the same builder
        // held by two modules puts its queue in the list twice.
        let workers = vec![worker(Job::Builder, &[7]), worker(Job::Builder, &[7])];
        let views = vec![view(7, ViewClass::Crafter, &[70])];
        assert_eq!(
            gather(&Feed::Crafters, &workers, &views),
            vec![token(70), token(70)]
        );
    }

    #[test]
    fn a_citizen_with_no_job_view_contributes_nothing() {
        // `citizen.getJobView() instanceof ...` is false for a null view (`:24`).
        let workers = vec![worker(Job::Baker, &[1, 2])];
        let views = vec![view(2, ViewClass::Crafter, &[22])];
        assert_eq!(gather(&Feed::Crafters, &workers, &views), vec![token(22)]);
        assert!(gather(&Feed::Crafters, &[], &views).is_empty(), "no module, no tab");
    }
}
