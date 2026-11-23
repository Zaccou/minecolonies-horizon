//! Registering a citizen entity with its colony, and the one lifecycle every
//! other handler depends on.
//!
//! Java reference: `api/entity/citizen/citizenhandlers/ICitizenColonyHandler.java`
//! (75 lines, 12 methods), `core/entity/citizen/citizenhandlers/
//! CitizenColonyHandler.java` (231 lines: the gate at `:81-122`, the client copy
//! at `:128-158`, the sync flag at `:161-169`, the removal at `:223-230`).
//!
//! **A citizen exists before it belongs to a colony, and that gap is the whole
//! handler.** `registerWithColony` can end four ways, and only one of them makes
//! the entity usable:
//!
//! | What | Java | Effect |
//! | --- | --- | --- |
//! | already registered | `:83-86` | nothing at all — not even a re-read |
//! | not in the world | `:88-93` | the entity is **discarded** |
//! | a zero id | `:98-102` | discarded, **after** both ids were written |
//! | unknown colony | `:106-111` | discarded |
//! | colony without a world | `:113-117` | nothing, and **not registered** — the next call retries |
//!
//! The order matters and is kept: the two ids are written (`:95-96`) *before* the
//! zero test, so a discarded entity still shows the id it was told. A caller that
//! reads `colony_id()` on a discarded registration gets the id, not zero — that is
//! Java's, and [`Registration::register`] says it with [`Outcome`].
//!
//! **The client never registers.** `getColonyOrRegister` runs the registration
//! only when `!isClientSide` (`:186-189`); a client learns its ids from the sync
//! data instead, which is [`Registration::update_client`] and its nine accessors
//! (`:163-165`). One of those nine is easy to miss: **`DATA_TEXTURE_SUFFIX` and
//! `DATA_STYLE` are in the list and `DATA_IS_ASLEEP` is not** — sleep state does
//! not re-copy the model, a texture does.
//!
//! **What is not here.** The colony object, the manager and the world lookup are
//! the caller's: this module is told whether the colony was found and whether its
//! world is ready ([`Join`]), so a test drives all five branches with no server.

use crate::building::Kind;
use crate::entity::data::Citizen;

/// Java's ids start at `1`; `0` is "not set yet" (`:98`, `:137`).
pub const NO_ID: i32 = 0;

/// Why a registration did not end with a registered citizen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `:88-93`: the entity is not added to the world yet, and Java discards it.
    NotInWorld,
    /// `:98-102`: the colony id or the citizen id is zero.
    NoIdentity { colony: i32, citizen: i32 },
    /// `:106-111`: no colony answers to that id.
    UnknownColony { colony: i32 },
}

impl Refusal {
    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotInWorld => "citizen_handlers.refusal.not_in_world",
            Refusal::NoIdentity { .. } => "citizen_handlers.refusal.no_identity",
            Refusal::UnknownColony { .. } => "citizen_handlers.refusal.unknown_colony",
        }
    }
}

/// What one `registerWithColony` call ended with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the five branches of `:81-122`
pub enum Outcome {
    Registered,
    /// `:83-86`: the first branch, before anything is read.
    AlreadyRegistered,
    /// `:113-117`: the colony exists, its world does not. Nothing was set; the
    /// next call retries with the same ids.
    Waiting,
    /// The entity is gone: three of the four refusals lead here.
    Discarded(Refusal),
}

/// The facts one registration reads — everything `registerWithColony` asks the
/// world and the colony manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Join {
    /// `citizen.level.getEntity(citizen.getId()) == citizen` (`:88`).
    pub in_world: bool,
    pub colony: i32,
    pub citizen: i32,
    /// `IColonyManager.getColonyByWorld(colonyId, level) != null` (`:104`).
    pub colony_found: bool,
    /// `colony.getWorld() != null` (`:113`).
    pub world_ready: bool,
}

