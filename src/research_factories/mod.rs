//! The three research factories: the door an outside value comes through.
//!
//! Java reference: `api/research/factories/` — three interfaces and a
//! `package-info.java`, **229 lines** (119 + 57 + 50 + 3), plus what implements
//! them in `core/research/`: `GlobalResearchFactory` (254 lines),
//! `LocalResearchFactory` (104), and **nothing at all** for the third.
//!
//! # What a factory is for
//!
//! A research is held three ways in Java, and the factories are the two doors
//! between them:
//!
//! | Shape | Written by | Held here |
//! | --- | --- | --- |
//! | a row of the data table | datagen, then `ResearchListener` | `research::tree::Research` |
//! | one colony's record of a run | the colony save, and a packet | `research::progress::Progress` |
//! | a strength applied to the colony | `LocalResearch.research` | `research::progress::Effects` |
//!
//! The first door is the **untyped argument list**: `getNewInstance(controller,
//! token, Object... context)` (`IGlobalResearchFactory.java:20`,
//! `ILocalResearchFactory.java:19`, `IResearchEffectFactory.java:18`), which
//! checks each slot's class in order and throws `IllegalArgumentException` on the
//! first that does not match. That is the entry this module ports, and it is the
//! one nothing in Java actually calls — see premise 4.
//!
//! | Factory | Slots | What it creates | Java |
//! | --- | --- | --- | --- |
//! | [`global`] | 12 | a row of the shared tree: id, parent, branch, two keys, depth, sort, five flags | `IGlobalResearchFactory.java:20-87` |
//! | [`local`] | 5 (3 read) | one colony's record: id, branch, depth — no state, no progress | `ILocalResearchFactory.java:19-45` |
//! | [`effect`] | 2 | one strength: an effect id and an amount | `IResearchEffectFactory.java:18-38` |
//!
//! [`read`] is the single door: one `Factory`, one argument list, one [`Value`].
//!
//! # Four premises that do not hold
//!
//! 1. **"the minimum argument count is the constant"** — `PARAMS_GLOBAL_RESEARCH`
//!    is **5** (`Constants.java:40`) and the interface reads `context[0]` to
//!    `context[11]` (`:22-85`); `PARAMS_LOCAL_RESEARCH` is **3** (`:41`) and it
//!    reads `context[4]` (`:36-43`). Java's guard is `context.length < 5`, so a
//!    five-argument global call passes it and the sixth read throws
//!    `ArrayIndexOutOfBoundsException` — not the `IllegalArgumentException` the
//!    class advertises. A three-argument local call **always** throws. The port
//!    counts the slots it reads ([`Factory::slots`]) and keeps the constants as
//!    [`Factory::declared_args`], so the disagreement is data a test can read.
//! 2. **"the third factory creates effects"** — `IResearchEffectFactory` has no
//!    implementation and no registration anywhere in the 2 105 Java files of the tree; the
//!    initialiser registers the other two and stops
//!    (`StandardFactoryControllerInitializer.java:68-69`). It is a signature
//!    without a producer, and the port has to *choose* what its `Object` is
//!    ([`effect::read`] takes a number, and says why).
//! 3. **"`serialize` writes the row"** — `GlobalResearchFactory.serialize`'s NBT
//!    half returns the **outer** `compound` from all three `map` calls instead of
//!    the element compound each one just filled (`:83-89`, `:92-98`, `:101-107`),
//!    so the tag written under `cost`, `requirements`, `effects` and
//!    `hasResearchedChild` holds *n* copies of the record itself, and no cost, no
//!    requirement and no effect. Reading it back finds no `cost-type`, the registry
//!    answers `null` for the empty name, and `:142` dereferences it. That pair also
//!    has **no caller**: the shared tree is never written to a save, it is loaded
//!    from data and synced by packet (`GlobalResearchTree.java:242`), and the
//!    packet writer (`:158-199`) is a different method that works. The port writes
//!    the intended shape, carries no writer for the broken one, and the report has
//!    the three lines.
//! 4. **"the factories are the entry point"** — they are registered and reachable
//!    by serialisation id, but the argument-list overload is called for **no
//!    research** anywhere: the controller can dispatch to it
//!    (`StandardFactoryController.java:348-356`) and the tree's forty-odd
//!    `getNewInstance` calls name no research type, so the two live factories are
//!    reached only through `deserialize`. This module therefore does not restore a
//!    lost path, it **defines** one — with the refusals the interface promised and
//!    the shipped code did not deliver.
//!
//! A fifth premise lives in [`global`] because it bites there: the 12-slot path
//! cannot express a **root** research, although `parent` is documented "or null
//! if not" (`IGlobalResearchFactory.java:93`).
//!
//! # What this is not
//!
//! `research_api::build::Row` writes a row for **datagen** (its arguments are
//! typed builder fields), and `research_api::registry` maps the `type` strings of
//! costs and requirements. Neither reads an untyped list, and neither is repeated
//! here. The record's `state` and `progress` are `research::progress`'s
//! (`Local::read` deliberately does not carry them: Java's five slots do not),
//! and the effect bookkeeping is `research::progress::Effects`.
//!
//! What the SDK cannot express, with what each gap costs, is `MANQUANT.md`; the
//! four premises above, line by line, are `RAPPORT.md`.

