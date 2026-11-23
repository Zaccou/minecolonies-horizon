//! The sentence the player reads when a builder finishes, and the two keys
//! Java picks for it.
//!
//! Java reference: `core/entity/ai/workers/builder/EntityAIStructureBuilder.java:296-333`
//! (`sendCompletionMessage`), `api/colony/workorders/WorkOrderType.java:8-33`
//! (the four completion keys), `api/util/MessageUtils.java:87-113`
//! (`forCitizen`, the job-and-name prefix, and the `NOOP` answer),
//! `core/colony/workorders/WorkOrderBuilding.java:136-151` (`getDisplayName`),
//! `api/util/BlockPosUtil.java:552-569` (the distance) and
//! `api/util/constant/TranslationConstants.java:35-41` (the four keys).
//!
//! **The sentence, argument by argument** (`:314-325`):
//!
//! ```text
//! translatable(workOrderType.getCompletionMessageID(), wo.getDisplayName(), direction)
//!     .hover("message.positiondist", x, y, z, (int) dist(centre, site))
//!     .green()
//! ```
//!
//! plus, when the builder was in manual mode and had no other order claimed
//! (`:300-312`, `:327-330`), a suffix saying so.
//!
//! **Six facts the port carries and one it cannot.** The key, the building's
//! name, the direction ([`super::Direction`]), the position, the distance and
//! the suffix are all data; the *recipient* —
//! `colony.getImportantMessageEntityPlayers()` (`:332`) — is not, and is
//! [`MANQUANT.md`](MANQUANT) §4.
//!
//! **`getDisplayName` loses two things in the port, both named.** Java answers the
//! hut's custom name when the player gave it one, and prefixes the parent's name
//! (`WorkOrderBuilding.java:136-151`); `crate::colony::WorkOrder` keeps neither
//! (`src/colony/ordre.rs:109-127`), so the message names the kind's translation
//! key, which is the order's `building` field. Divergence 2 of the module note.
//!
//! **The manual suffix is a scan, not a flag.** Java starts from
//! `building.getManualMode()`, then walks **every live work order** of the colony
//! and clears the suffix when it finds one *other* order claimed by the same hut
//! (`:305-311`) — so a builder in manual mode with a queue still says nothing
//! about having finished by hand. The loop never sets the flag back, and the port
//! keeps that: one answer, one direction.

use crate::colony::{Colony, WorkOrder};

use super::direction::{calc_direction, Direction};
use super::Kind;

/// `COM_MINECOLONIES_COREMOD_ENTITY_BUILDER_BUILD_COMPLETE`
/// (`TranslationConstants.java:35`), asked by **both** `BUILD` and `UPGRADE`
/// (`WorkOrderType.java:10-11`).
pub const KEY_BUILD_COMPLETE: &str = "entity.builder.messagebuildcomplete";
/// `COM_MINECOLONIES_COREMOD_ENTITY_BUILDER_REPAIRING_COMPLETE` (`:37`).
pub const KEY_REPAIR_COMPLETE: &str = "entity.builder.messagerepaircomplete";
/// `COM_MINECOLONIES_COREMOD_ENTITY_BUILDER_DECONSTRUCTION_COMPLETE` (`:39`).
pub const KEY_REMOVAL_COMPLETE: &str = "entity.builder.messageremovalcomplete";
/// `COM_MINECOLONIES_COREMOD_ENTITY_BUILDER_MANUAL_SUFFIX` (`:41`).
pub const KEY_MANUAL_SUFFIX: &str = "entity.builder.messagebuildmanualfinish";
/// The hover text: `Component.translatable("message.positiondist", …)`
/// (`EntityAIStructureBuilder.java:320`) — a literal, not a `TranslationConstants`
/// entry, which is why it is spelled here with its line.
pub const KEY_POSITION_DISTANCE: &str = "message.positiondist";
/// `ChatFormatting.GREEN` (`:325`).
pub const STYLE_COLOUR: &str = "green";
/// What Java puts between the job and the citizen's name (`:97-99`) and after
/// the name (`:99`, `:105`): `" "` then `": "`.
pub const PREFIX_JOB_SEPARATOR: &str = " ";
/// `:99`, `:105`.
pub const PREFIX_NAME_SEPARATOR: &str = ": ";

