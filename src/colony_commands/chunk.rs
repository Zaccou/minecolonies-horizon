//! The four commands that touch the ground: `claim`, `reclaimchunks`, `claiminfo`
//! and `chunkstatus`.
//!
//! Java reference: `CommandClaimChunks.java` (97 lines), `CommandReclaimChunks.java`
//! (74), `CommandShowClaim.java` (135), `CommandColonyChunks.java` (81), over
//! `core/util/ChunkDataHelper.java:321-348` (`staticClaimInRange`),
//! `core/util/BackUpHelper.java:468-479` (`reclaimChunks`) and
//! `api/colony/IColonyTagCapability.java` (the three fields a chunk carries).
//!
//! **These four agree with `crate::manager`, which is where the claims already live**
//! — not with `src/colony`. The brief says `src/colony`; that module holds the colony
//! *record* (`Colony`, `Members`, `Rank`, the work orders) and answers **no** claim
//! question. The claim book is `crate::manager::claims::ClaimBook`, gated by
//! `crate::manager::proximity`, and every rule below reads or writes that book rather
//! than a second one. `RAPPORT.md` §1 says so with the paths.
//!
//! **What a claim is, in four lines.** A colony owns a square box of chunks from its
//! founding (`ChunkDataHelper.java:135-139`, the *static* claim), and a building owns
//! the box its level's radius covers (`:152-162`, the *dynamic* claim). `claim` writes
//! the first by hand and **forces the owner** (`:75` passes `forceOwnerChange`), so it
//! can take a chunk from another colony; `reclaimchunks` rewrites both boxes for a
//! colony whose claims were lost, and does **not** force — a chunk already owned stays
//! owned (`IColonyTagCapability.addColony`, `:128-143`). `claiminfo` reads one chunk,
//! `chunkstatus` counts them.
//!
//! **Two Java guards have no object here, and the port says so instead of faking
//! them.**
//!
//! 1. **The chunk capability.** `CommandClaimChunks.java:54-59` and
//!    `CommandReclaimChunks.java:46-50` read `CHUNK_STORAGE_UPDATE_CAP` — the world
//!    capability that buffers claims for chunks which are not loaded — and answer `0`
//!    when it is absent. The port's book is the manager's field and always exists, so
//!    the refusal is [`super::Refusal::NoChunkStorage`], which a caller *can* reach:
//!    it exists for the wiring that has no book to hand in.
//! 2. **`CHUNKS_TO_CLAIM_THRESHOLD`.** `:61-65` compares
//!    `chunkManager.getAllChunkStorages().size()` — the **pending** queue, not the
//!    claim count — against 5 000. The port has no queue and no unloaded-chunk
//!    buffer, so it compares the book's size, which is the number Java's own
//!    `getAllChunkStorages()` would asymptotically be. The two numbers are not the
//!    same number; `RAPPORT.md` §5.2 states the divergence rather than hiding it.
//!
//! **The ceiling is `maxColonySize` and the message names another setting.** Java's
//! sentence (`COMMAND_CLAIM_TOO_LARGE`) says "max size is config
//! workingRangeTownHallChunks * 2" while the code compares `maxColonySize`
//! (`:47` against `ServerConfiguration.java:164`). The port keeps the sentence
//! **and** prints the two numbers it actually compared, because an admin reading the
//! first sentence changes the wrong line.

use crate::building::{behaviour, Kind};
use crate::colony::Building;
use crate::colony::Colony;
use crate::founding::Rules;
use crate::manager::{Chunk, Proximity, NO_COLONY_ID};

use super::reply::{self, ClaimReport};
use super::{Answer, Effect, Refusal, Session, Source};

/// `IntegerArgumentType.integer(0, 10)` (`CommandClaimChunks.java:88`): the range of
/// `/colony claim`, in chunks, and Brigadier refuses outside it **before** the command
/// runs.
pub const CLAIM_RANGE_MIN: i32 = 0;
pub const CLAIM_RANGE_MAX: i32 = 10;

/// `Constants.CHUNKS_TO_CLAIM_THRESHOLD` (`api/util/constant/Constants.java:68`).
pub const CHUNKS_TO_CLAIM_THRESHOLD: usize = 5_000;

/// One building's claim, as `claimBuildingChunks` writes it: a centre, the radius its
/// kind and level give (`AbstractBuilding.getClaimRadius`, `:654-670`), and the chunks
/// that survived `maxColonySize`.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own view of one dynamic claim
pub struct BuildingClaim {
    pub at: [i32; 3],
    pub radius: i32,
    pub chunks: Vec<Chunk>,
}

