//! What an idle citizen sounds like, and how often Java lets it out.
//!
//! Java reference: `api/sounds/EventType.java` (the seventeen genres, each an
//! id and a chance, `:6-66`) and `api/util/SoundUtils.java` —
//! `playRandomSound` (`:98-169`), which picks a genre from one draw, and
//! `playSoundAtCitizenWith` (`:249-305`), which then plays it only if the
//! genre's chance beats a second draw. The caller that drives both in Java is
//! `EntityCitizen.onLivingSoundUpdate` (`EntityCitizen.java:918-920`), itself
//! called every twenty ticks, by day, when the citizen is not silent; that
//! cadence belongs to the caller here too.
//!
//! **Nothing here draws, reads a world, or emits a sound.** The facts the
//! rule reads ([`Facts`]) and the two draws arrive in parameters, exactly as
//! Java reads them off the citizen — its saturation, its happiness, whether
//! it is sick, asleep or idle at its job, whether it rains. And the answer is
//! the **genre and its id**, never a sound asset: turning an id into a
//! `ModSoundEvents` entry is content, outside this port, so [`speak`] hands
//! back a [`Speech`] carrying the id with the `length`/`repetitions`/`volume`
//! Java passes to `queueSound` (`SoundUtils.java:305`: 60, 0, the volume),
//! ready for the caller to queue in `crate::manager_01::sound`.

/// One of the seventeen sound genres, `EventType.java:8-25`, in Java's order.
///
/// Each variant carries the two things Java stores on it: its chance
/// (`getChance`, `:53`) — a percentage over 100, so `2.0` plays two times in
/// a hundred — and its id (`getId`, `:62`), the string the sound tables are
/// keyed by. The slice that picks a genre is [`choose`]; the second lock is
/// [`speak`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    General,
    Noise,
    OffToBed,
    BadWeather,
    SaturationLow,
    SaturationHigh,
    BadHousing,
    GoodHousing,
    Greeting,
    Farewell,
    MissingEquipment,
    Happy,
    Unhappy,
    Sickness,
    Interaction,
    Success,
    Danger,
}

impl EventType {
    /// Every genre, in `EventType.java:8-25` declaration order.
    pub const ALL: [EventType; 17] = [
        EventType::General,
        EventType::Noise,
        EventType::OffToBed,
        EventType::BadWeather,
        EventType::SaturationLow,
        EventType::SaturationHigh,
        EventType::BadHousing,
        EventType::GoodHousing,
        EventType::Greeting,
        EventType::Farewell,
        EventType::MissingEquipment,
        EventType::Happy,
        EventType::Unhappy,
        EventType::Sickness,
        EventType::Interaction,
        EventType::Success,
        EventType::Danger,
    ];

    /// Every genre, for a caller that wants the list rather than the table.
    pub fn all() -> &'static [EventType; 17] {
        &Self::ALL
    }

    /// The genre's id, `EventType.java:8-25` (`getId`, `:62`).
    pub fn id(self) -> &'static str {
        match self {
            EventType::General => "general",
            EventType::Noise => "noise",
            EventType::OffToBed => "gotobed",
            EventType::BadWeather => "badweather",
            EventType::SaturationLow => "lowsaturation",
            EventType::SaturationHigh => "highsaturation",
            EventType::BadHousing => "badhousing",
            EventType::GoodHousing => "goodhousing",
            EventType::Greeting => "greeting",
            EventType::Farewell => "farewell",
            EventType::MissingEquipment => "missingequipment",
            EventType::Happy => "happy",
            EventType::Unhappy => "unhappy",
            EventType::Sickness => "sick",
            EventType::Interaction => "interaction",
            EventType::Success => "success",
            EventType::Danger => "danger",
        }
    }

    /// The genre's chance (`getChance`, `:53`), a percentage over 100.
    pub fn chance(self) -> f64 {
        match self {
            EventType::General => 0.2,
            EventType::Noise => 2.0,
            EventType::OffToBed => 2.0,
            EventType::BadWeather => 2.0,
            EventType::SaturationLow => 0.2,
            EventType::SaturationHigh => 0.2,
            EventType::BadHousing => 0.2,
            EventType::GoodHousing => 0.2,
            EventType::Greeting => 2.0,
            EventType::Farewell => 2.0,
            EventType::MissingEquipment => 2.0,
            EventType::Happy => 0.2,
            EventType::Unhappy => 0.2,
            EventType::Sickness => 0.2,
            EventType::Interaction => 100.0,
            EventType::Success => 20.0,
            EventType::Danger => 2.0,
        }
    }

    /// The genre an id names, or `None` when no genre carries it.
    pub fn from_id(id: &str) -> Option<EventType> {
        EventType::ALL.iter().copied().find(|kind| kind.id() == id)
    }
}

