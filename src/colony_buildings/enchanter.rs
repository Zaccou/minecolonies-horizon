//! The enchanter's station book: which stations there are, and which one
//! has already been drained.
//!
//! Java reference: `core/colony/buildings/modules/EnchanterStationsModule.java`
//! (154 lines). Its whole state is `buildingToGatherFrom: Map<BlockPos,
//! Boolean>` (`:31`): the station's position, and whether it has already
//! been gathered from. The module key exists in the catalog
//! ([`super::key::ModuleKey::EnchanterStations`]) but until now nothing
//! carried that map.
//!
//! | What | Java | Here |
//! | --- | --- | --- |
//! | the station -> already-gathered map | `buildingToGatherFrom` (`:31`) | [`StationBook`] |
//! | a station joins, not yet drained | `addWorker` (`:130-134`) | [`StationBook::add_worker`] |
//! | a station leaves | `removeWorker` (`:141-145`) | [`StationBook::remove_worker`] |
//! | a station is marked drained, created if absent | `setAsGathered` (`:120-123`) | [`StationBook::set_as_gathered`] |
//! | every known station, a copy | `getBuildingsToGatherFrom` (`:94-98`) | [`StationBook::buildings`] |
//! | the not-yet-drained stations | the filter of `getRandomBuildingToDrainFrom` (`:107`) | [`StationBook::not_gathered`] |
//! | waking the hut makes every station drainable again | `onWakeUp` (`:148-153`) | [`StationBook::on_wake_up`] |
//! | the book on disk | `serializeNBT`/`deserializeNBT` (`:39-51`, `:69-87`) | [`StationBook::to_compound`], [`StationBook::from_compound`] |
//! | the two station effects of the enchanter's AI | `Effect::MarkStationGathered`, `Effect::DropStation` (`crate::ai_work_12`) | [`StationBook::apply`] |
//!
//! **The book does not draw at random.** Java's
//! `getRandomBuildingToDrainFrom` (`:105-118`) filters the not-gathered
//! stations and picks one with `random.nextInt(...)`. Here
//! [`StationBook::not_gathered`] is only that filter: the draw already
//! lives in `EnchantingFacts` (`crate::ai_work_12::facts`, `drain_draw`),
//! and duplicating it here would give the port two randoms for one Java
//! call.
//!
//! **`Effect::SetDrainTarget` is not this book's business.** It is
//! `job.setBuildingToDrainFrom(pos)`, a setting of the enchanter's job,
//! not an entry of the map, so [`StationBook::apply`] refuses it like
//! every other variant it does not execute.
//!
//! **Not wired to a scene yet — honest limit.** This book is the storage
//! the two station effects land in, but no enchanter drains a station in
//! game through it: the channel carrying the station list to the
//! enchanter's scene does not exist. `ServiceTrade::job_facts()`
//! (`crate::ai_work_12`) builds `EnchantingFacts::default()`, and
//! `WorldFacts` derives `Eq` (`crate::ai::facts`) while the job facts
//! carry `f64`s — do not add a `JobFacts::Enchanter` variant to fix that
//! (the documented trap at `crate::ai_work_04::facts`). Until a scene
//! feeds `drain_stations`/`drainable` from a book, whoever applies the
//! effects owns the wiring.
//!
//! **Pure and ordered.** Nothing here calls the host. The map is a
//! [`BTreeMap`], so [`StationBook::buildings`] and
//! [`StationBook::not_gathered`] come out sorted by position, where
//! Java's `HashMap` answers in its own order.

use std::collections::BTreeMap;

use mod_api::{Compound, Tag};

use crate::ai_work_12::Effect;

/// `TAG_GATHER_LIST` (`api/util/constant/NbtTagConstants.java:587`): the
/// key of the station list in the saved compound.
pub const TAG_GATHER_LIST: &str = "buildingstogather";
/// `TAG_GATHERED_ALREADY` (`NbtTagConstants.java:589`): the key of the
/// already-gathered flag inside a station record.
pub const TAG_GATHERED_ALREADY: &str = "gatheredalready";
/// `TAG_POS` (`NbtTagConstants.java:51`): the key of a station's position
/// inside its record.
pub const TAG_POS: &str = "pos";

