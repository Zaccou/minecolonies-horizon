//! What a raider has to remember across a save, and why it is an attachment.
//!
//! Java keeps five facts about a raider in its own fields and lets Forge write
//! them into the entity's `CompoundTag`:
//!
//! | Fact | Java field | Saved by |
//! |---|---|---|
//! | the colony it raids | `colony` (`AbstractEntityMinecoloniesRaider.java:84`) | `TAG_COLONY_ID` (`:228`, read `:248-255`) |
//! | the raid event inside that colony | `eventID` (`:104`) | `TAG_EVENT_ID` (`:229`, read `:247`) |
//! | when it spawned | `worldTimeAtSpawn` (`:94`) | `TAG_TIME` (`:227`, read `:246`) |
//! | its raid difficulty | `difficulty` (`:134`) | **nothing** — re-derived at registration (`:410`, `initStatsFor` `:533-537`) |
//! | where it first stood | `spawnPos` (`AbstractEntityMinecoloniesMonster.java:86`) | `TAG_SPAWN_POS` (`:333-337`, read `:343-346`) — **by Java only; the port does not save it** (see below) |
//!
//! **`spawnPos` is the one row of that table [`Raider`] does not carry.** Java
//! writes it (`Monster:333-337`) and reads it back (`:343-346`), and its only
//! reader in the tree is the camp's walk box:
//! `camp/aitasks/CampWalkAI.java:50`, `entity.getSpawnPos() == null ?
//! entity.blockPosition() : entity.getSpawnPos()`. A raid raider's `spawnPos` is
//! written and never read. The port keeps the value **volatile**
//! (`super::life::Life::spawn_pos`, captured by [`super::life::Life::monster_tick`])
//! and adds **no key** for it: a reloaded raider therefore re-captures on its next
//! tick instead of resuming the saved anchor, which is invisible for the 18 raid
//! types and would be wrong for a camp mob that respawns across a save. That is a
//! T8 rule with a Java line, not a decision taken here — `RAPPORT_AUDIT.md` §5
//! names it as a gap.
//!
//! The port has no per-entity NBT of its own: an `EntityPart` is stateless
//! (`GAP_RAIDS.md` §4.0), and the one carrier the SDK offers for state that
//! must survive a save is `AttachmentType` with a codec — "optional on-disk
//! representation" (`crates/horizon-mod-runtime/src/attachments.rs:355-372`).
//! [`RAIDER`] is that carrier, and [`Raider`] is its value.
//!
//! **Two keys are the port's own, and they are named as such.** Java resolves
//! the colony from its id through the colony manager
//! (`IColonyManager.getColonyByWorld(colonyId, level())`, `:253`); the port has
//! no colony index (`src/wiring.rs:32-37` declares the claim map missing), so
//! it cannot go from an id to a record. §4.1 of `GAP_RAIDS.md` names the two
//! primitives that would close that (M-1 `colony_by_id`, M-2 a public
//! `record_at`); until one exists, the raider saves **where its colony's record
//! stands** — the main building's position the caller already holds when it
//! reads the colony — and a reader goes back through that position. That is
//! [`KEY_MAIN_POS`], and it is not a Java tag.
//!
//! **The difficulty is saved here although Java re-derives it.** Java does not
//! write `difficulty` at all: `registerWithColony` (`:403-413`) runs again on
//! every reload, because `isRegistered` is not saved either (`:109`), and
//! `setMobAttributes` → `initStatsFor` (`:410`, `:533-537`) puts the number
//! back. The port has no such re-registration yet — T3 registers once, at
//! spawn — so a reloaded raider would hold the attribute values the engine
//! re-reads from its own saved attribute map while this value stayed behind.
//! Saving it keeps the two in step, and [`KEY_DIFFICULTY`] is named as
//! `minecolonies:difficulty` rather than `difficulty` so it cannot be mistaken
//! for one of Java's three tags.
//!
//! **The three Java tags keep Java's own reads.** `CompoundTag.getInt` and
//! `getLong` answer **zero** for a key of another kind as well as for a missing
//! one, and a zero colony or a zero event is what [`Raider::reload`] turns into
//! a discard (`:257-260`). Reading them strictly would be a *different*
//! behaviour, not a stricter one: it would drop a raider whose `time` tag a
//! hand-edited save turned into a string, where Java keeps it and never
//! despawns it. Only [`KEY_MAIN_POS`], which Java does not have, is read
//! strictly — [`Refusal`] is what a failure there costs, by name.