/// The sync accessors that re-copy the client model (`:163-165`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: nine accessors in Java's `if`, and `Other` for everything else
pub enum Accessor {
    Colony,
    Citizen,
    Female,
    Child,
    Model,
    Texture,
    Suffix,
    Style,
    RenderMetadata,
    /// Any other accessor — health, saturation, the pose. Java compares against
    /// nine and ignores the rest, so this one leaves the flag alone.
    Other(&'static str),
}

impl Accessor {
    /// The nine of `:163-165`, in the order Java lists them.
    pub const SYNCED: [Accessor; 9] = [
        Accessor::Colony,
        Accessor::Citizen,
        Accessor::Female,
        Accessor::Child,
        Accessor::Model,
        Accessor::Texture,
        Accessor::Suffix,
        Accessor::Style,
        Accessor::RenderMetadata,
    ];
}

/// What one client-side update ended with (`:128-158`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: three branches of `updateColonyClient`
pub enum Client {
    /// The flag was not set: nine accessors out of every synced field set it.
    Nothing,
    Applied { colony: i32, citizen: i32 },
    /// `:137-141`: a colony id of zero on the client discards the entity.
    Discarded,
}

/// `CitizenColonyHandler`'s four fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Registration {
    colony_id: i32,
    citizen: i32,
    registered: bool,
    stale: bool,
}

impl Registration {
    /// A fresh handler: no ids, not registered (`:30-43`).
    pub fn new() -> Registration {
        Registration::default()
    }

    pub fn colony_id(&self) -> i32 {
        self.colony_id
    }

    pub fn citizen(&self) -> i32 {
        self.citizen
    }

    pub fn registered(&self) -> bool {
        self.registered
    }

    /// One `registerWithColony` call, in Java's order.
    pub fn register(&mut self, join: Join) -> Outcome {
        if self.registered {
            return Outcome::AlreadyRegistered;
        }
        if !join.in_world {
            return Outcome::Discarded(Refusal::NotInWorld);
        }
        // `:95-96`: written before anything can refuse, and not rolled back.
        self.colony_id = join.colony;
        self.citizen = join.citizen;
        if self.colony_id == NO_ID || self.citizen == NO_ID {
            return Outcome::Discarded(Refusal::NoIdentity {
                colony: self.colony_id,
                citizen: self.citizen,
            });
        }
        if !join.colony_found {
            return Outcome::Discarded(Refusal::UnknownColony {
                colony: self.colony_id,
            });
        }
        if !join.world_ready {
            return Outcome::Waiting;
        }
        self.registered = true;
        Outcome::Registered
    }

    /// `getColonyOrRegister` (`:182-192`): register when not yet registered, then
    /// answer the id. `None` when the registration did not land.
    pub fn colony_or_register(&mut self, join: Join) -> Option<i32> {
        if !self.registered {
            self.register(join);
        }
        if self.registered {
            Some(self.colony_id)
        } else {
            None
        }
    }

    /// `onSyncDataUpdate` (`:161-169`): only the nine accessors raise the flag.
    pub fn note(&mut self, accessor: Accessor) {
        if !matches!(accessor, Accessor::Other(_)) {
            self.stale = true;
        }
    }

    pub fn stale(&self) -> bool {
        self.stale
    }

    /// `updateColonyClient` (`:128-158`) without the eight field copies, which
    /// need the entity's sync data.
    ///
    /// Two guarantees: a colony id of `0` is first read from the sync data
    /// (`:132-135`) and a still-zero id discards (`:137-141`) **without clearing
    /// the flag** — Java returns there, so the entity tries again before it is
    /// gone; and the citizen id is only read when it is still zero (`:144-147`).
    pub fn update_client(&mut self, sync_colony: i32, sync_citizen: i32) -> Client {
        if !self.stale {
            return Client::Nothing;
        }
        if self.colony_id == NO_ID {
            self.colony_id = sync_colony;
        }
        if self.colony_id == NO_ID {
            return Client::Discarded;
        }
        if self.citizen == NO_ID {
            self.citizen = sync_citizen;
        }
        self.stale = false;
        Client::Applied {
            colony: self.colony_id,
            citizen: self.citizen,
        }
    }

    /// `onCitizenRemoved` (`:223-230`): the colony is told, and the last position
    /// is recorded — but only for a citizen that has data, is registered and has a
    /// colony. `false` means "unregister nothing".
    pub fn removal(&self, has_data: bool) -> bool {
        has_data && self.registered
    }
}

/// `getWorkBuilding` (`:60-65`): `null` when the citizen has no data, which is a
/// different fact from "has data and no job".
pub fn work_hut(citizen: Option<&Citizen>) -> Option<Kind> {
    citizen.and_then(|citizen| citizen.posting.hut)
}

