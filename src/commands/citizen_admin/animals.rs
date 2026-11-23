//! `/minecolonies kill …`: which entities a filter selects, and how the count is said.
//!
//! Java reference: `core/commands/killcommands/` — seven commands, one file each,
//! all of them an `IMCOPCommand` whose `onExecute` counts the entities of one
//! level that match a test, removes them, and answers
//! `Component.literal(count + " entities killed")`
//! (`CommandKillAnimal.java:21-35`, and its six siblings).
//!
//! **What a filter is, in Java.** Two shapes: an **exact** `EntityType`
//! (`EntityType.CHICKEN`, `CommandKillChicken.java:25`) or a **class** test
//! (`EntityTypeTest.forClass(Animal.class)`, `CommandKillAnimal.java:25`;
//! `Monster.class`, `CommandKillMonster.java:25`). The port keeps both shapes,
//! because it cannot answer the second one: this crate has no entity-class table,
//! so a class filter is **data the host answers** and [`Filter::selects`] says
//! `None` instead of guessing (`MANQUANT.md` §1).
//!
//! **One filter differs in more than its type**: sheep are removed `KILLED` where
//! the other six use `DISCARDED` (`CommandKillSheep.java:26` against
//! `CommandKillCow.java:26`), which is a different removal reason in vanilla — a
//! death with drops rather than a silent discard. [`Filter::removal`] carries it.
//!
//! **`raider` is not here.** It does three things the port has no home for: it
//! kills through `die(console),` it removes, **and** it sets the raider's colony
//! event to `DONE` (`CommandKillRaider.java:32-41`), which needs
//! `IColonyEvent`/`EventManager` — a subsystem this port does not have. The six
//! filters that only count and remove are ported; `MANQUANT.md` §2 names the
//! missing one.

use mod_api::Text;

/// The number Java appends to the count (`CommandKillAnimal.java:33`).
pub const SUFFIX: &str = " entities killed";

/// `Entity.RemovalReason` (`Entity.java:4601-4612`), the two values these seven
/// commands use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two reasons the kill commands name
pub enum Removal {
    /// `Entity.RemovalReason.DISCARDED` (`CommandKillAnimal.java:29`): six times.
    Discarded,
    /// `Entity.RemovalReason.KILLED` (`CommandKillSheep.java:26`): sheep alone.
    Killed,
}

impl Removal {
    /// The reason's name, as vanilla spells it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Discarded => "DISCARDED",
            Self::Killed => "KILLED",
        }
    }
}

/// What a filter tests, in the two shapes Java uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the two entity tests the seven commands use
pub enum Selection {
    /// `EntityTypeTest.forClass(X.class)` (`CommandKillAnimal.java:25`): a class
    /// test, which the port cannot answer — see [`Filter::selects`].
    Class {
        /// The Java class the test names, for the host to match.
        java: &'static str,
    },
    /// `EntityType.X` (`CommandKillChicken.java:25`): one registry type.
    Type {
        /// The registry path, `minecraft:chicken`.
        path: &'static str,
    },
}

/// One `/minecolonies kill …` subcommand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the six filters ported, and `raider` deliberately absent
pub enum Filter {
    Animals,
    Chicken,
    Cow,
    Monster,
    Pig,
    Sheep,
}

impl Filter {
    /// Every ported filter, in the order `EntryPoint.java:30-37` registers them
    /// minus `raider` (`MANQUANT.md` §2).
    pub const ALL: [Filter; 6] = [
        Filter::Animals,
        Filter::Chicken,
        Filter::Cow,
        Filter::Monster,
        Filter::Pig,
        Filter::Sheep,
    ];