use mod_api::{AttachmentCodec, AttachmentError, AttachmentType, Compound, Tag};

/// The namespace every id in this module is built in (`Constants.MOD_ID`).
pub const NAMESPACE: &str = "minecolonies";

/// The attachment's name: `minecolonies:raider` is where the five facts live.
pub const ATTACHMENT_NAME: &str = "raider";

/// `TAG_TIME` — `worldTimeAtSpawn`, the game time the raider was stamped with
/// (`api/util/constant/NbtTagConstants.java:521`, written `:227`, read `:246`).
pub const KEY_TIME: &str = "time";

/// `TAG_COLONY_ID` — the colony's id, `0` for none
/// (`NbtTagConstants.java:61`, written `:228`, read `:248-255`).
pub const KEY_COLONY: &str = "colony";

/// `TAG_EVENT_ID` — the raid event's id inside that colony, `0` for none
/// (`NbtTagConstants.java:122`, written `:229`, read `:247`).
pub const KEY_EVENT: &str = "mc_event_id";

/// **The port's own key** (M-1/M-2): the block position of the block entity that
/// holds the colony's record — the main building, the anchor `wiring::colony_of`
/// answers with. Three ints, as `BlockPosUtil` lays a position out
/// (`api/util/BlockPosUtil.java:219-226`), in one `IntArray` so no second read
/// helper is needed.
pub const KEY_MAIN_POS: &str = "minecolonies:raider_main";

/// **The port's own key**: `difficulty` (`AbstractEntityMinecoloniesRaider.java:134`),
/// which Java re-derives on reload and the port saves (see the module note).
pub const KEY_DIFFICULTY: &str = "minecolonies:difficulty";

/// The five facts of one raider.
///
/// A flat `Copy` value on purpose: it is the *content* of one attachment, not an
/// entity. Nothing here reads a level, calls the host, or knows that a colony
/// exists — [`Raider::reload`] answers a verdict, it does not go looking for the
/// record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raider {
    /// The colony it raids, `0` for none — Java's `colony.getID()` or the `0`
    /// `:228` substitutes for a null colony.
    colony_id: i32,
    /// The block position of the block entity holding that colony's record. The
    /// port's stand-in for `getColonyByWorld`, see [`KEY_MAIN_POS`].
    main_pos: [i32; 3],
    /// The raid event's id inside that colony, `0` for none (`:229`).
    event_id: i32,
    /// The game time the raider was stamped with, `0` while it has not been —
    /// Java stamps it on the first cadence tick of `aiStep` (`:300-305`), so a
    /// raider fresh out of [`Raider::spawned`] carries `0`, exactly like Java.
    spawn_time: i64,
    /// Its raid difficulty (`:134`), the same `double` `setMobAttributes` hands
    /// `initStatsFor` (`RaiderMobUtils.java:70`, `:84`).
    difficulty: f64,
}

impl Raider {
    /// The value an absent attachment reads as: no colony, the origin, no event,
    /// never stamped, difficulty 1.0.
    ///
    /// `difficulty` is 1.0 because that is Java's field initialiser (`:134`), and
    /// the other four are zero because `CompoundTag.getInt`/`getLong` answer zero
    /// for an absent key — so this default is Java's own answer to a raider with
    /// no saved data. [`Raider::reload`] discards it, which is what Java does at
    /// `:257-260`.
    pub const fn empty() -> Raider {
        Raider {
            colony_id: 0,
            main_pos: [0, 0, 0],
            event_id: 0,
            spawn_time: 0,
            difficulty: 1.0,
        }
    }

    /// The value `RaiderMobUtils.spawn` leaves behind once it has called
    /// `setColony` (`:135`) and `setEventID` (`:136`).
    ///
    /// `spawn_time` is **0**: Java's `worldTimeAtSpawn` is only written by the
    /// first cadence tick of `aiStep` (`:302-305`), never by the spawn, and
    /// `shouldDespawn` reads `worldTimeAtSpawn != 0` first (`:221`) — so a raider
    /// saved between its spawn and that first tick comes back unstamped, and the
    /// port reproduces that instead of stamping early.
    pub const fn spawned(
        colony_id: i32,
        main_pos: [i32; 3],
        event_id: i32,
        difficulty: f64,
    ) -> Raider {
        Raider {
            colony_id,
            main_pos,
            event_id,
            spawn_time: 0,
            difficulty,
        }
    }

