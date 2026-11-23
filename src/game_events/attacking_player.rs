//! `core/colony/pvp/AttackingPlayer.java`: the guards a player brings, and whether
//! that attack is one the colony has to take seriously.
//!
//! Java reference: `core/colony/pvp/AttackingPlayer.java`, **154 lines**, one class,
//! no branch beyond a null test and the two conjuncts of one `return`. It is the
//! per-player half of
//! PvP: a player, and the list of guards engaged against the citizens of a colony
//! he attacked. The colony half — the list of these players, the messages, the
//! "colony defended" notice — is `Colony.java:660-685` and `:1699-1768`, and it is
//! **not** here: it belongs to `crate::colony`, which owns the colony record these
//! values hang off. What is here is the value those methods hold, and the one rule
//! that decides whether an attack counts.
//!
//! | Rule | Java | Here |
//! | --- | --- | --- |
//! | which attacks are valid at all | `isValidAttack(citizen, colony)` `:55-70` | [`is_valid_attack`] |
//! | a new attacking player | constructor `:33-36`, `getPlayer` `:43-46` | [`AttackingPlayer::new`], [`AttackingPlayer::player`] |
//! | the guards, in insertion order | `guards` `:26`, `getGuards` `:77-80` | [`AttackingPlayer::guards`] |
//! | engaging a guard once | `addGuard` `:88-96` | [`AttackingPlayer::add_guard`] |
//! | is *this* player's attack valid | `isValidAttack(colony)` `:104-112` | [`AttackingPlayer::is_valid_attack`] |
//! | releasing a guard | `removeGuard` `:119-122` | [`AttackingPlayer::remove_guard`] — **it adds**, see below |
//! | dropping the guards that are gone | `refreshList` `:129-132` | [`AttackingPlayer::refresh_list`] |
//! | two of these are the same player | `equals`/`hashCode` `:135-153` | `PartialEq`/`Eq`/`Hash` |
//!
//! ## Three things the Java does that a "cleaner" port would hide
//!
//! 1. **`removeGuard` does not remove.** `:121` is `guards.add(guard)` — the same
//!    call `addGuard` makes one method above, without its `contains` test. Releasing
//!    a guard therefore **appends a second copy of it**, and calling it twice leaves
//!    the guard in the list twice. This is not a misreading: `:119-122` is the whole
//!    method, and the only caller (`Colony.java`) never calls it. The port keeps the
//!    Java's body and says so in [`AttackingPlayer::remove_guard`] rather than
//!    quietly writing the `remove` the name promises — a port that "fixed" it would
//!    be a different mod, and the day the caller appears the difference would be a
//!    behaviour change nobody recorded.
//! 2. **Equality ignores the guards.** `equals` compares `player` only (`:135-147`)
//!    and `hashCode` hashes `player` only (`:149-153`), so two attacking players of
//!    the same player with different guard lists are **equal**. That is not
//!    sloppiness, it is what makes `Colony.java:670` work:
//!    `attackingPlayers.remove(new AttackingPlayer(player))` relies on the guard list
//!    being no part of the identity. `PartialEq`, `Eq` and `Hash` here are written by
//!    hand for that reason.
//! 3. **The first clause short-circuits the raid levels.** `:63-66` returns `true`
//!    as soon as the attacked colony marks the *guard colony's* owner hostile, and
//!    never compares a raid level — which is why a guard colony a thousand times the
//!    size of the target may take part through that door. The second clause (`:68-69`)
//!    is the only one that reads them, and it reads them as `<=` with a factor of
//!    two: *exactly* twice is accepted.
//!
//! ## The numbers this file does not invent
//!
//! `getRaiderManager().getColonyRaidLevel()` (`:69`, twice) is a whole computation
//! and the port already has it: `crate::manager_03::raid::colony_raid_level`
//! (`RaidManager.java:823-854`). It arrives here as [`Settlement::raid_level`], the
//! same way every other module of this port takes a computed colony fact as a value.
//! `getPermissions()` is `crate::colony::Members` and `getRank(uuid)` is
//! [`Members::rank_of`](crate::colony::Members::rank_of) — including its answer for
//! somebody the colony has never heard of (`Rank::Neutral`, `Permissions.java:789-792`,
//! which is also what Java answers for a **null** owner: `players.get(null)` is null).
//! `getPermissions().getOwner()` is `crate::commands::rules::owner`, the port's single
//! reading of `Permissions.getOwner` (`Permissions.java:538`).
//!
//! ## What is not here, and why that is not an omission
//!
//! The five `Colony.java` methods that keep the list (`addGuardToAttackers`
//! `:1737-1768`, `isValidAttackingPlayer` `:1699-1713`, `isValidAttackingGuard`
//! `:1722-1726`, `updateAttackingPlayers` `:660-685`, `isColonyUnderAttack`
//! `:1775-1778`) are the registry, and they are `crate::colony`'s work, not this
//! value's. Two call sites are outside this file as well: the PvP gate in
//! `ColonyPermissionEventHandler.java:471` (guarded by `pvp_mode`) and the guard's
//! own target test in `AbstractEntityAIGuard.java:834`. And the "riposte" the brief
//! asks about is the guard AI's — this class says *whether* the attack is valid, it
//! never makes a guard attack. `src/game_events/MANQUANT.md` §18 names the two
//! primitives the callers are missing.

