//! The two ways a player touches a visitor: a hit, and something in its hand.
//!
//! Java reference: `VisitorCitizen.hurt` (`:161-198`) and
//! `checkAndHandleImportantInteractions` + `directPlayerInteraction` (`:408-468`).
//!
//! **A visitor is not a citizen, and the difference is a rule.** `hurt`'s first test
//! is `!(damageSource.getEntity() instanceof EntityCitizen)` (`:163`): a **colonist**
//! cannot wound a visitor, whatever the permissions say. The test is on
//! `EntityCitizen`, and `VisitorCitizen extends AbstractEntityCitizen` — so one
//! visitor can hit another, and this port says so rather than "no citizen may fight".
//!
//! **The permission is checked after the wound.** `super.hurt(...)` runs in the
//! condition (`:163`) — for every source but a colonist — then the guests are
//! alerted (`:165-179`), and only then does
//! `HURT_VISITOR` decide the return value (`:181-193`). A player without the bit
//! therefore leaves a visitor already hurt and receives `false`. [`Hit`] carries both
//! facts separately — `answered` is Java's boolean, `alerts` is whether the tavern was
//! warned — because a port that answered one boolean would have to lie about one of
//! them.
//!
//! **The alert is not "everybody is told".** `:171-179` walks the tavern's *own*
//! guest list and rewrites `lastHurtByMob` only on the guests whose field is still
//! null: the victim is skipped (vanilla set its attacker during `super.hurt`) and so
//! is a guest that was already hit by somebody else. [`guests_to_alert`] is that
//! filter, three facts per guest.
//!
//! **Two players, two rules, one difference.** On the server the answer is
//! `damage <= 1 || hasPermission(HURT_VISITOR)` (`:186`). On the client the colony is a
//! *view* and may be absent, so the rule is `damage <= 1 || view == null || permission`
//! (`:190-191`): a client with no colony view allows the hit, because it has nothing
//! to ask. [`Culprit::Player`]'s `may_hurt: None` **is** that third case.
//!
//! **One point of damage is free, and the threshold for an alarm is not the same
//! number.** `damage <= 1` passes without any permission (`:186`), while the guests
//! are alerted only above `1.01f` (`:165`). So a hit of exactly `1.0` is legal *and*
//! silent, and a hit between `1.0` and `1.01` needs `HURT_VISITOR` but **still raises
//! no alarm** — two thresholds, two constants, and the strict comparison of each is
//! reproduced as written.
//!
//! **What is not here.** The eat sound, the item particle message, `consumeFood`'s
//! stack arithmetic and the two client screens (`:432-441`) are entity, network and
//! GUI work: `MANQUANT.md` §3 and §5. This module decides *what* happens; the caller
//! plays it.

use crate::colony::{Action, Members, Refusal as PermissionsRefusal};

/// `damage > 1.01f` (`:165`): above this, the other guests learn who did it.
pub const HURT_THRESHOLD: f32 = 1.01;
/// `damage <= 1` (`:186`, `:191`): at or below this, no permission is asked.
pub const FREE_DAMAGE: f32 = 1.0;
/// `MESSAGE_INTERACTION_VISITOR_FOOD` (`TranslationConstants.java:654`).
pub const FOOD_KEY: &str = "com.minecolonies.coremod.interaction.visitor.food";

/// Who dealt the blow, as `hurt` asks it: three `instanceof` tests and a null.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the four cases `damageSource.getEntity()` can be here
pub enum Culprit {
    /// `instanceof EntityCitizen` (`:163`) — a **colonist**. A visitor is not one.
    Citizen,
    /// `instanceof Player` (`:182`). `may_hurt` is the `HURT_VISITOR` answer;
    /// `None` is Java's client branch with no colony view (`:190-191`).
    Player { may_hurt: Option<bool> },
    /// Any other `LivingEntity` (`:165`): a zombie, a guard's arrow's shooter.
    Other,
    /// `getEntity() == null` (`:165`): a cactus, an unowned arrow, the void. Nothing
    /// to alert the guests about, and no permission to ask.
    Nobody,
}