pub mod effect;
pub mod global;
pub mod local;

use crate::research::branch::Branch;
use crate::research::MAX_DEPTH;

/// Which factory an argument list is being read for. The name is the Java
/// interface without its `I`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three interfaces of `api/research/factories/`
pub enum Factory {
    Global,
    Local,
    Effect,
}

impl Factory {
    /// A stable name for logs and tests, namespaced like a registry entry.
    pub fn name(self) -> &'static str {
        match self {
            Factory::Global => "minecolonies:research-factories/global",
            Factory::Local => "minecolonies:research-factories/local",
            Factory::Effect => "minecolonies:research-factories/effect",
        }
    }

    /// The minimum Java declares: `PARAMS_GLOBAL_RESEARCH` 5,
    /// `PARAMS_LOCAL_RESEARCH` 3, `PARAMS_RESEARCH_EFFECT` 2
    /// (`Constants.java:39-41`). For the first two this is **wrong**, which is
    /// premise 1.
    pub fn declared_args(self) -> usize {
        match self {
            Factory::Global => 5,
            Factory::Local => 3,
            Factory::Effect => 2,
        }
    }

    /// How many slots the interface actually reads — the highest index it touches
    /// plus one. The port checks this count, not the constant.
    pub fn slots(self) -> usize {
        match self {
            Factory::Global => 12,
            Factory::Local => 5,
            Factory::Effect => 2,
        }
    }

    /// The Java file and line the slot list comes from.
    pub fn source(self) -> &'static str {
        match self {
            Factory::Global => "api/research/factories/IGlobalResearchFactory.java:20-87",
            Factory::Local => "api/research/factories/ILocalResearchFactory.java:19-45",
            Factory::Effect => "api/research/factories/IResearchEffectFactory.java:18-38",
        }
    }

    /// Java's length guard, at the count the port reads instead of the one Java
    /// declares. A list shorter than [`Self::slots`] is refused **by name**
    /// instead of throwing on the first missing index.
    fn check(self, facts: &[Fact]) -> Result<(), FactoryError> {
        if facts.len() < self.slots() {
            return Err(FactoryError::TooFewArguments {
                factory: self,
                wanted: self.slots(),
                found: facts.len(),
            });
        }
        Ok(())
    }
}