    /// The word after `kill` — `getName()` of each command.
    pub fn word(self) -> &'static str {
        match self {
            Self::Animals => "animals",
            Self::Chicken => "chicken",
            Self::Cow => "cow",
            Self::Monster => "monster",
            Self::Pig => "pig",
            Self::Sheep => "sheep",
        }
    }

    /// The filter a typed word names, or `None` for the refused ones.
    pub fn from_word(word: &str) -> Option<Filter> {
        Filter::ALL.into_iter().find(|filter| filter.word() == word)
    }

    /// What the command tests.
    pub fn selection(self) -> Selection {
        match self {
            // `getEntities(EntityTypeTest.forClass(Animal.class), e -> true)`
            // (`CommandKillAnimal.java:25`).
            Self::Animals => Selection::Class {
                java: "net.minecraft.world.entity.animal.Animal",
            },
            // `getEntities(EntityType.CHICKEN, entity -> true)`
            // (`CommandKillChicken.java:25`).
            Self::Chicken => Selection::Type {
                path: "minecraft:chicken",
            },
            // `EntityType.COW` (`CommandKillCow.java:24`).
            Self::Cow => Selection::Type {
                path: "minecraft:cow",
            },
            // `forClass(Monster.class)` (`CommandKillMonster.java:25`).
            Self::Monster => Selection::Class {
                java: "net.minecraft.world.entity.monster.Monster",
            },
            // `EntityType.PIG` (`CommandKillPig.java:24`).
            Self::Pig => Selection::Type {
                path: "minecraft:pig",
            },
            // `EntityType.SHEEP` (`CommandKillSheep.java:24`).
            Self::Sheep => Selection::Type {
                path: "minecraft:sheep",
            },
        }
    }

    /// How the matched entities go (`:29` of each file, sheep `:26`).
    pub fn removal(self) -> Removal {
        match self {
            // The six that discard; `CommandKillSheep.java:26` is the exception.
            Self::Animals | Self::Chicken | Self::Cow | Self::Monster | Self::Pig => {
                Removal::Discarded
            }
            Self::Sheep => Removal::Killed,
        }
    }

    /// Whether an entity of this registry path is selected — as far as this crate
    /// can say.
    ///
    /// `Some(true)` / `Some(false)` for an [`Selection::Type`], which is a
    /// string comparison. `None` for an [`Selection::Class`]: Java asks the
    /// entity's **class**, and this crate has no entity-class table, so the host
    /// answers and the port never invents a membership.
    pub fn selects(self, entity_type: &str) -> Option<bool> {
        match self.selection() {
            Selection::Type { path } => Some(entity_type == path),
            Selection::Class { .. } => None,
        }
    }
}

/// The line Java answers, once the level has been swept
/// (`Component.literal(entitiesKilled + " entities killed")`, `:33`).
///
/// The count is the host's to produce: Java resets a field, counts as it removes
/// and prints afterwards. [`super::Answer`] therefore carries the
/// [`super::Effect`] alone, and this function builds the line when the host
/// answers — see `reply`'s module note.
pub fn killed(count: usize) -> Text {
    Text::literal(format!("{count}{SUFFIX}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_filters_are_the_words_java_registers() {
        let words: Vec<&str> = Filter::ALL.iter().map(|filter| filter.word()).collect();
        assert_eq!(words, ["animals", "chicken", "cow", "monster", "pig", "sheep"]);
        for filter in Filter::ALL {
            assert_eq!(Filter::from_word(filter.word()), Some(filter));
        }
        assert_eq!(
            Filter::from_word("raider"),
            None,
            "raider needs the colony event manager the port has not (MANQUANT §2)"
        );
    }

    #[test]
    fn an_exact_type_selects_its_own_path_and_nothing_else() {
        // `EntityType.COW` (`CommandKillCow.java:24`).
        assert_eq!(Filter::Cow.selects("minecraft:cow"), Some(true));
        assert_eq!(Filter::Cow.selects("minecraft:mooshroom"), Some(false));
        // `EntityType.CHICKEN` (`CommandKillChicken.java:25`).
        assert_eq!(Filter::Chicken.selects("minecraft:chicken"), Some(true));
        assert_eq!(Filter::Chicken.selects("minecraft:cow"), Some(false));
        assert_eq!(Filter::Pig.selects("minecraft:pig"), Some(true));
        assert_eq!(Filter::Sheep.selects("minecraft:sheep"), Some(true));
    }

    #[test]
    fn a_class_filter_is_the_hosts_answer_not_a_guess() {
        // `forClass(Animal.class)` (`CommandKillAnimal.java:25`) and
        // `forClass(Monster.class)` (`CommandKillMonster.java:25`): a cow is
        // obviously an animal, and the port still refuses to say so itself.
        assert_eq!(Filter::Animals.selects("minecraft:cow"), None);
        assert_eq!(Filter::Monster.selects("minecraft:zombie"), None);
        assert_eq!(
            Filter::Animals.selection(),
            Selection::Class {
                java: "net.minecraft.world.entity.animal.Animal"
            }
        );
    }

    #[test]
    fn sheep_alone_is_killed_and_the_six_others_are_discarded() {
        for filter in Filter::ALL {
            let expected = if filter == Filter::Sheep {
                Removal::Killed
            } else {
                Removal::Discarded
            };
            assert_eq!(filter.removal(), expected, "{filter:?}");
        }
        // `CommandKillSheep.java:26` is `KILLED`; `CommandKillCow.java:26` is not.
        assert_eq!(Removal::Killed.name(), "KILLED");
        assert_eq!(Removal::Discarded.name(), "DISCARDED");
    }

    #[test]
    fn the_answer_is_the_count_then_javas_three_words() {
        assert_eq!(
            crate::commands::citizen_admin::reply::plain(&killed(0)),
            "0 entities killed"
        );
        assert_eq!(
            crate::commands::citizen_admin::reply::plain(&killed(3)),
            "3 entities killed"
        );
    }
}
