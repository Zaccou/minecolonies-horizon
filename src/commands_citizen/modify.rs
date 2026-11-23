//! `citizens modify <colonyID> <citizenID> saturation (=|+|-) <value>` — the one
//! command of the subtree that writes a citizen's saturation.
//!
//! Java reference: `CommandCitizenModify.java` (137 lines) — the tree at
//! `:52-74`, the three operations at `:57-72`, the pipeline at `:91-136`. The
//! value the record keeps is `ICitizenData.MAX_SATURATION` (`:30`) and the three
//! setters are `CitizenData.java:1157-1202`.
//!
//! **The value is an argument, the field is a literal.** `saturation` is a
//! `LiteralArgumentBuilder` (`:57`) and `=`, `+`, `-` are three more (`:58`,
//! `:63`, `:68`); only `value` is a `DoubleArgumentType` and it is bounded to
//! `[0, MAX_SATURATION]` by the argument type itself (`:59`). So `61` is refused
//! by Brigadier, before any command code runs — which is why the port refuses it
//! while parsing, and a fire-and-forget `setSaturation` never sees an
//! out-of-range value.
//!
//! **The message names the field, not the operation.** Java reads its first
//! argument back out of the parsed node list: `context.getNodes().get(5)`
//! (`:84`). Counting from the first child of the dispatcher root
//! (`minecolonies` → `citizens` → `modify` → colonyID → citizenID →
//! `saturation` → operation → value), index 5 is **`saturation`**, and the
//! operation sits at 6. A port that printed the operation would say "The + of Ada
//! is now 4.0." — [`reply::modify_success`] is given [`FIELD`], and a test holds
//! it.
//!
//! **Three setters, three different rules.** `setSaturation` stores exactly what
//! it is given (`CitizenData.java:1199-1202`, no clamp — the argument already
//! bounded it); `increaseSaturation` adds the **absolute** value and clamps at
//! `MAX_SATURATION` (`:1158-1161`); `decreaseSaturation` subtracts the absolute
//! value **times `foodModifier`**, clamps at `MIN_SATURATION`, and does
//! **nothing at all** when the colony is not active (`:1164-1171`). All three are
//! [`Adjust::apply`], and each has its own test.
//!
//! **And the source has to be allowed to write at all.** The precondition
//! (`IMCColonyOfficerCommand`, applied by [`super::officer_gate`]) comes first,
//! then the config switch `canPlayerUseModifyCitizensCommand` — **false by
//! default** — which an operator ignores (`:101-105`), then the source itself:
//! the server console is allowed, a player must be in **creative mode**
//! (`:107-119`), and anything else is refused. A command block is the case the
//! port cannot see (`MANQUANT.md` §2).

use super::{
    citizen_id, colony_arg, only, required, Actor, Answer, Command, Config, Effect, Refusal,
    Session, Subcommand,
};
use crate::colony::Colony;
use crate::commands;
use crate::commands::citizen_admin;
use crate::commands::citizen_admin::target;

/// `ICitizenData.MAX_SATURATION` (`:30`) — 60, and the upper bound of
/// `DoubleArgumentType.doubleArg(0, MAX_SATURATION)` (`:59`).
pub const MAX_SATURATION: f64 = 60.0;

/// `CitizenData.MIN_SATURATION` (`:93`) — 0, the floor `decreaseSaturation`
/// clamps to (`:1168`).
pub const MIN_SATURATION: f64 = 0.0;

/// The field literal (`CommandCitizenModify.java:57`), which is also the word the
/// success line names (see the module note).
pub const FIELD: &str = "saturation";

/// `VALUE_ARG = "value"` (`:35`).
pub const VALUE_ARG: &str = "value";

/// The `canPlayerUseModifyCitizensCommand` switch (`ServerConfiguration.java:157`).
pub const CONFIG_FLAG: &str = "canPlayerUseModifyCitizensCommand";