/// One slot of the argument list — Java's `Object[]`, closed.
///
/// The five shapes are exactly the `instanceof` tests the three interfaces make:
/// `ResourceLocation` (`IGlobalResearchFactory.java:27-40`), `Integer` (`:52-60`),
/// `Boolean` (`:62-84`), `TranslatableContents` (`:42-50`) and `String`
/// (`IResearchEffectFactory.java:25`). `Null` is Java's `null`, which only the
/// effect interface rejects (`:30-33`); Rust has no null, so a caller that has
/// one writes it down.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: one variant per `instanceof` the three interfaces make
pub enum Fact {
    /// A resource location, `namespace:path` or a bare path.
    Id(String),
    /// An `int` slot: depth, sort order.
    Int(i32),
    /// A `boolean` slot: one of the five flags.
    Bool(bool),
    /// A `TranslatableContents` slot. The SDK has no text component, so the port
    /// keeps the **translation key** it was built from
    /// (`GlobalResearchFactory.java:74`, `:78`).
    Text(String),
    /// The effect factory's `Object`, narrowed to the one number
    /// `GlobalResearchEffect` carries (`GlobalResearchEffect.java:60`, `:93`).
    Number(f64),
    /// Java's `null` in an `Object[]`.
    Null,
}

impl Fact {
    /// What this slot holds, in the words a refusal uses.
    pub fn kind(&self) -> &'static str {
        match self {
            Fact::Id(_) => "a resource location",
            Fact::Int(_) => "an int",
            Fact::Bool(_) => "a boolean",
            Fact::Text(_) => "a translation key",
            Fact::Number(_) => "a number",
            Fact::Null => "null",
        }
    }
}

/// Why a factory said no, named.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own refusal set, closed on purpose
pub enum FactoryError {
    /// Fewer slots than the interface reads ([`Factory::slots`]). Java's guard
    /// uses the smaller constant and lets the next read throw.
    TooFewArguments {
        factory: Factory,
        wanted: usize,
        found: usize,
    },
    /// A slot of the wrong class — Java's "Parameter N is supposed to be …",
    /// with the slot numbered from zero as `context` is.
    WrongType {
        factory: Factory,
        slot: usize,
        wanted: &'static str,
        found: &'static str,
    },
    /// A `null` where a value is required (`IResearchEffectFactory.java:30-33`).
    Null { factory: Factory, slot: usize },
    /// Text that is not a resource location: an empty path, or a second colon.
    NotAnId { slot: usize, text: String },
    /// A branch id this port has no branch for. Java would build the
    /// `ResourceLocation` and put the row in a fifth branch map.
    UnknownBranch { tag: String },
    /// A number outside what the port can hold: a depth outside
    /// `1..=MAX_DEPTH`, or a sort order that is negative or above `u16::MAX`.
    OutOfRange { field: &'static str, value: i64 },
    /// A strength that is NaN or infinite. `Math.abs(NaN) > x` is false, so such
    /// an effect would never be overridden and read as NaN for ever.
    NotANumber { what: &'static str },
    /// A row the table does not hold.
    UnknownRow { id: String },
    /// A declaration that contradicts the row the table ships. The table is
    /// compiled in, so it wins.
    Disagrees {
        id: String,
        field: &'static str,
        declared: String,
        shipped: String,
    },
    /// An effect id no category declares, or one in another namespace.
    UnknownEffect { id: String },
}

impl FactoryError {
    /// A stable name for logs and tests, namespaced so it can never be read as a
    /// translated sentence.
    pub fn name(&self) -> &'static str {
        match self {
            FactoryError::TooFewArguments { .. } => "minecolonies:research-factories/too-few-arguments",
            FactoryError::WrongType { .. } => "minecolonies:research-factories/wrong-type",
            FactoryError::Null { .. } => "minecolonies:research-factories/null",
            FactoryError::NotAnId { .. } => "minecolonies:research-factories/not-an-id",
            FactoryError::UnknownBranch { .. } => "minecolonies:research-factories/unknown-branch",
            FactoryError::OutOfRange { .. } => "minecolonies:research-factories/out-of-range",
            FactoryError::NotANumber { .. } => "minecolonies:research-factories/not-a-number",
            FactoryError::UnknownRow { .. } => "minecolonies:research-factories/unknown-row",
            FactoryError::Disagrees { .. } => "minecolonies:research-factories/disagrees",
            FactoryError::UnknownEffect { .. } => "minecolonies:research-factories/unknown-effect",
        }
    }
}

impl std::fmt::Display for FactoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FactoryError::TooFewArguments {
                factory,
                wanted,
                found,
            } => write!(
                formatter,
                "{}: {} reads {wanted} slots, {found} given",
                self.name(),
                factory.name()
            ),
            FactoryError::WrongType {
                factory,
                slot,
                wanted,
                found,
            } => write!(
                formatter,
                "{}: {} slot {slot} is {found}, wanted {wanted}",
                self.name(),
                factory.name()
            ),
            FactoryError::Null { factory, slot } => {
                write!(
                    formatter,
                    "{}: {} slot {slot} is null",
                    self.name(),
                    factory.name()
                )
            }
            FactoryError::NotAnId { slot, text } => {
                write!(formatter, "{}: slot {slot} is {text:?}", self.name())
            }
            FactoryError::UnknownBranch { tag } => {
                write!(formatter, "{}: {tag}", self.name())
            }
            FactoryError::OutOfRange { field, value } => {
                write!(formatter, "{}: {field} is {value}", self.name())
            }
            FactoryError::NotANumber { what } => write!(formatter, "{}: {what}", self.name()),
            FactoryError::UnknownRow { id } => write!(formatter, "{}: {id}", self.name()),
            FactoryError::Disagrees {
                id,
                field,
                declared,
                shipped,
            } => write!(
                formatter,
                "{}: {id} declares {field} {declared}, the table ships {shipped}",
                self.name()
            ),
            FactoryError::UnknownEffect { id } => write!(formatter, "{}: {id}", self.name()),
        }
    }
}

