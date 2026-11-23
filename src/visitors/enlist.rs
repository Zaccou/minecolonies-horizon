//! How a guest stops being a guest: the price is taken, the seal is broken, and
//! one time in thirty-three he runs off with the goods.
//!
//! Java reference: `core/colony/interactionhandling/RecruitmentInteraction.java:152-212`
//! (`onServerResponseTriggered`), plus the two statistics keys it bumps
//! (`api/util/constant/StatisticsConstants.java:124-125`).
//!
//! **The order Java takes is the whole rule, and the price comes first.** Written
//! out, `:159-204` is:
//!
//! | # | What | Line |
//! | --- | --- | --- |
//! | 1 | is the colony under `getPotentialMaxCitizens()`? | `:159` |
//! | 2 | take the price from the player's inventory (creative skips it) | `:161-163` |
//! | 3 | **unregister the visitor** from the colony's visitor list | `:166` |
//! | 4 | clear its home building and its job | `:167-168` |
//! | 5 | **roll**: one in a hundred-ish he bolts | `:172` |
//! | 6 | create a citizen record and copy the visitor's own NBT into it | `:184-185` |
//! | 7 | clear the parents, keep the last position | `:186-187` |
//! | 8 | spawn the citizen body, **then** discard the visitor body | `:190-191` |
//! | 9 | announce, and post `CitizenAddedModEvent(HIRED)` | `:193-204` |
//!
//! Step 3 before step 5 is why **an absconding guest costs the player the price and
//! yields nothing**: the items left the inventory at step 2, the record left the
//! colony at step 3, and the roll at step 5 ends the method at `:178`. There is no
//! refund and no second roll.
//!
//! **`BAD_VISITOR_CHANCE = 2` is a 3 % chance, not 2 %.** The test is
//! `colony.getWorld().random.nextInt(100) <= BAD_VISITOR_CHANCE` (`:172`): draws
//! `0`, `1` and `2` all satisfy it, and that is three draws out of a hundred. The
//! constant's own name (`:70`, *"Chance for a bad visitor"*) reads like a
//! percentage and is off by one; [`ABSCOND_DRAWS`] says how many draws really bolt
//! and a test counts them.
//!
//! **The copy is a serialisation, not a field-by-field move** (`:185`), and that
//! decides what survives:
//!
//! | Field | Survives? | Why |
//! | --- | --- | --- |
//! | name, gender, suffix, texture, voice, skills, saturation, inventory, chat | **yes** | `CitizenData.serializeNBT` writes them (`:1318-1352`) and `deserializeNBT` reads them (`:1425-1502`) |
//! | last position | yes, **twice** | written from the live entity (`:1332`), then overwritten by the visitor's stored one at `:187` |
//! | parents | no | written (`:1369-1370`) then cleared at `:186` |
//! | job | no | cleared at `:168`, so `:1339` writes nothing |
//! | home building | no | cleared at `:167`; it is not part of the citizen compound |
//! | `rcost` / `rcostqty` / `sit` | **no** | written by `VisitorData.serializeNBT` (`VisitorData.java:57-60`), read by `VisitorData.deserializeNBT` only — the new record is a plain `CitizenData` |
//! | the id | **no** | `serializeNBT` writes `TAG_ID` (`:1320`) and `deserializeNBT` **never reads it back**, so the new citizen keeps the id the citizen counter gave it (the visitor's is negative, `VisitorManager.java:65`, `:298`) |
//!
//! That last row is the one worth stating out loud: had `deserializeNBT` read
//! `TAG_ID`, every recruited visitor would collide with the negative guest id it
//! came from and two records would answer to one key. It does not, and
//! [`Refusal::CitizenIdNotPositive`] is the port's guard on the same assumption.
//!
//! **A sixth field does survive and it is a wart**: `TAG_CHAT_OPTIONS` is written
//! (`:1358-1366`) and rebuilt on the new record (`:1491-1506`), so the freshly
//! hired citizen carries the **recruitment dialogue** that just recruited him. It
//! is inert — both halves test `instanceof IVisitorData`/`IVisitorDataView`
//! (`:137`, `:156`) and a citizen is neither — but it is a dangling chat option on
//! a citizen, and the port says so rather than pretend the copy is clean. The chat
//! list belongs to `crate::manager_03::interaction`, which is why nothing here
//! tries to strip it.