/// What one hit did.
#[derive(Debug, PartialEq, Eq)]
// exhaustive: the two facts Java's single boolean conflates
pub struct Hit {
    /// The value `hurt` returns. `false` for a player without `HURT_VISITOR`
    /// (`:186`, `:191`) — **after** the wound was applied.
    pub answered: bool,
    /// Whether the alert branch ran (`:165`). **Who** it touches is
    /// [`guests_to_alert`]: Java walks the tavern's guest list and skips every guest
    /// that already has an attacker (`:171-179`).
    pub alerts: bool,
}

/// One guest of the tavern, as the alert loop asks it (`:171-179`).
///
/// The three conditions are Java's, one field each, because each answers a different
/// question and a single flag would lose one: the record can be gone from the
/// manager while the id is still in the tavern's list, the record can exist with no
/// entity in the world, and the entity can already have an attacker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guest {
    /// `getCivilian(id) != null` (`:173`): the manager still holds the record.
    pub known: bool,
    /// `data.getEntity().isPresent()` (`:174`).
    pub embodied: bool,
    /// `getEntity().get().getLastHurtByMob() == null` (`:174`): nobody has hit it
    /// yet. The **victim itself fails this test** — vanilla's `super.hurt` already
    /// set its attacker — which is why Java's loop never rewrites the victim's own
    /// `lastHurtByMob`, and why a guest hit earlier keeps its first attacker.
    pub unhurt: bool,
}

/// The guests that learn who hit the visitor: the indices of
/// `module.getExternalCitizens()` that pass all three tests (`:171-174`).
///
/// A guest that is already angry at somebody is not re-pointed, however hard the
/// visitor is hit. The list holds the tavern's **own** visitors, not every visitor of
/// the colony (`getExternalCitizens`, `TavernBuildingModule.java:320-323`).
pub fn guests_to_alert(guests: &[Guest]) -> Vec<usize> {
    guests
        .iter()
        .enumerate()
        .filter(|(_, guest)| guest.known && guest.embodied && guest.unhurt)
        .map(|(index, _)| index)
        .collect()
}

/// `VisitorCitizen.hurt` (`:161-198`), from the facts a caller has.
///
/// `landed` is `super.hurt(damageSource, damage)` (`:163`) — the caller ran it,
/// because it is the entity that owns the health; `damage` is the same float Java
/// compares.
///
/// **The order is Java's, and it is not the obvious one.** `:163` is
/// `!(source instanceof EntityCitizen) && super.hurt(...)`: the type test is the
/// **left** operand, so for a colonist vanilla's `hurt` is never called and no
/// damage is applied at all. The caller must therefore ask this function *before*
/// running vanilla's damage, and `landed` is a fact only the other three culprits
/// can bring. A colonist is refused first — a version that tested `landed` first
/// answered `NotHurt` for a blow that never reached the entity, which is Java's
/// `false` at `:197` for a completely different reason. Then a hit that did not land
/// stops everything, the alert happens **before** the player test, and the
/// free-damage floor applies only to players.
pub fn hurt(culprit: Culprit, damage: f32, landed: bool) -> Result<Hit, Refusal> {
    if culprit == Culprit::Citizen {
        return Err(Refusal::ByCitizen);
    }
    if !landed {
        return Err(Refusal::NotHurt);
    }
    // `damageSource.getEntity() instanceof LivingEntity && damage > 1.01f` (`:165`).
    // Every culprit left is living, so the flag is the plain comparison; `Nobody`
    // is the null source, which sets no attacker on anybody.
    let alerts = culprit != Culprit::Nobody && damage > HURT_THRESHOLD;
    let answered = match culprit {
        // Unreachable — refused above, before `super.hurt` is even asked. Java's own
        // answer for it is `false` (`:197`), but the port names the reason instead.
        Culprit::Citizen => false,
        Culprit::Player { may_hurt } => damage <= FREE_DAMAGE || may_hurt != Some(false),
        // `return true` at `:195`, reached by every non-player living source.
        Culprit::Other | Culprit::Nobody => true,
    };
    Ok(Hit { answered, alerts })
}

