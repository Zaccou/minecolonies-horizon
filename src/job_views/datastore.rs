//! The two job views that add a request-system data store: the crafter's and the
//! courier's.
//!
//! Java reference: `core/colony/jobs/views/CrafterJobView.java` (59 lines) and
//! `core/colony/jobs/views/DmanJobView.java` (59 lines). **They are the same class
//! twice**, and the diff is three lines: the field's type, the accessor's return
//! type, and the `TypeConstants` entry the store is looked up by
//! (`CrafterJobView.java:43-49` against `DmanJobView.java:43-49`). The port keeps
//! one value with a [`DataStoreKind`] instead of two structs that would drift.
//!
//! | Accessor | Answers | Java |
//! | --- | --- | --- |
//! | [`DataStoreView::job`] | the job view underneath | `extends DefaultJobView` `:14` |
//! | [`DataStoreView::token`] | the store's token, or a refusal | `getRsDataStoreToken` `:55-58` |
//! | [`DataStoreView::data_store`] | the store that token names | `getDataStore` `:43-49` |
//! | [`DataStoreView::decode_token`] | the token, read after the parent | `deserialize` `:31-36` |
//!
//! # What the accessor really does, in three steps that can each fail
//!
//! `getDataStore` is one expression in Java (`:45-48`) and three lookups in the
//! port, because a client that is out of step can fail at each:
//!
//! ```text
//! getColonyView()          → the colony id this view was built for (no failure)
//!  .getRequestManager()    → the store book, which the caller holds
//!  .getDataStoreManager()
//!  .get(token, TYPE)       → the store, or a named refusal
//! ```
//!
//! Java's `get` **creates an empty store when the token is unknown**
//! (`StandardDataStoreManager.java:48-54`), so a token no message ever mentioned
//! answers an empty store rather than an error. The port refuses
//! [`Refusal::UnknownStore`], because an empty store read as "the crafter has
//! nothing queued" is a lie a window would print.
//!
//! **The type is not checked, and cannot be.** Java passes a `TypeToken` so the
//! factory controller hands back the right class; the port's book keys an opaque
//! body with no type at all (`manager_07/datastores.rs:96-101`). So a crafter view
//! given a courier's token finds *a* store, and only its shape is wrong — that gap
//! is in `MANQUANT.md` §2, not papered over here.
//!
//! **The token is 128 bits and the book is keyed by 32.** Java's token is a `UUID`
//! (`StandardToken.java:33`); `crate::colony_requests::Token` keeps both halves,
//! and `crate::manager_07::datastores::Book` keys the `i32` the rest of the port
//! uses. [`DataStoreView::data_store`] converts only when the top half is zero and
//! the bottom half fits, and refuses otherwise ([`Refusal::TokenTooWide`]) rather
//! than truncating a token into a different one.

use crate::colony_requests::Token;
use crate::jobs::Job;
use crate::manager_07::datastores::{Book, Store};

use super::job::JobView;
use super::kind::{JobViewKind, view_of};

/// `TypeConstants.REQUEST_SYSTEM_CRAFTER_JOB_DATA_STORE`
/// (`api/util/constant/TypeConstants.java:66`).
pub const CRAFTER_STORE_TYPE: &str = "IRequestSystemCrafterJobDataStore";

/// `TypeConstants.REQUEST_SYSTEM_DELIVERY_MAN_JOB_DATA_STORE`
/// (`api/util/constant/TypeConstants.java:64`).
pub const DELIVERYMAN_STORE_TYPE: &str = "IRequestSystemDeliveryManJobDataStore";

/// Which of the two classes this value is, and therefore which type constant it
/// would pass to `get`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two classes that add a store
pub enum DataStoreKind {
    /// `CrafterJobView` — 20 jobs, not one (`kind::JOB_VIEW_ROWS`).
    Crafter,
    /// `DmanJobView` — the deliveryman alone (`ModJobsInitializer.java:40`).
    Deliveryman,
}

impl DataStoreKind {
    /// The `TypeToken` the Java accessor passes, by its simple name.
    pub fn type_constant(self) -> &'static str {
        match self {
            DataStoreKind::Crafter => CRAFTER_STORE_TYPE,
            DataStoreKind::Deliveryman => DELIVERYMAN_STORE_TYPE,
        }
    }

    /// The line of `TypeConstants` that declares it.
    pub fn source(self) -> &'static str {
        match self {
            DataStoreKind::Crafter => "TypeConstants.java:66",
            DataStoreKind::Deliveryman => "TypeConstants.java:64",
        }
    }
}

