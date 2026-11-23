//! Whether a chain of requests needs the player before it can be finished.
//!
//! Java reference: `api/colony/requestsystem/request/RequestUtils.java:30-55` —
//! `getRequestForToken` (`:32`), `hasChildren`/`getChildren` (`:38-40`), the
//! recursion (`:42`), and the leaf test (`:50-51`): **`IN_PROGRESS` and held by
//! the player resolver or the retrying one**.
//!
//! **The shape of the answer, and why the parent's own resolver never matters.** A
//! request with children answers only through them (`:38-47`): even an
//! `IN_PROGRESS` request held by the player resolver answers `false` while a child
//! exists that does not need the player. That is the point of the function — it
//! asks "will the colony stop here", and a parent is not where the colony stops
//! while something below it is still unresolved.
//!
//! **A missing token is not "probably fine", it is `false`** (`:33-36`). Java
//! answers `false` for a token the manager does not know, and so does this: a
//! chain whose parent was cleaned up is not waiting on anybody.
//!
//! **The two resolvers that mean "the player".** `IPlayerRequestResolver` is the
//! resolver that puts a request in front of a human, and
//! `IRetryingRequestResolver` is the one that retries a request the colony cannot
//! satisfy (`RequestUtils.java:5-6`, `:51`). Any other resolver — the warehouse,
//! a builder, the crafting resolver — does not involve the player, and neither does
//! `null`, which is what an unassigned request answers.
//!
//! **One decision: a cycle terminates instead of overflowing.** Java's `addChild`
//! is a bare `children.add` (`AbstractRequest.java:245-248`) with no cycle check,
//! so a save that names a loop makes this recursive walk grow the stack until
//! `StackOverflowError`. The port walks an explicit stack and visits each token
//! once. For the question being asked, a second visit cannot add information — the
//! answer is "does *any* leaf qualify" — so the port answers the same thing a
//! cycle-free chain would and stops. The report says this is a divergence, not a
//! port.
//!
//! **A trait instead of the manager.** Java reads `IRequestManager`; the two facts
//! this function needs are "the request behind a token" and "the resolver behind a
//! token", so [`Tree`] asks exactly those. It also means a test can state a cycle
//! in three lines, which no manager can.

use std::collections::HashSet;

use crate::colony_requests::Token;
use crate::requests::State;

/// One request as this walk sees it: its state, and its children.
///
/// Only these two facts are read (`RequestUtils.java:32-40`); the port's
/// `requests::Request` carries a state but no child list (`requests/request.rs:20-27`
/// says why), so the caller supplies both.
#[derive(Clone, Debug, PartialEq, Eq)]
// exhaustive: this port's own value, not a `mod_api` type
pub struct Node {
    /// `request.getState()`.
    pub state: State,
    /// `request.getChildren()`, in the order the request holds them.
    pub children: Vec<Token>,
}

impl Node {
    /// A request with no children: the only shape that can answer `true`.
    pub fn leaf(state: State) -> Node {
        Node { state, children: Vec::new() }
    }

    /// A request that waits on these children.
    pub fn waiting_for(state: State, children: Vec<Token>) -> Node {
        Node { state, children }
    }
}

/// What serves a request, reduced to the one distinction `:51` makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// exhaustive: Java's `instanceof` pair, plus everything else
pub enum ResolverKind {
    /// `IPlayerRequestResolver` — a human has to fetch or decide.
    Player,
    /// `IRetryingRequestResolver` — the colony keeps retrying, which is also a
    /// player's problem to clear.
    Retrying,
    /// Any other resolver, **and `null`**: an unassigned request holds no
    /// resolver, and Java's two `instanceof` tests are both false for it.
    Other,
}

/// The two reads `requestChainNeedsPlayer` makes of the manager.
pub trait Tree {
    /// `manager.getRequestForToken(token)` (`:32`), or `None` for a token the
    /// caller does not know.
    fn request(&self, token: Token) -> Option<Node>;
    /// `manager.getResolverForRequest(token)` (`:50`), classified.
    fn resolver(&self, token: Token) -> ResolverKind;
}

