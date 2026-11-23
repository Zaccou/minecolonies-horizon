//! What the player reads when a town hall does or does not found a colony.
//!
//! Java reference: `api/util/constant/TranslationConstants.java` for the keys
//! (`:216`, `:218`, `:566`, `:604`, `:660`, `:662`, `:666`, `:828`) and
//! `core/network/messages/server/CreateColonyMessage.java:104-201` for the
//! arguments each one is sent with — `minDistance - spawnDistance` at `:149`,
//! `spawnDistance - maxDistance` at `:159`, the neighbour's name at `:172`.
//!
//! **Every line is a translatable component, never a finished sentence.** This
//! crate owns no language file (`assets/minecolonies/lang/` belongs to the
//! content, not to a hook), so each key carries an English `fallback` — the
//! string `manual_en_us.json` holds, verbatim — exactly as `crate::commands::reply`
//! does for its own keys.
//!
//! **The keys of this port are marked as such**: they contain `.port.`, so a
//! reader (and a test) can tell in one look which lines a Java build has and which
//! ones only this port answers. There are three refusals Java never makes
//! ([`super::Refusal::NoSpawn`], `NoPlayerName`, `StoreUnreadable`) and two rules
//! the port owns (`founding::Refusal::PlotBlocked`, and the `Building` variant's
//! own reasons).

use mod_api::text::TextContent;
use mod_api::Text;

use crate::founding::{Colonies, Refusal as FoundingRefusal};
use crate::manager::LookupRefusal;

use super::place::Line;
use super::Refusal;

/// One message: Java's key, and the English a caller reads while the key is not
/// in the language file. The fallback is the real string, not a translation.
#[derive(Clone, Copy, Debug)]
// exhaustive: static message data, read only
pub struct Msg {
    pub key: &'static str,
    pub english: &'static str,
}

impl Msg {
    /// The component, with `arguments` in the order the template uses them.
    pub fn text(&self, arguments: Vec<Text>) -> Text {
        Text::new(TextContent::Translatable {
            key: self.key.to_owned(),
            fallback: Some(self.english.to_owned()),
            arguments,
        })
    }
}

/// Java's keys, kept verbatim, and this port's own, marked `.port.`.
pub mod key {
    use super::Msg;

