//! The real access: which colony a `/colony` command reads, and the name of
//! every way that can fail.
//!
//! **What this replaces, and why it exists.** `crate::wiring` reads the colony
//! a command stands in and hands it to `commands::run` (`src/wiring.rs:349-379`);
//! when the world names none it answers an **empty fleet**, and the command then
//! says "There is no colony here" — which is correct, and indistinguishable
//! from three other situations: a record deleted to id `0`, a hut whose link
//! points at a record that no longer holds that colony, and a source standing in
//! no block entity at all. A player cannot tell them apart, and neither can a
//! log. This module reads the same two keys and answers **the rule that fired**,
//! with a stable name, plus the four numbers every colony view starts from.
//!
//! **Three rules, none of them re-implemented.**
//!
//! | Question | Answer | The rule's owner |
//! | --- | --- | --- |
//! | where does the record live? | [`Holder`] | `crate::wiring` (the main building's compound) |
//! | does the store hold it, and who owns it? | [`Access::here`], [`Access::mine`] | `crate::manager::Manager` |
//! | may this player read it? | [`Access::require`] | `crate::commands::rules::authorize` |
//!
//! The refusal set, [`AccessRefusal`], is **thin on purpose**: four variants are
//! facts of this layer (a block entity that stands nowhere, one that holds no
//! record, one whose record was deleted, a hut link that names another colony),
//! and two borrow the name of the rule that decided (`manager::LookupRefusal`,
//! `commands::Refusal`). One rule, one name — a reader never has to guess whether
//! `unknown_colony` came from the store or from the command tree. The four are
//! the situations Java's `getIColony` answers null for, one sentence in Java and
//! four named causes here.
//!
//! **What a caller plugs where.** `wiring::World` is `fleet` plus `anchor`; this
//! layer is the same shape with the refusals spelled out:
//!
//! ```text
//! let mut access = wire_commands::read(host, level, at, actor.player);
//! let answer = commands::run(access.fleet(), actor, config, &asked);
//! if let Ok((colony, holder)) = access.here() { /* holder.level/at: write back */ }
//! let facts = access.facts(&tree)?;          // level, citizens, buildings, research
//! ```
//!
//! `read` **never refuses**, for the same reason `wiring::World::read` does not:
//! `/colony list` runs where no colony stands (`CommandListColonies.java:22` is
//! a plain `IMCCommand`), so a refusal at read time would refuse the one
//! subcommand that needs no record. The refusal is [`Access::here`]'s, asked
//! when a command does need one.
//!
//! **What it does not do**, each with its cost in `MANQUANT.md`: no index (the
//! port still knows one colony per position, so `list` shows one line), no name
//! lookup (`Fleet::with_name` stays `wiring`'s, the host answers it), and no
//! write ([`crate::wiring::write_colony`] is the one writer, and [`Holder`] is
//! exactly what it takes).

pub mod access;
pub mod facts;