/// One of the three operations, with its argument.
///
/// The three variants are not decoration: each ends in a different setter, and
/// the three setters disagree about clamping, about `foodModifier`, and about an
/// inactive colony.
#[derive(Clone, Copy, Debug, PartialEq)]
// exhaustive: the three literals of `CommandCitizenModify.java:58-72`
pub enum Adjust {
    /// `=` — `setSaturation(value)` (`:61`, `CitizenData.java:1199`).
    Set(f64),
    /// `+` — `increaseSaturation(value)` (`:66`, `CitizenData.java:1158`).
    Increase(f64),
    /// `-` — `decreaseSaturation(value)` (`:71`, `CitizenData.java:1164`).
    Decrease(f64),
}

impl Adjust {
    /// The literal word, as the tree spells it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Set(_) => "=",
            Self::Increase(_) => "+",
            Self::Decrease(_) => "-",
        }
    }

    /// The argument, as typed.
    pub fn value(self) -> f64 {
        match self {
            Self::Set(value) | Self::Increase(value) | Self::Decrease(value) => value,
        }
    }

    /// The value the record holds after the operation.
    ///
    /// `food_modifier` is the server's `foodModifier` and `active` the colony's
    /// own flag; both are only read by `-`, which is Java's shape.
    ///
    /// | Operation | Java | Clamp |
    /// | --- | --- | --- |
    /// | `=` | `this.saturation = saturation` (`CitizenData.java:1201`) | none |
    /// | `+` | `min(MAX, saturation + abs(extra))` (`:1160`) | at 60 |
    /// | `-` | `max(MIN, saturation - abs(extra * foodModifier))` (`:1168`) | at 0 |
    ///
    /// The `-` case is guarded: `if (colony != null && colony.isActive())`
    /// (`:1166`) — an inactive colony leaves the value untouched, and Java does
    /// not say so to the player.
    pub fn apply(self, current: f64, food_modifier: f64, active: bool) -> f64 {
        match self {
            // `:1201`: no clamp, no absolute value, no config.
            Self::Set(value) => value,
            // `:1160`.
            Self::Increase(value) => (current + value.abs()).min(MAX_SATURATION),
            // `:1166-1168`.
            Self::Decrease(value) => {
                if !active {
                    current
                } else {
                    (current - (value * food_modifier).abs()).max(MIN_SATURATION)
                }
            }
        }
    }
}

/// `modify <colonyID> <citizenID> saturation (=|+|-) <value>`, read in the order
/// Brigadier reads it: the two arguments, the field literal, the operation
/// literal, the value.
pub fn parse(args: &[&str]) -> Result<Command, Refusal> {
    let usage = Subcommand::CitizensModify.usage();
    let colony = colony_arg(args, 0, &usage)?;
    let citizen = citizen_id(args, 1, &usage)?;
    // `:57` — the field literal. A wrong word here is Brigadier's error, which
    // has no name; `BadLiteral` is the port's.
    let field = required(args, 2, FIELD, &usage)?;
    if field != FIELD {
        return Err(Refusal::BadLiteral {
            word: field.to_owned(),
            expected: FIELD,
        });
    }
    // `:58-72` — `=` / `+` / `-`, each followed by the same value argument.
    // Brigadier matches the **literal** before it parses the argument, so a wrong
    // operation is reported even when the value is wrong too; the port keeps that
    // order rather than reading the value first.
    let operation = required(args, 3, "operation", &usage)?;
    let build: fn(f64) -> Adjust = match operation {
        "=" => Adjust::Set,
        "+" => Adjust::Increase,
        "-" => Adjust::Decrease,
        word => {
            return Err(Refusal::BadLiteral {
                word: word.to_owned(),
                expected: "=, + or -",
            })
        }
    };
    let value_word = required(args, 4, VALUE_ARG, &usage)?;
    let value = saturation_value(value_word)?;
    only(args, 5, &usage)?;
    Ok(Command::Modify {
        colony,
        citizen,
        adjust: build(value),
    })
}