/// The enchanter's station book (`buildingToGatherFrom`,
/// `EnchanterStationsModule.java:31`): every known station and whether it
/// has already been gathered from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StationBook {
    stations: BTreeMap<[i32; 3], bool>,
}

impl StationBook {
    /// An empty book: no station known yet.
    pub fn new() -> StationBook {
        StationBook::default()
    }

    /// Add a station, not yet drained (`addWorker`, `:130-134`):
    /// `put(pos, false)`, so adding a station already known — even one
    /// marked gathered — writes `false` again.
    pub fn add_worker(&mut self, at: [i32; 3]) {
        self.stations.insert(at, false);
    }

    /// Forget a station (`removeWorker`, `:141-145`). Removing a station
    /// the book does not hold changes nothing.
    pub fn remove_worker(&mut self, at: [i32; 3]) {
        self.stations.remove(&at);
    }

    /// Mark a station gathered (`setAsGathered`, `:120-123`):
    /// `put(pos, true)`, which **creates the entry when it is missing** —
    /// a station drained without ever being added still lands in the book,
    /// already gathered.
    pub fn set_as_gathered(&mut self, at: [i32; 3]) {
        self.stations.insert(at, true);
    }

    /// Every known station, sorted, as a fresh list
    /// (`getBuildingsToGatherFrom`, `:94-98`: `new HashSet<>(keySet())`,
    /// a copy — mutating the answer cannot reach the book).
    pub fn buildings(&self) -> Vec<[i32; 3]> {
        self.stations.keys().copied().collect()
    }

    /// The known stations not yet gathered from, sorted: the `false`
    /// entries `getRandomBuildingToDrainFrom` filters on (`:107`). The
    /// random pick itself is not duplicated here (see the module docs).
    pub fn not_gathered(&self) -> Vec<[i32; 3]> {
        self.stations
            .iter()
            .filter(|(_, gathered)| !**gathered)
            .map(|(at, _)| *at)
            .collect()
    }

    /// Make every station drainable again (`onWakeUp`, `:148-153`): all
    /// values back to `false`, the stations themselves kept.
    pub fn on_wake_up(&mut self) {
        for gathered in self.stations.values_mut() {
            *gathered = false;
        }
    }

    /// The book as Java writes it (`serializeNBT`, `:48-51`): always
    /// `buildingstogather`, a list of `{pos, gatheredalready}` records
    /// (`:81-87`), the position as the `{x, y, z}` compound
    /// `BlockPosUtil.write` lays out, the flag a boolean byte
    /// (`putBoolean`, `:85`). The list is written **even when empty** —
    /// no guard, unlike the hospital book.
    pub fn to_compound(&self) -> Compound {
        let stations = self
            .stations
            .iter()
            .map(|(at, gathered)| {
                Tag::compound([
                    (TAG_POS, crate::hut::position(*at)),
                    (TAG_GATHERED_ALREADY, Tag::Byte(u8::from(*gathered) as i8)),
                ])
            })
            .collect();
        Compound::from([(TAG_GATHER_LIST.into(), Tag::List(stations))])
    }

    /// Read a book back (`deserializeNBT`, `:39-45`): Java clears the map,
    /// then `put`s each record (`:44`), so a station read twice keeps the
    /// **last** flag — unlike the hospital book, whose Java read keeps the
    /// first.
    ///
    /// An absent `buildingstogather` key is an empty book — Java's
    /// `getList` answers an empty list. A record without a readable
    /// position, or one that is not a compound at all, is skipped without
    /// panicking the read (the same tolerance as
    /// `crate::colony_buildings::hospital::BedBook::from_compound`); a
    /// missing flag reads `false`, as `getBoolean` does (`:72`).
    pub fn from_compound(data: &Compound) -> StationBook {
        let mut book = StationBook::new();
        let Some(Tag::List(records)) = data.get(&TAG_GATHER_LIST.into()) else {
            return book;
        };
        for record in records {
            let Tag::Compound(record) = record else {
                continue;
            };
            let Some(at) = crate::hut::position_in(record, TAG_POS) else {
                continue;
            };
            book.stations
                .insert(at, bool_in(record, TAG_GATHERED_ALREADY));
        }
        book
    }

