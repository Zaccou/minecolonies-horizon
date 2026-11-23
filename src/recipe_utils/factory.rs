//! The contract that turns a requestable payload into a request: what it
//! validates, what it refuses, and what it hands back.
//!
//! Java reference: `api/colony/requestsystem/request/IRequestFactory.java` (92
//! lines) — `NUMBER_OF_PROPERTIES` (`:19`), the inherited
//! `getNewInstance(controller, t, context...)` that does the checking
//! (`:32-67`), the two-argument overload it delegates to (`:77-80`), and the
//! four-argument one every concrete factory implements (`:91`).
//! `core/colony/requestsystem/requests/StandardRequestFactories.java:53-120` is
//! one concrete factory, `RequestHandler.java:46-58` the fresh-request caller.
//!
//! **The rule is a safety check on an untyped argument list, and that is the whole
//! interface.** `IFactory.getNewInstance` takes `Object... context`, and a request
//! factory needs a *token*, a *requester* and optionally a *state* in that order.
//! Java validates the array and then dispatches to the overload that takes typed
//! arguments (`:49-66`). Three of the four checks produce an
//! `IllegalArgumentException`, and the port turns each into a
//! [`Refusal`](super::Refusal) carrying **Java's own sentence**.
//!
//! **Why the port models the array at all, instead of two typed arguments.** Typed
//! arguments would make the check unrepresentable, and with it four behaviours a
//! caller can observe: a call with four entries is refused rather than silently
//! ignoring the fourth; a call whose first entry is a state is refused even when
//! the second and third are right; the arity check runs **before** any type check;
//! and an exact-two call carries `CREATED`, not "the state you forgot". Those are
//! the four tests below, and they need the array.
//!
//! **Two callers, two arities, both in the tree.** A fresh request goes through
//! `RequestHandler.createRequest` → `getNewInstance(type, request, token,
//! requester)` (`RequestHandler.java:52-56`, two context entries, hence
//! `CREATED`), while a request read back from a save goes through the factories'
//! `deserialize`, which passes the saved state as a **third** entry
//! (`StandardRequestFactories.java:117-120`). Dropping the state on the way back
//! would resurrect every `IN_PROGRESS` request as `CREATED`.
//!
//! **What the port cannot honour is the state's own domain.** `RequestState` has
//! thirteen values (`RequestState.java:13-78`); [`State`] has the five this port
//! models, and `requests/mod.rs:33-41` explains why. A save that holds
//! `REPORTING` or `FINALIZING` therefore has no `State` to be handed in as, and
//! this module does not invent one — `MANQUANT.md` §3 names the gap.

use crate::colony_requests::Token;
use crate::requests::{Requester, State};

use super::Refusal;

/// How many context entries the short form takes: `NUMBER_OF_PROPERTIES = 2`
/// (`IRequestFactory.java:19`). The long form is this plus the state.
pub const NUMBER_OF_PROPERTIES: usize = 2;

/// One live entry of Java's `Object... context`.
///
/// [`Argument::Other`] is the case Java's `instanceof` fails on: it names what the
/// entry was, so the refusal can say more than "wrong type". Nothing in Java
/// inspects the class name either — the sentence is a constant (`:41`, `:46`,
/// `:59`) — and the port keeps the constant *and* the name, which is what a log
/// line needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three types Java accepts, plus "anything else"
pub enum Argument<'a> {
    /// `context[0] instanceof IToken` (`:39`).
    Token(Token),
    /// `context[1] instanceof IRequester` (`:44`).
    Requester(&'a Requester),
    /// `context[2] instanceof RequestState` (`:57`).
    State(State),
    /// An entry of any other type, named by the caller.
    Other(&'static str),
}

/// The three typed values a context array carries, in Java's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: the three entries Java reads out of the array
pub struct Slots<'a> {
    /// `context[0]`, the request's identity.
    pub token: Token,
    /// `context[1]`, who asks.
    pub requester: &'a Requester,
    /// `context[2]`, or `CREATED` when there was no third entry (`:49-55`).
    pub state: State,
}