/// The worker whose name prefixes the message (`MessageUtils.java:87-109`).
///
/// Java reads two things off the entity: the job's translation key
/// (`:96`, `job.getJobRegistryEntry().getTranslationKey()`) and the citizen's
/// custom name (`:98`). Both are strings a caller supplies; a wasm mod has no
/// entity to ask.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the two facts the prefix is built from
pub struct Worker {
    /// The job's translation key. **Empty is Java's `job == null`** branch
    /// (`:102-107`), which prints the name alone — not an error.
    pub job_key: String,
    /// `citizen.getCustomName()`.
    pub name: String,
}

impl Worker {
    /// What `forCitizen` builds around the sentence: `"<job> <name>"` when the
    /// citizen has a job, `"<name>"` when it has none, then `": "`
    /// (`:96-107`).
    pub fn prefix_literal(&self) -> String {
        let mut prefix = String::new();
        if !self.job_key.is_empty() {
            prefix.push_str(&self.job_key);
            prefix.push_str(PREFIX_JOB_SEPARATOR);
        }
        prefix.push_str(&self.name);
        prefix.push_str(PREFIX_NAME_SEPARATOR);
        prefix
    }
}

/// The builder's own hut, and the two facts about it the message needs.
///
/// Java reads them off `building`, which in the builder's AI is **the builder's
/// hut**, not the site being built: `building.getManualMode()` (`:302`) and
/// `building.getID()` compared against each order's `getClaimedBy()` (`:307`).
/// The site is `wo.getLocation()` and comes in through the order.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the hut, its mode and its worker
pub struct Builder {
    /// The builder's hut, which is what the colony's orders name as their
    /// claimant (`AbstractWorkOrder.java:398-411`).
    pub hut: [i32; 3],
    /// `building.getManualMode()` (`:302`).
    pub manual: bool,
    /// The citizen, or `None` — which is Java's `NOOP` (`MessageUtils.java:112`):
    /// a worker with no colony sends **nothing at all**, message included.
    pub worker: Option<Worker>,
}

/// One completion sentence, as data.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: the six arguments Java passes, and nothing else
pub struct Message {
    /// [`Key`](Kind::completion_key), the first argument.
    pub key: &'static str,
    /// The second argument: the hut's name (`WorkOrderBuilding.java:136-151`),
    /// cut to the order's translation key — divergence 2 of the module note.
    pub building: String,
    /// The third argument: where the site lies relative to the town hall
    /// (`EntityAIStructureBuilder.java:317`).
    pub direction: Direction,
    /// The site, `wo.getLocation()`, for the hover.
    pub at: [i32; 3],
    /// `(int) BlockPosUtil.dist(colony.getCenter(), position)` (`:324`).
    pub distance: i32,
    /// The hover's key (`:320`).
    pub hover_key: &'static str,
    /// The colour of the whole component (`:325`).
    pub colour: &'static str,
    /// `Some` when the suffix applies (`:327-330`), `None` otherwise.
    pub manual_suffix: Option<&'static str>,
    /// `None` is Java's `NOOP`: the prefix could not be built, so the message is
    /// never sent (`MessageUtils.java:112`).
    pub prefix: Option<Worker>,
}

impl Message {
    /// `sendCompletionMessage(wo)`, from the facts the caller has: the colony, the
    /// order that just finished, the description type it produced, and the
    /// builder's hut.
    ///
    /// Called **before** the description and before the order leaves the manager
    /// (`AbstractEntityAIStructureWithWorkOrder.java:398`), which is why the
    /// manual-suffix scan still sees the finished order in `colony.orders`.
    pub fn completion(colony: &Colony, order: &WorkOrder, kind: Kind, builder: &Builder) -> Message {
        Message {
            key: kind.completion_key(),
            building: order.building.clone(),
            direction: calc_direction(colony.center, order.at),
            at: order.at,
            distance: distance(colony.center, order.at),
            hover_key: KEY_POSITION_DISTANCE,
            colour: STYLE_COLOUR,
            manual_suffix: if manual_suffix(colony, order, builder) {
                Some(KEY_MANUAL_SUFFIX)
            } else {
                None
            },
            prefix: builder.worker.clone(),
        }
    }

    /// Whether [`prefix`](Self::prefix) is there, i.e. whether Java's builder
    /// would have been a `NOOP` (`:112`).
    pub fn is_addressed(&self) -> bool {
        self.prefix.is_some()
    }