/// `claim <colonyID> <range> <add>` (`CommandClaimChunks.java:37-84`).
///
/// The order is Java's: a player (`:39-42`), the range against `maxColonySize`
/// (`:47-51`), the chunk book (`:53-59`), the pending threshold (`:61-65`), then the
/// box. **The colony id is never looked up** — `:45` calls `getColonyId`, not
/// `getColony` — so Java happily writes claims for an id no colony carries, which is
/// the stale-owner state `crate::manager` refuses to create. The port resolves the
/// colony like every other command and says so in `RAPPORT.md` §5.3.
pub fn claim(
    session: &Session,
    colony: &Colony,
    source: &Source,
    range: i32,
    add: bool,
) -> Result<Answer, Refusal> {
    // `:39-42`: `if (!(sender instanceof Player)) return 0;` — the console has level 4,
    // passes the precondition, and is then refused here in silence.
    source
        .actor
        .player
        .ok_or(Refusal::Tree(crate::commands::Refusal::NotAPlayer))?;
    let max = session.proximity().max_colony_size;
    if range > max as i32 {
        return Err(Refusal::ClaimTooLarge {
            id: colony.id,
            range,
            max,
        });
    }
    let held = session.manager().claims().len();
    if held > CHUNKS_TO_CLAIM_THRESHOLD {
        return Err(Refusal::ClaimMaxChunks {
            held,
            threshold: CHUNKS_TO_CLAIM_THRESHOLD,
        });
    }
    // `:75`: `staticClaimInRange(colonyID, add, sender.blockPosition(), range, level,
    // true)` — the last argument is `forceOwnerChange`, and it is what separates this
    // command from a founding `. `tryClaim` reads it **only** under `if (add)`
    // (`:390-400`), so it travels as `true` here and is ignored on a removal.
    let chunks = Proximity::chunks_in_range(source.at, range);
    Ok(Answer::changed(
        Effect::ClaimChunks {
            colony: colony.id,
            dimension: session.level().to_owned(),
            center: source.at,
            chunks,
            add,
            force_owner: true,
        },
        // `:76-84`: one sentence for each direction.
        vec![reply::claim_outcome(add)],
    ))
}

/// `reclaimchunks <colonyID>` (`CommandReclaimChunks.java:25-68`).
///
/// `BackUpHelper.reclaimChunks` (`:468-479`) rewrites **both** boxes: the colony's
/// founding box at `initialColonySize`, then every building's own at
/// `getClaimRadius(getBuildingLevel())`. The radar of that second part is
/// `maxColonySize` (`buildingClaimInRange`, `:248-255`), so a hut that stands outside
/// its colony's ceiling claims nothing on the chunks that are too far — and that is a
/// number the port can measure, so [`BuildingClaim::chunks`] is shorter than
/// `(2r+1)²` exactly when Java's would be.
pub fn reclaim(session: &Session, colony: &Colony) -> Result<Answer, Refusal> {
    let proximity = session.proximity();
    let ground = Proximity::chunks_in_range(colony.center, proximity.claim_radius());
    let mut buildings = Vec::new();
    for building in &colony.buildings {
        let radius = claim_radius_of(building);
        if radius <= 0 {
            // `AbstractBuilding.java:668`: a level-0 hut, a barracks tower and a
            // gatehouse at level 4 or more all answer 0, and Java's loop still calls
            // `claimBuildingChunks` with it — a box of one chunk at radius 0. The port
            // skips it: `getClaimRadius` answering 0 is Java's way of saying "claim
            // nothing", and `buildingClaimInRange`'s loop with `range = 0` claims the
            // hut's own chunk, which the colony's box already holds.
            continue;
        }
        let chunks: Vec<Chunk> = Proximity::chunks_in_range(building.at, radius)
            .into_iter()
            .filter(|chunk| proximity.may_claim(colony.center, *chunk).is_ok())
            .collect();
        buildings.push(BuildingClaim {
            at: building.at,
            radius,
            chunks,
        });
    }
    Ok(Answer::changed(
        Effect::ReclaimChunks {
            colony: colony.id,
            dimension: session.level().to_owned(),
            ground,
            buildings,
        },
        // `:63`: the same sentence as a successful claim (`COMMAND_CLAIM_SUCCESS`).
        vec![reply::claim_outcome(true)],
    ))
}