/// What one door produced.
#[derive(Clone, Debug, PartialEq)]
// exhaustive: one variant per factory
pub enum Value {
    Global(global::Global),
    Local(local::Local),
    Effect(effect::Effect),
}

/// The one door: dispatch an argument list to the factory it was written for.
///
/// The `Factory` argument is the caller saying **which** declaration it is
/// filling — Java infers it from the interface it called, which is why a
/// five-slot list read for the wrong factory is a crash rather than a refusal.
pub fn read(factory: Factory, facts: &[Fact]) -> Result<Value, FactoryError> {
    match factory {
        Factory::Global => global::read(facts).map(Value::Global),
        Factory::Local => local::read(facts).map(Value::Local),
        Factory::Effect => effect::read(facts).map(Value::Effect),
    }
}

/// A slot of the wrong class, with the slot number and what was found.
pub(crate) fn wrong(
    factory: Factory,
    slot: usize,
    facts: &[Fact],
    wanted: &'static str,
) -> FactoryError {
    FactoryError::WrongType {
        factory,
        slot,
        wanted,
        found: facts.get(slot).map_or("nothing", Fact::kind),
    }
}

/// The path of a resource location, or `None` when the text is not one.
///
/// `ResourceLocation` splits on `:` — no colon means the `minecraft` namespace
/// (`GlobalResearchFactory.java:125` reads whatever the tag held), one colon
/// means `namespace:path`, and a **second** colon is not a resource location at
/// all. An empty path is refused here and accepted by
/// `new ResourceLocation("")`, which yields `minecraft:`; that is the shape the
/// broken serialiser above would read back, and the port has no use for it.
pub(crate) fn resource_path(text: &str) -> Option<&str> {
    let path = match text.split_once(':') {
        Some((namespace, path)) => {
            if namespace.is_empty() {
                return None;
            }
            path
        }
        None => text,
    };
    if path.is_empty() || path.contains(':') {
        return None;
    }
    Some(path)
}