use std::hash::{Hash, Hasher};

use crate::colony::{Colony, Rank};
use crate::colony_world::Claim;
use crate::commands::rules::owner as colony_owner;
use crate::entity_ai::facts::Tuned;
use crate::entity_ai::threat::EntityId;

/// The factor the guard colony's raid level is compared against: `:69`, the `* 2`
/// of `<= colony.getRaiderManager().getColonyRaidLevel() * 2`. Written with its
/// source, as every constant of this port is.
pub const RAID_LEVEL_FACTOR: Tuned = Tuned::new(2, "core/colony/pvp/AttackingPlayer.java:69");

/// The class itself, for a report that has to name what this file ports.
pub const JAVA_SOURCE: &str = "core/colony/pvp/AttackingPlayer.java:16-154";

/// Why an attack, a guard, or a refresh was refused: the rule that fired, never a
/// bare `false`.
///
/// Java answers `boolean` to the two static questions and silently does nothing in
/// the other two places; the variants below name each of those answers, plus two
/// cases Java cannot reach because an entity object always answers (`isDead()`,
/// `blockPosition()`). A caller that cannot tell "that guard is not one of mine"
/// from "that guard's colony is not hostile" retries the wrong thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum Refusal {
    /// `citizen.getCitizenColonyHandler().getColonyOrRegister()` answered `null`
    /// (`:57-61`): a guard with no colony attacks nothing. Java tries to *register*
    /// the link first (`CitizenColonyHandler.java:184-192`), a write the port has no
    /// form of, so the caller passes the settlement it knows and this is the "nobody
    /// knows this guard's colony" case.
    GuardWithoutColony,
    /// The attacked colony does not mark the guard colony's owner hostile (`:68`):
    /// the first clause failed and the second one starts with this.
    NotHostile,
    /// The guard colony *is* hostile to the target's owner, but is more than twice
    /// its raid level (`:69`). A colony does not get to send a guard five times the
    /// size of the settlement it is attacking — that is what the `* 2` is for.
    RaidTooHigh { guard: i32, ceiling: i32 },
    /// This player has engaged no guard, so there is no attack to judge
    /// (`:106-109`). Java answers `false` without touching `guards.get(0)`.
    NoGuards,
    /// The guard is already in this player's list: `guards.contains(guard)`
    /// (`:90`) answered `true`, so `addGuard` answers `false` and adds nothing.
    GuardAlreadyEngaged { guard: EntityId },
    /// `refreshList` holds a guard the caller described nothing about. Java's
    /// predicate reads `isDead()` and `blockPosition()` off a live entity object
    /// (`:131`); in the port those two facts come from the caller, so a guard the
    /// caller cannot describe is a question the port refuses to guess.
    GuardNotObserved { guard: EntityId },
    /// The caller described one guard twice. Java's list holds entity objects, one
    /// observation per guard; two contradicting ones would make the answer depend on
    /// which came first.
    GuardObservedTwice { guard: EntityId },
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::GuardWithoutColony => "pvp.refusal.no_colony",
            Self::NotHostile => "pvp.refusal.not_hostile",
            Self::RaidTooHigh { .. } => "pvp.refusal.raid_level",
            Self::NoGuards => "pvp.refusal.no_guard",
            Self::GuardAlreadyEngaged { .. } => "pvp.refusal.engaged",
            Self::GuardNotObserved { .. } => "pvp.refusal.unobserved",
            Self::GuardObservedTwice { .. } => "pvp.refusal.observed_twice",
        }
    }

    /// The Java line this refusal comes from — `:131` and `:90` for the ones that
    /// are a Java answer, the method itself for the two the port adds.
    pub fn source(self) -> &'static str {
        match self {
            Self::GuardWithoutColony => "AttackingPlayer.java:57-61",
            Self::NotHostile => "AttackingPlayer.java:68",
            Self::RaidTooHigh { .. } => "AttackingPlayer.java:69",
            Self::NoGuards => "AttackingPlayer.java:106-109",
            Self::GuardAlreadyEngaged { .. } => "AttackingPlayer.java:90-95",
            Self::GuardNotObserved { .. } => "AttackingPlayer.java:131 (port's own)",
            Self::GuardObservedTwice { .. } => "AttackingPlayer.java:131 (port's own)",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

/// One colony as [`is_valid_attack`] reads it: the record `getPermissions()` and
/// `getRaiderManager()` come from, plus the raid level, which is a computation of
/// its own.
///
/// The record is the real one — `crate::colony::Colony` — because both ranks are
/// asked of the member list and the owner is `Permissions.getOwner`; restating the
/// two as booleans would hide which of the two questions failed.
#[derive(Clone, Copy, Debug)]
pub struct Settlement<'a> {
    /// The colony: its id, its dimension, its members.
    pub colony: &'a Colony,
    /// `getRaiderManager().getColonyRaidLevel()`, as
    /// `crate::manager_03::raid::colony_raid_level` computes it
    /// (`RaidManager.java:823-854`).
    pub raid_level: i32,
}