    /// `TranslationConstants.java:660` (`WARNING_TOWN_HALL_NO_TILE_ENTITY`),
    /// `manual_en_us.json:1241`. Java sends it when the click's cell holds no
    /// colony block entity.
    pub const NO_TILE_ENTITY: Msg = Msg {
        key: "com.minecolonies.coremod.gui.colony.create.notileentity",
        english: "Missing tile entity for the Town Hall block, try placing it down again!",
    };
    /// `TranslationConstants.java:216`, `manual_en_us.json:2715`. Java's `%d` is
    /// `minDistanceFromWorldSpawn - spawnDistance` (`CreateColonyMessage.java:149`).
    pub const TOO_CLOSE_TO_SPAWN: Msg = Msg {
        key: "com.minecolonies.core.founding.tooclosetospawn",
        english: "We can't settle here. This place is too close to the world spawn and claimed by the Herobrine family. Let's journey further out, by at least another %d blocks.",
    };
    /// `TranslationConstants.java:218`, `manual_en_us.json:2716`; the `%d` is
    /// `spawnDistance - maxDistanceFromWorldSpawn` (`:159`).
    pub const TOO_FAR_FROM_SPAWN: Msg = Msg {
        key: "com.minecolonies.core.founding.toofarfromspawn",
        english: "We can't settle out here. This place is too far from the usual trade routes. Let's turn back and retreat by at least %d blocks.",
    };
    /// `TranslationConstants.java:566` (`MESSAGE_COLONY_CREATE_DENIED_TOO_CLOSE`),
    /// `manual_en_us.json:1245`; the argument is the neighbour's name
    /// (`CreateColonyMessage.java:167`, `colony.getName()`). Java sends this one
    /// both for a neighbour and for a claimed chunk, because both make
    /// `isFarEnoughFromColonies` answer false (`ColonyManager.java:311-324`); the
    /// port keeps it for the **claim**, which is the case whose fact it names —
    /// the colony whose box this position is inside.
    pub const DENIED_TOO_CLOSE: Msg = Msg {
        key: "com.minecolonies.coremod.gui.colony.denied.tooclose",
        english: "§l§4 Colony %s is too close.",
    };
    /// `TranslationConstants.java:220` (`CANT_PLACE_COLONY_TOO_CLOSE_TO_OTHER_COLONY`),
    /// `manual_en_us.json:2717`; the argument is a number of blocks to walk, which
    /// is why it carries the **distance** refusal: `required - distance`.
    ///
    /// **The constant has no caller in the Java tree of this version** (`:220` is
    /// its only occurrence), so Java never shows this sentence for a founding. The
    /// port uses it for `TooCloseToColony` because it is the one message whose
    /// wording and argument are about a distance, where `denied.tooclose` asks for
    /// a colony name. Two refusals, two facts for the player, two keys.
    pub const TOO_CLOSE_TO_OTHER_COLONY: Msg = Msg {
        key: "com.minecolonies.core.founding.tooclosetocolony",
        english: "We can't settle here. This spot is already claimed by a closeby colony. Let's respectfully give them their space and seek out new horizons, at least %d blocks from here.",
    };
    /// `TranslationConstants.java:666` (`WARNING_COLONY_FOUNDING_FAILED`),
    /// `manual_en_us.json:1242`.
    pub const CREATE_FAILED: Msg = Msg {
        key: "com.minecolonies.coremod.gui.colony.create.failed",
        english: "Oopsy, just noticed you already got a colony. Please try again!",
    };
    /// `TranslationConstants.java:828` (`MESSAGE_WARNING_TOWN_HALL_NOT_PRESENT`),
    /// `manual_en_us.json:284`.
    pub const NOT_A_TOWN_HALL: Msg = Msg {
        key: "tile.blockhut.messagenotownhall",
        english: "You need to place a Town Hall first!",
    };
    /// `TranslationConstants.java:604` (`WARNING_DUPLICATE_TOWN_HALL`),
    /// `manual_en_us.json:302`; the argument is where the standing one is.
    pub const ALREADY_PLACED: Msg = Msg {
        key: "tile.blockhuttownhall.messageplacedalready",
        english: "This colony already has a Town Hall placed at: %s",
    };
    /// `TranslationConstants.java:662` (`MESSAGE_COLONY_FOUNDED`),
    /// `manual_en_us.json:2741`. Java's line takes no argument; the name and id
    /// are appended by [`super::line`] instead of being forced into the template.
    pub const FOUNDED: Msg = Msg {
        key: "com.minecolonies.coremod.progress.colony_founded",
        english: "News spreads swiftly of the newly founded settlement. Before long, pioneers from distant lands will flock to join the ranks of your burgeoning colony.",
    };