/// What the **player** holds when it right clicks the visitor (`:417`, `:455`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three branches `checkAndHandleImportantInteractions` takes
pub enum Held {
    /// An empty hand (`ItemStackUtils.isEmpty`, `:417`).
    Empty,
    /// A name tag: vanilla's own naming, which `super` handles (`:417-420`).
    NameTag,
    /// `ISFOOD.test(...)` (`:456`).
    Food,
}

/// The two client branches the port refuses to build (`:430-441`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: `player.isShiftKeyDown()` and its else
pub enum Screen {
    /// Sneaking: `OpenInventoryMessage` (`:432`) — the citizen's inventory.
    Inventory,
    /// Otherwise: `new WindowInteraction(citizenDataView).open()` (`:439`) — the
    /// dialogue, which is the tavern conversation this port does not have.
    Dialogue,
}

/// What a right click on a visitor is.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the four answers `checkAndHandleImportantInteractions` can give
pub enum Interaction {
    /// `InteractionResult.FAIL`: the colony exists and the player lacks
    /// `ACCESS_HUTS` (`:411-415`).
    NoAccess(PermissionsRefusal),
    /// `super.checkAndHandleImportantInteractions(...)` (`:419`): vanilla names it.
    NameTag,
    /// Food eaten; `announce` is `!level.isClientSide()`, the only side that sends the
    /// line (`:458-464`).
    Fed { announce: bool },
    /// A screen the port does not have.
    Screen(Screen),
    /// Server side, nothing in hand: `InteractionResult.SUCCESS` and no follow-up
    /// (`:443`).
    Nothing,
}

/// `checkAndHandleImportantInteractions` (`:408-444`) and `directPlayerInteraction`
/// (`:453-468`), in Java's order.
///
/// The colony test comes first and is a **view** test: no view, no permission asked
/// (`:412`). Then the name tag wins over the food (`:417` before `:422`), which is why
/// a player holding a name tag cannot feed anybody. The food branch returns `CONSUME`
/// and never reaches the screens.
///
/// **`members` is the client's colony view, and on a dedicated server there is
/// none.** `IColonyManager.getColonyView` reads a map that only
/// `ColonyViewMessage` fills, and that message is a client message
/// (`ColonyManager.java:729-736`, `ColonyViewMessage.java:99`); a server-side call
/// therefore gets `null` and asks nothing. Passing the colony's real permissions on
/// the server would refuse a player Java lets through, so the caller must pass
/// `None` there — the guard is a client-side gate, not an access control.
pub fn interact(
    members: Option<&Members>,
    player: u128,
    held: Held,
    server: bool,
    sneaking: bool,
) -> Interaction {
    if let Some(members) = members {
        if let Err(refusal) = members.may(player, Action::AccessHuts) {
            return Interaction::NoAccess(refusal);
        }
    }
    match held {
        Held::NameTag => return Interaction::NameTag,
        Held::Food => return Interaction::Fed { announce: server },
        Held::Empty => {}
    }
    if server {
        // `:428` guards the screens on `isClientSide`; the server answers SUCCESS.
        return Interaction::Nothing;
    }
    Interaction::Screen(if sneaking { Screen::Inventory } else { Screen::Dialogue })
}

/// Why a hit or a hand was refused, named.
///
/// There is **no variant for a missing permission**, and that is the finding: Java
/// applies the damage before it asks (`:163` before `:186`), so a refusal here would
/// claim an undo that never happened. [`Hit::answered`] carries that answer instead,
/// and [`Interaction::NoAccess`] keeps the permission refusal whole for the case where
/// *nothing* was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: this module's own refusal set, closed on purpose
pub enum Refusal {
    /// A colonist cannot wound a visitor (`:163`).
    ByCitizen,
    /// `super.hurt` answered `false`: dead, invulnerable, or already dying (`:163`).
    NotHurt,
}

