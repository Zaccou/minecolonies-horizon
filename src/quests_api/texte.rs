//! The three places a dialogue text can hold, and the order they are filled in.
//!
//! Java reference: `QuestDialogueInteraction.processText` (`:193-212`) — the only
//! place in the mod that rewrites a dialogue line before showing it. It is an
//! instance method of the *screen's* interaction, which is why nothing in
//! `src/quests` has it: the model keeps the translation key, and this is the one
//! rule that turns a stored text into a line about a specific colony.
//!
//! | Place | Filled with | Java |
//! | --- | --- | --- |
//! | `$0` | the **quest giver**'s name | `:199` |
//! | `$1` … `$n` | the `n`-th **participant**'s name, in list order | `:200-205` |
//! | `$d` | the open objective's `getMissingQuantity()` | `:207-210` |
//!
//! **Six rules, all of them Java's, three of them surprises.**
//!
//! 1. **No `$`, no lookup.** The whole block is behind `localText.contains("$")`
//!    (`:197`), so a text without a place is returned untouched even if every
//!    citizen of the colony is gone.
//! 2. **The names are resolved whether or not the place appears.** `$0` is
//!    replaced with `getCitizen(giverId).getName()` the moment the text has a
//!    `$` (`:199`), and the loop resolves **every** participant (`:201-205`). A
//!    citizen the colony lost therefore throws on a text that only mentions `$d`.
//!    [`Refus::NoName`] names which place pointed at nobody.
//! 3. **`$d` is left alone when there is no counter.** The outer condition
//!    includes `getCurrentObjectiveInstance() != null` (`:207`), so a dialogue,
//!    delivery or research objective keeps a literal `$d` in the line — the
//!    placeholder is *not* turned into `0` or `null`.
//! 4. **`String.replace` replaces every occurrence**, and the loop counts up, so
//!    with ten participants `$10` is mangled: the `$1` pass has already rewritten
//!    its first two characters into `<name>0`. Ten is the smallest count that
//!    shows it, and a test measures it — the port keeps the order rather than
//!    sorting the places longest-first.
//! 5. **`$d` is a number, not a phrase**: `String.valueOf(int)`, so a negative
//!    missing quantity would render with its sign. The three objectives that
//!    answer `0` always (a building objective, `BuildBuildingObjectiveTemplate.java:325-329`)
//!    therefore say `$d` → `0` even when they are not fulfilled.
//! 6. **A quest that is not held does no substitution at all** (`:197`,
//!    `:207` both test `colonyQuest != null`); [`process`] takes `None` for that
//!    state and returns the text verbatim.

use super::refus::Refus;

/// The citizen names and the counter a line is filled with, gathered by the
/// caller from the colony and the quest.
///
/// `None` in a name slot is Java's `getCitizen(id) == null`; `missing` is
/// `getCurrentObjectiveInstance()`, which is `None` when the objective has no
/// counter ([`super::objectif::Expose::state`] answers
/// [`super::objectif::Etat::NoCounter`] in that case).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noms<'a> {
    /// `getCitizen(quest.getQuestGiverId()).getName()`.
    pub giver: Option<&'a str>,
    /// Every name, in `getParticipants()` order. Index `i` is place `$` `i + 1`.
    pub participants: &'a [Option<&'a str>],
    /// `getCurrentObjectiveInstance().getMissingQuantity()`.
    pub missing: Option<i32>,
}

/// `processText(text)` (`:193-212`).
///
/// `noms` is `None` when the colony's quest book does not hold the quest any more
/// — Java's `colonyQuest == null` — and the text then comes back unchanged.
pub fn process(text: &str, noms: Option<&Noms<'_>>) -> Result<String, Refus> {
    let Some(noms) = noms else {
        return Ok(text.to_owned());
    };
    // Rule 1: the whole block is behind this test.
    if !text.contains('$') {
        return Ok(text.to_owned());
    }

    // Rule 2: resolved before knowing whether `$0` is used at all.
    let giver = noms.giver.ok_or_else(|| Refus::NoName {
        placeholder: "$0".into(),
    })?;
    let mut out = text.replace("$0", giver);

    for (index, name) in noms.participants.iter().enumerate() {
        let placeholder = format!("${}", index + 1);
        let name = name.ok_or_else(|| Refus::NoName {
            placeholder: placeholder.clone(),
        })?;
        // Rule 4: `replace` is exhaustive, and the places are done in order.
        out = out.replace(&placeholder, name);
    }

    // Rule 3: no counter, no substitution.
    if out.contains("$d") {
        if let Some(missing) = noms.missing {
            out = out.replace("$d", &missing.to_string());
        }
    }
    Ok(out)
}