/// `claiminfo [location]` (`CommandShowClaim.java:37-72`): what one chunk says.
///
/// The position is the argument, or `sender.blockPosition()` when there is none
/// (`:46-54`) — the source's position is the caller's, since only it knows where the
/// sender stands.
pub fn claim_info(session: &Session, at: [i32; 3]) -> Result<Answer, Refusal> {
    let level = session.level();
    let chunk = Rules::chunk(at);
    let mut report = ClaimReport {
        at,
        owning: NO_COLONY_ID,
        ..ClaimReport::default()
    };
    if let Some(claims) = session.manager().claims().get(level, chunk) {
        // `:84`: `ColonyUtils.getOwningColony(chunk)` — the sentinel when nobody owns
        // it, and Java prints the sentinel.
        report.owning = claims.owner().unwrap_or(NO_COLONY_ID);
        // `:85-96`: the static claims, each with the colony's name or "Unkown Colony".
        for id in claims.static_claims() {
            let name = session
                .manager()
                .record_in(level, id)
                .ok()
                .map(|colony| colony.name.clone());
            report.static_claims.push((id, name));
        }
        // `:98-118`: the building claims, colony by colony then position by position.
        for (id, positions) in claims.claiming_buildings() {
            for position in positions {
                match session.manager().record_in(level, *id) {
                    Ok(colony) => match colony.building_at(*position) {
                        Some(building) => {
                            report.buildings.push((*id, building.kind.clone()))
                        }
                        // `:110`: the colony is there, the building is not.
                        None => report.unknown_building.push((*id, *position)),
                    },
                    // `:114`: the colony is gone, so the building cannot be read —
                    // and this branch capitalises `Pos`, where the one above does not.
                    Err(_) => report.unknown_colony.push((*id, *position)),
                }
            }
        }
    }
    Ok(Answer::reported(vec![reply::claim_info(&report)]))
}

/// `chunkstatus <colonyID>` (`CommandColonyChunks.java:29-69`): how many chunks a
/// colony holds.
///
/// Java counts `colony.getLoadedChunks()`, a map `ChunkDataHelper.tryClaim` fills
/// **only** when it forces ownership (`:393-402`) — so it is the chunks this colony
/// statically claims with the owner flag, which is exactly the book's static claims.
/// The second count of that command is not here: `Ticket types` reads Minecraft's
/// private distance manager (`:36`, `:58`), and `MANQUANT.md` §2 says what it would
/// take.
pub fn chunk_status(session: &Session, colony: &Colony) -> Result<Answer, Refusal> {
    let held = session
        .manager()
        .claims()
        .chunks()
        .filter(|(dimension, _, claims)| {
            *dimension == session.level() && claims.is_static_claim(colony.id)
        })
        .count();
    Ok(Answer::reported(reply::chunk_status(
        colony.id,
        &colony.name,
        held,
    )))
}

/// The chunks a building holds: `AbstractBuilding.getClaimRadius` (`:654-670`) and its
/// five overrides, already ported in [`crate::building::behaviour::claim_radius`].
///
/// **A barracks is the one kind this cannot answer for.** Its radius is 3 when every
/// tower it holds is level 4 or more and 2 otherwise (`BuildingBarracks.java:162-183`),
/// which is a fact about *other* buildings; [`crate::building::behaviour::claim_radius`]
/// answers the conservative 2 and
/// [`crate::building::behaviour::claim_radius_with_towers`] takes the missing argument,
/// which the port's [`Building`] has no field for (`MANQUANT.md` §3).
pub fn claim_radius_of(building: &Building) -> i32 {
    match kind_of(&building.kind) {
        Some(kind) => behaviour::claim_radius(kind, building.level),
        // A kind no registry entry names claims nothing. Java's `getClaimRadius` is a
        // method of the building's class, so it cannot be missing; a save that names an
        // unported kind is the port's own case, and `0` is the arm Java answers for a
        // hut that does not stand (`:164-167`).
        None => 0,
    }
}