    /// The whole sentence as one untranslated string, for a log line or a test:
    /// prefix, key, the two arguments, the suffix.
    pub fn literal(&self) -> String {
        let mut text = String::new();
        if let Some(worker) = &self.prefix {
            text.push_str(&worker.prefix_literal());
        }
        text.push_str(self.key);
        text.push(' ');
        text.push_str(&self.building);
        text.push(' ');
        text.push_str(&self.direction.long_joined());
        text.push(' ');
        text.push_str(&format!("{},{},{}", self.at[0], self.at[1], self.at[2]));
        text.push(' ');
        text.push_str(&self.distance.to_string());
        if let Some(suffix) = self.manual_suffix {
            text.push(' ');
            text.push_str(suffix);
        }
        text
    }
}

/// `showManualSuffix` (`:301-312`): manual mode **and** no other live order
/// claimed by this same hut.
///
/// The order being completed is excluded by id (`:307`), and the scan is over
/// the colony's live orders, which at this point still holds it — the port's
/// `complete` builds the message before removing it, as Java does at `:398`
/// against `:424`.
pub fn manual_suffix(colony: &Colony, order: &WorkOrder, builder: &Builder) -> bool {
    if !builder.manual {
        return false;
    }
    !colony
        .orders
        .iter()
        .any(|other| other.id != order.id && other.claimed_by() == Some(builder.hut))
}