/// Does this chain need the player? — `RequestUtils.requestChainNeedsPlayer`
/// (`:30-55`).
///
/// `true` as soon as **one leaf** is `IN_PROGRESS` and resolved by the player or
/// the retrying resolver. A parent's own state and resolver are consulted only
/// when it has no children, exactly as in Java.
pub fn chain_needs_player(tree: &dyn Tree, token: Token) -> bool {
    let mut stack = vec![token];
    let mut seen: HashSet<Token> = HashSet::new();

    while let Some(current) = stack.pop() {
        // A loop in a corrupt save stops here instead of growing the stack; a
        // token already examined cannot make the answer change.
        if !seen.insert(current) {
            continue;
        }

        let Some(node) = tree.request(current) else {
            // `:33-36` — an unknown token answers "no" for its whole subtree.
            continue;
        };

        if node.children.is_empty() {
            // `:50-51` — the leaf test: the state *and* the resolver.
            if node.state == State::InProgress
                && matches!(tree.resolver(current), ResolverKind::Player | ResolverKind::Retrying)
            {
                return true;
            }
        } else {
            // `:38-47` — a parent answers only through its children.
            stack.extend(node.children);
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A manager stand-in: a node table and a resolver table.
    #[derive(Default)]
    struct Table {
        nodes: HashMap<Token, Node>,
        resolvers: HashMap<Token, ResolverKind>,
    }

    impl Table {
        fn with(mut self, token: u128, node: Node, kind: ResolverKind) -> Table {
            self.nodes.insert(Token::new(token), node);
            self.resolvers.insert(Token::new(token), kind);
            self
        }

        fn leaf(self, token: u128, state: State, kind: ResolverKind) -> Table {
            self.with(token, Node::leaf(state), kind)
        }

        fn parent(mut self, token: u128, state: State, children: &[u128]) -> Table {
            self.nodes
                .insert(Token::new(token), Node::waiting_for(state, children.iter().map(|id| Token::new(*id)).collect()));
            self
        }
    }

    impl Tree for Table {
        fn request(&self, token: Token) -> Option<Node> {
            self.nodes.get(&token).cloned()
        }

        fn resolver(&self, token: Token) -> ResolverKind {
            self.resolvers.get(&token).copied().unwrap_or(ResolverKind::Other)
        }
    }

    #[test]
    fn an_unknown_token_needs_nobody() {
        let table = Table::default();
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn an_unknown_token_needs_nobody_even_when_a_resolver_exists_for_it() {
        // `:32-36` returns before `:50` is reached.
        let mut table = Table::default();
        table.resolvers.insert(Token::new(1), ResolverKind::Player);
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_leaf_in_progress_held_by_the_player_needs_the_player() {
        let table = Table::default().leaf(1, State::InProgress, ResolverKind::Player);
        assert!(chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_leaf_in_progress_held_by_the_retrying_resolver_needs_the_player_too() {
        let table = Table::default().leaf(1, State::InProgress, ResolverKind::Retrying);
        assert!(chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_leaf_in_progress_held_by_anyone_else_needs_nobody() {
        let table = Table::default().leaf(1, State::InProgress, ResolverKind::Other);
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_leaf_the_player_holds_but_has_not_started_needs_nobody() {
        for state in [State::Created, State::Assigned, State::Delivered, State::Cancelled] {
            let table = Table::default().leaf(1, state, ResolverKind::Player);
            assert!(!chain_needs_player(&table, Token::new(1)), "{state:?}");
        }
    }

    #[test]
    fn a_parent_answers_through_a_child_that_needs_the_player() {
        let table = Table::default()
            .parent(1, State::Assigned, &[2, 3])
            .leaf(2, State::InProgress, ResolverKind::Other)
            .leaf(3, State::InProgress, ResolverKind::Player);
        assert!(chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_parent_that_the_player_holds_needs_nobody_while_its_children_do_not() {
        // `:38-47` is an `else`: the parent's own resolver is never consulted.
        let table = Table::default()
            .with(1, Node::waiting_for(State::InProgress, vec![Token::new(2)]), ResolverKind::Player)
            .leaf(2, State::Assigned, ResolverKind::Other);
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn the_answer_comes_from_three_levels_down() {
        let table = Table::default()
            .parent(1, State::Assigned, &[2])
            .parent(2, State::Assigned, &[3])
            .leaf(3, State::InProgress, ResolverKind::Retrying);
        assert!(chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_child_the_manager_does_not_know_is_skipped_and_the_others_still_count() {
        let table = Table::default()
            .parent(1, State::Assigned, &[2, 99])
            .leaf(2, State::InProgress, ResolverKind::Player);
        assert!(chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_cycle_terminates_without_needing_the_player() {
        // `addChild` has no cycle check (`AbstractRequest.java:245-248`), so Java
        // recurses until the stack gives out. The port answers and stops.
        let table = Table::default()
            .parent(1, State::InProgress, &[2])
            .parent(2, State::InProgress, &[1]);
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_self_cycle_terminates_too() {
        let table = Table::default().parent(1, State::InProgress, &[1]);
        assert!(!chain_needs_player(&table, Token::new(1)));
    }

    #[test]
    fn a_leaf_reached_twice_through_a_cycle_still_answers_yes() {
        let table = Table::default()
            .parent(1, State::Assigned, &[2])
            .with(
                2,
                Node::waiting_for(State::InProgress, vec![Token::new(2), Token::new(3)]),
                ResolverKind::Other,
            )
            .leaf(3, State::InProgress, ResolverKind::Player);
        assert!(chain_needs_player(&table, Token::new(1)));
    }
}
