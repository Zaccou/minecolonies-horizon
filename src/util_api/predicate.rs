//! `OptionalPredicate`: yes, no, or "I cannot tell", and what the operators do with
//! the third answer.
//!
//! Java reference: `api/util/OptionalPredicate.java` (175 lines). A functional
//! interface whose one method answers `Optional<Boolean>` instead of `boolean`, plus
//! eight default and static methods that combine two of them. It exists because a
//! placement handler has three answers about a block — "allowed", "refused" and "not
//! my business, ask the next handler" — and a `boolean` collapses the last two.
//!
//! # Why the third value is not an error
//!
//! `None` here is **not** "the predicate failed": it is "this predicate has no
//! opinion". The difference decides whether a chain stops. `and` and `or` are
//! written so that an absent operand *yields to the present one* (`:137-148`,
//! `:162-173`) — `Some(true) and None` is `true`, not `None` — which is what lets
//! ten placement handlers be asked in order and the first opinionated one win.
//!
//! | `and` | `Some(true)` | `Some(false)` | `None` |
//! | --- | --- | --- | --- |
//! | `Some(true)` | `true` | `false` | **`true`** |
//! | `Some(false)` | `false` | `false` | **`false`** |
//! | `None` | `true` | `false` | `None` |
//!
//! | `or` | `Some(true)` | `Some(false)` | `None` |
//! | --- | --- | --- | --- |
//! | `Some(true)` | `true` | `true` | **`true`** |
//! | `Some(false)` | `true` | `false` | **`false`** |
//! | `None` | `true` | `false` | `None` |
//!
//! The bold cells are the whole design: an absent opinion never erases a present
//! one. The `None`/`None` cell is the only one that stays absent, and it is the only
//! one where the chain has nothing to say.
//!
//! # The right operand is a closure, and that is the short circuit
//!
//! Java evaluates `other.test(t)` only when the left side did not already decide
//! (`:141-146`, `:165-170`). With `Option<bool>` and no laziness, `and(false,
//! expensive())` would still run `expensive`; so the right side is a closure, called
//! at most once, and the tests prove it by counting.
//!
//! # In Rust, the predicate is a closure
//!
//! Java's `OptionalPredicate<T>` is a type; here it is `impl Fn(&T) -> Option<bool>`,
//! because the only thing the interface offers is the eight combinators below and a
//! closure already has a type. [`pass_if`] and [`fail_if`] are the two adapters from
//! a plain predicate, and they are the ones a caller uses most:
//!
//! ```text
//! pass_if(|state| state.is_water())   // Some(true) when it is, None when it is not
//! fail_if(|state| state.is_water())   // Some(false) when it is, None when it is not
//! ```
//!
//! Neither ever answers `Some(false)` for a non-match / `Some(true)` for a match: a
//! "pass if" that is not satisfied has **no opinion**, not a refusal. Java's docs say
//! it twice (`:47-52`, `:60-65`) because getting it wrong turns every handler after
//! the first into dead code.

/// The logical AND of two answers, with the right side evaluated only if the left
/// one did not already refuse — `OptionalPredicate.and` (`OptionalPredicate.java:137-148`).
///
/// ```java
/// final Optional<Boolean> lhs = test(t);
/// if (lhs.isPresent() && !lhs.get()) { return lhs; }
/// final Optional<Boolean> rhs = other.test(t);
/// return rhs.isPresent() ? rhs : lhs;
/// ```
///
/// The Java body verbatim: `Some(false)` returns before asking, and an absent right
/// side leaves the left one standing.
pub fn and(lhs: Option<bool>, rhs: impl FnOnce() -> Option<bool>) -> Option<bool> {
    if lhs == Some(false) {
        return lhs;
    }
    match rhs() {
        Some(answer) => Some(answer),
        None => lhs,
    }
}

/// The logical OR of two answers — `OptionalPredicate.or` (`OptionalPredicate.java:162-173`).
///
/// The mirror of [`and`]: `Some(true)` decides alone, and an absent right side
/// leaves the left one standing — which is why `Some(false) or None` is `false` and
/// not `None`.
pub fn or(lhs: Option<bool>, rhs: impl FnOnce() -> Option<bool>) -> Option<bool> {
    if lhs == Some(true) {
        return lhs;
    }
    match rhs() {
        Some(answer) => Some(answer),
        None => lhs,
    }
}

/// The opposite answer, and the same absence — `OptionalPredicate.negate`
/// (`:121-124`).
///
/// `Optional.map(b -> !b)`: `None` stays `None`.
pub fn negate(value: Option<bool>) -> Option<bool> {
    value.map(|answer| !answer)
}

/// `Some(true)` when `condition` holds, and **no opinion** otherwise —
/// `OptionalPredicate.passIf` (`:54-57`).
pub fn pass_if(condition: bool) -> Option<bool> {
    if condition {
        Some(true)
    } else {
        None
    }
}

/// `Some(false)` when `condition` holds, and **no opinion** otherwise —
/// `OptionalPredicate.failIf` (`:67-70`).
pub fn fail_if(condition: bool) -> Option<bool> {
    if condition {
        Some(false)
    } else {
        None
    }
}

/// A plain predicate's answer, with the absence replaced by `fallback` —
/// `OptionalPredicate.orElse` (`:80-83`).
pub fn or_default(value: Option<bool>, fallback: bool) -> bool {
    match value {
        Some(answer) => answer,
        None => fallback,
    }
}