/// Java's standard volume (`SoundUtils.java:49`, `VOLUME`): what every genre
/// plays at except `Noise`, which passes `VOLUME / 2` in hard (`:166`).
pub const VOLUME: f32 = 0.5;

/// The facts `playRandomSound` reads off the citizen and the world
/// (`SoundUtils.java:100-163`). Every field is a value the port already
/// carries — saturation in `crate::citizens::Needs`, happiness as the total
/// `crate::citizens::happiness` computes, sickness in
/// `crate::citizens::happiness::disease`, idleness in
/// `crate::citizens::happiness::factors` — gathered here because the rule
/// must not go and fetch them itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    /// A player stands within ten blocks (`:79`, `:100-113`): the squared
    /// distance is under `10 * 10`, strictly.
    pub player_close: bool,
    /// `citizen.isAsleep()` (`:115`).
    pub asleep: bool,
    /// `citizen.getEntity().isPresent()` (`:149`): the sickness slice does
    /// not fire for a citizen with no entity in the world.
    pub present: bool,
    /// `citizen.getSaturation()` (`:122`): under 2 is low, 2 is not.
    pub saturation: f64,
    /// `getCitizenHappinessHandler().getHappiness(...)` (`:133`): under 5 is
    /// unhappy, 5 is not.
    pub happiness: f64,
    /// `getCitizenDiseaseHandler().isSick()` (`:149`).
    pub sick: bool,
    /// `getHomeBuilding().getBuildingLevelEquivalent()` (`:152`), or `None`
    /// when there is no home building at all — Java fires on either.
    pub home_level: Option<i32>,
    /// `worldIn.isRaining()` (`:156`).
    pub raining: bool,
    /// `citizen.isIdleAtJob()` (`:160`).
    pub idle_at_job: bool,
}

/// `playRandomSound`'s choice (`SoundUtils.java:98-169`), in Java's order.
///
/// `draw` is the caller's `rand.nextDouble()` (`:121`), in `0..1`. No player
/// close enough means no genre at all (`:100-113`); asleep means `OffToBed`
/// and out (`:115-119`), whatever the draw. Then the draw opens its slices,
/// boundaries inclusive: at most 0.1 the saturation pair, 0.2 the happiness
/// pair, 0.3 `General` — unconditional — and then sickness, housing, weather
/// and idleness, each behind its condition. Java is an `else if` chain, so a
/// slice whose condition fails (`0.35` but not sick) falls through to the
/// next slices rather than to `Noise`; only `0.8` and beyond, or every
/// condition missed, lands on `Noise` (`:166`).
pub fn choose(facts: &Facts, draw: f64) -> Option<EventType> {
    if !facts.player_close {
        return None;
    }
    if facts.asleep {
        return Some(EventType::OffToBed);
    }
    if draw <= 0.1 {
        Some(if facts.saturation < 2.0 {
            EventType::SaturationLow
        } else {
            EventType::SaturationHigh
        })
    } else if draw <= 0.2 {
        Some(if facts.happiness < 5.0 {
            EventType::Unhappy
        } else {
            EventType::Happy
        })
    } else if draw <= 0.3 {
        Some(EventType::General)
    } else if draw <= 0.4 && facts.present && facts.sick {
        Some(EventType::Sickness)
    } else if draw <= 0.5 && facts.home_level.is_none_or(|level| level <= 2) {
        Some(EventType::BadHousing)
    } else if draw <= 0.6 && facts.raining {
        Some(EventType::BadWeather)
    } else if draw <= 0.8 && facts.idle_at_job {
        Some(EventType::MissingEquipment)
    } else {
        Some(EventType::Noise)
    }
}

/// One sound that passed the second lock, shaped for `queueSound`
/// (`SoundUtils.java:305`): the genre's id, a length of 60 ticks, no
/// repetitions, and the volume Java plays it at. The position, source and
/// pitch `queueSound` also takes are the caller's, not this rule's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speech {
    /// The genre that won both draws.
    pub kind: EventType,
    /// The genre's id ([`EventType::id`]) — the name a sound table is keyed
    /// by, not a sound asset; resolving it is content, outside this port.
    pub sound_event: &'static str,
    /// `queueSound`'s length (`:305`): 60 ticks.
    pub length: i32,
    /// `queueSound`'s repetitions (`:305`): 0, played once.
    pub repetitions: u32,
    /// The volume: [`VOLUME`] for every genre but `Noise`, which Java calls
    /// with `VOLUME / 2` in hard (`:166`), so 0.25.
    pub volume: f32,
}