impl<'a> Settlement<'a> {
    /// One colony with its raid level.
    pub fn new(colony: &'a Colony, raid_level: i32) -> Settlement<'a> {
        Settlement { colony, raid_level }
    }

    /// `getPermissions().getRank(other.getPermissions().getOwner())` — the rank
    /// **this** colony gives the owner of **`other`** (`:63` and `:68` read it in
    /// both directions).
    ///
    /// A colony with no owner answers [`Rank::Neutral`], which is what Java's
    /// `getRank((UUID) null)` does: `players.get(null)` is null and the method falls
    /// back to `ranks.get(NEUTRAL_RANK_ID)` (`Permissions.java:789-792`).
    pub fn rank_of_owner_of(&self, other: &Settlement<'_>) -> Rank {
        match colony_owner(other.colony) {
            Some(player) => self.colony.members.rank_of(player),
            None => Rank::Neutral,
        }
    }
}

/// `isValidAttack(AbstractEntityCitizen, Colony)` (`:55-70`): may this guard take
/// part in an attack on this colony?
///
/// **The order is the rule.** A guard with no colony is refused first (`:57-61`);
/// then, if the attacked colony marks the guard colony's owner hostile, the answer is
/// yes **without looking at any raid level** (`:63-66`); only then does the second
/// clause ask whether the guard colony marks the target's owner hostile (`:68`) and
/// whether the guard colony's raid level is at most twice the target's (`:69`).
///
/// `guard` is `None` when `getColonyOrRegister()` answers null — the caller's
/// lookup, because the port's guards are handles, not colony records.
pub fn is_valid_attack(
    guard: Option<&Settlement<'_>>,
    colony: &Settlement<'_>,
) -> Result<(), Refusal> {
    let Some(guard_colony) = guard else {
        return Err(Refusal::GuardWithoutColony);
    };

    // `colony.getPermissions().getRank(guardColony.getPermissions().getOwner()).isHostile()`
    // (`:63`): the target itself marks the guard colony's owner as an enemy.
    if colony.rank_of_owner_of(guard_colony).is_hostile() {
        return Ok(());
    }

    // `guardColony.getPermissions().getRank(colony.getPermissions().getOwner()).isHostile()`
    // (`:68`): the guard's own colony is at war with the target.
    if !guard_colony.rank_of_owner_of(colony).is_hostile() {
        return Err(Refusal::NotHostile);
    }

    // `guardColony.getRaiderManager().getColonyRaidLevel() <= colony.…() * 2` (`:69`).
    // `wrapping_mul` because Java's `int * 2` wraps; raid levels are sums of five per
    // adult, five plus a squared building level per hut and three per research
    // (`RaidManager.java:823-848`), so no real colony comes near the wrap — but a port
    // that answered differently at the edge would not be this rule.
    let ceiling = colony.raid_level.wrapping_mul(RAID_LEVEL_FACTOR.v() as i32);
    if guard_colony.raid_level <= ceiling {
        Ok(())
    } else {
        Err(Refusal::RaidTooHigh {
            guard: guard_colony.raid_level,
            ceiling,
        })
    }
}

/// One guard as [`AttackingPlayer::refresh_list`] reads it: the two facts Java asks
/// the entity itself, and its identity.
///
/// `alive` is `!citizen.isDead()` (`EntityCitizen.java:1211-1214`, i.e.
/// `!isAlive()`), which the host answers with `living(entity)` then `living_alive`
/// (`host/living.rs:15`, `:123`). `at` is `citizen.blockPosition()`
/// (`host/entities.rs:150`). The identity is [`EntityId`], the port's name for the
/// identity of a living entity — **not** the colony citizen id: two entities cannot
/// share one, and a citizen id is not a handle the position and the health can be
/// asked of (`src/colony/colonie.rs:61-64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardState {
    pub guard: EntityId,
    pub alive: bool,
    pub at: [i32; 3],
}

impl GuardState {
    /// A guard the world still holds, where it stands.
    pub fn living(guard: EntityId, at: [i32; 3]) -> GuardState {
        GuardState {
            guard,
            alive: true,
            at,
        }
    }

    /// A guard whose `isDead()` answers true.
    pub fn dead(guard: EntityId, at: [i32; 3]) -> GuardState {
        GuardState {
            guard,
            alive: false,
            at,
        }
    }
}