use super::offer::Answer;

/// `BAD_VISITOR_CHANCE` (`:70`). Its name says "chance"; the test at `:172` makes
/// it a bound on a hundred-sided draw.
pub const BAD_VISITOR_CHANCE: i32 = 2;
/// Where it is written.
pub const BAD_VISITOR_CHANCE_SOURCE: &str = "RecruitmentInteraction.java:70";

/// `nextInt(100)` (`:172`).
pub const ABSCOND_ROLL: i32 = 100;
/// Where it is written.
pub const ABSCOND_ROLL_SOURCE: &str = "RecruitmentInteraction.java:172";

/// How many of the hundred draws really bolt: `0`, `1` and `2` → **three**. The
/// constant above names two.
pub const ABSCOND_DRAWS: i32 = BAD_VISITOR_CHANCE + 1;

/// `MESSAGE_RECRUITMENT_RAN_OFF` (`TranslationConstants.java:584`).
pub const RAN_OFF_KEY: &str = "com.minecolonies.coremod.recruit.runaway";
/// `MESSAGE_RECRUITMENT_SUCCESS_CUSTOM` (`TranslationConstants.java:586`).
pub const SUCCESS_CUSTOM_KEY: &str = "com.minecolonies.coremod.recruit.message.custom";
/// `MESSAGE_RECRUITMENT_SUCCESS` (`TranslationConstants.java:588`).
pub const SUCCESS_KEY: &str = "com.minecolonies.coremod.recruit.message";

/// `StatisticsConstants.VISITORS_RECRUITED` (`StatisticsConstants.java:124`).
pub const STAT_ENLISTED: &str = "visitors_recruited";
/// `StatisticsConstants.VISITORS_ABSCONDED` (`:125`).
pub const STAT_ABSCONDED: &str = "visitors_absconded";

/// The source the mod event carries at `:204` (`CitizenAddedSource.HIRED`,
/// `CitizenAddedModEvent.java:53`).
///
/// The enum is `crate::events::CitizenAddedSource`, which already cites this very
/// line; the port names it here instead of declaring a second one, so the
/// conversion and the event bus cannot drift.
pub const EVENT_SOURCE: crate::events::CitizenAddedSource =
    crate::events::CitizenAddedSource::Hired;

/// Why the enlistment could not be decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// A draw outside `nextInt(100)`. A caller can hand one in; Java cannot draw
    /// one.
    DrawOutOfRange { draw: i32 },
    /// A citizen id that is not positive. **The port's own guard**: visitor ids are
    /// negative by construction (`VisitorManager.java:65`, `:298`) and citizen ids
    /// start at one, so a non-positive id here would make the two counters meet in
    /// one record.
    CitizenIdNotPositive { id: i32 },
}