/// The second lock, `playSoundAtCitizenWith` (`SoundUtils.java:249-305`):
/// the genre's chance — a percentage over 100 — must beat the draw.
///
/// `chance_draw` is the caller's `rand.nextDouble() * 100` (`:292`), already
/// on the 0-to-100 scale Java compares it on, so a draw of 2.5 refuses a
/// genre at 2 and lets a genre at 100 through. The comparison is strict,
/// `chance > draw`, as Java writes it. `Noise` needs no special chance —
/// Java passes its own chance in hard (`:166`) — only its half volume.
pub fn speak(kind: EventType, chance_draw: f64) -> Option<Speech> {
    if kind.chance() > chance_draw {
        Some(Speech {
            kind,
            sound_event: kind.id(),
            length: 60,
            repetitions: 0,
            volume: if kind == EventType::Noise {
                VOLUME / 2.0
            } else {
                VOLUME
            },
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A loaded, awake, fed, content, healthy citizen in a level-5 home,
    /// with no rain and a job it is busy at: every conditional slice shut.
    fn facts() -> Facts {
        Facts {
            player_close: true,
            asleep: false,
            present: true,
            saturation: 10.0,
            happiness: 10.0,
            sick: false,
            home_level: Some(5),
            raining: false,
            idle_at_job: false,
        }
    }

    #[test]
    fn all_seventeen_genres_carry_their_id_and_chance() {
        let expected = [
            (EventType::General, "general", 0.2),
            (EventType::Noise, "noise", 2.0),
            (EventType::OffToBed, "gotobed", 2.0),
            (EventType::BadWeather, "badweather", 2.0),
            (EventType::SaturationLow, "lowsaturation", 0.2),
            (EventType::SaturationHigh, "highsaturation", 0.2),
            (EventType::BadHousing, "badhousing", 0.2),
            (EventType::GoodHousing, "goodhousing", 0.2),
            (EventType::Greeting, "greeting", 2.0),
            (EventType::Farewell, "farewell", 2.0),
            (EventType::MissingEquipment, "missingequipment", 2.0),
            (EventType::Happy, "happy", 0.2),
            (EventType::Unhappy, "unhappy", 0.2),
            (EventType::Sickness, "sick", 0.2),
            (EventType::Interaction, "interaction", 100.0),
            (EventType::Success, "success", 20.0),
            (EventType::Danger, "danger", 2.0),
        ];
        assert_eq!(EventType::all().len(), 17);
        assert_eq!(EventType::ALL.len(), 17);
        for (kind, id, chance) in expected {
            assert_eq!(kind.id(), id, "{kind:?}");
            assert_eq!(kind.chance(), chance, "{kind:?}");
            assert_eq!(EventType::from_id(id), Some(kind), "{id} round-trips");
        }
        assert_eq!(EventType::from_id("singing"), None);
        let mut ids: Vec<&str> = EventType::all().iter().map(|kind| kind.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 17, "an id carried by two genres");
    }

    #[test]
    fn the_first_slice_is_the_saturation_pair() {
        let mut hungry = facts();
        hungry.saturation = 1.0;
        assert_eq!(choose(&hungry, 0.05), Some(EventType::SaturationLow));
        assert_eq!(choose(&facts(), 0.05), Some(EventType::SaturationHigh));
        let mut exactly_two = facts();
        exactly_two.saturation = 2.0;
        assert_eq!(
            choose(&exactly_two, 0.05),
            Some(EventType::SaturationHigh),
            ":122 under 2 is low, 2 itself is not"
        );
    }

    #[test]
    fn the_second_slice_is_the_happiness_pair() {
        let mut glum = facts();
        glum.happiness = 4.0;
        assert_eq!(choose(&glum, 0.15), Some(EventType::Unhappy));
        assert_eq!(choose(&facts(), 0.15), Some(EventType::Happy));
        let mut exactly_five = facts();
        exactly_five.happiness = 5.0;
        assert_eq!(
            choose(&exactly_five, 0.15),
            Some(EventType::Happy),
            ":133 under 5 is unhappy, 5 itself is not"
        );
    }

    #[test]
    fn each_later_slice_lands_on_its_genre() {
        assert_eq!(choose(&facts(), 0.25), Some(EventType::General));

        let mut sick = facts();
        sick.sick = true;
        assert_eq!(choose(&sick, 0.35), Some(EventType::Sickness));

        let mut homeless = facts();
        homeless.home_level = None;
        assert_eq!(choose(&homeless, 0.45), Some(EventType::BadHousing));

        let mut wet = facts();
        wet.raining = true;
        assert_eq!(choose(&wet, 0.55), Some(EventType::BadWeather));

        let mut idle = facts();
        idle.idle_at_job = true;
        assert_eq!(choose(&idle, 0.75), Some(EventType::MissingEquipment));

        assert_eq!(choose(&facts(), 0.95), Some(EventType::Noise));
    }

    #[test]
    fn the_boundaries_are_inclusive() {
        let mut hungry = facts();
        hungry.saturation = 1.0;
        assert_eq!(
            choose(&hungry, 0.1),
            Some(EventType::SaturationLow),
            "0.1 exactly is still the first slice"
        );
        let mut glum = facts();
        glum.happiness = 4.0;
        assert_eq!(
            choose(&glum, 0.2),
            Some(EventType::Unhappy),
            "0.2 exactly is still the second slice"
        );
        assert_eq!(choose(&facts(), 0.3), Some(EventType::General));
    }

    #[test]
    fn a_failed_condition_falls_through_to_the_next_slice() {
        // 0.35 but not sick: Java's chain keeps looking, and a homeless
        // citizen is heard as bad housing, not as noise.
        let mut homeless = facts();
        homeless.home_level = None;
        assert_eq!(choose(&homeless, 0.35), Some(EventType::BadHousing));

        // 0.35, sick, but no entity in the world: :149 asks for both.
        let mut ghost = facts();
        ghost.sick = true;
        ghost.present = false;
        ghost.home_level = None;
        assert_eq!(choose(&ghost, 0.35), Some(EventType::BadHousing));

        // A level-2 home is still bad housing; level 3 is not.
        let mut level_two = facts();
        level_two.home_level = Some(2);
        assert_eq!(choose(&level_two, 0.45), Some(EventType::BadHousing));
        let mut level_three = facts();
        level_three.home_level = Some(3);
        assert_eq!(choose(&level_three, 0.45), Some(EventType::Noise));
    }

    #[test]
    fn asleep_is_off_to_bed_whatever_the_draw() {
        let mut sleeping = facts();
        sleeping.asleep = true;
        assert_eq!(choose(&sleeping, 0.05), Some(EventType::OffToBed));
        assert_eq!(choose(&sleeping, 0.95), Some(EventType::OffToBed));
    }

    #[test]
    fn no_player_close_means_no_genre() {
        let mut away = facts();
        away.player_close = false;
        assert_eq!(choose(&away, 0.05), None);
        assert_eq!(choose(&away, 0.95), None);

        // The player check comes first in Java (:100 before :115), so even
        // asleep goes unheard when nobody is near.
        let mut asleep_away = away;
        asleep_away.asleep = true;
        assert_eq!(choose(&asleep_away, 0.5), None);
    }

    #[test]
    fn noise_speaks_at_chance_two_and_half_volume() {
        assert_eq!(EventType::Noise.chance(), 2.0);
        let speech = speak(EventType::Noise, 0.0).expect("a zero draw always passes");
        assert_eq!(speech.kind, EventType::Noise);
        assert_eq!(speech.sound_event, "noise");
        assert_eq!(speech.volume, 0.25, "VOLUME / 2, SoundUtils.java:166");
        assert_eq!(speech.length, 60);
        assert_eq!(speech.repetitions, 0);
    }

    #[test]
    fn a_chance_draw_of_two_and_a_half_refuses_two_and_lets_hundred_through() {
        assert_eq!(speak(EventType::Noise, 2.5), None, "2 beats nothing at 2.5");
        let speech = speak(EventType::Interaction, 2.5).expect("100 beats 2.5");
        assert_eq!(speech.sound_event, "interaction");
        assert_eq!(speech.volume, VOLUME);

        // The lock is strict (:292): a draw equal to the chance refuses.
        assert_eq!(speak(EventType::Noise, 2.0), None);
        assert!(speak(EventType::Noise, 1.9).is_some());
    }

    #[test]
    fn every_genre_speaks_its_own_id_at_the_standard_volume_unless_noise() {
        for kind in EventType::all().iter().copied() {
            let speech = speak(kind, 0.0).expect("a zero draw always passes");
            assert_eq!(speech.kind, kind);
            assert_eq!(speech.sound_event, kind.id(), "{kind:?}");
            assert_eq!(speech.length, 60, "{kind:?}");
            assert_eq!(speech.repetitions, 0, "{kind:?}");
            let volume = if kind == EventType::Noise {
                VOLUME / 2.0
            } else {
                VOLUME
            };
            assert_eq!(speech.volume, volume, "{kind:?}");
        }
    }
}