/// `(int) BlockPosUtil.dist(a, b)` (`:552-569`), truncated toward zero like the
/// cast Java writes in the message (`EntityAIStructureBuilder.java:324`).
///
/// Java squares the three differences in `int`; the port squares them in `i64`,
/// which is the divergence named in [`super::direction`]'s note and is
/// unreachable for a position a world holds.
pub fn distance(centre: [i32; 3], at: [i32; 3]) -> i32 {
    let x = (centre[0] as i64) - (at[0] as i64);
    let y = (centre[1] as i64) - (at[1] as i64);
    let z = (centre[2] as i64) - (at[2] as i64);
    let squared = x * x + y * y + z * z;
    (squared as f64).sqrt() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building;
    use crate::colony::{WorkOrder, WorkType};
    use std::collections::BTreeSet;

    const HUT: [i32; 3] = [8, 64, 8];
    const SITE: [i32; 3] = [40, 64, 8];

    fn colony() -> Colony {
        Colony::new(3, "Village", "minecraft:overworld", [0, 64, 0], 1)
    }

    fn builder(manual: bool) -> Builder {
        Builder {
            hut: HUT,
            manual,
            worker: Some(Worker {
                job_key: "com.minecolonies.coremod.job.builder".to_owned(),
                name: "Bob".to_owned(),
            }),
        }
    }

    fn claimed(id: i32, at: [i32; 3], status: crate::colony::OrderState) -> WorkOrder {
        let mut order = WorkOrder::new(id, "minecolonies:farmer", at, WorkType::Build, 1);
        order.state = status;
        order
    }

    #[test]
    fn build_and_upgrade_share_one_key_and_the_other_two_have_their_own() {
        assert_eq!(Kind::Built.completion_key(), KEY_BUILD_COMPLETE, "WorkOrderType.java:10");
        assert_eq!(Kind::Upgraded.completion_key(), KEY_BUILD_COMPLETE, ":11 — the same constant");
        assert_eq!(Kind::Repaired.completion_key(), KEY_REPAIR_COMPLETE, ":12");
        assert_eq!(Kind::Deconstructed.completion_key(), KEY_REMOVAL_COMPLETE, ":13");
        let distinct: BTreeSet<&str> = Kind::ALL.iter().map(|k| k.completion_key()).collect();
        assert_eq!(distinct.len(), 3, "four types, three keys");
    }

    #[test]
    fn the_message_carries_the_site_the_direction_and_the_truncated_distance() {
        let colony = colony();
        let order = claimed(7, SITE, crate::colony::OrderState::Claimed { by: HUT });
        let message = Message::completion(&colony, &order, Kind::Upgraded, &builder(false));
        assert_eq!(message.key, KEY_BUILD_COMPLETE);
        assert_eq!(message.building, "minecolonies:farmer");
        assert_eq!(message.at, SITE);
        // xDiff = 0 - 40 = -40, zDiff = 0: atan2(-40, 0) = -90, +360 = 270, EAST.
        assert_eq!(message.direction, Direction::East, ":317");
        assert_eq!(message.distance, 40, ":324, (int) dist");
        assert_eq!(message.hover_key, "message.positiondist", ":320");
        assert_eq!(message.colour, "green", ":325");
        assert_eq!(message.manual_suffix, None);
        assert!(message.is_addressed());
        assert_eq!(
            message.literal(),
            "com.minecolonies.coremod.job.builder Bob: entity.builder.messagebuildcomplete \
             minecolonies:farmer com.minecolonies.coremod.gui.direction.east 40,64,8 40"
        );
    }

    #[test]
    fn the_distance_is_truncated_not_rounded() {
        // (3, 4, 0) away: exactly 5.
        assert_eq!(distance([0, 0, 0], [3, 4, 0]), 5);
        // (1, 1, 1) away: 1.732…, Java's (int) answers 1, not 2.
        assert_eq!(distance([0, 0, 0], [1, 1, 1]), 1);
        // Vertical offset counts, java squares all three (`:554-557`).
        assert_eq!(distance([0, 64, 0], [0, 67, 0]), 3);
    }

    #[test]
    fn the_manual_suffix_needs_manual_mode_and_no_other_order_for_that_hut() {
        let mut colony = colony();
        let order = claimed(7, SITE, crate::colony::OrderState::Claimed { by: HUT });
        colony.orders.push(order.clone());

        // Not manual: no suffix, whatever else stands.
        assert_eq!(manual_suffix(&colony, &order, &builder(false)), false, ":302-304");

        // Manual, and the only order this hut holds.
        assert_eq!(manual_suffix(&colony, &order, &builder(true)), true, ":305-311");

        // Manual, and a second order the same hut claimed: the loop clears it.
        colony.orders.push(claimed(8, [60, 64, 60], crate::colony::OrderState::Claimed { by: HUT }));
        assert_eq!(manual_suffix(&colony, &order, &builder(true)), false, ":307-310");

        // Manual, and another order claimed by a *different* hut: the suffix stays.
        colony.orders.pop();
        colony.orders.push(claimed(9, [90, 64, 90], crate::colony::OrderState::Claimed { by: [200, 64, 200] }));
        assert_eq!(manual_suffix(&colony, &order, &builder(true)), true, ":307 compares the hut");

        // Manual, and another *open* order for this hut: nobody claimed it, so it
        // does not count (`getClaimedBy()` is the origin, `:307`).
        colony.orders.pop();
        colony.orders.push(claimed(10, [90, 64, 90], crate::colony::OrderState::Open));
        assert_eq!(manual_suffix(&colony, &order, &builder(true)), true);

        // The finished order itself never counts against itself (`other.id != wo.getID()`).
        colony.orders.clear();
        colony.orders.push(order.clone());
        assert_eq!(manual_suffix(&colony, &order, &builder(true)), true);
    }

    #[test]
    fn a_worker_with_no_job_prints_its_name_and_a_missing_worker_is_java_s_noop() {
        let worker = Worker {
            job_key: String::new(),
            name: "Ada".to_owned(),
        };
        assert_eq!(worker.prefix_literal(), "Ada: ", ":102-107");
        let with_job = Worker {
            job_key: "com.minecolonies.coremod.job.builder".to_owned(),
            name: "Bob".to_owned(),
        };
        assert_eq!(
            with_job.prefix_literal(),
            "com.minecolonies.coremod.job.builder Bob: ",
            ":96-100"
        );

        let colony = colony();
        let order = claimed(7, SITE, crate::colony::OrderState::Claimed { by: HUT });
        let mut nobody = builder(false);
        nobody.worker = None;
        let message = Message::completion(&colony, &order, Kind::Built, &nobody);
        assert!(!message.is_addressed(), "MessageUtils.java:112 returns NOOP");
        assert!(!message.literal().contains(": "), "a NOOP has no prefix at all");
    }

    #[test]
    fn the_message_names_the_orders_building_field_because_no_custom_name_exists() {
        let colony = colony();
        let mut order = claimed(7, SITE, crate::colony::OrderState::Claimed { by: HUT });
        // Java would print the player's custom name, then the kind's translation
        // key (`WorkOrderBuilding.java:136-151`); `crate::colony::WorkOrder` has
        // neither, so what it has is what the sentence says.
        order.building = "minecolonies:farmer".to_owned();
        let message = Message::completion(&colony, &order, Kind::Built, &builder(false));
        assert_eq!(message.building, "minecolonies:farmer");
        // The string is still a name the rest of the port resolves to a kind.
        assert_eq!(
            crate::building::Kind::from_path(&message.building),
            Some(building::Kind::Farmer)
        );
        assert_eq!(
            crate::building::Kind::from_name(&message.building),
            None,
            "a namespaced path is not a bare name: two spellings, one reader each"
        );
    }
}