/// The attacking player (`:16-154`): one player, and the guards engaged against the
/// colony he attacked, **in the order they joined**.
///
/// Java holds `List<AbstractEntityCitizen>` (`:26`) — an `ArrayList`, so insertion
/// order, duplicates allowed. The port holds [`EntityId`] handles in a `Vec`, which is
/// the same list with the same order: `Colony.addGuardToAttackers`
/// (`Colony.java:1737-1768`) appends, and the "colony defended" notice counts
/// `getGuards().size()`.
///
/// The two order-sensitive places are worth naming: [`AttackingPlayer::guards`] is a
/// slice, so nobody can append behind the class's back (Java returns
/// `ImmutableList.copyOf`, `:79`), and [`AttackingPlayer::is_valid_attack`] judges
/// **only the first guard** — the second one's colony is never consulted.
#[derive(Clone, Debug)]
pub struct AttackingPlayer {
    /// The player which is attacking (`:21`): the UUID every colony list keys on
    /// (`host/players.rs:18`, `crate::colony::Members`).
    player: u128,
    /// The guards coming with him (`:26`), in insertion order.
    guards: Vec<EntityId>,
}

impl AttackingPlayer {
    /// `new AttackingPlayer(Player)` (`:33-36`): a player who has engaged nobody yet.
    pub fn new(player: u128) -> AttackingPlayer {
        AttackingPlayer {
            player,
            guards: Vec::new(),
        }
    }

    /// `getPlayer()` (`:43-46`). The UUID, not a handle: a `PlayerRef` is resolved per
    /// call (`host/players.rs:18`) and the class keeps its player across ticks.
    pub fn player(&self) -> u128 {
        self.player
    }

    /// `getGuards()` (`:77-80`): the list as it stands, insertion order preserved.
    ///
    /// Java copies into an `ImmutableList`; a borrow is the same guarantee without the
    /// copy, and it cannot be appended to.
    pub fn guards(&self) -> &[EntityId] {
        &self.guards
    }

    /// `addGuard(AbstractEntityCitizen)` (`:88-96`): engage this guard once.
    ///
    /// `guards.contains(guard)` is the whole test, so the same guard twice is refused
    /// and nothing is added; a **different** guard is appended after the ones already
    /// there. Java's `true`/`false` is `Ok(())`/`Err(GuardAlreadyEngaged)` here.
    pub fn add_guard(&mut self, guard: EntityId) -> Result<(), Refusal> {
        if self.guards.contains(&guard) {
            return Err(Refusal::GuardAlreadyEngaged { guard });
        }
        self.guards.push(guard);
        Ok(())
    }