/// Why a data-store view will not answer.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// The view was built and its `deserialize` never ran: `rsDataStoreToken` is
    /// `null` (`CrafterJobView.java:19`) and Java throws on `getDataStore`.
    NoToken,
    /// A token whose top half is not zero, or whose bottom half is negative or
    /// past `i32::MAX`: the book cannot key it (`manager_07/datastores.rs:96-101`).
    TokenTooWide { token: Token },
    /// The book holds no store under that token. Java would create an empty one
    /// (`StandardDataStoreManager.java:48-54`).
    UnknownStore { token: Token },
    /// A job the initialiser does not give a `CrafterJobView`
    /// (`ModJobsInitializer.java:23-333`).
    NotACrafterJob { job: Job },
    /// A job that is not the deliveryman (`:40`).
    NotADeliverymanJob { job: Job },
}

impl Refusal {
    pub fn name(&self) -> &'static str {
        match self {
            Refusal::NoToken => "views.datastore.no_token",
            Refusal::TokenTooWide { .. } => "views.datastore.token_too_wide",
            Refusal::UnknownStore { .. } => "views.datastore.unknown_store",
            Refusal::NotACrafterJob { .. } => "views.datastore.not_a_crafter_job",
            Refusal::NotADeliverymanJob { .. } => "views.datastore.not_a_deliveryman_job",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())?;
        match self {
            Refusal::NoToken => Ok(()),
            Refusal::TokenTooWide { token } | Refusal::UnknownStore { token } => {
                write!(f, " ({token})")
            }
            Refusal::NotACrafterJob { job } | Refusal::NotADeliverymanJob { job } => {
                write!(f, " ({})", job.path())
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// A `CrafterJobView` or a `DmanJobView`: a [`JobView`] plus the token of the
/// request store the job owns.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the parent view, which class, and the token it has or has not
pub struct DataStoreView {
    job: JobView,
    kind: DataStoreKind,
    token: Option<Token>,
}

impl DataStoreView {
    /// `CrafterJobView`, for a job the initialiser gives that class.
    pub fn crafter(job: JobView) -> Result<DataStoreView, Refusal> {
        if !matches!(view_of(job.entry()), Ok(row) if row.kind == JobViewKind::Crafter) {
            return Err(Refusal::NotACrafterJob { job: job.entry() });
        }
        Ok(DataStoreView {
            job,
            kind: DataStoreKind::Crafter,
            token: None,
        })
    }

    /// `DmanJobView`, for the deliveryman and nothing else.
    pub fn deliveryman(job: JobView) -> Result<DataStoreView, Refusal> {
        if !matches!(view_of(job.entry()), Ok(row) if row.kind == JobViewKind::Deliveryman) {
            return Err(Refusal::NotADeliverymanJob { job: job.entry() });
        }
        Ok(DataStoreView {
            job,
            kind: DataStoreKind::Deliveryman,
            token: None,
        })
    }

    /// The parent view — the entry, the name, the async requests.
    pub fn job(&self) -> &JobView {
        &self.job
    }

    /// Which class this value stands for.
    pub fn kind(&self) -> DataStoreKind {
        self.kind
    }

    /// `getRsDataStoreToken` (`:55-58`), with the null state named.
    pub fn token(&self) -> Result<Token, Refusal> {
        self.token.ok_or(Refusal::NoToken)
    }

    /// The second half of `deserialize` (`:31-36`): the parent's fields first,
    /// then the token. A `Token` and not an `Option`, because Java reads one
    /// unconditionally — the "no token" state is a view whose `deserialize` never
    /// ran, which is [`Refusal::NoToken`] and not a value a decode can produce.
    pub fn decode_token(&mut self, token: Token) {
        self.token = Some(token);
    }

    /// `getDataStore` (`:43-49`): the store the token names, or why not.
    pub fn data_store<'a>(&self, book: &'a Book) -> Result<&'a Store, Refusal> {
        let token = self.token()?;
        let key = key_of(token).ok_or(Refusal::TokenTooWide { token })?;
        book.get(key).ok_or(Refusal::UnknownStore { token })
    }
}

/// The `i32` a 128-bit token keys the book with, when it fits.
///
/// Java's token is a `UUID`; the book's key is the `i32` the rest of the port
/// uses (`manager_07/datastores.rs:96-101`), written as `{Id_MSB: 0, Id_LSB: n}`.
/// So a token fits exactly when its top half is zero and its bottom half is a
/// non-negative `i32` — the shape the book itself writes.
fn key_of(token: Token) -> Option<i32> {
    if token.msb() != 0 {
        return None;
    }
    let low = token.lsb();
    if low < 0 || low > i32::MAX as i64 {
        return None;
    }
    Some(low as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_views::kind::JOB_VIEW_ROWS;

    #[test]
    fn the_two_type_constants_are_the_two_java_ones() {
        assert_eq!(
            DataStoreKind::Crafter.type_constant(),
            "IRequestSystemCrafterJobDataStore"
        );
        assert_eq!(
            DataStoreKind::Deliveryman.type_constant(),
            "IRequestSystemDeliveryManJobDataStore"
        );
        assert_eq!(DataStoreKind::Crafter.source(), "TypeConstants.java:66");
        assert_eq!(DataStoreKind::Deliveryman.source(), "TypeConstants.java:64");
    }

    #[test]
    fn the_crafter_view_refuses_a_builder_and_names_it() {
        let refused = DataStoreView::crafter(JobView::new(0, Job::Builder))
            .expect_err("a builder has a DefaultJobView");
        assert_eq!(refused, Refusal::NotACrafterJob { job: Job::Builder });
        assert_eq!(refused.name(), "views.datastore.not_a_crafter_job");
        assert_eq!(refused.to_string(), "views.datastore.not_a_crafter_job (builder)");
    }

    #[test]
    fn the_deliveryman_view_refuses_every_other_job_including_a_crafter() {
        assert!(DataStoreView::deliveryman(JobView::new(0, Job::Chef)).is_err());
        assert!(DataStoreView::deliveryman(JobView::new(0, Job::Builder)).is_err());
        let view = DataStoreView::deliveryman(JobView::new(0, Job::Deliveryman))
            .expect("the courier's own job");
        assert_eq!(view.kind(), DataStoreKind::Deliveryman);
        assert_eq!(view.job().name(), "com.minecolonies.job.deliveryman");
    }

    #[test]
    fn a_view_whose_deserialize_never_ran_has_no_token_and_no_store() {
        // Java throws on `getDataStore` here (`CrafterJobView.java:19`, `:45`).
        let view = DataStoreView::crafter(JobView::new(0, Job::Baker)).expect("a baker crafts");
        assert_eq!(view.token(), Err(Refusal::NoToken));
        let book = Book::new();
        assert_eq!(view.data_store(&book), Err(Refusal::NoToken));
    }

    #[test]
    fn the_store_is_the_one_the_token_names() {
        let mut view = DataStoreView::crafter(JobView::new(2, Job::Sawmill)).expect("a sawmill crafts");
        view.decode_token(Token::new(7));
        assert_eq!(view.token(), Ok(Token::new(7)));

        let mut book = Book::new();
        book.get_or_create(7);
        let store = view.data_store(&book).expect("the token was filed");
        assert_eq!(store.id(), 7);
        // ... and a token the book does not hold is refused, not created.
        view.decode_token(Token::new(8));
        assert_eq!(
            view.data_store(&book),
            Err(Refusal::UnknownStore { token: Token::new(8) })
        );
    }

    #[test]
    fn a_token_whose_high_half_is_not_zero_is_refused_by_name() {
        // `Token::from_halves` is how a Java-written `UUID` reads back; the book
        // only ever writes `{Id_MSB: 0, Id_LSB: n}`.
        let mut view = DataStoreView::crafter(JobView::new(0, Job::Blacksmith)).expect("crafts");
        view.decode_token(Token::from_halves(1, 5));
        let book = Book::new();
        assert_eq!(
            view.data_store(&book),
            Err(Refusal::TokenTooWide {
                token: Token::from_halves(1, 5)
            })
        );
        // A negative low half is refused for the same reason.
        view.decode_token(Token::from_halves(0, -1));
        assert!(matches!(
            view.data_store(&book),
            Err(Refusal::TokenTooWide { .. })
        ));
    }

    #[test]
    fn every_job_with_a_crafter_view_can_build_one() {
        let mut built = 0;
        for row in JOB_VIEW_ROWS {
            if row.kind == JobViewKind::Crafter {
                let view = DataStoreView::crafter(JobView::new(0, row.job))
                    .unwrap_or_else(|error| panic!("{}: {error}", row.job.path()));
                assert_eq!(view.kind(), DataStoreKind::Crafter);
                built += 1;
            }
        }
        assert_eq!(built, 20, "the 20 jobs of `kind::JOB_VIEW_ROWS`");
    }
}