/// `DoubleArgumentType.doubleArg(0, MAX_SATURATION)` (`:59`), which Brigadier
/// enforces before the command is executed.
fn saturation_value(word: &str) -> Result<f64, Refusal> {
    word.parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .filter(|value| *value >= MIN_SATURATION && *value <= MAX_SATURATION)
        .ok_or_else(|| {
            Refusal::Tree(commands::Refusal::BadArgument {
                name: VALUE_ARG,
                word: word.to_owned(),
                expected: "a number between 0 and 60",
            })
        })
}

/// The five steps of `CommandCitizenModify.execute` (`:91-136`), in its order.
///
/// The precondition (colony then manager) has already run in
/// [`super::officer_gate`], because Java's precondition runs before the body.
pub fn execute(
    session: &Session,
    actor: Actor,
    config: Config,
    colony: &Colony,
    citizen: i32,
    adjust: Adjust,
) -> Result<Answer, Refusal> {
    // `:101-105` — the switch, read **after** the rank and **before** the
    // citizen; an operator ignores it.
    if !actor.op && !config.modify_citizens {
        return Err(Refusal::Tree(commands::Refusal::DisabledInConfig {
            flag: CONFIG_FLAG,
        }));
    }

    // `:107-119` — the console is allowed (`source instanceof MinecraftServer`),
    // a player must be in creative, and anything else falls into the `else`.
    if let Some(player) = actor.player {
        if !session.is_creative(player) {
            return Err(Refusal::RequiresCreative);
        }
    }

    // `:121-127` — `getCivilian(id)` on this colony.
    let target = target::citizen(colony, citizen).map_err(Refusal::Ported)?;

    // `:129` — `action.applyAsInt(citizenData)`, which reads the record's own
    // saturation. The colony record has none (`MANQUANT.md` §4), so a caller who
    // did not supply one gets the sibling's `NoFacts` rather than a zero that
    // would silently wipe the citizen's food level.
    let current = session.saturation(colony.id, target.id).ok_or_else(|| {
        Refusal::Ported(citizen_admin::Refusal::NoFacts {
            colony: colony.id,
            id: target.id,
        })
    })?;

    let saturation = adjust.apply(current, config.food_modifier, session.is_active());

    // `:84-86` — the field, the citizen's **record** name, the new value.
    Ok(Answer {
        success: true,
        lines: vec![super::reply::modify_success(
            FIELD,
            &target.name,
            saturation,
        )],
        effect: Effect::SetSaturation {
            colony: colony.id,
            citizen: target.id,
            saturation,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Citizen as RecordCitizen, Rank};
    use crate::commands::citizen_admin;
    use super::super::{Fleet, Sheet};

    const OWNER: u128 = 1;
    const FRIEND: u128 = 3;

    fn colony() -> Colony {
        let mut colony = Colony::new(7, "Bridgewater", "minecraft:overworld", [0, 70, 0], OWNER);
        colony.members.set(FRIEND, Rank::Friend);
        colony.citizens.push(RecordCitizen::new(1, "Ada"));
        colony
    }

    /// One citizen at 30, in the overworld, colony active.
    fn session() -> Session {
        Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(7, Sheet::new(1, [0, 64, 0]))
            .with_saturation(7, 1, 30.0)
            .with_creative(OWNER)
    }

    fn run(words: &[&str], session: &Session, actor: Actor, config: Config) -> Answer {
        super::super::run(session, actor, config, words)
    }

    #[test]
    fn the_three_operations_read_their_value() {
        assert_eq!(
            parse(&["7", "1", "saturation", "=", "12.5"]),
            Ok(Command::Modify {
                colony: super::super::ColonyRef::Id(7),
                citizen: 1,
                adjust: Adjust::Set(12.5)
            })
        );
        assert_eq!(
            parse(&["7", "1", "saturation", "+", "1"]),
            Ok(Command::Modify {
                colony: super::super::ColonyRef::Id(7),
                citizen: 1,
                adjust: Adjust::Increase(1.0)
            })
        );
        assert_eq!(
            parse(&["7", "1", "saturation", "-", "2.5"]),
            Ok(Command::Modify {
                colony: super::super::ColonyRef::Id(7),
                citizen: 1,
                adjust: Adjust::Decrease(2.5)
            })
        );
    }

    #[test]
    fn the_word_round_trips_for_every_operation() {
        for expected in [
            Adjust::Set(1.0),
            Adjust::Increase(1.0),
            Adjust::Decrease(1.0),
        ] {
            assert_eq!(
                parse(&["7", "1", "saturation", expected.word(), "1"]),
                Ok(Command::Modify {
                    colony: super::super::ColonyRef::Id(7),
                    citizen: 1,
                    adjust: expected
                }),
                "{} must read back as {expected:?}",
                expected.word()
            );
            assert!(expected.value() > 0.0);
        }
    }

    #[test]
    fn a_value_is_bounded_by_the_argument_type() {
        // `DoubleArgumentType.doubleArg(0, MAX_SATURATION)` (`:59`).
        assert!(parse(&["7", "1", "saturation", "=", "0"]).is_ok());
        assert!(parse(&["7", "1", "saturation", "=", "60"]).is_ok());
        for word in ["60.1", "-1", "abc", "", "NaN", "inf"] {
            assert_eq!(
                parse(&["7", "1", "saturation", "=", word]),
                Err(Refusal::Tree(commands::Refusal::BadArgument {
                    name: VALUE_ARG,
                    word: word.to_owned(),
                    expected: "a number between 0 and 60"
                })),
                "{word} must not reach a setter"
            );
        }
    }

    #[test]
    fn a_wrong_field_or_operation_is_a_named_refusal() {
        assert_eq!(
            parse(&["7", "1", "health", "=", "10"]),
            Err(Refusal::BadLiteral {
                word: "health".to_owned(),
                expected: "saturation"
            })
        );
        assert_eq!(
            parse(&["7", "1", "saturation", "*", "10"]),
            Err(Refusal::BadLiteral {
                word: "*".to_owned(),
                expected: "=, + or -"
            })
        );
    }

    #[test]
    fn every_position_is_required_and_nothing_more_is_accepted() {
        assert_eq!(
            parse(&["7", "1", "saturation", "="]),
            Err(Refusal::Tree(commands::Refusal::MissingArgument {
                name: VALUE_ARG,
                usage: Subcommand::CitizensModify.usage()
            }))
        );
        assert_eq!(
            parse(&["7", "1", "saturation", "=", "1", "2"]),
            Err(Refusal::Tree(commands::Refusal::UnexpectedArgument {
                word: "2".to_owned(),
                usage: Subcommand::CitizensModify.usage()
            }))
        );
        // `modify <colony> <citizen> saturation` alone: the literal has no
        // executor, so Brigade answers "incomplete command".
        assert_eq!(
            parse(&["7", "1", "saturation"]),
            Err(Refusal::Tree(commands::Refusal::MissingArgument {
                name: "operation",
                usage: Subcommand::CitizensModify.usage()
            }))
        );
    }

    #[test]
    fn setting_stores_the_value_without_clamping() {
        // `CitizenData.java:1201`: the argument already bounded the range.
        assert_eq!(Adjust::Set(60.0).apply(3.0, 12.0, false), 60.0);
        assert_eq!(Adjust::Set(0.0).apply(3.0, 1.0, true), 0.0);
    }

    #[test]
    fn increasing_clamps_at_sixty() {
        // `CitizenData.java:1160`: `min(MAX, saturation + abs(extra))`.
        assert_eq!(Adjust::Increase(2.0).apply(30.0, 1.0, true), 32.0);
        assert_eq!(Adjust::Increase(2.0).apply(59.0, 1.0, true), 60.0);
    }

    #[test]
    fn decreasing_multiplies_by_the_food_modifier_and_floors_at_zero() {
        // `CitizenData.java:1168`: `max(MIN, saturation - abs(extra * foodModifier))`.
        assert_eq!(Adjust::Decrease(2.0).apply(30.0, 1.0, true), 28.0);
        assert_eq!(Adjust::Decrease(2.0).apply(30.0, 2.0, true), 26.0);
        assert_eq!(Adjust::Decrease(40.0).apply(30.0, 1.0, true), 0.0);
        // A negative modifier cannot raise the value: Java takes the absolute.
        assert_eq!(Adjust::Decrease(2.0).apply(30.0, -2.0, true), 26.0);
    }

    #[test]
    fn decreasing_does_nothing_on_an_inactive_colony() {
        // `CitizenData.java:1166`: `if (colony != null && colony.isActive())`.
        assert_eq!(Adjust::Decrease(2.0).apply(30.0, 1.0, false), 30.0);
        // And the increase has no such guard (`:1158-1161`).
        assert_eq!(Adjust::Increase(2.0).apply(30.0, 1.0, false), 32.0);
    }

    #[test]
    fn the_switch_is_read_before_the_citizen_and_an_operator_ignores_it() {
        let session = session();
        assert_eq!(
            run(
                &["modify", "7", "1", "saturation", "=", "10"],
                &session,
                Actor::player(OWNER),
                Config::default()
            ),
            Answer::refused(&Refusal::Tree(commands::Refusal::DisabledInConfig {
                flag: CONFIG_FLAG
            }))
        );
        let answer = run(
            &["modify", "7", "1", "saturation", "=", "10"],
            &session,
            Actor::operator(OWNER),
            Config::default(),
        );
        assert!(answer.success);
    }

    #[test]
    fn a_survival_player_is_refused_and_the_console_is_not() {
        let session = session();
        // The owner is in creative in the fixture; a stranger is not — and is
        // not a manager either, so the rank refuses first.
        let friend = run(
            &["modify", "7", "1", "saturation", "=", "10"],
            &session,
            Actor::player(FRIEND),
            Config::all_enabled(),
        );
        assert_eq!(
            friend,
            Answer::refused(&Refusal::Tree(commands::Refusal::NotManager {
                rank: Rank::Friend
            }))
        );

        // An operator who is not in creative gets the creative refusal.
        let op = run(
            &["modify", "7", "1", "saturation", "=", "10"],
            &session,
            Actor::operator(FRIEND),
            Config::all_enabled(),
        );
        assert_eq!(op, Answer::refused(&Refusal::RequiresCreative));

        // The console is allowed (`:107-110`).
        let console = run(
            &["modify", "7", "1", "saturation", "=", "10"],
            &session,
            Actor::console(),
            Config::all_enabled(),
        );
        assert!(console.success);
    }

    #[test]
    fn the_answer_names_the_field_the_citizen_and_the_new_value() {
        let answer = run(
            &["modify", "7", "1", "saturation", "+", "12.5"],
            &session(),
            Actor::player(OWNER),
            Config::all_enabled(),
        );
        assert_eq!(
            answer,
            Answer {
                success: true,
                lines: vec![super::super::reply::modify_success("saturation", "Ada", 42.5)],
                effect: Effect::SetSaturation {
                    colony: 7,
                    citizen: 1,
                    saturation: 42.5
                }
            }
        );
    }

    #[test]
    fn an_unknown_citizen_and_a_missing_record_are_both_named() {
        let session = session();
        assert_eq!(
            run(
                &["modify", "7", "9", "saturation", "=", "10"],
                &session,
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::UnknownCitizen {
                colony: 7,
                id: 9
            }))
        );
        let no_record = Session::new(Fleet::new(vec![colony()]), "minecraft:overworld")
            .with_sheet(7, Sheet::new(1, [0, 64, 0]))
            .with_creative(OWNER);
        assert_eq!(
            run(
                &["modify", "7", "1", "saturation", "=", "10"],
                &no_record,
                Actor::player(OWNER),
                Config::all_enabled()
            ),
            Answer::refused(&Refusal::Ported(citizen_admin::Refusal::NoFacts {
                colony: 7,
                id: 1
            }))
        );
    }
}