pub use access::{read, Access, AccessRefusal, Holder};
pub use facts::{citizen_lines, Facts, Known, Running};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colony::{Building, Citizen, Rank};
    use crate::commands::{self, Actor, Config, Refusal};
    use crate::harness::FakeHost;
    use crate::manager::LookupRefusal;
    use mod_api::{Compound, Tag};

    const OWNER: u128 = 7;
    const MAIN: [i32; 3] = [10, 64, 10];
    const ID: i32 = 7;

    /// `Bridgewater`, id 7, one citizen and one hut.
    fn colony() -> crate::colony::Colony {
        let mut colony =
            crate::colony::Colony::new(ID, "Bridgewater", "minecraft:overworld", MAIN, OWNER);
        colony.citizens.push(Citizen::new(1, "Ada"));
        colony
            .buildings
            .push(Building::new(crate::hut::BLOCK_ID, MAIN, 1));
        colony
    }

    /// A world whose main building holds the record.
    fn world() -> FakeHost {
        let mut host = FakeHost::new();
        host.level.put_block(MAIN, crate::hut::BLOCK_ID, None);
        host.level.put_data(
            MAIN,
            Compound::from([(
                crate::wiring::KEY_RECORD.into(),
                Tag::Compound(colony().to_compound()),
            )]),
        );
        host
    }

    fn text(lines: &[mod_api::Text]) -> Vec<String> {
        lines.iter().map(commands::reply::plain).collect()
    }

    /// Every refusal says which rule fired, namespaced, and the two borrowed
    /// ones answer with the same name their owner gives them: one rule, one
    /// name, wherever it is read from.
    #[test]
    fn every_refusal_has_a_namespaced_name_and_the_borrowed_ones_delegate() {
        assert_eq!(
            AccessRefusal::NoColonyHere { at: MAIN }.name(),
            "wire_commands.refusal.no_colony_here"
        );
        assert_eq!(
            AccessRefusal::StaleLink { id: ID, at: MAIN }.name(),
            "wire_commands.refusal.stale_link"
        );
        assert_eq!(
            AccessRefusal::NoColonyOwned { player: OWNER }.name(),
            "wire_commands.refusal.no_colony_owned"
        );
        assert_eq!(
            AccessRefusal::Lookup(LookupRefusal::UnknownColony { id: ID }).name(),
            LookupRefusal::UnknownColony { id: ID }.name(),
            "the store's own name, not a second spelling of it"
        );
        assert_eq!(
            AccessRefusal::Lookup(LookupRefusal::UnknownColony { id: ID }).name(),
            "manager.refusal.unknown_colony"
        );
        assert_eq!(
            AccessRefusal::Denied(Refusal::NotManager { rank: Rank::Friend }).name(),
            Refusal::NotManager { rank: Rank::Friend }.name(),
            "and the command tree's"
        );
        assert_eq!(
            AccessRefusal::Denied(Refusal::NotManager { rank: Rank::Friend }).name(),
            "colony.command.not_manager"
        );
        assert_eq!(
            AccessRefusal::NoColonyHere { at: MAIN }.to_string(),
            "wire_commands.refusal.no_colony_here",
            "a log line and a Display agree"
        );
    }

    /// The whole point of the module: the words reach `commands::run` with the
    /// record the source stands in, and the answer is the real colony's.
    #[test]
    fn a_colony_command_answers_from_the_record_under_the_source() {
        let host = world();
        let level = host.level.level();
        let mut access = read(&host, level, MAIN, Some(OWNER));
        let answer = commands::run(
            access.fleet(),
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["info", "@here"],
        );
        assert!(answer.success);
        let lines = text(&answer.lines);
        assert_eq!(lines[0], "ID: 7 Name: Bridgewater");
        assert_eq!(lines[2], "Citizens: 1/1");
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Ok(ID),
            "the same read serves the write-back"
        );
    }

    /// Where no colony stands, the access names the reason and the command says
    /// what Java says: `ERROR_UNKNOWN_COLONY`, whose component takes no argument
    /// (`ColonyIdArgument.java:32-33`, thrown `:142`; the text is
    /// `manual_en_us.json:393`, "There is no colony here").
    #[test]
    fn a_command_where_no_colony_stands_is_refused_and_the_access_names_why() {
        let host = FakeHost::new();
        let level = host.level.level();
        let mut access = read(&host, level, [1, 2, 3], Some(OWNER));
        assert_eq!(access.fleet().len(), 0);
        let answer = commands::run(
            access.fleet(),
            Actor::operator(OWNER),
            Config::all_enabled(),
            &["info", "@here"],
        );
        assert!(!answer.success);
        assert_eq!(text(&answer.lines), ["There is no colony here"]);
        assert_eq!(
            access.here().map(|(colony, _)| colony.id),
            Err(AccessRefusal::NoColonyHere { at: [1, 2, 3] }),
            "the access says the rule; `commands` says the sentence"
        );
    }
}