    /// `isValidAttack(Colony)` (`:104-112`): this player's attack, judged on his
    /// **first** guard and on nothing else.
    ///
    /// The empty test comes first, as in Java (`:106-109`): with no guard the answer
    /// is [`Refusal::NoGuards`] and nothing else is read, not even the observations.
    /// Java then calls `AttackingPlayer.isValidAttack(guards.get(0), colony)` on the
    /// citizen object it holds; the port holds handles, so `observed` is the caller's
    /// lookup from a guard to the colony it belongs to — and the **class** picks the
    /// entry of `guards()[0]`, so a caller cannot make the mistake of describing the
    /// second guard instead. A first guard the caller does not describe is
    /// [`Refusal::GuardNotObserved`]: Java cannot reach that case, an entity object
    /// always answers `getCitizenColonyHandler()`.
    ///
    /// `None` in an entry is `getColonyOrRegister()` answering null (`:57-61`). An id
    /// written twice here is read as its **first** entry: only `guards()[0]` is judged,
    /// so a second entry for a guard that is not first is never looked at. (The
    /// [`Self::refresh_list`] pass, which judges every guard, refuses the ambiguity
    /// instead of picking.)
    pub fn is_valid_attack(
        &self,
        observed: &[(EntityId, Option<Settlement<'_>>)],
        colony: &Settlement<'_>,
    ) -> Result<(), Refusal> {
        let Some(first) = self.guards.first().copied() else {
            return Err(Refusal::NoGuards);
        };
        let Some((_, settlement)) = observed.iter().find(|(guard, _)| *guard == first) else {
            return Err(Refusal::GuardNotObserved { guard: first });
        };
        is_valid_attack(settlement.as_ref(), colony)
    }

    /// `removeGuard(AbstractEntityCitizen)` (`:119-122`) — which **adds the guard**.
    ///
    /// `:121` is `guards.add(guard)`, not `guards.remove(guard)`: no `contains` test,
    /// no removal. Java's only caller never calls it (`Colony.java` has no
    /// `removeGuard` call at all), so the bug has never had a symptom. The port keeps
    /// it exactly as written and records it here instead of writing the removal the
    /// name promises — the day a caller appears, "release that guard" would otherwise
    /// mean two different things in the two codebases.
    ///
    /// Consequence a caller must know: this grows the list, and a caller that calls it
    /// in a loop grows it without bound. See [`Refusal`] — there is no refusal here,
    /// because the Java has no test to refuse.
    pub fn remove_guard(&mut self, guard: EntityId) {
        self.guards.push(guard);
    }

    /// `refreshList(final Colony colony)` (`:129-132`): drop every guard that is dead
    /// or that no longer stands inside the colony.
    ///
    /// Java's predicate is `citizen.isDead() || !colony.isCoordInColony(colony.getWorld(),
    /// citizen.blockPosition())` and it runs through `removeIf`, so **both** conditions
    /// remove, in one pass, and a guard that is dead *and* outside is removed once.
    /// The insertion order of the survivors is kept, and so is a duplicate (Java's
    /// `removeIf` removes every matching element, which with duplicates means all of
    /// them).
    ///
    /// `claim` is `isCoordInColony`: `Colony.java:1307` asks the chunk's owning colony,
    /// which the port already answers through `crate::colony_world::Claim` —
    /// `Manager::owner_at` for real (`src/manager/index.rs:188`), a table in a test.
    /// Being inside is `owner_at == Some(colony.id)`, because `isCoordInColony`
    /// compares the **owner**, not a static claim (`src/base/claims.rs:84-89`).
    ///
    /// Java returns nothing; the caller then checks whether the list became empty and
    /// sends `COLONY_DEFENDED_SUCCESS_MESSAGE` (`Colony.java:676-683`). The removed ids
    /// are returned in list order so that caller has what it needs without a second
    /// pass. Nothing is removed when a guard has no observation, or two: the answer
    /// would depend on data the port cannot check, so it is refused whole rather than
    /// half-applied.
    pub fn refresh_list(
        &mut self,
        colony: &Colony,
        observed: &[GuardState],
        claim: &impl Claim,
    ) -> Result<Vec<EntityId>, Refusal> {
        for (index, state) in observed.iter().enumerate() {
            if observed[index + 1..]
                .iter()
                .any(|other| other.guard == state.guard)
            {
                return Err(Refusal::GuardObservedTwice { guard: state.guard });
            }
        }

        // Built into new lists and swapped in at the end: a guard nobody described
        // leaves the class exactly as it was rather than half refreshed.
        let mut kept = Vec::with_capacity(self.guards.len());
        let mut removed = Vec::new();
        for guard in self.guards.iter().copied() {
            let Some(state) = observed.iter().find(|state| state.guard == guard) else {
                return Err(Refusal::GuardNotObserved { guard });
            };
            let inside = claim.owner_at(&colony.dimension, state.at) == Some(colony.id);
            if state.alive && inside {
                kept.push(guard);
            } else {
                removed.push(guard);
            }
        }
        self.guards = kept;
        Ok(removed)
    }
}

// `equals`/`hashCode` (`:135-153`): the **player** is the identity, the guards are
// not part of it. Hand-written rather than derived for that one reason — a derived
// `PartialEq` would compare the guard lists and break `Colony.java:670`, where
// `attackingPlayers.remove(new AttackingPlayer(player))` finds the entry by player.
impl PartialEq for AttackingPlayer {
    fn eq(&self, other: &AttackingPlayer) -> bool {
        self.player == other.player
    }
}

impl Eq for AttackingPlayer {}

impl Hash for AttackingPlayer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.player.hash(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, hash_map::DefaultHasher};
    use std::hash::{Hash, Hasher};

    const PLAYER: u128 = 0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10;
    const OTHER_PLAYER: u128 = 0x1112_1314_1516_1718_191a_1b1c_1d1e_1f20;
    const GUARD: EntityId = EntityId(41);
    const SECOND_GUARD: EntityId = EntityId(42);

    /// A colony whose `founder` is its owner, at the origin of the overworld.
    fn colony(id: i32, founder: u128) -> Colony {
        Colony::new(id, "colony", "minecraft:overworld", [0, 64, 0], founder)
    }

    /// The attacker's colony: owned by `PLAYER`, who is its only member.
    fn attacking(id: i32) -> Colony {
        colony(id, PLAYER)
    }

    /// The attacker's colony as the **second** clause of `:68` needs it: owned by
    /// `PLAYER`, and marking `OTHER_PLAYER` — the attacked colony's owner — hostile.
    /// Without this, `:68`'s `getRank(colony.getPermissions().getOwner()).isHostile()`
    /// answers `Neutral` and no raid level is ever compared.
    fn at_war(id: i32) -> Colony {
        let mut colony = colony(id, PLAYER);
        colony.members.set(OTHER_PLAYER, Rank::Hostile);
        colony
    }

    /// The attacked colony, owned by somebody else, who marked `PLAYER` hostile when
    /// `hostile_to_attacker` is set (`Permissions.getRank` answers `Hostile`).
    fn attacked(id: i32, hostile_to_attacker: bool) -> Colony {
        let mut colony = colony(id, OTHER_PLAYER);
        if hostile_to_attacker {
            colony.members.set(PLAYER, Rank::Hostile);
        }
        colony
    }

    /// The claim book a test gives `refresh_list`: a position's owning colony.
    /// Stands for `Manager::owner_at` without a whole manager.
    struct Claims(BTreeMap<[i32; 3], i32>);

    impl Claims {
        fn new(entries: &[([i32; 3], i32)]) -> Claims {
            Claims(entries.iter().copied().collect())
        }
    }

    impl Claim for Claims {
        fn owner_at(&self, _dimension: &str, at: [i32; 3]) -> Option<i32> {
            self.0.get(&at).copied()
        }
    }

    fn inside() -> Claims {
        Claims::new(&[([10, 64, 10], 1), ([20, 64, 20], 1)])
    }

    // ── `isValidAttack(citizen, colony)` — `:55-70` ────────────────────────

    #[test]
    fn a_guard_whose_colony_the_target_marks_hostile_may_attack() {
        // `:63-66`: the first clause alone is enough.
        let guard = attacking(1);
        let target = attacked(2, true);
        assert_eq!(
            is_valid_attack(Some(&Settlement::new(&guard, 0)), &Settlement::new(&target, 0)),
            Ok(())
        );
    }

    #[test]
    fn the_first_clause_returns_before_any_raid_level_is_compared() {
        // A guard colony a thousand times the size of the target: still accepted,
        // because `:63-66` returns before `:69` is reached.
        let guard = attacking(1);
        let target = attacked(2, true);
        assert_eq!(
            is_valid_attack(
                Some(&Settlement::new(&guard, 10_000)),
                &Settlement::new(&target, 10)
            ),
            Ok(()),
            "the raid ceiling of `:69` is the second clause's"
        );
    }

    #[test]
    fn a_guard_colony_at_exactly_twice_the_raid_level_is_accepted() {
        // `:69` is `<=`, not `<`.
        let guard = at_war(1);
        let target = attacked(2, false);
        assert_eq!(
            is_valid_attack(
                Some(&Settlement::new(&guard, 20)),
                &Settlement::new(&target, 10)
            ),
            Ok(())
        );
    }

    #[test]
    fn one_raid_level_above_the_ceiling_is_refused_with_both_levels() {
        let guard = at_war(1);
        let target = attacked(2, false);
        assert_eq!(
            is_valid_attack(
                Some(&Settlement::new(&guard, 21)),
                &Settlement::new(&target, 10)
            ),
            Err(Refusal::RaidTooHigh {
                guard: 21,
                ceiling: 20
            })
        );
    }

    #[test]
    fn the_ceiling_doubles_with_the_wrapping_of_a_java_int() {
        // `:69` is an `int * 2`. Java wraps; the port wraps rather than saturating or
        // widening, so the answer at the edge is the same one the Java gives. No real
        // colony reaches this: the level is a sum of fives and research threes
        // (`RaidManager.java:823-848`).
        let guard = at_war(1);
        let target = attacked(2, false);
        assert_eq!(
            is_valid_attack(
                Some(&Settlement::new(&guard, 0)),
                &Settlement::new(&target, i32::MAX)
            ),
            Err(Refusal::RaidTooHigh {
                guard: 0,
                ceiling: -2
            })
        );
    }

    #[test]
    fn a_guard_colony_the_target_is_not_at_war_with_is_refused() {
        // `:68`: the second clause needs the guard's own colony to mark the target's
        // owner hostile.
        let guard = attacking(1);
        let target = attacked(2, false);
        assert_eq!(
            is_valid_attack(Some(&Settlement::new(&guard, 0)), &Settlement::new(&target, 0)),
            Err(Refusal::NotHostile)
        );
    }

    #[test]
    fn a_guard_with_no_colony_is_refused_before_anything_else() {
        // `:57-61`: `getColonyOrRegister()` answered null.
        let target = attacked(2, true);
        assert_eq!(
            is_valid_attack(None, &Settlement::new(&target, 0)),
            Err(Refusal::GuardWithoutColony)
        );
    }

    // ── the attacking player itself — `:33-46` ────────────────────────────

    #[test]
    fn a_new_attacking_player_keeps_his_player_and_engages_nobody() {
        let player = AttackingPlayer::new(PLAYER);
        assert_eq!(player.player(), PLAYER);
        assert!(player.guards().is_empty());
    }

    #[test]
    fn adding_a_guard_keeps_the_insertion_order() {
        // `guards` is an `ArrayList` (`:26`): appended, never sorted.
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(SECOND_GUARD).expect("first time");
        player.add_guard(GUARD).expect("first time");
        assert_eq!(player.guards(), &[SECOND_GUARD, GUARD]);
    }

    #[test]
    fn adding_the_same_guard_twice_is_refused_and_leaves_the_list_alone() {
        // `:90-95`.
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        assert_eq!(
            player.add_guard(GUARD),
            Err(Refusal::GuardAlreadyEngaged { guard: GUARD })
        );
        assert_eq!(player.guards(), &[GUARD], "nothing was added");
    }

    // ── `isValidAttack(colony)` — `:104-112` ──────────────────────────────

    #[test]
    fn the_attack_is_the_first_guard_s_and_only_his() {
        // `:111` judges `guards.get(0)`; the second guard's colony is never read, even
        // though the caller described it in the same table.
        let at_war_guard = at_war(1);
        let peaceful = attacking(3);
        let target = attacked(2, false);

        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(SECOND_GUARD).expect("first time"); // peaceful, first
        player.add_guard(GUARD).expect("first time"); // at war, second
        let observed = [
            (SECOND_GUARD, Some(Settlement::new(&peaceful, 0))),
            (GUARD, Some(Settlement::new(&at_war_guard, 0))),
        ];
        assert_eq!(
            player.is_valid_attack(&observed, &Settlement::new(&target, 0)),
            Err(Refusal::NotHostile),
            "the at-war guard is in the list and in the observations, and is not read"
        );

        // Put the at-war guard first and the same two observations answer yes: the list
        // position is the whole difference.
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        player.add_guard(SECOND_GUARD).expect("first time");
        assert_eq!(
            player.is_valid_attack(&observed, &Settlement::new(&target, 0)),
            Ok(())
        );
    }

    #[test]
    fn an_attacking_player_with_no_guard_is_refused_before_anything_is_read() {
        // `:106-109`: `guards.isEmpty()` answers `false` and `guards.get(0)` is never
        // evaluated, so neither the observations nor the colony change the answer.
        let target = attacked(2, true);
        let player = AttackingPlayer::new(PLAYER);
        let observed = [(GUARD, Some(Settlement::new(&target, 0)))];
        assert_eq!(
            player.is_valid_attack(&observed, &Settlement::new(&target, 0)),
            Err(Refusal::NoGuards)
        );
        assert_eq!(
            player.is_valid_attack(&[], &Settlement::new(&target, 0)),
            Err(Refusal::NoGuards),
            "no guard, no attack — and not `GuardNotObserved` either"
        );
    }

    #[test]
    fn a_first_guard_with_no_known_colony_is_refused_through_the_list_too() {
        // `:57-61` reached through the instance method: the entry exists and says
        // "no colony".
        let target = attacked(2, true);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        assert_eq!(
            player.is_valid_attack(&[(GUARD, None)], &Settlement::new(&target, 0)),
            Err(Refusal::GuardWithoutColony)
        );
    }

    #[test]
    fn a_first_guard_the_caller_did_not_describe_is_refused() {
        let target = attacked(2, true);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        assert_eq!(
            player.is_valid_attack(&[(SECOND_GUARD, None)], &Settlement::new(&target, 0)),
            Err(Refusal::GuardNotObserved { guard: GUARD }),
            "the described guard is not the one in the list"
        );
    }

    // ── `removeGuard` — `:119-122` ────────────────────────────────────────

    #[test]
    fn releasing_a_guard_adds_him_again() {
        // `:121` is `guards.add(guard)`. Written as found: the port does not turn the
        // name into a behaviour the Java does not have.
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        player.remove_guard(GUARD);
        assert_eq!(player.guards(), &[GUARD, GUARD], "`:121` appended a second copy");
        // …and calling it twice is two appends, not an empty list.
        player.remove_guard(GUARD);
        assert_eq!(player.guards().len(), 3);
    }

    // ── `refreshList` — `:129-132` ────────────────────────────────────────

    #[test]
    fn refreshing_drops_a_dead_guard_and_keeps_the_living_one_in_order() {
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        player.add_guard(SECOND_GUARD).expect("first time");
        let observed = [
            GuardState::dead(GUARD, [10, 64, 10]),
            GuardState::living(SECOND_GUARD, [20, 64, 20]),
        ];
        assert_eq!(player.refresh_list(&colony, &observed, &inside()), Ok(vec![GUARD]));
        assert_eq!(player.guards(), &[SECOND_GUARD]);
    }

    #[test]
    fn refreshing_drops_a_guard_that_no_longer_stands_in_the_colony() {
        // `colony.isCoordInColony(colony.getWorld(), citizen.blockPosition())`: the
        // chunk's owner is compared to the colony's id (`Colony.java:1307`).
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        // Same position, owned by somebody else — a `-1`/0 sentinel is not needed to
        // make the point, and an unclaimed position is the second half.
        let elsewhere = Claims::new(&[([10, 64, 10], 9)]);
        let observed = [GuardState::living(GUARD, [10, 64, 10])];
        assert_eq!(
            player.refresh_list(&colony, &observed, &elsewhere),
            Ok(vec![GUARD])
        );
        assert!(player.guards().is_empty());

        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        let unclaimed = Claims::new(&[]);
        assert_eq!(
            player.refresh_list(&colony, &observed, &unclaimed),
            Ok(vec![GUARD]),
            "an unclaimed chunk is nobody's colony"
        );
    }

    #[test]
    fn refreshing_reports_the_guards_it_removed_in_list_order() {
        // The caller sends the "colony defended" notice when the list empties
        // (`Colony.java:676-683`); the report is what lets it say how many.
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        for guard in [SECOND_GUARD, GUARD] {
            player.add_guard(guard).expect("first time");
        }
        let observed = [
            GuardState::dead(GUARD, [10, 64, 10]),
            GuardState::dead(SECOND_GUARD, [20, 64, 20]),
        ];
        assert_eq!(
            player.refresh_list(&colony, &observed, &inside()),
            Ok(vec![SECOND_GUARD, GUARD]),
            "the order is the list's, not the observations'"
        );
        assert!(player.guards().is_empty());
    }

    #[test]
    fn a_dead_guard_outside_the_colony_is_removed_once() {
        // `removeIf` with an `||`: both conditions true is still one removal, and the
        // id appears once in the report.
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        let observed = [GuardState::dead(GUARD, [99, 64, 99])];
        assert_eq!(player.refresh_list(&colony, &observed, &inside()), Ok(vec![GUARD]));
    }

    #[test]
    fn refreshing_refuses_a_guard_nobody_observed_and_removes_nothing() {
        // Java reads `isDead()` and `blockPosition()` off a live entity, so the case
        // does not exist there; here it is a caller that cannot answer, and the whole
        // pass is refused rather than half applied.
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        player.add_guard(SECOND_GUARD).expect("first time");
        let observed = [GuardState::dead(GUARD, [10, 64, 10])];
        assert_eq!(
            player.refresh_list(&colony, &observed, &inside()),
            Err(Refusal::GuardNotObserved {
                guard: SECOND_GUARD
            })
        );
        assert_eq!(
            player.guards(),
            &[GUARD, SECOND_GUARD],
            "nothing was removed, not even the one that was observed dead"
        );
    }

    #[test]
    fn refreshing_refuses_one_guard_described_twice() {
        let colony = colony(1, PLAYER);
        let mut player = AttackingPlayer::new(PLAYER);
        player.add_guard(GUARD).expect("first time");
        let observed = [
            GuardState::living(GUARD, [10, 64, 10]),
            GuardState::dead(GUARD, [20, 64, 20]),
        ];
        assert_eq!(
            player.refresh_list(&colony, &observed, &inside()),
            Err(Refusal::GuardObservedTwice { guard: GUARD })
        );
        assert_eq!(player.guards(), &[GUARD]);
    }

    // ── `equals`/`hashCode` — `:135-153` ──────────────────────────────────

    fn digest(player: &AttackingPlayer) -> u64 {
        let mut hasher = DefaultHasher::new();
        player.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn two_attacking_players_of_one_player_are_equal_whatever_their_guards() {
        // `Objects.equals(player, that.player)` (`:146`) and `Objects.hash(player)`
        // (`:152`): the guard list is not part of the identity, which is exactly what
        // `attackingPlayers.remove(new AttackingPlayer(player))` relies on
        // (`Colony.java:670`).
        let empty = AttackingPlayer::new(PLAYER);
        let mut engaged = AttackingPlayer::new(PLAYER);
        engaged.add_guard(GUARD).expect("first time");
        engaged.add_guard(SECOND_GUARD).expect("first time");
        assert_eq!(empty, engaged);
        assert_eq!(digest(&empty), digest(&engaged));
    }

    #[test]
    fn two_attacking_players_of_different_players_are_not_equal() {
        let mine = AttackingPlayer::new(PLAYER);
        let theirs = AttackingPlayer::new(OTHER_PLAYER);
        assert_ne!(mine, theirs);
        assert_ne!(digest(&mine), digest(&theirs));
    }

    // ── the refusal set and the constant ─────────────────────────────────

    #[test]
    fn every_refusal_has_its_own_name_and_its_own_source() {
        let all = [
            Refusal::GuardWithoutColony,
            Refusal::NotHostile,
            Refusal::RaidTooHigh {
                guard: 21,
                ceiling: 20,
            },
            Refusal::NoGuards,
            Refusal::GuardAlreadyEngaged { guard: GUARD },
            Refusal::GuardNotObserved { guard: GUARD },
            Refusal::GuardObservedTwice { guard: GUARD },
        ];
        for (index, refusal) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(refusal.name(), other.name(), "two refusals share a name");
            }
            assert!(refusal.name().starts_with("pvp.refusal."), "{refusal}");
            // The source names the file and a line range, so a report can quote it.
            assert!(refusal.source().starts_with("AttackingPlayer.java:"), "{refusal:?}");
        }
        assert_eq!(
            Refusal::NoGuards.to_string(),
            "pvp.refusal.no_guard",
            "a player with no guard is not an attacking player"
        );
    }

    #[test]
    fn the_raid_factor_is_the_java_constant_with_its_source() {
        assert_eq!(RAID_LEVEL_FACTOR.v(), 2);
        assert_eq!(
            RAID_LEVEL_FACTOR.source,
            "core/colony/pvp/AttackingPlayer.java:69"
        );
        assert!(JAVA_SOURCE.starts_with("core/colony/pvp/AttackingPlayer.java:"));
    }
}