    /// The colony it raids; `0` means none.
    pub const fn colony_id(&self) -> i32 {
        self.colony_id
    }

    /// Where that colony's record stands — the block entity to re-read it from,
    /// once M-1 or M-2 exists.
    pub const fn main_pos(&self) -> [i32; 3] {
        self.main_pos
    }

    /// The raid event inside that colony; `0` means none.
    pub const fn event_id(&self) -> i32 {
        self.event_id
    }

    /// The game time it was stamped with; `0` means "not yet", as in Java
    /// (`:221`, `:302-305`).
    pub const fn spawn_time(&self) -> i64 {
        self.spawn_time
    }

    /// Its raid difficulty.
    pub const fn difficulty(&self) -> f64 {
        self.difficulty
    }

    /// Whether the spawn time has been stamped. `false` is Java's
    /// `worldTimeAtSpawn == 0`, the state in which `shouldDespawn` is `false`
    /// whatever the clock says (`:221`).
    pub const fn is_stamped(&self) -> bool {
        self.spawn_time != 0
    }

    /// The first cadence tick's stamp: `if (worldTimeAtSpawn == 0)
    /// worldTimeAtSpawn = level().getGameTime()` (`:302-305`).
    ///
    /// **Once, and never again**: the second and later calls change nothing, which
    /// is the whole point of the guard — a raider that re-stamped itself on every
    /// tick would never reach `TICKS_TO_DESPAWN` (`:219-222`). T4 calls this from
    /// its tick; the return value says whether the value moved.
    pub fn stamp(&mut self, now: i64) -> bool {
        if self.spawn_time != 0 {
            return false;
        }
        self.spawn_time = now;
        true
    }

    /// What reading this value back from a save means: keep the raider, or
    /// discard it — Java's `readAdditionalSaveData` verdict.
    ///
    /// `:257-260` is `if (colony == null || eventID == 0) remove(DISCARDED)`.
    /// Java's `colony == null` has **two** causes: the saved id was 0, or the
    /// colony manager did not know the id (`:253` answered null). The port can
    /// only decide the first — going from an id to a record is M-1 — so
    /// [`Discard::NoColony`] is exactly "the id is 0", and an id nobody can
    /// resolve stays a *keep* until M-1 lands. That is the honest half, not the
    /// whole rule, and it is named here rather than silently widened.
    pub const fn reload(&self) -> Reload {
        if self.colony_id == 0 {
            return Reload::Discard(Discard::NoColony);
        }
        if self.event_id == 0 {
            return Reload::Discard(Discard::NoEvent);
        }
        Reload::Keep(self.main_pos)
    }
}

/// What a reloaded raider is worth (`AbstractEntityMinecoloniesRaider.java:257-260`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two branches of Java's reload check, plus the position a keep hands back
pub enum Reload {
    /// It still names a colony and an event: read the record at that position.
    Keep([i32; 3]),
    /// `:259` — `this.remove(RemovalReason.DISCARDED)`.
    Discard(Discard),
}

/// Why a reloaded raider is discarded, named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two halves of Java's `colony == null || eventID == 0`
pub enum Discard {
    /// `colony == null` (`:257`): the saved colony id was 0. *(An id the port
    /// cannot resolve is M-1's half — see [`Raider::reload`].)*
    NoColony,
    /// `eventID == 0` (`:257`): the raider names no raid event.
    NoEvent,
}

impl Discard {
    /// The refusal's name, for a log line or a test.
    pub const fn name(self) -> &'static str {
        match self {
            Discard::NoColony => "no_colony",
            Discard::NoEvent => "no_event",
        }
    }
}