/// `getHomeBuilding` (`:67-72`), same two `None`s.
pub fn home_at(citizen: Option<&Citizen>) -> Option<[i32; 3]> {
    citizen.and_then(|citizen| citizen.home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::citizens::Posting;
    use crate::jobs::Job;

    fn join(colony: i32, citizen: i32) -> Join {
        Join {
            in_world: true,
            colony,
            citizen,
            colony_found: true,
            world_ready: true,
        }
    }

    #[test]
    fn a_fresh_registration_has_no_id_and_is_not_registered() {
        let mut registration = Registration::new();
        assert_eq!((registration.colony_id(), registration.citizen()), (0, 0));
        assert!(!registration.registered());
        assert_eq!(registration.colony_or_register(join(4, 7)), Some(4));
    }

    #[test]
    fn an_entity_not_in_the_world_keeps_no_id_at_all() {
        let mut registration = Registration::new();
        let outcome = registration.register(Join {
            in_world: false,
            ..join(4, 7)
        });
        assert_eq!(
            outcome,
            Outcome::Discarded(Refusal::NotInWorld),
            ":88-93 returns before the ids are written"
        );
        assert_eq!((registration.colony_id(), registration.citizen()), (0, 0));
    }

    #[test]
    fn the_two_ids_are_written_before_a_zero_refuses_them() {
        let mut registration = Registration::new();
        assert_eq!(
            registration.register(join(0, 7)),
            Outcome::Discarded(Refusal::NoIdentity {
                colony: 0,
                citizen: 7
            })
        );
        assert_eq!(registration.citizen(), 7, ":95-96 ran first");
        assert!(!registration.registered());
    }

    #[test]
    fn an_unknown_colony_and_a_missing_world_are_two_different_answers() {
        let mut registration = Registration::new();
        assert_eq!(
            registration.register(Join {
                colony_found: false,
                ..join(4, 7)
            }),
            Outcome::Discarded(Refusal::UnknownColony { colony: 4 })
        );

        let mut waiting = Registration::new();
        assert_eq!(
            waiting.register(Join {
                world_ready: false,
                ..join(4, 7)
            }),
            Outcome::Waiting,
            ":113-117 is not a discard — the next call retries"
        );
        assert_eq!(waiting.colony_id(), 4);
        assert!(!waiting.registered());
        assert_eq!(waiting.register(join(4, 7)), Outcome::Registered);
        assert_eq!(waiting.register(join(9, 9)), Outcome::AlreadyRegistered);
        assert_eq!(waiting.colony_id(), 4, "the first branch touches nothing");
    }

    #[test]
    fn only_the_nine_synced_accessors_raise_the_client_flag() {
        let mut registration = Registration::new();
        for accessor in Accessor::SYNCED {
            let mut fresh = Registration::new();
            fresh.note(accessor);
            assert!(fresh.stale(), "{accessor:?} is one of the nine");
        }
        registration.note(Accessor::Other("health"));
        assert!(!registration.stale(), "health does not copy the model");
    }

    #[test]
    fn a_client_learns_its_ids_from_sync_data_and_a_zero_colony_discards_it() {
        let mut registration = Registration::new();
        assert_eq!(registration.update_client(4, 7), Client::Nothing);

        registration.note(Accessor::Colony);
        assert_eq!(
            registration.update_client(4, 7),
            Client::Applied {
                colony: 4,
                citizen: 7
            }
        );
        assert!(!registration.stale());

        let mut lost = Registration::new();
        lost.note(Accessor::Model);
        assert_eq!(lost.update_client(0, 7), Client::Discarded);
        assert!(lost.stale(), ":139 returns before the flag is cleared");
    }

    #[test]
    fn a_removal_needs_data_a_registration_and_a_colony() {
        let mut registration = Registration::new();
        assert!(!registration.removal(true), "not registered yet");
        registration.register(join(4, 7));
        assert!(registration.removal(true));
        assert!(
            !registration.removal(false),
            ":225 also requires citizen data"
        );
    }

    #[test]
    fn the_work_and_home_getters_separate_no_data_from_no_posting() {
        let mut citizen = Citizen::new(7, "Cato");
        assert_eq!(work_hut(None), None, "no citizen data");
        assert_eq!(home_at(None), None);
        assert_eq!(work_hut(Some(&citizen)), None, "data, no job");
        assert_eq!(home_at(Some(&citizen)), None, "data, no home");
        citizen.posting = Posting::employed(Kind::Builder, Job::Builder);
        citizen.home = Some([3, 64, 3]);
        assert_eq!(work_hut(Some(&citizen)), Some(Kind::Builder));
        assert_eq!(home_at(Some(&citizen)), Some([3, 64, 3]));
    }
}