    /// **Port key.** The world has not chosen a spawn yet, so neither spawn
    /// distance can be measured (`super::super::Refusal::NoSpawn`).
    pub const NO_SPAWN: Msg = Msg {
        key: "com.minecolonies.port.founding.no_spawn",
        english: "This world has no spawn point yet, so this place cannot be measured. Try again in a moment.",
    };
    /// **Port key.** The host could not name the placing player, so the default
    /// colony name has nothing to be built from.
    pub const NO_PLAYER_NAME: Msg = Msg {
        key: "com.minecolonies.port.founding.no_player_name",
        english: "Your player name could not be read, so the colony has no name to take.",
    };
    /// **Port key.** The manager's compound at that block could not be read; the
    /// port refuses rather than found a colony on top of a save it does not
    /// understand.
    pub const STORE_UNREADABLE: Msg = Msg {
        key: "com.minecolonies.port.founding.store_unreadable",
        english: "The colonies saved here could not be read, so no colony was founded.",
    };
    /// **Port key.** `founding::Refusal::PlotBlocked`: something stands in the
    /// box the colony's first building covers.
    pub const PLOT_BLOCKED: Msg = Msg {
        key: "com.minecolonies.port.founding.plot_blocked",
        english: "Something stands where the colony's first building goes, at %s. Clear it and place the Town Hall again.",
    };
    /// **Port key.** `founding::Refusal::Building`: the colony's own placement
    /// rules refused it, and the rule is named.
    pub const BUILDING_RULE: Msg = Msg {
        key: "com.minecolonies.port.founding.building",
        english: "The colony's own rules refused this building: %s",
    };
    /// **Port key.** `founding::Refusal::UnknownKind`: a saved building names a
    /// kind the registry cannot read.
    pub const UNKNOWN_KIND: Msg = Msg {
        key: "com.minecolonies.port.founding.unknown_kind",
        english: "A building of an unknown kind stands here: %s",
    };
    /// **Port key.** The colony exists but the world refused one of its writes
    /// (`super::super::Applied::missing`).
    pub const INCOMPLETE: Msg = Msg {
        key: "com.minecolonies.port.founding.incomplete",
        english: "The colony was founded, but part of its record could not be written. Break nothing: report this.",
    };
    /// **Port key.** The store refused the new colony's id.
    pub const UNREGISTERED: Msg = Msg {
        key: "com.minecolonies.port.founding.unregistered",
        english: "The colony could not be registered: %s",
    };
}

/// The line one placement shows, or `None` when it shows nothing.
///
/// `colonies` is only read to name the colony a refusal names: Java passes
/// `colony.getName()` (`CreateColonyMessage.java:172`) and the port keeps the id
/// in the refusal, not a copy of the name.
pub fn line(line: &Line, colonies: &dyn Colonies) -> Option<Text> {
    match line {
        Line::Silent => None,
        Line::Founded { id, name } => Some(
            key::FOUNDED
                .text(Vec::new())
                .append(Text::literal(format!(" {name} (ID: {id})"))),
        ),
        Line::Refused(refusal) => Some(refused(refusal, colonies)),
    }
}

/// The line a refusal shows.
fn refused(refusal: &Refusal, colonies: &dyn Colonies) -> Text {
    match refusal {
        // Java: `WARNING_TOWN_HALL_NO_TILE_ENTITY` before any distance is measured.
        Refusal::Founding(FoundingRefusal::NoTownHall { .. }) => key::NO_TILE_ENTITY.text(Vec::new()),
        Refusal::Founding(FoundingRefusal::TooCloseToSpawn { distance, allowed }) => {
            key::TOO_CLOSE_TO_SPAWN.text(vec![Text::literal(
                (*allowed - *distance).to_string(),
            )])
        }
        Refusal::Founding(FoundingRefusal::TooFarFromSpawn { distance, allowed }) => {
            key::TOO_FAR_FROM_SPAWN.text(vec![Text::literal(
                (*distance - *allowed).to_string(),
            )])
        }
        // The distance: how far the walk still is (`CreateColonyMessage.java:149`
        // prints the same shape for the spawn), with the constant whose wording is
        // about blocks (`TranslationConstants.java:220`).
        Refusal::Founding(FoundingRefusal::TooCloseToColony {
            distance, required, ..
        }) => key::TOO_CLOSE_TO_OTHER_COLONY.text(vec![Text::literal(
            (*required - *distance).to_string(),
        )]),
        // The claim: whose box this position is inside, named as
        // `CreateColonyMessage.java:167` names it.
        Refusal::Founding(FoundingRefusal::GroundClaimed { id, .. }) => {
            key::DENIED_TOO_CLOSE.text(vec![Text::literal(name_of(colonies, *id))])
        }
        Refusal::Founding(FoundingRefusal::AlreadyOwns { .. }) => {
            key::CREATE_FAILED.text(Vec::new())
        }
        Refusal::Founding(FoundingRefusal::OutsideColony { .. }) => {
            key::NOT_A_TOWN_HALL.text(Vec::new())
        }
        Refusal::Founding(FoundingRefusal::PositionTaken { at }) => {
            key::ALREADY_PLACED.text(vec![Text::literal(position(*at))])
        }
        Refusal::Founding(FoundingRefusal::PlotBlocked { at }) => {
            key::PLOT_BLOCKED.text(vec![Text::literal(position(*at))])
        }
        Refusal::Founding(FoundingRefusal::Building(inner)) => {
            key::BUILDING_RULE.text(vec![Text::literal(inner.to_string())])
        }
        Refusal::Founding(FoundingRefusal::UnknownKind { path }) => {
            key::UNKNOWN_KIND.text(vec![Text::literal(path.clone())])
        }
        Refusal::NoSpawn { at } => key::NO_SPAWN.text(vec![Text::literal(position(*at))]),
        Refusal::NoPlayerName { .. } => key::NO_PLAYER_NAME.text(Vec::new()),
        Refusal::StoreUnreadable { refusal } => {
            key::STORE_UNREADABLE.text(vec![Text::literal(refusal.name().to_owned())])
        }
    }
}