/// Why a compound could not be read as a [`Raider`], or written from one.
///
/// Every variant names the key it is about: a codec that fails is a refusal with
/// a reason, never an `unwrap` on data that came out of a save file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Refusal {
    /// The key is not in the compound at all. Java's `getInt` would answer 0;
    /// only the port's own strict keys refuse this way.
    Missing(&'static str),
    /// The key is there, but not as the kind it must be.
    WrongKind {
        /// The key.
        key: &'static str,
        /// What it had to be, in words, for the log line.
        expected: &'static str,
    },
    /// An integer array that is not the three coordinates of a position.
    WrongLength {
        /// The key.
        key: &'static str,
        /// How many it had to hold.
        expected: usize,
        /// How many it held.
        found: usize,
    },
    /// A number no attribute can hold: NaN or an infinity.
    NotFinite(&'static str),
}

impl Refusal {
    /// The refusal's name, and the key it is about.
    pub const fn name(self) -> &'static str {
        match self {
            Refusal::Missing(_) => "missing",
            Refusal::WrongKind { .. } => "wrong_kind",
            Refusal::WrongLength { .. } => "wrong_length",
            Refusal::NotFinite(_) => "not_finite",
        }
    }

    /// The key this refusal is about.
    pub const fn key(self) -> &'static str {
        match self {
            Refusal::Missing(key)
            | Refusal::WrongKind { key, .. }
            | Refusal::WrongLength { key, .. }
            | Refusal::NotFinite(key) => key,
        }
    }
}

/// **The attachment**: `minecolonies:raider`, saved with the entity, copied to
/// nobody, sent to no client.
///
/// `copy_on_death` is false because the raider *is* the value: Java's tags live
/// on the entity and die with it, and `copy_on_death` exists for values that
/// outlive a holder (a soulbound item). It also needs a codec to be allowed at
/// all (`attachments.rs:384-391`), which this type has.
///
/// `sync` is false because nothing on the client reads any of the five facts:
/// Java's `colony`, `eventID`, `worldTimeAtSpawn` and `difficulty` are plain
/// fields the client never receives.
pub static RAIDER: AttachmentType<Raider> = AttachmentType {
    namespace: NAMESPACE,
    name: ATTACHMENT_NAME,
    default: Raider::empty,
    codec: Some(AttachmentCodec {
        encode: encode,
        decode: decode,
    }),
    copy_on_death: false,
    sync: false,
};

/// The saved form of one [`Raider`]: Java's three tags, then the port's two.
///
/// Written in Java's own order (`:227-229`) so a reader comparing this against
/// `addAdditionalSaveData` sees the same three lines first. The two port keys
/// come after them and are named as the port's.
///
/// Refuses a non-finite difficulty: NBT can hold a NaN bit pattern, but no
/// attribute accepts one, so writing it would encode a raider that cannot be
/// given stats. [`Refusal::NotFinite`] is the name that costs.
pub fn to_compound(raider: &Raider) -> Result<Compound, Refusal> {
    if !raider.difficulty.is_finite() {
        return Err(Refusal::NotFinite(KEY_DIFFICULTY));
    }
    Ok(Compound::from([
        // `:227` — `compound.putLong(TAG_TIME, worldTimeAtSpawn)`
        (KEY_TIME.into(), Tag::Long(raider.spawn_time)),
        // `:228` — `compound.putInt(TAG_COLONY_ID, colony == null ? 0 : colony.getID())`
        (KEY_COLONY.into(), Tag::Int(raider.colony_id)),
        // `:229` — `compound.putInt(TAG_EVENT_ID, eventID)`
        (KEY_EVENT.into(), Tag::Int(raider.event_id)),
        // The port's own: the record's anchor (M-1/M-2) and the difficulty it
        // saves because nothing re-registers a reloaded raider yet.
        (KEY_MAIN_POS.into(), Tag::IntArray(raider.main_pos.to_vec())),
        (KEY_DIFFICULTY.into(), Tag::Double(raider.difficulty.to_bits())),
    ]))
}