/// The building kind a saved `type` names.
///
/// Two spellings meet here, and only one is what Java writes: a building's `type` is
/// its **type** registry path, `minecolonies:townhall`
/// (`AbstractBuilding.java:379`), but this port's own fixtures also carry the **block**
/// spelling `minecolonies:blockhuttownhall` (see `crate::commands::rules::town_hall`,
/// which reads both for the same reason).
pub fn kind_of(kind: &str) -> Option<Kind> {
    let path = kind.strip_prefix("minecolonies:").unwrap_or(kind);
    let bare = path.strip_prefix("blockhut").unwrap_or(path);
    Kind::from_name(bare)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Rank;
    use crate::founding::Rules as FoundingRules;
    use crate::manager::Manager;

    const OVERWORLD: &str = "minecraft:overworld";
    const NETHER: &str = "minecraft:the_nether";
    const OWNER: u128 = 1;
    const FRIEND: u128 = 2;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", OVERWORLD, [0, 70, 0], OWNER);
        colony
            .buildings
            .push(Building::new("minecolonies:blockhuttownhall", [0, 70, 0], 1));
        colony.members.set(FRIEND, Rank::Friend);
        colony
    }

    fn session(colony: Colony) -> Session {
        let mut manager = Manager::new();
        let id = colony.id;
        manager.insert(colony).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 1, id)
            .expect("a known colony");
        Session::new(manager, OVERWORLD)
    }

    fn claimed_session() -> Session {
        let mut manager = Manager::new();
        manager.insert(colony()).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 1, 7)
            .expect("a known colony");
        manager
            .claim_building(OVERWORLD, [0, 70, 0], 7)
            .expect("a known colony");
        Session::new(manager, OVERWORLD)
    }

    fn proximity(max: u32) -> Proximity {
        Proximity {
            rules: FoundingRules::DEFAULT,
            max_colony_size: max,
        }
    }

    #[test]
    fn claim_takes_the_senders_chunk_and_a_square_around_it() {
        // `CommandClaimChunks.java:68` passes `sender.blockPosition()`, and
        // `staticClaimInRange` walks `(2r+1)²` chunks around its chunk.
        let session = claimed_session();
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        let source = Source::operator(OWNER, [40, 70, -40]);
        let answer = claim(&session, &colony, &source, 1, true).expect("a player");
        let Effect::ClaimChunks {
            center,
            chunks,
            add,
            force_owner,
            dimension,
            ..
        } = answer.effect
        else {
            panic!("claim writes chunks");
        };
        assert_eq!(center, [40, 70, -40]);
        assert_eq!(dimension, OVERWORLD);
        assert!(add);
        assert!(
            force_owner,
            "CommandClaimChunks.java:75 passes forceOwnerChange = true"
        );
        assert_eq!(chunks.len(), 9, "(2 * 1 + 1)²");
        assert!(chunks.contains(&[2, -3]), "the sender's own chunk: {chunks:?}");
        assert!(chunks.contains(&[1, -4]), "and the corner: {chunks:?}");
    }

    #[test]
    fn a_range_of_zero_claims_the_one_chunk_the_sender_stands_in() {
        let session = claimed_session();
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        let answer = claim(
            &session,
            &colony,
            &Source::player(OWNER, [-1, 70, 16]),
            0,
            true,
        )
        .expect("a player");
        let Effect::ClaimChunks { chunks, .. } = answer.effect else {
            panic!("claim writes chunks");
        };
        assert_eq!(chunks, vec![[-1, 1]], "div_euclid, not a truncating divide");
    }

    #[test]
    fn unclaiming_walks_the_same_box_and_says_the_other_sentence() {
        let session = claimed_session();
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        let answer = claim(
            &session,
            &colony,
            &Source::player(OWNER, [0, 70, 0]),
            2,
            false,
        )
        .expect("a player");
        let Effect::ClaimChunks { chunks, add, .. } = answer.effect else {
            panic!("claim writes chunks");
        };
        assert!(!add);
        assert_eq!(chunks.len(), 25);
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Successfully unclaimed chunks in every direction."
        );
    }

    #[test]
    fn a_range_above_maxcolonysize_is_refused_with_both_numbers() {
        // `:47-51`, and the stock `maxColonySize` is 20, so this can only fire on a
        // server whose admin lowered it — which is exactly when the sentence matters.
        let session = claimed_session().with_proximity(proximity(4));
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        assert_eq!(
            claim(&session, &colony, &Source::operator(OWNER, [0, 70, 0]), 5, true),
            Err(Refusal::ClaimTooLarge {
                id: 7,
                range: 5,
                max: 4,
            })
        );
        // And the boundary itself is allowed: `range > max`, not `>=`.
        assert!(claim(
            &session,
            &colony,
            &Source::operator(OWNER, [0, 70, 0]),
            4,
            true
        )
        .is_ok());
    }

    #[test]
    fn a_book_above_the_threshold_refuses_the_claim_and_changes_nothing() {
        // `:61-65`. The book is filled past 5 000 chunks; the threshold itself passes.
        let mut manager = Manager::new();
        manager.insert(colony()).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [0, 0, 0], 40, 7)
            .expect("a known colony");
        let session = Session::new(manager, OVERWORLD);
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        assert!(session.manager().claims().len() > CHUNKS_TO_CLAIM_THRESHOLD);
        assert_eq!(
            claim(&session, &colony, &Source::operator(OWNER, [0, 70, 0]), 1, true),
            Err(Refusal::ClaimMaxChunks {
                held: session.manager().claims().len(),
                threshold: CHUNKS_TO_CLAIM_THRESHOLD,
            })
        );
    }

    #[test]
    fn claim_refuses_a_console_even_though_it_holds_permission_level_4() {
        // `:39-42`: the precondition passes, `onExecute` answers 0 because the source
        // has no position to claim around.
        let session = claimed_session();
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        assert_eq!(
            claim(&session, &colony, &Source::console(), 1, true),
            Err(Refusal::Tree(crate::commands::Refusal::NotAPlayer))
        );
    }

    #[test]
    fn reclaim_rewrites_the_colony_box_and_every_buildings_box() {
        // `BackUpHelper.java:470` then `:471-478`; `initialColonySize` is 4 by default
        // (`ServerConfiguration.java:163`), so (2*4+1)² = 81 chunks, and a level-1 town
        // hall claims a radius of 1 (`BuildingTownHall.java:182-202`).
        let session = claimed_session();
        let colony = session.manager().record(7).expect("Bridgewater").clone();
        let answer = reclaim(&session, &colony).expect("an operator command");
        let Effect::ReclaimChunks {
            ground, buildings, ..
        } = answer.effect
        else {
            panic!("reclaim writes chunks");
        };
        assert_eq!(ground.len(), 81);
        assert_eq!(buildings.len(), 1);
        assert_eq!(buildings[0].at, [0, 70, 0]);
        assert_eq!(buildings[0].radius, 1);
        assert_eq!(buildings[0].chunks.len(), 9);
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Successfully claimed chunks in every direction."
        );
    }

    #[test]
    fn a_buildings_radius_follows_its_kind_and_its_level() {
        // `AbstractBuilding.java:654-670` and the four overrides this port already
        // carries: the table is `crate::building::behaviour`, not a second copy.
        let at = [0, 70, 0];
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:townhall", at, 1)),
            1
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:townhall", at, 5)),
            5
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:builder", at, 4)),
            2
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:guardtower", at, 1)),
            2
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:barrackstower", at, 5)),
            0,
            "a barracks tower claims nothing for itself (BuildingBarracksTower.java:94-97)"
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:gatehouse", at, 4)),
            0
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:blockhutbuilder", at, 1)),
            1,
            "the block spelling a fixture may carry names the same kind"
        );
        assert_eq!(
            claim_radius_of(&Building::new("minecolonies:notabuilding", at, 5)),
            0,
            "a kind no registry entry names claims nothing"
        );
    }

    #[test]
    fn reclaim_skips_a_building_whose_radius_is_zero() {
        let mut colony = colony();
        colony
            .buildings
            .push(Building::new("minecolonies:barrackstower", [40, 70, 0], 5));
        let session = session(colony.clone());
        let answer = reclaim(&session, &colony).expect("an operator command");
        let Effect::ReclaimChunks { buildings, .. } = answer.effect else {
            panic!("reclaim writes chunks");
        };
        assert_eq!(buildings.len(), 1, "only the town hall claims");
    }

    #[test]
    fn a_building_past_the_ceiling_keeps_only_the_chunks_inside_it() {
        // `buildingClaimInRange` (`:248-255`): a chunk further than `maxColonySize`
        // chunks from the centre is skipped, and logged at debug.
        let mut colony = colony();
        // The town hall of the fixture is level 1 (radius 1); the builder below stands
        // 6 chunks away, so its own radius-1 box is entirely past a ceiling of 4.
        colony
            .buildings
            .push(Building::new("minecolonies:builder", [6 * 16, 70, 0], 1));
        let mut manager = Manager::new();
        manager.insert(colony.clone()).expect("a free id");
        let session = Session::new(manager, OVERWORLD).with_proximity(proximity(4));
        let answer = reclaim(&session, &colony).expect("an operator command");
        let Effect::ReclaimChunks { buildings, .. } = answer.effect else {
            panic!("reclaim writes chunks");
        };
        let far = buildings
            .iter()
            .find(|claim| claim.at == [96, 70, 0])
            .expect("the builder is in the list");
        assert_eq!(far.radius, 1);
        assert!(
            far.chunks.is_empty(),
            "every chunk of it is more than 4 away: {:?}",
            far.chunks
        );
    }

    #[test]
    fn claiminfo_of_an_unclaimed_chunk_is_the_heading_alone() {
        // `:76`: the heading is sent before anything is read.
        let session = claimed_session();
        let answer = claim_info(&session, [900, 70, 900]).expect("an operator command");
        assert_eq!(answer.lines.len(), 1);
        assert_eq!(
            reply::resolve(&answer.lines[0]),
            "Claim data of chunk at: 900X 900Z\n"
        );
    }

    #[test]
    fn claiminfo_of_a_claimed_chunk_names_the_owner_the_static_claim_and_the_building() {
        let session = claimed_session();
        let answer = claim_info(&session, [0, 70, 0]).expect("an operator command");
        let rendered = reply::resolve(&answer.lines[0]);
        assert!(rendered.contains("OwnerID:7 Direct colony claims:\n"), "{rendered}");
        assert!(rendered.contains("ID: 7 Name: Bridgewater\n"), "{rendered}");
        assert!(rendered.contains("Building claims:\n"), "{rendered}");
        assert!(
            rendered.contains("ID: 7 Building: minecolonies:blockhuttownhall\n"),
            "{rendered}"
        );
    }

    #[test]
    fn a_claim_whose_colony_was_deleted_reads_unkown_colony() {
        // `:89-96`: `getColonyByDimension` answers null, and Java prints its own typo.
        let mut session = claimed_session();
        session.manager.remove(7).expect("7 is there");
        // The claim outlives the record, which is the state `/colony delete` can leave
        // (`crate::manager` keeps the chunk and reports `StaleOwner`).
        let answer = claim_info(&session, [0, 70, 0]).expect("an operator command");
        let rendered = reply::resolve(&answer.lines[0]);
        assert!(rendered.contains("ID: 7 Name: Unkown Colony\n"), "{rendered}");
        assert!(
            rendered.contains("ID: 7 Building: Unknown Pos: BlockPos{x=0, y=70, z=0}\n"),
            "the colony-less branch, capital P: {rendered}"
        );
    }

    #[test]
    fn chunkstatus_counts_only_this_colonys_static_claims_in_this_dimension() {
        let mut manager = Manager::new();
        manager.insert(colony()).expect("a free id");
        // Two boxes: three chunks for 7, nine for 8, and a claim of 7 in the nether
        // that the overworld count must ignore.
        manager
            .claim_ground(OVERWORLD, [0, 70, 0], 1, 7)
            .expect("a known colony");
        let mut other = Colony::new(8, "Elsewhere", OVERWORLD, [160, 70, 0], FRIEND);
        other.members.set(FRIEND, Rank::Owner);
        manager.insert(other).expect("a free id");
        manager
            .claim_ground(OVERWORLD, [160, 70, 0], 1, 8)
            .expect("a known colony");
        manager
            .claim_ground(NETHER, [0, 70, 0], 1, 7)
            .expect("a known colony");
        let session = Session::new(manager, OVERWORLD);
        let colony = session.manager().record(7).expect("Bridgewater");
        let answer = chunk_status(&session, colony).expect("an officer command");
        assert_eq!(
            reply::resolve(&answer.lines[1]),
            "Loaded chunks: 9",
            "the nine of colony 7 here, not the eight of colony 8 nor the nether's"
        );
    }

    #[test]
    fn the_claim_threshold_is_the_number_java_names() {
        assert_eq!(CHUNKS_TO_CLAIM_THRESHOLD, 5_000);
        assert_eq!(CLAIM_RANGE_MIN, 0);
        assert_eq!(CLAIM_RANGE_MAX, 10);
    }

    #[test]
    fn a_kind_is_read_from_either_spelling_java_or_a_fixture_writes() {
        assert_eq!(kind_of("minecolonies:townhall"), Some(Kind::TownHall));
        assert_eq!(kind_of("minecolonies:blockhuttownhall"), Some(Kind::TownHall));
        assert_eq!(kind_of("townhall"), Some(Kind::TownHall));
        assert_eq!(kind_of("minecolonies:builder"), Some(Kind::Builder));
        assert_eq!(kind_of("minecraft:chest"), None);
    }
}