impl Refusal {
    /// The namespaced name, value included.
    pub fn name(self) -> String {
        match self {
            Self::DrawOutOfRange { draw } => {
                format!("visitors.enlist.refusal.draw_out_of_range({draw})")
            }
            Self::CitizenIdNotPositive { id } => {
                format!("visitors.enlist.refusal.citizen_id_not_positive({id})")
            }
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl std::error::Error for Refusal {}

/// The guest as the conversion reads him — the fields the copy looks at.
///
/// Not `VisitorData`: `crate::entity::visitor::Visitor` owns that record. This is
/// the **input of one function**, so a caller that has the record in hand can hand
/// over exactly what the copy touches, and a test can say what does and does not
/// come out the other side.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the fields of the copy that decide something, plus the two it drops
pub struct Record {
    /// `TAG_NAME` (`CitizenData.java:1321`), kept.
    pub name: String,
    /// `TAG_SATURATION` (`:1337`), kept: the new citizen is as hungry as the guest.
    pub saturation: f64,
    /// `TAG_POS` read back at `:1451`, then overwritten at `:187`. Kept.
    pub last_position: [i32; 3],
    /// `hasCustomTexture()` (`:193`): which of the two success lines is sent.
    pub custom_texture: bool,
    /// `rcost` + `rcostqty` (`VisitorData.java:57-59`). **Dropped** — a plain
    /// `CitizenData` never reads those keys.
    pub recruit_cost: Option<(&'static str, i32)>,
    /// `sit` (`VisitorData.java:60`). **Dropped** for the same reason.
    pub sitting: Option<[i32; 3]>,
}

/// The citizen record the copy produces (`:184-187`).
#[derive(Clone, Debug, PartialEq)]
// exhaustive: what survives the serialisation, and nothing else
pub struct Citizen {
    /// The id `createAndRegisterCivilianData` handed out (`:184`) — positive, and
    /// **not** the visitor's.
    pub id: i32,
    /// `TAG_NAME`, kept (`:1321` → `:1427`).
    pub name: String,
    /// `TAG_SATURATION`, kept (`:1337` → `:1460`).
    pub saturation: f64,
    /// `setLastPosition(data.getLastPosition())` (`:187`), which wins over the
    /// entity's own position written at `:1332`.
    pub last_position: [i32; 3],
}

/// What the colony hears once the roll is known (`:172-200`).
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: three lines, and the first two are the two success variants
pub enum Message {
    /// `MESSAGE_RECRUITMENT_RAN_OFF` (`:177`).
    RanOff { name: String },
    /// `MESSAGE_RECRUITMENT_SUCCESS` or its `_CUSTOM` twin (`:193-200`).
    Enlisted { name: String, custom: bool },
}

impl Message {
    /// The translation key, and whether it is the custom variant.
    pub fn key(&self) -> &'static str {
        match self {
            Self::RanOff { .. } => RAN_OFF_KEY,
            Self::Enlisted { custom: true, .. } => SUCCESS_CUSTOM_KEY,
            Self::Enlisted { custom: false, .. } => SUCCESS_KEY,
        }
    }

    /// The statistic the colony bumps for this outcome (`:174-175`, `:180-181`).
    pub fn stat(&self) -> &'static str {
        match self {
            Self::RanOff { .. } => STAT_ABSCONDED,
            Self::Enlisted { .. } => STAT_ENLISTED,
        }
    }

    /// The name the line is formatted with (`:177`, `:195`, `:199`).
    pub fn name(&self) -> &str {
        match self {
            Self::RanOff { name } | Self::Enlisted { name, .. } => name,
        }
    }
}

/// The roll of `:172`, alone, so the odds can be counted rather than believed.
///
/// `draw` is the `nextInt(100)`; `Ok(Fate::Absconded)` is the guest bolting. Java
/// treats **any** answer whose `response` is not the recruit one earlier (`:156`),
/// so this function is only reached for that answer — [`Answer`] is the check, and
/// a caller that skips it is the caller's bug, not this table's.
pub fn fate(draw: i32) -> Result<Fate, Refusal> {
    if !(0..ABSCOND_ROLL).contains(&draw) {
        return Err(Refusal::DrawOutOfRange { draw });
    }
    if draw <= BAD_VISITOR_CHANCE {
        Ok(Fate::Absconded)
    } else {
        Ok(Fate::Enlisted)
    }
}

/// The two ends of the roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: he bolts, or he stays as a citizen
pub enum Fate {
    /// `:172-179` — the price is already gone and the record is already
    /// unregistered.
    Absconded,
    /// `:180-204`.
    Enlisted,
}

/// What the server does with the packet once space and purse are cleared.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: the two ends of `:172`, each with its line
pub enum Step {
    /// The guest left with the price (`:174-178`). Nothing became a citizen.
    Absconded(Message),
    /// A citizen was created, given the visitor's own body of data, and announced
    /// (`:184-204`).
    Enlisted { citizen: Citizen, message: Message },
}

/// The conversion itself (`:172-204`), from the roll and the new id.
///
/// **Everything before this call has already happened**: the price left the
/// player's inventory (`:161-163`) and the visitor left the colony's list
/// (`:166`). That is why both arms mean "the guest is gone" and only one of them
/// means "a citizen exists".
///
/// `citizen_id` is the id `createAndRegisterCivilianData` handed out (`:184`); the
/// port refuses a non-positive one for the reason in
/// [`Refusal::CitizenIdNotPositive`].
pub fn enlist(record: &Record, citizen_id: i32, draw: i32) -> Result<Step, Refusal> {
    if citizen_id <= 0 {
        return Err(Refusal::CitizenIdNotPositive { id: citizen_id });
    }
    match fate(draw)? {
        Fate::Absconded => Ok(Step::Absconded(Message::RanOff {
            name: record.name.clone(),
        })),
        Fate::Enlisted => Ok(Step::Enlisted {
            citizen: Citizen {
                id: citizen_id,
                name: record.name.clone(),
                saturation: record.saturation,
                last_position: record.last_position,
            },
            message: Message::Enlisted {
                name: record.name.clone(),
                custom: record.custom_texture,
            },
        }),
    }
}

/// The answer that reaches this file at all (`:156`): only the recruit one.
pub fn reached_by(answer: Answer) -> bool {
    answer.is_recruit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guest() -> Record {
        Record {
            name: "Astrid the Wanderer".to_string(),
            saturation: 12.5,
            last_position: [7, 64, -3],
            custom_texture: false,
            recruit_cost: Some(("minecraft:iron_ingot", 45)),
            sitting: Some([2, 64, 2]),
        }
    }

    #[test]
    fn the_chance_named_two_is_three_draws_out_of_a_hundred() {
        // `:70` says 2, `:172` says `<= 2`, and that is three values.
        assert_eq!(BAD_VISITOR_CHANCE, 2);
        assert_eq!(ABSCOND_ROLL, 100);
        assert_eq!(ABSCOND_DRAWS, 3);
        let bolted = (0..ABSCOND_ROLL)
            .filter(|draw| fate(*draw) == Ok(Fate::Absconded))
            .count();
        assert_eq!(bolted as i32, ABSCOND_DRAWS, "3 of 100, not 2 of 100");
        assert_eq!(fate(0), Ok(Fate::Absconded));
        assert_eq!(fate(2), Ok(Fate::Absconded));
        assert_eq!(fate(3), Ok(Fate::Enlisted), "the fourth draw stays");
        assert_eq!(fate(99), Ok(Fate::Enlisted));
    }

    #[test]
    fn a_draw_outside_the_percentage_is_refused_by_name() {
        assert_eq!(fate(100), Err(Refusal::DrawOutOfRange { draw: 100 }));
        assert_eq!(fate(-1), Err(Refusal::DrawOutOfRange { draw: -1 }));
    }

    #[test]
    fn the_guest_becomes_a_citizen_under_the_id_the_citizen_counter_gave() {
        // `:184` — the visitor's id is negative, the citizen's is not.
        let step = enlist(&guest(), 12, 50).expect("a legal enlistment");
        match step {
            Step::Enlisted { citizen, message } => {
                assert_eq!(citizen.id, 12);
                assert_eq!(citizen.name, "Astrid the Wanderer");
                assert_eq!(citizen.saturation, 12.5, ":1337 -> :1460, the hunger came along");
                assert_eq!(citizen.last_position, [7, 64, -3], ":187");
                assert_eq!(message.key(), SUCCESS_KEY);
                assert_eq!(message.stat(), STAT_ENLISTED);
            }
            Step::Absconded(_) => panic!("draw 50 is not in the bad band"),
        }
    }

    #[test]
    fn a_non_positive_citizen_id_is_refused_because_that_is_the_visitor_counter() {
        // `VisitorManager.java:65`, `:298` — every visitor id is negative.
        assert_eq!(
            enlist(&guest(), 0, 50),
            Err(Refusal::CitizenIdNotPositive { id: 0 })
        );
        assert_eq!(
            enlist(&guest(), -1, 50),
            Err(Refusal::CitizenIdNotPositive { id: -1 })
        );
    }

    #[test]
    fn an_absconding_guest_takes_the_price_with_him_and_leaves_no_citizen() {
        // `:161-178`: the items went at `:163`, the record at `:166`, the roll at
        // `:172` ends the method at `:178`. No refund exists in the code.
        let step = enlist(&guest(), 12, 2).expect("a legal draw");
        match step {
            Step::Absconded(message) => {
                assert_eq!(message.key(), RAN_OFF_KEY);
                assert_eq!(message.stat(), STAT_ABSCONDED);
                assert_eq!(message.name(), "Astrid the Wanderer");
            }
            Step::Enlisted { .. } => panic!("draw 2 is in the bad band"),
        }
    }

    #[test]
    fn the_two_success_lines_are_chosen_by_the_texture_not_by_the_tier() {
        // `:193-200`.
        let mut decorated = guest();
        decorated.custom_texture = true;
        match enlist(&decorated, 4, 99).expect("a legal enlistment") {
            Step::Enlisted { message, .. } => {
                assert_eq!(message.key(), SUCCESS_CUSTOM_KEY);
                assert_eq!(message.stat(), STAT_ENLISTED, "the stat is shared");
            }
            Step::Absconded(_) => panic!("draw 99 stays"),
        }
        match enlist(&guest(), 4, 99).expect("a legal enlistment") {
            Step::Enlisted { message, .. } => assert_eq!(message.key(), SUCCESS_KEY),
            Step::Absconded(_) => panic!("draw 99 stays"),
        }
    }

    #[test]
    fn the_price_and_the_seat_do_not_follow_the_guest_into_the_citizen() {
        // `VisitorData.serializeNBT` writes them (`:57-60`) and the new record is a
        // plain `CitizenData`, which reads its own keys only (`:1425-1502`).
        let record = guest();
        assert!(record.recruit_cost.is_some(), "the guest had a price");
        assert!(record.sitting.is_some(), "and a seat");
        match enlist(&record, 9, 50).expect("a legal enlistment") {
            Step::Enlisted { citizen, .. } => {
                // The type is the assertion: a `Citizen` has no price and no seat, so
                // neither value can follow.
                assert_eq!(citizen.id, 9);
                assert_eq!(citizen.name, record.name);
                assert_eq!(citizen.saturation, record.saturation);
            }
            Step::Absconded(_) => panic!("draw 50 stays"),
        }
    }

    #[test]
    fn only_the_recruit_answer_reaches_the_enlistment() {
        // `:156` — `response.equals(recruitAnswer) && data instanceof IVisitorData`.
        assert!(reached_by(Answer::Recruit));
        assert!(!reached_by(Answer::ShowStats));
        assert!(!reached_by(Answer::NotNow));
    }

    #[test]
    fn the_statistics_keys_are_the_two_the_colony_counts() {
        // `StatisticsConstants.java:124-125`, bumped at `:174-175` and `:180-181`.
        assert_eq!(STAT_ENLISTED, "visitors_recruited");
        assert_eq!(STAT_ABSCONDED, "visitors_absconded");
        assert_ne!(
            Message::RanOff { name: "x".into() }.stat(),
            Message::Enlisted { name: "x".into(), custom: false }.stat()
        );
        // And the mod event the enlistment posts is the bus's own variant, not a
        // second one: `crate::events::CitizenAddedSource` cites `:204`.
        assert_eq!(EVENT_SOURCE, crate::events::CitizenAddedSource::Hired);
        assert!(crate::events::CitizenAddedSource::ALL.contains(&EVENT_SOURCE));
    }
}