/// Compare one field of a declaration with the row the table ships.
pub(crate) fn agree(
    id: &str,
    field: &'static str,
    declared: String,
    shipped: String,
) -> Result<(), FactoryError> {
    if declared == shipped {
        Ok(())
    } else {
        Err(FactoryError::Disagrees {
            id: id.to_string(),
            field,
            declared,
            shipped,
        })
    }
}

/// The branch a branch id names, with the namespace rule the tree's compat path
/// already applies.
///
/// A branch is `minecolonies:civilian` in the data (`research::branch::BRANCHES`),
/// a bare path in the table, and `minecraft:civilian` in a save written by an older
/// version — which Java re-keys to the mod's own path
/// (`LocalResearchTree.java:365-383`, and `research::progress::normalise` does the
/// same). An id in **another** namespace is a branch this port does not have:
/// `GlobalResearchTree.addBranchData` would have opened a fifth map for it
/// (`:132-136`), and mapping it by path alone would silently file it in one of the
/// four.
pub(crate) fn branch_of(text: &str, slot: usize) -> Result<Branch, FactoryError> {
    let Some(path) = resource_path(text) else {
        return Err(FactoryError::NotAnId {
            slot,
            text: text.to_string(),
        });
    };
    if let Some((namespace, _)) = text.split_once(':') {
        // `LocalResearchTree.java:371` tests `getNamespace().contains("minecraft")`,
        // not equality, so a namespace that merely *contains* it is re-keyed too.
        // Java's sloppiness, kept: the compat path is the one that has to match.
        if namespace != "minecolonies" && !namespace.contains("minecraft") {
            return Err(FactoryError::UnknownBranch {
                tag: text.to_string(),
            });
        }
    }
    Branch::from_path(path).ok_or_else(|| FactoryError::UnknownBranch {
        tag: text.to_string(),
    })
}

/// The deepest depth [`global::read`] accepts, re-exported so a caller of this
/// module does not have to know where the tree keeps it.
pub const DEPTH_CEILING: u8 = MAX_DEPTH;

#[cfg(test)]
mod tests {
    use super::*;

    /// The two counts disagree for two of the three factories, which is premise 1
    /// in numbers: `Constants.java:39-41` against the slots the interfaces read.
    #[test]
    fn the_declared_count_is_not_the_count_read() {
        let counts: Vec<(usize, usize)> = [Factory::Global, Factory::Local, Factory::Effect]
            .into_iter()
            .map(|factory| (factory.declared_args(), factory.slots()))
            .collect();
        assert_eq!(counts, vec![(5, 12), (3, 5), (2, 2)]);
        for factory in [Factory::Global, Factory::Local, Factory::Effect] {
            assert!(factory.name().starts_with("minecolonies:research-factories/"));
            assert!(factory.source().contains("api/research/factories/"));
        }
    }

    /// The guard counts slots: five arguments are enough for Java's constant and
    /// **not** enough for the twelve reads, so the port refuses where Java throws.
    #[test]
    fn the_guard_counts_the_slots_it_reads() {
        let five = vec![Fact::Null; 5];
        assert_eq!(
            global::read(&five),
            Err(FactoryError::TooFewArguments {
                factory: Factory::Global,
                wanted: 12,
                found: 5,
            })
        );
        let three = vec![Fact::Null; 3];
        assert_eq!(
            local::read(&three),
            Err(FactoryError::TooFewArguments {
                factory: Factory::Local,
                wanted: 5,
                found: 3,
            }),
            "three arguments are the documented minimum and the shipped crash"
        );
        assert_eq!(
            effect::read(&[Fact::Null]),
            Err(FactoryError::TooFewArguments {
                factory: Factory::Effect,
                wanted: 2,
                found: 1,
            })
        );
    }

    /// The one door dispatches to the same answer as the direct call, so a caller
    /// that knows only the factory at run time loses nothing.
    #[test]
    fn the_door_and_the_direct_call_agree() {
        let tree = crate::research::tree::Tree::load().expect("the shipped table loads");
        let row = tree
            .get("civilian/swift")
            .expect("civilian/swift exists")
            .clone();

        let declared = global::Global::of(&row);
        assert_eq!(
            read(Factory::Global, &declared.facts()),
            Ok(Value::Global(declared.clone()))
        );

        let record = local::Local::of(&row);
        assert_eq!(
            read(Factory::Local, &record.facts()),
            Ok(Value::Local(record))
        );
    }