impl Refusal {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Self::ByCitizen => "entity.refusal.by_citizen",
            Self::NotHurt => "entity.refusal.not_hurt",
        }
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl std::error::Error for Refusal {}

#[cfg(test)]
mod tests {
    use super::*;

    fn guild() -> Members {
        // A colony with one owner: a stranger is `Neutral`, which holds neither
        // `ACCESS_HUTS` nor `HURT_VISITOR` (`Permissions.java:173-219`).
        Members::with_owner(1)
    }

    #[test]
    fn a_colonist_cannot_wound_a_visitor_whatever_the_damage() {
        assert_eq!(hurt(Culprit::Citizen, 20.0, true), Err(Refusal::ByCitizen));
        assert_eq!(
            hurt(Culprit::Citizen, 0.5, true),
            Err(Refusal::ByCitizen),
            ":163 refuses before the free-damage floor"
        );
        assert_eq!(Refusal::ByCitizen.name(), "entity.refusal.by_citizen");
    }

    #[test]
    fn a_hit_that_did_not_land_stops_before_the_alert_and_the_permission() {
        assert_eq!(hurt(Culprit::Other, 20.0, false), Err(Refusal::NotHurt));
        assert_eq!(Refusal::NotHurt.name(), "entity.refusal.not_hurt");
    }

    #[test]
    fn a_colonist_is_refused_before_vanilla_is_asked_so_it_never_lands() {
        // `:163`: `!(source instanceof EntityCitizen) && super.hurt(...)` — the type
        // test is the left operand, so a colonist's blow is answered `false` without
        // vanilla's damage ever running. `landed` cannot be true for one, and a port
        // that tested `landed` first answered `NotHurt` — Java's `false` at `:197`,
        // which is the *other* question — for a hit that never reached the entity.
        assert_eq!(
            hurt(Culprit::Citizen, 20.0, false),
            Err(Refusal::ByCitizen),
            "the colonist test comes first, so no `landed` fact can outrank it"
        );
    }

    #[test]
    fn only_a_guest_nobody_has_hit_yet_learns_who_did_it() {
        // `:174`: a known record, an entity in the world, and a still-null
        // `lastHurtByMob`. The first is the victim itself: vanilla's `super.hurt` set
        // its attacker, so Java's loop skips it.
        let guests = [
            Guest { known: true, embodied: true, unhurt: false },
            Guest { known: true, embodied: true, unhurt: true },
            Guest { known: false, embodied: true, unhurt: true },
            Guest { known: true, embodied: false, unhurt: true },
            Guest { known: true, embodied: true, unhurt: true },
        ];
        assert_eq!(guests_to_alert(&guests), vec![1, 4]);
        assert_eq!(guests_to_alert(&[]), Vec::<usize>::new());
    }

    #[test]
    fn a_player_without_the_bit_is_answered_no_after_the_wound_and_the_guests_are_told() {
        let hit = hurt(Culprit::Player { may_hurt: Some(false) }, 5.0, true)
            .expect("the wound happened");
        assert!(!hit.answered, ":186 answers false on the server");
        assert!(hit.alerts, ":167-179 runs before the permission test");
    }

    #[test]
    fn one_point_of_damage_needs_no_visitor_bit_and_raises_no_alarm() {
        let hit = hurt(Culprit::Player { may_hurt: Some(false) }, 1.0, true)
            .expect("the wound happened");
        assert!(hit.answered, "damage <= 1 passes without HURT_VISITOR (:186)");
        assert!(!hit.alerts, "and 1.0 is not above 1.01 (:165)");
        // Between the two thresholds the bit is required and the alarm still silent:
        // 1.005 > 1 and not > 1.01.
        let between = hurt(Culprit::Player { may_hurt: Some(false) }, 1.005, true)
            .expect("the wound happened");
        assert!(!between.answered, "1.005 > 1, so HURT_VISITOR is asked (:186)");
        assert!(!between.alerts, "and 1.005 is not above 1.01 (:165)");
        // The alarm threshold is strict.
        assert!(
            !hurt(Culprit::Player { may_hurt: Some(true) }, HURT_THRESHOLD, true)
                .expect("a wound")
                .alerts,
            "1.01 is not > 1.01"
        );
    }