/// What an entry is, for a refusal.
fn kind(argument: &Argument<'_>) -> &'static str {
    match argument {
        Argument::Token(_) => "token",
        Argument::Requester(_) => "requester",
        Argument::State(_) => "state",
        Argument::Other(name) => name,
    }
}

/// Validate and unpack a request factory's context — `IRequestFactory`'s default
/// `getNewInstance` (`:32-67`), in Java's own order.
///
/// The order is the rule: **arity first** (`:34-37`), so a one-entry or four-entry
/// array is refused before anything is looked at; then `[0]` (`:39-42`), then
/// `[1]` (`:44-47`), then the two-entry short path (`:49-55`), and only then `[2]`
/// (`:57-60`). A three-entry array whose first entry is wrong therefore reports
/// the token, never the state.
pub fn slots<'a>(context: &'a [Argument<'a>]) -> Result<Slots<'a>, Refusal> {
    if context.len() != NUMBER_OF_PROPERTIES && context.len() != NUMBER_OF_PROPERTIES + 1 {
        return Err(Refusal::UnsupportedArity { got: context.len() });
    }

    let token = match context[0] {
        Argument::Token(token) => token,
        other => return Err(Refusal::NotAToken { found: kind(&other) }),
    };

    let requester = match context[1] {
        Argument::Requester(requester) => requester,
        other => return Err(Refusal::NotARequester { found: kind(&other) }),
    };

    if context.len() == NUMBER_OF_PROPERTIES {
        return Ok(Slots { token, requester, state: State::Created });
    }

    let state = match context[2] {
        Argument::State(state) => state,
        other => return Err(Refusal::NotAState { found: kind(&other) }),
    };

    Ok(Slots { token, requester, state })
}

/// A factory that builds a request from its payload — Java's
/// `IRequestFactory<T, R>` (`:16`).
///
/// The three methods are Java's three overloads: [`Self::new_instance`] is the
/// abstract four-argument one (`:91`), [`Self::fresh`] the two-argument default
/// that supplies `CREATED` (`:77-80`), and [`Self::build`] the context-checking
/// door (`:32-67`). An implementation only writes the first; the other two are
/// derived, exactly as in Java.
pub trait RequestFactory {
    /// `T extends IRequestable` — the payload a requestable carries.
    type Input;
    /// `R extends IRequest<T>` — what comes out. Java's bound is on the request
    /// interface; the port leaves it to the implementation, because the request
    /// types themselves live in `crate::requests`.
    type Request;

    /// `getNewInstance(input, location, token, initialState)` (`:91`).
    fn new_instance(
        &self,
        input: &Self::Input,
        requester: &Requester,
        token: Token,
        state: State,
    ) -> Result<Self::Request, Refusal>;

    /// `getNewInstance(input, location, token)` (`:77-80`): the same with
    /// `RequestState.CREATED`.
    fn fresh(
        &self,
        input: &Self::Input,
        requester: &Requester,
        token: Token,
    ) -> Result<Self::Request, Refusal> {
        self.new_instance(input, requester, token, State::Created)
    }

    /// `getNewInstance(controller, t, context...)` (`:32-67`): validate the array,
    /// then delegate. A refused array never reaches [`Self::new_instance`].
    fn build(
        &self,
        input: &Self::Input,
        context: &[Argument<'_>],
    ) -> Result<Self::Request, Refusal> {
        let slots = slots(context)?;
        self.new_instance(input, slots.requester, slots.token, slots.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn requester() -> Requester {
        Requester::new("baker", [10, 64, -20])
    }

    /// A factory that records what it was handed, so a test can prove the context
    /// arrived intact — and that a refused context never arrived at all.
    struct Recorder {
        seen: Cell<Option<(u32, Token, State, [i32; 3])>>,
    }

    impl Recorder {
        fn new() -> Recorder {
            Recorder { seen: Cell::new(None) }
        }
    }

    impl RequestFactory for Recorder {
        type Input = u32;
        type Request = (u32, Token, State, [i32; 3]);

        fn new_instance(
            &self,
            input: &u32,
            requester: &Requester,
            token: Token,
            state: State,
        ) -> Result<Self::Request, Refusal> {
            self.seen.set(Some((*input, token, state, requester.at)));
            Ok((*input, token, state, requester.at))
        }
    }

    #[test]
    fn an_arity_that_is_neither_two_nor_three_is_refused_before_anything_is_read() {
        for got in [0usize, 1, 4, 5] {
            let context: Vec<Argument<'_>> = (0..got).map(|_| Argument::Other("string")).collect();
            assert_eq!(
                slots(&context),
                Err(Refusal::UnsupportedArity { got }),
                "{got} entries"
            );
        }
    }

    #[test]
    fn a_context_of_one_string_says_too_many_parameters_exactly_like_java() {
        // `:36` — the sentence does not change when the array is too *short*.
        let context = [Argument::Other("string")];
        let refused = slots(&context).expect_err("one entry is not two or three");
        assert_eq!(refused.java_message(), Some("Unsupported context - Too many parameters."));
    }

    #[test]
    fn a_first_entry_that_is_not_a_token_is_refused_by_its_name() {
        let owner = requester();
        let context = [Argument::State(State::Assigned), Argument::Requester(&owner)];
        assert_eq!(slots(&context), Err(Refusal::NotAToken { found: "state" }));
    }

    #[test]
    fn a_second_entry_that_is_not_a_requester_is_refused_by_its_name() {
        let context = [Argument::Token(Token::new(7)), Argument::Other("location")];
        assert_eq!(slots(&context), Err(Refusal::NotARequester { found: "location" }));
    }

    #[test]
    fn a_third_entry_that_is_not_a_state_is_refused_by_its_name() {
        let owner = requester();
        let context = [
            Argument::Token(Token::new(7)),
            Argument::Requester(&owner),
            Argument::Other("byte"),
        ];
        assert_eq!(slots(&context), Err(Refusal::NotAState { found: "byte" }));
    }

    #[test]
    fn the_token_is_reported_before_the_state_in_a_three_entry_context() {
        // `:39` runs before `:57`, so a doubly-wrong array names the first fault.
        let owner = requester();
        let context = [
            Argument::Other("uuid"),
            Argument::Requester(&owner),
            Argument::Other("byte"),
        ];
        assert_eq!(slots(&context), Err(Refusal::NotAToken { found: "uuid" }));
    }

    #[test]
    fn two_entries_mean_the_request_starts_created() {
        let owner = requester();
        let context = [Argument::Token(Token::new(7)), Argument::Requester(&owner)];
        assert_eq!(
            slots(&context),
            Ok(Slots { token: Token::new(7), requester: &owner, state: State::Created })
        );
    }

    #[test]
    fn three_entries_carry_the_saved_state_and_not_created() {
        let owner = requester();
        let context = [
            Argument::Token(Token::new(7)),
            Argument::Requester(&owner),
            Argument::State(State::InProgress),
        ];
        assert_eq!(
            slots(&context),
            Ok(Slots { token: Token::new(7), requester: &owner, state: State::InProgress })
        );
    }

    #[test]
    fn a_fresh_request_reaches_the_factory_with_created() {
        let recorder = Recorder::new();
        let built = recorder.fresh(&3, &requester(), Token::new(9)).expect("no refusal");
        assert_eq!(built, (3, Token::new(9), State::Created, [10, 64, -20]));
    }

    #[test]
    fn a_checked_context_reaches_the_factory_with_its_own_state() {
        let recorder = Recorder::new();
        let owner = requester();
        let context = [
            Argument::Token(Token::new(9)),
            Argument::Requester(&owner),
            Argument::State(State::Delivered),
        ];
        let built = recorder.build(&3, &context).expect("no refusal");
        assert_eq!(built.1, Token::new(9));
        assert_eq!(built.2, State::Delivered);
    }

    #[test]
    fn a_refused_context_never_reaches_the_factory() {
        let recorder = Recorder::new();
        let context = [Argument::Token(Token::new(9))];
        assert!(recorder.build(&3, &context).is_err());
        assert_eq!(recorder.seen.get(), None, "the factory must not have run");
    }

    #[test]
    fn the_number_of_properties_is_javas_two() {
        assert_eq!(NUMBER_OF_PROPERTIES, 2);
        // The long form is that plus the state, which is why `slots` accepts three.
        let owner = requester();
        let three = [
            Argument::Token(Token::new(1)),
            Argument::Requester(&owner),
            Argument::State(State::Cancelled),
        ];
        assert!(slots(&three).is_ok());
    }
}