    /// Every refusal names itself, and the display starts with that name so a log
    /// line cannot be mistaken for a sentence.
    #[test]
    fn every_error_names_itself() {
        let cases = [
            FactoryError::TooFewArguments {
                factory: Factory::Global,
                wanted: 12,
                found: 0,
            },
            FactoryError::WrongType {
                factory: Factory::Local,
                slot: 2,
                wanted: "a resource location",
                found: "an int",
            },
            FactoryError::Null {
                factory: Factory::Effect,
                slot: 1,
            },
            FactoryError::NotAnId {
                slot: 0,
                text: "a:b:c".into(),
            },
            FactoryError::UnknownBranch {
                tag: "minecraft:nowhere".into(),
            },
            FactoryError::OutOfRange {
                field: "depth",
                value: 9,
            },
            FactoryError::NotANumber {
                what: "an effect strength",
            },
            FactoryError::UnknownRow {
                id: "civilian/nope".into(),
            },
            FactoryError::Disagrees {
                id: "civilian/swift".into(),
                field: "depth",
                declared: "4".into(),
                shipped: "5".into(),
            },
            FactoryError::UnknownEffect {
                id: "minecolonies:effects/nope".into(),
            },
        ];
        for error in cases {
            let name = error.name();
            assert!(
                name.starts_with("minecolonies:research-factories/"),
                "{name} is not namespaced"
            );
            assert!(error.to_string().starts_with(name));
        }
    }

    /// A fact says what it is, in the words a refusal uses, and the two namings of
    /// an id are one path.
    #[test]
    fn a_fact_says_what_it_is() {
        assert_eq!(Fact::Id("minecolonies:civilian".into()).kind(), "a resource location");
        assert_eq!(Fact::Int(5).kind(), "an int");
        assert_eq!(Fact::Bool(true).kind(), "a boolean");
        assert_eq!(Fact::Text("a.key".into()).kind(), "a translation key");
        assert_eq!(Fact::Number(0.5).kind(), "a number");
        assert_eq!(Fact::Null.kind(), "null");
        assert_eq!(resource_path("minecolonies:civilian"), Some("civilian"));
        assert_eq!(resource_path("civilian"), Some("civilian"));
        for bad in ["", "minecolonies:", ":civilian", "a:b:c"] {
            assert_eq!(resource_path(bad), None, "{bad:?}");
        }
    }

    /// A branch id is the mod's own (`minecolonies:civilian`), a bare path, or the
    /// `minecraft:` spelling an old save carries — and an id in another namespace is
    /// a branch this port does not have, not one of the four with its prefix removed.
    #[test]
    fn a_branch_id_is_the_mods_or_the_legacy_minecraft_one() {
        assert_eq!(branch_of("minecolonies:civilian", 2), Ok(Branch::Civilian));
        assert_eq!(branch_of("civilian", 2), Ok(Branch::Civilian));
        assert_eq!(branch_of("minecraft:civilian", 2), Ok(Branch::Civilian));
        // `:371` is a `contains`, so this is re-keyed too — Java's own test, not a
        // preference of the port.
        assert_eq!(
            branch_of("minecraftlegacy:civilian", 2),
            Ok(Branch::Civilian)
        );
        for refused in ["othermod:civilian", "minecolonies:nowhere"] {
            assert_eq!(
                branch_of(refused, 2),
                Err(FactoryError::UnknownBranch {
                    tag: refused.to_string()
                }),
                "{refused:?}"
            );
        }
        assert_eq!(
            branch_of("", 2),
            Err(FactoryError::NotAnId {
                slot: 2,
                text: String::new(),
            })
        );
    }
}