    #[test]
    fn a_permitted_player_wounds_and_the_alert_branch_runs() {
        let hit = hurt(Culprit::Player { may_hurt: Some(true) }, 5.0, true).expect("a wound");
        assert!(hit.answered);
        assert!(hit.alerts);
        let zombie = hurt(Culprit::Other, 5.0, true).expect("a wound");
        assert!(zombie.answered, ":195 returns true for every non-player");
        assert!(zombie.alerts, "a zombie is a LivingEntity (:165)");
    }

    #[test]
    fn a_client_with_no_colony_view_allows_the_hit_because_it_has_nothing_to_ask() {
        let hit = hurt(Culprit::Player { may_hurt: None }, 5.0, true).expect("a wound");
        assert!(hit.answered, ":190-191 colonyView == null");
        assert!(hit.alerts);
    }

    #[test]
    fn a_source_that_is_not_an_entity_wounds_without_alarming_anyone() {
        let hit = hurt(Culprit::Nobody, 5.0, true).expect("a wound");
        assert!(hit.answered, "no player, no permission to ask");
        assert!(!hit.alerts, "getEntity() == null is not a LivingEntity (:165)");
    }

    #[test]
    fn without_access_huts_the_right_click_fails_before_everything_else() {
        let guild = guild();
        assert_eq!(
            interact(Some(&guild), 2, Held::Food, true, false),
            Interaction::NoAccess(PermissionsRefusal::LacksAction {
                rank: crate::colony::Rank::Neutral,
                action: Action::AccessHuts,
            }),
            ":411-415, and the food is not eaten"
        );
        assert_eq!(
            interact(Some(&guild), 1, Held::Food, true, false),
            Interaction::Fed { announce: true },
            "the owner holds ACCESS_HUTS"
        );
        assert_eq!(
            interact(None, 2, Held::Food, true, false),
            Interaction::Fed { announce: true },
            ":412 asks a colony *view*, and no view asks nothing"
        );
    }

    #[test]
    fn a_name_tag_wins_over_the_food_and_goes_to_vanilla() {
        let guild = guild();
        assert_eq!(interact(Some(&guild), 1, Held::NameTag, true, false), Interaction::NameTag);
        assert_eq!(
            interact(Some(&guild), 1, Held::Empty, true, false),
            Interaction::Nothing,
            ":443 SUCCESS, nothing done on the server"
        );
    }

    #[test]
    fn food_is_eaten_and_only_the_server_send_the_line() {
        let guild = guild();
        assert_eq!(
            interact(Some(&guild), 1, Held::Food, true, false),
            Interaction::Fed { announce: true }
        );
        assert_eq!(
            interact(Some(&guild), 1, Held::Food, false, false),
            Interaction::Fed { announce: false },
            ":458 the sound and the line are server-only"
        );
        assert_eq!(FOOD_KEY, "com.minecolonies.coremod.interaction.visitor.food");
    }

    #[test]
    fn the_two_client_screens_are_sneak_and_no_sneak_and_both_are_refused() {
        let guild = guild();
        assert_eq!(
            interact(Some(&guild), 1, Held::Empty, false, true),
            Interaction::Screen(Screen::Inventory),
            ":432 shift opens the citizen's inventory"
        );
        assert_eq!(
            interact(Some(&guild), 1, Held::Empty, false, false),
            Interaction::Screen(Screen::Dialogue),
            ":439 the interaction window"
        );
    }
}