/// The [`Raider`] a saved compound holds, or the named refusal.
///
/// **Java's three tags tolerate a wrong kind** — `CompoundTag.getInt` and
/// `getLong` answer 0 for a tag that is not a number, and `:257-260` turns that
/// 0 into a discard — so [`number`] does the same instead of refusing. The
/// port's own keys are strict: a missing or malformed [`KEY_MAIN_POS`] is a
/// [`Refusal`], because a keep with no anchor is a colony nobody can find.
pub fn from_compound(data: &Compound) -> Result<Raider, Refusal> {
    let main_pos = match data.get(&KEY_MAIN_POS.into()) {
        None => return Err(Refusal::Missing(KEY_MAIN_POS)),
        Some(Tag::IntArray(coords)) if coords.len() == 3 => [coords[0], coords[1], coords[2]],
        Some(Tag::IntArray(coords)) => {
            return Err(Refusal::WrongLength {
                key: KEY_MAIN_POS,
                expected: 3,
                found: coords.len(),
            })
        }
        Some(_) => {
            return Err(Refusal::WrongKind {
                key: KEY_MAIN_POS,
                expected: "an int array of three coordinates",
            })
        }
    };
    let difficulty = match data.get(&KEY_DIFFICULTY.into()) {
        // Java's field initialiser, for a save that predates this key.
        None => 1.0,
        Some(Tag::Double(bits)) => {
            let value = f64::from_bits(*bits);
            if !value.is_finite() {
                return Err(Refusal::NotFinite(KEY_DIFFICULTY));
            }
            value
        }
        Some(Tag::Float(bits)) => {
            let value = f64::from(f32::from_bits(*bits));
            if !value.is_finite() {
                return Err(Refusal::NotFinite(KEY_DIFFICULTY));
            }
            value
        }
        Some(_) => {
            return Err(Refusal::WrongKind {
                key: KEY_DIFFICULTY,
                expected: "a double",
            })
        }
    };
    Ok(Raider {
        // `:246` — `worldTimeAtSpawn = compound.getLong(TAG_TIME)`
        spawn_time: long(data, KEY_TIME),
        // `:250-254` — read only inside `if (compound.contains(TAG_COLONY_ID))`;
        // `getInt` on what is there.
        colony_id: number(data, KEY_COLONY),
        // `:247` — `eventID = compound.getInt(TAG_EVENT_ID)`
        event_id: number(data, KEY_EVENT),
        main_pos,
        difficulty,
    })
}

/// The `tag` behind one of Java's three tags, as Java reads it: a number of any
/// width, or 0 (`CompoundTag.getInt` and `getLong` on a missing or foreign tag).
fn number(data: &Compound, key: &str) -> i32 {
    match data.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        _ => 0,
    }
}

/// The same tolerance for `getLong`: a `Long` as saved, a narrower integer read
/// as Java widens it, and 0 for anything else.
fn long(data: &Compound, key: &str) -> i64 {
    match data.get(&key.into()) {
        Some(Tag::Long(value)) => *value,
        Some(Tag::Int(value)) => i64::from(*value),
        Some(Tag::Short(value)) => i64::from(*value),
        Some(Tag::Byte(value)) => i64::from(*value),
        _ => 0,
    }
}

/// The [`AttachmentCodec`]'s encoder: [`to_compound`], with the refusal folded
/// into the one name the attachment API has for it.
///
/// `AttachmentError::Encode` carries no payload (`attachments.rs:96-120`), so the
/// refusal's own name is lost at this boundary on purpose: a caller that wants
/// the reason calls [`to_compound`] itself. `spawn_raiders` does the same check
/// up front instead — its `Refusal::NotFinite` guard — so a raider is never
/// created and then found unsaveable.
fn encode(raider: &Raider) -> Result<Compound, AttachmentError> {
    to_compound(raider).map_err(|_| AttachmentError::Encode)
}