    /// Execute one of the enchanter AI's station effects on this book:
    /// `MarkStationGathered` marks (`setAsGathered`, `:120-123`, creating
    /// the entry if absent) and `DropStation` removes
    /// (`removeWorker`, `:141-145`); both answer `true`. Every other
    /// variant — `SetDrainTarget` included, a job setting rather than a
    /// map entry — is refused: `false`, and the book is unchanged.
    pub fn apply(&mut self, effect: &Effect) -> bool {
        match effect {
            Effect::MarkStationGathered { at } => {
                self.set_as_gathered([at.x, at.y, at.z]);
                true
            }
            Effect::DropStation { at } => {
                self.remove_worker([at.x, at.y, at.z]);
                true
            }
            _ => false,
        }
    }
}

/// The boolean stored under `key`: `putBoolean` writes a byte, and
/// `getBoolean` (`:72`) answers "nonzero byte", `false` for anything else
/// — absent included.
fn bool_in(data: &Compound, key: &str) -> bool {
    matches!(data.get(&key.into()), Some(Tag::Byte(value)) if *value != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::facts::Pos;

    const HERE: [i32; 3] = [10, 64, -3];
    const THERE: [i32; 3] = [20, 64, 10];
    const ELSEWHERE: [i32; 3] = [5, 64, 10];

    #[test]
    fn adding_and_removing_a_worker_adds_and_forgets_a_station() {
        // `addWorker` (`:130-134`), `removeWorker` (`:141-145`).
        let mut book = StationBook::new();
        book.add_worker(HERE);
        book.add_worker(THERE);
        assert_eq!(book.buildings(), vec![HERE, THERE]);
        assert_eq!(book.not_gathered(), vec![HERE, THERE]);

        // `put(pos, false)` again: re-adding a gathered station makes it
        // drainable anew.
        book.set_as_gathered(HERE);
        book.add_worker(HERE);
        assert_eq!(book.not_gathered(), vec![HERE, THERE]);

        book.remove_worker(THERE);
        assert_eq!(book.buildings(), vec![HERE]);
        // Removing a station the book does not hold changes nothing.
        book.remove_worker(THERE);
        assert_eq!(book.buildings(), vec![HERE]);
    }

    #[test]
    fn set_as_gathered_creates_the_entry_when_absent_then_marks_it() {
        // `buildingToGatherFrom.put(pos, true)` (`:120-123`): a `Map.put`,
        // not a conditional update — the entry appears, already gathered.
        let mut book = StationBook::new();
        book.set_as_gathered(HERE);
        assert_eq!(book.buildings(), vec![HERE]);
        assert!(book.not_gathered().is_empty());

        // Marking again changes nothing.
        book.set_as_gathered(HERE);
        assert_eq!(book.buildings(), vec![HERE]);
        assert!(book.not_gathered().is_empty());
    }

    #[test]
    fn on_wake_up_makes_every_station_drainable_again() {
        // `onWakeUp` (`:148-153`): every value back to `false`.
        let mut book = StationBook::new();
        book.add_worker(HERE);
        book.add_worker(THERE);
        book.set_as_gathered(HERE);
        book.set_as_gathered(THERE);
        assert!(book.not_gathered().is_empty());

        book.on_wake_up();
        assert_eq!(book.buildings(), vec![HERE, THERE]);
        assert_eq!(book.not_gathered(), vec![HERE, THERE]);
    }

    #[test]
    fn not_gathered_excludes_the_marked_and_both_lists_are_sorted() {
        // The `!k.getValue()` filter of `:107`, over the book's sorted
        // order (Java's `HashMap` guarantees none; the port sorts).
        let mut book = StationBook::new();
        book.add_worker(THERE);
        book.add_worker(HERE);
        book.add_worker(ELSEWHERE);
        book.set_as_gathered(HERE);

        assert_eq!(book.buildings(), vec![ELSEWHERE, HERE, THERE]);
        assert_eq!(book.not_gathered(), vec![ELSEWHERE, THERE]);
    }

    #[test]
    fn the_book_round_trips_through_nbt_with_the_gathered_flag() {
        let mut book = StationBook::new();
        book.add_worker(HERE);
        book.add_worker(THERE);
        book.set_as_gathered(THERE);

        let data = book.to_compound();
        // The Java keys, exactly: `buildingstogather`
        // (`NbtTagConstants.java:587`), each record `{pos,
        // gatheredalready}` (`:51`, `:589`), `pos` the `{x, y, z}`
        // compound, the flag a boolean byte (`putBoolean`, `:85`).
        let Some(Tag::List(records)) = data.get(&TAG_GATHER_LIST.into()) else {
            panic!("buildingstogather is not a list");
        };
        assert_eq!(records.len(), 2);
        let mut seen = Vec::new();
        for record in records {
            let Tag::Compound(record) = record else {
                panic!("a station record is not a compound");
            };
            let at = crate::hut::position_in(record, TAG_POS).expect("a readable pos");
            assert_eq!(record.get(&TAG_POS.into()), Some(&crate::hut::position(at)));
            seen.push((at, bool_in(record, TAG_GATHERED_ALREADY)));
        }
        seen.sort();
        assert_eq!(seen, vec![(HERE, false), (THERE, true)]);

        assert_eq!(StationBook::from_compound(&data), book);
    }

    #[test]
    fn an_empty_book_still_writes_the_list_and_a_corrupt_element_is_ignored() {
        // Always written, even empty (`serializeNBT`, `:48-51` has no
        // guard) — and a save without the key reads back empty.
        let book = StationBook::new();
        let data = book.to_compound();
        assert_eq!(
            data.get(&TAG_GATHER_LIST.into()),
            Some(&Tag::List(Vec::new()))
        );
        assert_eq!(StationBook::from_compound(&data), book);
        assert_eq!(StationBook::from_compound(&Compound::new()), book);

        // A record with no readable position, and one that is not a
        // compound at all, are skipped without panicking the read; a
        // record whose flag is absent reads `false` (`getBoolean`, `:72`);
        // a station read twice keeps the last flag (`put`, `:44`).
        let record = |at: [i32; 3], gathered: Option<i8>| {
            let mut fields = vec![(TAG_POS, crate::hut::position(at))];
            if let Some(value) = gathered {
                fields.push((TAG_GATHERED_ALREADY, Tag::Byte(value)));
            }
            Tag::compound(fields)
        };
        let no_pos = Tag::compound([
            (TAG_GATHERED_ALREADY, Tag::Byte(1)),
            ("name", Tag::String("broken".into())),
        ]);
        let data = Compound::from([(
            TAG_GATHER_LIST.into(),
            Tag::List(vec![
                record(HERE, Some(0)),
                no_pos,
                Tag::Int(7),
                record(THERE, None),
                record(HERE, Some(1)),
            ]),
        )]);
        let book = StationBook::from_compound(&data);
        assert_eq!(book.buildings(), vec![HERE, THERE]);
        assert_eq!(book.not_gathered(), vec![THERE]);
    }

    #[test]
    fn apply_marks_and_drops_the_two_station_effects() {
        // `MarkStationGathered` (`enchanter.rs:352`, `setAsGathered`
        // `:120-123`) marks — creating the entry when absent — and
        // `DropStation` (`enchanter.rs:264`, `removeWorker` `:141-145`)
        // removes. Both are executed: `true`.
        let mut book = StationBook::new();
        book.add_worker(HERE);

        assert!(book.apply(&Effect::MarkStationGathered {
            at: Pos::new(HERE[0], HERE[1], HERE[2]),
        }));
        assert_eq!(book.buildings(), vec![HERE]);
        assert!(book.not_gathered().is_empty());

        assert!(book.apply(&Effect::MarkStationGathered {
            at: Pos::new(THERE[0], THERE[1], THERE[2]),
        }));
        assert_eq!(book.buildings(), vec![HERE, THERE]);

        assert!(book.apply(&Effect::DropStation {
            at: Pos::new(HERE[0], HERE[1], HERE[2]),
        }));
        assert_eq!(book.buildings(), vec![THERE]);
    }

    #[test]
    fn apply_refuses_every_other_effect_and_leaves_the_book_unchanged() {
        // `SetDrainTarget` included: `job.setBuildingToDrainFrom(pos)` is
        // a job setting, not a map entry. Refused effects answer `false`
        // and change nothing.
        let mut book = StationBook::new();
        book.add_worker(HERE);
        book.set_as_gathered(THERE);
        let before = book.clone();

        assert!(!book.apply(&Effect::Say {
            key: "say.no_station"
        }));
        assert_eq!(book, before);
        assert!(!book.apply(&Effect::SetDrainTarget {
            at: Pos::new(HERE[0], HERE[1], HERE[2]),
        }));
        assert_eq!(book, before);
    }
}