/// The first opinion of two, asking the second only when the first has none —
/// `OptionalPredicate.combine` (`:93-96`) and its static form (`:109-112`).
///
/// Generic in the answer, because Java's static `combine` is: it is used to chain
/// `Optional<Boolean>` and `Optional<BlockPos>` with the same rule.
pub fn first_present<X>(lhs: Option<X>, rhs: impl FnOnce() -> Option<X>) -> Option<X> {
    match lhs {
        Some(value) => Some(value),
        None => rhs(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// The `and` table, all nine cells.
    #[test]
    fn and_is_the_three_valued_table() {
        assert_eq!(and(Some(true), || Some(true)), Some(true));
        assert_eq!(and(Some(true), || Some(false)), Some(false));
        assert_eq!(and(Some(true), || None), Some(true));
        assert_eq!(and(Some(false), || Some(true)), Some(false));
        assert_eq!(and(Some(false), || Some(false)), Some(false));
        assert_eq!(and(Some(false), || None), Some(false));
        assert_eq!(and(None, || Some(true)), Some(true));
        assert_eq!(and(None, || Some(false)), Some(false));
        assert_eq!(and(None, || None), None);
    }

    /// The `or` table, all nine cells.
    #[test]
    fn or_is_the_three_valued_table() {
        assert_eq!(or(Some(true), || Some(true)), Some(true));
        assert_eq!(or(Some(true), || Some(false)), Some(true));
        assert_eq!(or(Some(true), || None), Some(true));
        assert_eq!(or(Some(false), || Some(true)), Some(true));
        assert_eq!(or(Some(false), || Some(false)), Some(false));
        assert_eq!(or(Some(false), || None), Some(false));
        assert_eq!(or(None, || Some(true)), Some(true));
        assert_eq!(or(None, || Some(false)), Some(false));
        assert_eq!(or(None, || None), None);
    }

    /// A refusing `and` never asks the right side (`:142-146`).
    #[test]
    fn and_does_not_evaluate_a_refused_right_side() {
        let called = Cell::new(0);
        let rhs = || {
            called.set(called.get() + 1);
            Some(true)
        };
        assert_eq!(and(Some(false), rhs), Some(false));
        assert_eq!(called.get(), 0);
    }

    /// A satisfied `or` never asks the right side either (`:166-170`).
    #[test]
    fn or_does_not_evaluate_a_satisfied_right_side() {
        let called = Cell::new(0);
        let rhs = || {
            called.set(called.get() + 1);
            Some(false)
        };
        assert_eq!(or(Some(true), rhs), Some(true));
        assert_eq!(called.get(), 0);
    }

    /// Everything else does ask, exactly once.
    #[test]
    fn every_other_case_asks_once() {
        let called = Cell::new(0);
        let mut rhs = || {
            called.set(called.get() + 1);
            None
        };
        assert_eq!(and(Some(true), &mut rhs), Some(true));
        assert_eq!(called.get(), 1);
        assert_eq!(and(None, &mut rhs), None);
        assert_eq!(called.get(), 2);
        assert_eq!(or(Some(false), &mut rhs), Some(false));
        assert_eq!(called.get(), 3);
        assert_eq!(or(None, &mut rhs), None);
        assert_eq!(called.get(), 4);
    }

    /// Negation flips a present answer and leaves an absent one absent (`:121-124`).
    #[test]
    fn negate_flips_only_a_present_answer() {
        assert_eq!(negate(Some(true)), Some(false));
        assert_eq!(negate(Some(false)), Some(true));
        assert_eq!(negate(None), None);
        // Twice is identity, including on the absence.
        assert_eq!(negate(negate(None)), None);
        assert_eq!(negate(negate(Some(true))), Some(true));
    }

    /// `pass_if` never refuses: not matching is an absence, not a `false`
    /// (`:47-52`).
    #[test]
    fn pass_if_has_no_opinion_when_it_does_not_pass() {
        assert_eq!(pass_if(true), Some(true));
        assert_eq!(pass_if(false), None);
    }

    /// `fail_if` never passes: matching is a refusal, not a `true` (`:60-65`).
    #[test]
    fn fail_if_never_answers_true() {
        assert_eq!(fail_if(true), Some(false));
        assert_eq!(fail_if(false), None);
    }

    /// The two adapters are the two halves of one predicate, and their combination
    /// is the "yes / no / next" trio a placement handler needs.
    #[test]
    fn the_adapters_split_one_predicate_into_two_answers() {
        let is_water = true;
        assert_eq!(pass_if(is_water), Some(true));
        assert_eq!(fail_if(is_water), Some(false));
        // Chained with `or`, "pass if water, else never mind" is one expression and
        // the first handler's yes wins.
        let answer = or(pass_if(is_water), || fail_if(false));
        assert_eq!(answer, Some(true));
        // …and with nothing to say on either side, the chain stays silent.
        assert_eq!(or(pass_if(false), || fail_if(false)), None);
    }

    /// The default is used only when nothing was answered (`:80-83`).
    #[test]
    fn the_default_replaces_only_the_absence() {
        assert!(or_default(Some(true), false));
        assert!(!or_default(Some(false), true));
        assert!(or_default(None, true));
        assert!(!or_default(None, false));
    }

    /// `first_present` asks the second only when the first is empty (`:109-112`),
    /// and works for any answer type.
    #[test]
    fn first_present_asks_lazily_and_is_generic() {
        assert_eq!(first_present(Some(3), || panic!("must not be asked")), Some(3));
        assert_eq!(first_present(None::<i32>, || Some(4)), Some(4));
        assert_eq!(first_present(None::<i32>, || None), None);
        assert_eq!(first_present(None::<&str>, || Some("second")), Some("second"));

        // The absence of an opinion, chained: the first predicate that has one wins
        // and the later ones are never asked.
        let asked = Cell::new(0);
        let first = and(None, || Some(true));
        let answer = first_present(first, || {
            asked.set(asked.get() + 1);
            Some(true)
        });
        assert_eq!(answer, Some(true));
        assert_eq!(asked.get(), 0);
    }
}