/// The extra line the hook adds when the world refused one of the writes: the
/// colony exists, so the player must not be told it failed.
pub fn incomplete() -> Text {
    key::INCOMPLETE.text(Vec::new())
}

/// The line for a store that refused the new colony's id (`manager::LookupRefusal`).
pub fn unregistered(refusal: &LookupRefusal) -> Text {
    key::UNREGISTERED.text(vec![Text::literal(refusal.name().to_owned())])
}

/// A colony's name, or its id when the store lost it — a line that says
/// `#4` is still better than one that says nothing.
fn name_of(colonies: &dyn Colonies, id: i32) -> String {
    colonies
        .colony(id)
        .map_or_else(|| format!("#{id}"), |colony| colony.name.to_owned())
}

/// A position, as this port prints one in a message. Java interpolates a
/// `BlockPos`, which reads `BlockPos{x=1, y=2, z=3}`; the port keeps the three
/// numbers and drops the wrapper, which the key's sentence already explains.
fn position(at: [i32; 3]) -> String {
    format!("[{}, {}, {}]", at[0], at[1], at[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::Colony;
    use crate::founding::Registry;
    use crate::manager::LoadRefusal;

    const OVERWORLD: &str = "minecraft:overworld";
    const AT: [i32; 3] = [100, 70, 100];

    /// The key and arguments a line shows, for an assertion that reads like the
    /// sentence a player gets. Owned on purpose: a test may hold the two while the
    /// component it read them from is dropped.
    fn shown(text: &Text) -> (String, Vec<String>) {
        let TextContent::Translatable {
            key, arguments, ..
        } = &text.content
        else {
            panic!("not a translation: {:?}", text.content);
        };
        let words = arguments
            .iter()
            .map(|argument| match &argument.content {
                TextContent::Literal(word) => word.clone(),
                other => format!("{other:?}"),
            })
            .collect();
        (key.clone(), words)
    }

    /// A store holding one colony called `name`, id 1.
    fn store_with(name: &str) -> Registry {
        let mut registry = Registry::new();
        registry.insert(Colony::new(1, name, OVERWORLD, AT, 9));
        registry
    }

    #[test]
    fn a_silent_placement_says_nothing_and_a_founded_one_names_the_colony() {
        let empty = Registry::new();
        assert!(line(&Line::Silent, &empty).is_none());

        let founded = Line::Founded {
            id: 1,
            name: "Simon's Colony".to_owned(),
        };
        let text = line(&founded, &empty).expect("a founded colony is announced");
        let (key, words) = shown(&text);
        assert_eq!(key, key::FOUNDED.key, "Java's own key, then the name after it");
        assert!(words.is_empty(), "Java's template takes no argument");
        let children: String = text
            .children
            .iter()
            .map(|child| match &child.content {
                TextContent::Literal(word) => word.clone(),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(children, " Simon's Colony (ID: 1)");
    }

    #[test]
    fn the_two_spawn_lines_carry_the_distance_java_prints() {
        let empty = Registry::new();
        // Java: `minDistance - spawnDistance` (`CreateColonyMessage.java:149`).
        let close = Line::Refused(Refusal::Founding(FoundingRefusal::TooCloseToSpawn {
            distance: 450,
            allowed: 500,
        }));
        let (key, words) = shown(&line(&close, &empty).expect("a line"));
        assert_eq!(key, key::TOO_CLOSE_TO_SPAWN.key);
        assert_eq!(words, vec!["50".to_owned()], "500 - 450, as Java prints it");

        // Java: `spawnDistance - maxDistance` (`:159`).
        let far = Line::Refused(Refusal::Founding(FoundingRefusal::TooFarFromSpawn {
            distance: 5_000,
            allowed: 1_000,
        }));
        let (key, words) = shown(&line(&far, &empty).expect("a line"));
        assert_eq!(key, key::TOO_FAR_FROM_SPAWN.key);
        assert_eq!(words, vec!["4000".to_owned()], "5000 - 1000, as Java prints it");
    }

    #[test]
    fn a_colony_too_close_gives_the_walk_and_a_claimed_chunk_gives_the_name() {
        let store = store_with("Bridgewater");

        // The neighbour: a distance, so the constant about blocks
        // (`TranslationConstants.java:220`) and `required - distance`.
        let close = Line::Refused(Refusal::Founding(FoundingRefusal::TooCloseToColony {
            id: 1,
            distance: 100,
            required: 128,
        }));
        let (key, words) = shown(&line(&close, &store).expect("a line"));
        assert_eq!(key, key::TOO_CLOSE_TO_OTHER_COLONY.key);
        assert_eq!(words, vec!["28".to_owned()], "128 - 100 blocks still to walk");

        // The claim: a colony, named — the key `CreateColonyMessage.java:167`
        // sends, whose `%s` is the name.
        let claimed = Line::Refused(Refusal::Founding(FoundingRefusal::GroundClaimed {
            chunk: [6, 6],
            id: 1,
        }));
        let (key, words) = shown(&line(&claimed, &store).expect("a line"));
        assert_eq!(key, key::DENIED_TOO_CLOSE.key);
        assert_eq!(words, vec!["Bridgewater".to_owned()]);
    }

    #[test]
    fn a_colony_the_store_lost_is_named_by_its_id() {
        let empty = Registry::new();
        let claimed = Line::Refused(Refusal::Founding(FoundingRefusal::GroundClaimed {
            chunk: [0, 0],
            id: 4,
        }));
        let (_, words) = shown(&line(&claimed, &empty).expect("a line"));
        assert_eq!(words, vec!["#4".to_owned()], "an id is still better than nothing");
    }

    #[test]
    fn every_refusal_has_a_line_and_none_of_them_is_silent() {
        let empty = Registry::new();
        let refusals = [
            Refusal::Founding(FoundingRefusal::NoTownHall { at: AT }),
            Refusal::Founding(FoundingRefusal::TooCloseToSpawn { distance: 1, allowed: 2 }),
            Refusal::Founding(FoundingRefusal::TooFarFromSpawn { distance: 3, allowed: 2 }),
            Refusal::Founding(FoundingRefusal::TooCloseToColony {
                id: 1,
                distance: 2,
                required: 3,
            }),
            Refusal::Founding(FoundingRefusal::GroundClaimed { chunk: [0, 0], id: 1 }),
            Refusal::Founding(FoundingRefusal::AlreadyOwns { id: 1 }),
            Refusal::Founding(FoundingRefusal::OutsideColony { at: AT }),
            Refusal::Founding(FoundingRefusal::PositionTaken { at: AT }),
            Refusal::Founding(FoundingRefusal::PlotBlocked { at: AT }),
            Refusal::Founding(FoundingRefusal::Building(crate::building::Refusal::TownHallMissing)),
            Refusal::Founding(FoundingRefusal::UnknownKind {
                path: "minecolonies:castle".to_owned(),
            }),
            Refusal::NoSpawn { at: AT },
            Refusal::NoPlayerName { player: 7 },
            Refusal::StoreUnreadable {
                refusal: LoadRefusal::NoColoniesKey,
            },
        ];
        let mut keys: Vec<String> = Vec::new();
        for refusal in &refusals {
            let text = line(&Line::Refused(refusal.clone()), &empty)
                .unwrap_or_else(|| panic!("{} says nothing", refusal.name()));
            let (key, _) = shown(&text);
            assert!(
                key.starts_with("com.minecolonies.") || key.starts_with("tile.blockhut"),
                "{key} is not a message key"
            );
            assert!(!keys.contains(&key), "{key} is used by two refusals");
            keys.push(key);
        }
        assert_eq!(keys.len(), refusals.len(), "one line each, no sharing");
    }

    #[test]
    fn the_keys_this_port_owns_are_marked_and_java_s_are_not() {
        // Java's, from `TranslationConstants.java`; the port's, from this file.
        for java in [
            key::NO_TILE_ENTITY,
            key::TOO_CLOSE_TO_SPAWN,
            key::TOO_FAR_FROM_SPAWN,
            key::DENIED_TOO_CLOSE,
            key::TOO_CLOSE_TO_OTHER_COLONY,
            key::CREATE_FAILED,
            key::NOT_A_TOWN_HALL,
            key::ALREADY_PLACED,
            key::FOUNDED,
        ] {
            assert!(java.key.starts_with("com.minecolonies.") || java.key.starts_with("tile."));
            assert!(
                !java.key.contains(".port."),
                "{} is Java's key and must not look like the port's",
                java.key
            );
            assert!(!java.english.is_empty());
        }
        for port in [
            key::NO_SPAWN,
            key::NO_PLAYER_NAME,
            key::STORE_UNREADABLE,
            key::PLOT_BLOCKED,
            key::BUILDING_RULE,
            key::UNKNOWN_KIND,
            key::INCOMPLETE,
            key::UNREGISTERED,
        ] {
            assert!(
                port.key.contains(".port."),
                "{} is the port's own and says so",
                port.key
            );
            assert!(!port.english.is_empty());
        }
    }

    #[test]
    fn a_save_the_port_cannot_read_is_named_and_the_extra_lines_say_what_they_mean() {
        let text = line(
            &Line::Refused(Refusal::StoreUnreadable {
                refusal: LoadRefusal::ColoniesNotList,
            }),
            &Registry::new(),
        )
        .expect("a line");
        let (key, words) = shown(&text);
        assert_eq!(key, key::STORE_UNREADABLE.key);
        assert_eq!(words, vec!["manager.load.colonies_not_list".to_owned()]);

        let (extra, _) = shown(&incomplete());
        assert_eq!(extra, key::INCOMPLETE.key);
        let (refused, words) = shown(&unregistered(&LookupRefusal::IdTaken { id: 3 }));
        assert_eq!(refused, key::UNREGISTERED.key);
        assert_eq!(words, vec!["manager.refusal.id_taken".to_owned()]);
    }

    #[test]
    fn a_position_reads_as_three_numbers_between_brackets() {
        assert_eq!(position([-3, 71, 1208]), "[-3, 71, 1208]");
        let text = line(
            &Line::Refused(Refusal::Founding(FoundingRefusal::PlotBlocked { at: [-3, 71, 1208] })),
            &Registry::new(),
        )
        .expect("a line");
        let (key, words) = shown(&text);
        assert_eq!(key, key::PLOT_BLOCKED.key);
        assert_eq!(words, vec!["[-3, 71, 1208]".to_owned()]);
    }
}