/// The codec's decoder: [`from_compound`], likewise folded into `Decode`.
fn decode(data: &Compound) -> Result<Raider, AttachmentError> {
    from_compound(data).map_err(|_| AttachmentError::Decode)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn position(x: i32, y: i32, z: i32) -> [i32; 3] {
        [x, y, z]
    }

    fn sample() -> Raider {
        let mut raider = Raider::spawned(7, position(-3, 71, 1208), 12, 2.5);
        assert!(raider.stamp(4_242), "the first stamp moves the value");
        raider
    }

    #[test]
    fn the_five_facts_come_back_from_the_codec() {
        let raider = sample();
        let saved = to_compound(&raider).expect("a finite difficulty is writable");
        let read = from_compound(&saved).expect("what this module wrote, it reads");
        assert_eq!(read, raider);
        assert_eq!(read.colony_id(), 7);
        assert_eq!(read.main_pos(), position(-3, 71, 1208));
        assert_eq!(read.event_id(), 12);
        assert_eq!(read.spawn_time(), 4_242);
        assert_eq!(read.difficulty(), 2.5);
    }

    #[test]
    fn the_codec_functions_agree_with_the_two_public_ones() {
        // The attachment's own function pointers, called as the runtime calls
        // them: a `Some(codec)` whose halves disagree with `to_compound` and
        // `from_compound` would save one raider and load another.
        let raider = sample();
        let saved = encode(&raider).expect("Encode");
        assert_eq!(decode(&saved).expect("Decode"), raider);
        assert_eq!(saved, to_compound(&raider).expect("the same compound"));
    }

    #[test]
    fn the_attachment_is_declared_as_the_raider_it_replaces() {
        assert_eq!(RAIDER.namespace, NAMESPACE);
        assert_eq!(RAIDER.name, ATTACHMENT_NAME);
        assert!(RAIDER.codec.is_some(), "a codec is what makes it survive a save");
        // `copy_on_death` false: the value is the entity's own state, as Java's
        // tags are (`:227-229`), and a copy on death would outlive it.
        assert!(!RAIDER.copy_on_death);
        // `sync` false: no client reads any of the five (`Raider`'s fields are
        // Java's plain fields, never sent).
        assert!(!RAIDER.sync);
        assert_eq!((RAIDER.default)(), Raider::empty());
    }

    #[test]
    fn java_s_three_keys_are_the_ones_java_writes() {
        // `NbtTagConstants.java:521`, `:61`, `:122`. A rename here would save a
        // raider Java could not read.
        assert_eq!(KEY_TIME, "time");
        assert_eq!(KEY_COLONY, "colony");
        assert_eq!(KEY_EVENT, "mc_event_id");
        let saved = to_compound(&sample()).expect("writable");
        assert!(matches!(saved.get(&KEY_TIME.into()), Some(Tag::Long(_))), "putLong");
        assert!(matches!(saved.get(&KEY_COLONY.into()), Some(Tag::Int(_))), "putInt");
        assert!(matches!(saved.get(&KEY_EVENT.into()), Some(Tag::Int(_))), "putInt");
    }

    #[test]
    fn a_wrong_kind_reads_as_zero_like_get_int_and_get_long() {
        // Java's `getInt`/`getLong` answer 0 for a tag of another kind; the two
        // consequences are the ones `:257-260` sees (a raider discarded) and
        // `:221` sees (a raider never despawned).
        let saved = Compound::from([
            (KEY_TIME.into(), Tag::String("yesterday".into())),
            (KEY_COLONY.into(), Tag::List(Vec::new())),
            (KEY_EVENT.into(), Tag::String("12".into())),
            (KEY_MAIN_POS.into(), Tag::IntArray(vec![1, 2, 3])),
        ]);
        let read = from_compound(&saved).expect("the port's own keys are intact");
        assert_eq!(read.spawn_time(), 0);
        assert_eq!(read.colony_id(), 0);
        assert_eq!(read.event_id(), 0);
        assert!(!read.is_stamped());
        assert_eq!(read.reload(), Reload::Discard(Discard::NoColony));
    }

    #[test]
    fn a_missing_main_pos_is_a_named_refusal() {
        let saved = Compound::from([
            (KEY_TIME.into(), Tag::Long(7)),
            (KEY_COLONY.into(), Tag::Int(7)),
            (KEY_EVENT.into(), Tag::Int(12)),
        ]);
        let refusal = from_compound(&saved).expect_err("a keep with no anchor is a refusal");
        assert_eq!(refusal, Refusal::Missing(KEY_MAIN_POS));
        assert_eq!(refusal.name(), "missing");
        assert_eq!(refusal.key(), KEY_MAIN_POS);
    }

    #[test]
    fn a_malformed_position_is_a_named_refusal_with_its_length() {
        let short = Compound::from([(KEY_MAIN_POS.into(), Tag::IntArray(vec![1, 2]))]);
        assert_eq!(
            from_compound(&short),
            Err(Refusal::WrongLength {
                key: KEY_MAIN_POS,
                expected: 3,
                found: 2
            })
        );
        let wrong = Compound::from([(KEY_MAIN_POS.into(), Tag::Long(2))]);
        assert_eq!(
            from_compound(&wrong),
            Err(Refusal::WrongKind {
                key: KEY_MAIN_POS,
                expected: "an int array of three coordinates"
            })
        );
    }

    #[test]
    fn a_non_finite_difficulty_is_never_written() {
        let mut raider = Raider::spawned(7, position(0, 64, 0), 12, f64::NAN);
        assert_eq!(to_compound(&raider), Err(Refusal::NotFinite(KEY_DIFFICULTY)));
        assert_eq!(encode(&raider), Err(AttachmentError::Encode));
        raider = Raider::spawned(7, position(0, 64, 0), 12, f64::INFINITY);
        assert_eq!(to_compound(&raider), Err(Refusal::NotFinite(KEY_DIFFICULTY)));
        // And a NaN that reached the file is refused on the way back in, not
        // handed to `set_attribute_base`.
        let saved = Compound::from([
            (KEY_MAIN_POS.into(), Tag::IntArray(vec![0, 64, 0])),
            (KEY_DIFFICULTY.into(), Tag::Double(f64::NAN.to_bits())),
        ]);
        assert_eq!(from_compound(&saved), Err(Refusal::NotFinite(KEY_DIFFICULTY)));
        assert_eq!(decode(&saved), Err(AttachmentError::Decode));
    }

    #[test]
    fn a_reload_without_a_colony_or_without_an_event_is_discarded() {
        // `:257-260` — `if (colony == null || eventID == 0) remove(DISCARDED)`.
        let no_colony = Raider::spawned(0, position(1, 2, 3), 12, 1.0);
        assert_eq!(no_colony.reload(), Reload::Discard(Discard::NoColony));
        let no_event = Raider::spawned(7, position(1, 2, 3), 0, 1.0);
        assert_eq!(no_event.reload(), Reload::Discard(Discard::NoEvent));
        // The empty attachment is both, and the colony is tested first, as in Java.
        assert_eq!(Raider::empty().reload(), Reload::Discard(Discard::NoColony));
        assert_eq!(Discard::NoColony.name(), "no_colony");
        assert_eq!(Discard::NoEvent.name(), "no_event");
        // A raider naming both keeps its anchor: that position is what a reader
        // re-reads the record from, and there is no other way to find it (M-1).
        assert_eq!(sample().reload(), Reload::Keep(position(-3, 71, 1208)));
    }

    #[test]
    fn a_raider_out_of_the_spawn_is_unstamped_and_stamps_once() {
        // `:302-305` — the stamp is written by the first cadence tick, not by the
        // spawn, and `:221` reads 0 as "do not despawn".
        let mut raider = Raider::spawned(7, position(0, 64, 0), 12, 1.0);
        assert!(!raider.is_stamped());
        assert_eq!(raider.spawn_time(), 0);
        assert!(raider.stamp(100));
        assert_eq!(raider.spawn_time(), 100);
        assert!(raider.is_stamped());
        // A second tick changes nothing, which is what lets `:219-222` count down.
        assert!(!raider.stamp(200));
        assert_eq!(raider.spawn_time(), 100);
        // And it survives the codec, so a reload keeps counting from the same tick.
        let read = from_compound(&to_compound(&raider).expect("writable")).expect("readable");
        assert_eq!(read.spawn_time(), 100);
    }

    #[test]
    fn a_save_without_the_port_s_two_keys_still_reads_what_java_saved() {
        // The shape of a save written before this module existed: Java's three
        // tags and nothing else. The two port keys then answer their Java
        // defaults — difficulty 1.0 (`:134`) — and the anchor refuses by name,
        // which is the only honest answer: `main_pos` has no Java counterpart.
        let java_only = Compound::from([
            (KEY_TIME.into(), Tag::Long(9_000)),
            (KEY_COLONY.into(), Tag::Int(7)),
            (KEY_EVENT.into(), Tag::Int(12)),
        ]);
        assert_eq!(from_compound(&java_only), Err(Refusal::Missing(KEY_MAIN_POS)));
        let with_anchor = Compound::from([
            (KEY_TIME.into(), Tag::Long(9_000)),
            (KEY_COLONY.into(), Tag::Int(7)),
            (KEY_EVENT.into(), Tag::Int(12)),
            (KEY_MAIN_POS.into(), Tag::IntArray(vec![4, 65, 4])),
        ]);
        let read = from_compound(&with_anchor).expect("readable");
        assert_eq!(read.difficulty(), 1.0);
        assert_eq!(read.spawn_time(), 9_000);
        assert_eq!(read.reload(), Reload::Keep([4, 65, 4]));
    }
}
