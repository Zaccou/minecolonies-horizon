//! What each response type expects as data, key by key.
//!
//! Java reference: `api/colony/interactionhandling/AbstractInteractionResponseHandler.java:102-136`
//! (the five keys every handler writes and reads back), `core/colony/interactionhandling/ServerCitizenInteraction.java:38-41`,
//! `:180-209` (the four a server handler adds), `PosBasedInteraction.java:28`, `:114-126`
//! (`pos`), `RequestBasedInteraction.java:33`, `:118-130` (`token`),
//! `QuestDialogueInteraction.java:227-245` (`questid`, `questindex`, `finishedquests`)
//! and `api/util/constant/NbtTagConstants.java:638-668`, `:740-745` (the names).
//!
//! **The kind is not in this file.** Which seven kinds exist, which class rebuilds
//! each and which of them is registered under a class it is not are
//! `crate::colony_modules::interaction` (a complete port) and
//! `crate::manager_03::interaction` (the reader `createFrom`). What neither carries
//! is the *payload*: the seven classes read seven different sets of keys, and
//! knowing which is which is the difference between "this saved interaction lost
//! its position" and "this saved interaction is fine, it just points at the
//! origin".
//!
//! **Every key has a default, and only two can throw.** `deserializeNBT` never
//! refuses a missing key: `getString` answers `""`, `getInt` answers `0`,
//! `getBoolean` answers `false` (`AbstractInteractionResponseHandler.java:127-135`).
//! So a table of "required keys" would be a lie; what this file publishes is the
//! default each key falls back to, plus the two places where a default is not
//! survivable:
//!
//! 1. **`questid` on a quest interaction.** `new ResourceLocation("")` throws
//!    (`QuestDialogueInteraction.java:240`) and `CitizenData.java:1504-1507` logs
//!    it as "Did the load Interaction for a quest vanish?" and keeps the citizen
//!    without that option — the `StateLost` refusal of
//!    [`crate::manager_03::interaction`].
//! 2. **A quest that is gone but named.** `GLOBAL_SERVER_QUESTS.get(questId).getObjective(index)`
//!    (`:242`) dereferences a `null` map answer, which is the same catch. That case
//!    needs a quest table, so [`fatal`] names it and leaves it to the caller.
//!
//! **Three keys survive a default and still break the interaction later**, which is
//! why the table gives each default a name instead of `Option`:
//! `priority` missing is `HIDDEN`, a priority nobody ever sees; `token` missing is a
//! `null` token (`StandardFactoryController.java:307-311` answers `null` instead of
//! throwing) that kills the option on the *next tick*, not at load; and `pos`
//! missing is `(0, 0, 0)` — `BlockPosUtil.readFromNBT` reads a missing compound as
//! zeros (`blockui`'s sibling in STRUCTURIZE, `BlockPosUtil.java:58-65`), so `pos` is
//! **never null** after a load and `PosBasedInteraction.isValid`'s `pos != null`
//! test (`:102`) is always true.

use mod_api::{Compound, Tag};

use crate::colony_modules::interaction::TypeKey;
use crate::misc_api::{Refusal, priority_at};
use crate::ui_window_05::interaction::ChatPriority;

/// `NbtTagConstants.TAG_INQUIRY` (`:638`).
pub const KEY_INQUIRY: &str = "inquiry";
/// `NbtTagConstants.TAG_RESPONSE` (`:643`) — one answer, inside an element of
/// `responses`.
pub const KEY_RESPONSE: &str = "response";
/// `NbtTagConstants.TAG_RESPONSES` (`:648`).
pub const KEY_RESPONSES: &str = "responses";
/// `NbtTagConstants.TAG_NEXT_INQUIRY` (`:653`) — where an answer leads, inside the
/// same element.
pub const KEY_NEXT_INQUIRY: &str = "nextinquiry";
/// `NbtTagConstants.TAG_PRIMARY` (`:658`).
pub const KEY_PRIMARY: &str = "primary";
/// `NbtTagConstants.TAG_PRIORITY` (`:663`).
pub const KEY_PRIORITY: &str = "priority";
/// `NbtTagConstants.TAG_HANDLER_TYPE` (`:668`).
pub const KEY_HANDLER_TYPE: &str = "handlertype";

/// `ServerCitizenInteraction.TAG_DELAY` (`:38`).
pub const KEY_DELAY: &str = "delay";
/// `TAG_PARENT` (`:39`) — inside one element of `parents`.
pub const KEY_PARENT: &str = "parent";
/// `TAG_PARENTS` (`:40`).
pub const KEY_PARENTS: &str = "parents";
/// `TAG_VALIDATOR_ID` (`:41`).
pub const KEY_VALIDATOR: &str = "validator";

/// `PosBasedInteraction.POS_TAG` (`:28`).
pub const KEY_POS: &str = "pos";
/// `RequestBasedInteraction.TOKEN_TAG` (`:33`).
pub const KEY_TOKEN: &str = "token";
/// `NbtTagConstants.TAG_QUEST_ID` (`:744`).
pub const KEY_QUEST_ID: &str = "questid";
/// `NbtTagConstants.TAG_QUEST_INDEX` (`:745`).
pub const KEY_QUEST_INDEX: &str = "questindex";
/// `NbtTagConstants.TAG_FINISHED` (`:740`), which the quest dialogue reuses as a
/// **boolean** (`QuestDialogueInteraction.java:232`, `:244`) while the same name
/// holds a list on the citizen (`:116`). Two compounds, one name: no collision, but
/// a reader must not confuse the two.
pub const KEY_FINISHED: &str = "finishedquests";

/// One key a handler writes, where the reader is, and what a save without it
/// means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// The NBT name.
    pub key: &'static str,
    /// `fichier.java:ligne` of the write or the read this key comes from.
    pub source: &'static str,
    /// What `deserializeNBT` answers for a compound without the key — never a
    /// refusal, always a default.
    pub absent: &'static str,
}

/// The five keys of `AbstractInteractionResponseHandler` (`:104-119` writes them,
/// `:127-136` reads them), which all seven kinds carry.
pub const COMMON: &[Field] = &[
    Field {
        key: KEY_INQUIRY,
        source: "AbstractInteractionResponseHandler.java:105,127",
        absent: "an empty string, which `Component.Serializer.fromJson` answers as a `null` component",
    },
    Field {
        key: KEY_RESPONSES,
        source: "AbstractInteractionResponseHandler.java:106-115,128-133",
        absent: "an empty list, so the option offers no answer at all",
    },
    Field {
        key: KEY_PRIMARY,
        source: "AbstractInteractionResponseHandler.java:116,134",
        absent: "`false` — and `hasPendingInteractions` reads exactly this (`CitizenDataView.java:516`)",
    },
    Field {
        key: KEY_PRIORITY,
        source: "AbstractInteractionResponseHandler.java:117,135",
        absent: "`0`, which is `HIDDEN` (`ChatPriority.java:8-12`): the option exists and is never shown",
    },
    Field {
        key: KEY_HANDLER_TYPE,
        source: "AbstractInteractionResponseHandler.java:118, `InteractionResponseHandlerManager.java:24-27`",
        absent: "`standard`, the one default `createFrom` documents",
    },
];

/// The four keys `ServerCitizenInteraction` adds (`:183-193` writes, `:197-209`
/// reads). **All seven kinds carry them**, quest dialogues included: they extend
/// `StandardInteraction`, which extends this class (`QuestDialogueInteraction.java:37`).
pub const SERVER: &[Field] = &[
    Field {
        key: KEY_DELAY,
        source: "ServerCitizenInteraction.java:183,200",
        absent: "`0`, which `isVisible` reads as \"display now\" (`:98-101`)",
    },
    Field {
        key: KEY_PARENTS,
        source: "ServerCitizenInteraction.java:184-191,202",
        absent: "an empty list — and nothing in the mod ever fills it: `addParent` has no caller",
    },
    Field {
        key: KEY_PARENT,
        source: "ServerCitizenInteraction.java:188,205",
        absent: "nothing usable: `:205` reads this key from the **outer** compound, not from the list element, so a saved parent comes back as the empty string (`read_parents`)",
    },
    Field {
        key: KEY_VALIDATOR,
        source: "ServerCitizenInteraction.java:192,207-208",
        absent: "the empty string, which is `null` after `Component.Serializer.fromJson`, so `loadValidator` installs **no** predicate and `isValid` (`:104-107`) answers `false` unless a parent is set",
    },
];

/// `pos` — only `PosBasedInteraction` writes it (`:114-119`) and reads it
/// (`:121-126`).
pub const POS: &[Field] = &[Field {
    key: KEY_POS,
    source: "PosBasedInteraction.java:117,125",
    absent: "`(0, 0, 0)`: `BlockPosUtil.readFromNBT` reads a missing compound as three zeros (`BlockPosUtil.java:58-65`), so the interaction points at the origin of its dimension instead of nowhere",
}];

/// `token` — only `RequestBasedInteraction`.
pub const REQUEST: &[Field] = &[Field {
    key: KEY_TOKEN,
    source: "RequestBasedInteraction.java:121,129",
    absent: "a `null` token: `StandardFactoryController.deserialize` catches every throwable and answers `null` (`StandardFactoryController.java:307-311`), so the option loads and dies on the next tick, inside `validator.test(citizen, null)` (`:114`)",
}];

/// The three keys of a quest dialogue (`QuestDialogueInteraction.java:230-232`,
/// `:240-244`). `QuestDeliveryInteraction` inherits all three and adds none.
pub const QUEST: &[Field] = &[
    Field {
        key: KEY_QUEST_ID,
        source: "QuestDialogueInteraction.java:230,240",
        absent: "a throw: `new ResourceLocation(\"\")` refuses the empty string, and `CitizenData.java:1504-1507` turns it into a log line",
    },
    Field {
        key: KEY_QUEST_INDEX,
        source: "QuestDialogueInteraction.java:231,241",
        absent: "`0` — the first objective of that quest",
    },
    Field {
        key: KEY_FINISHED,
        source: "QuestDialogueInteraction.java:232,244",
        absent: "`false`, so a dialogue that had finished comes back visible (`isVisible`, `:214-218`)",
    },
];

/// Every key a kind writes: the five common, the four server ones, and the kind's
/// own.
pub fn fields(kind: TypeKey) -> Vec<Field> {
    let mut all = Vec::with_capacity(COMMON.len() + SERVER.len() + QUEST.len());
    all.extend_from_slice(COMMON);
    all.extend_from_slice(SERVER);
    match kind {
        TypeKey::Pos => all.extend_from_slice(POS),
        TypeKey::Request => all.extend_from_slice(REQUEST),
        TypeKey::Quest | TypeKey::QuestAction => all.extend_from_slice(QUEST),
        TypeKey::Standard | TypeKey::SimpleNotification | TypeKey::Recruitment => {}
    }
    all
}

/// The key whose absence makes the *restore* throw, if any (`CitizenData.java:1498-1508`).
///
/// Only the quest kinds have one, and only `questid`: the other fatal case —
/// a `questid` that names a quest the global table no longer holds — is not a
/// missing key at all and needs the quest table, which this module does not own.
pub fn fatal(kind: TypeKey, compound: &Compound) -> Option<&'static str> {
    match kind {
        TypeKey::Quest | TypeKey::QuestAction => match compound.get(&KEY_QUEST_ID.into()) {
            Some(Tag::String(value)) if !value.to_string_lossy().is_empty() => None,
            _ => Some(KEY_QUEST_ID),
        },
        _ => None,
    }
}

/// The position a `pos` interaction was saved at — `BlockPosUtil.readFromNBT`
/// (`:58-65`), zeros for a missing coordinate and for a missing compound.
pub fn read_pos(compound: &Compound) -> [i32; 3] {
    let coords = match compound.get(&KEY_POS.into()) {
        Some(Tag::Compound(inner)) => Some(inner),
        _ => None,
    };
    let axis = |name: &str| -> i32 {
        coords
            .and_then(|inner| match inner.get(&name.into()) {
                Some(Tag::Int(value)) => Some(*value),
                _ => None,
            })
            .unwrap_or(0)
    };
    [axis("x"), axis("y"), axis("z")]
}

/// The parents a save held, **as `ServerCitizenInteraction.java:202-206` reads
/// them**: the loop walks the `parents` list but takes the value from the outer
/// compound's `parent` key, so every element yields the same string — the empty
/// one, because `serializeNBT` wrote `parent` inside the elements (`:186-190`).
///
/// The port keeps the bug rather than fixing it: `parents` has no writer anywhere
/// in the mod (`addParent` has no caller), so the only thing this function can be
/// tested against is the read it performs, and a "fixed" version would be a
/// behaviour no save can produce.
pub fn read_parents(compound: &Compound) -> Vec<String> {
    let count = match compound.get(&KEY_PARENTS.into()) {
        Some(Tag::List(items)) => items.len(),
        _ => 0,
    };
    let read = match compound.get(&KEY_PARENT.into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => String::new(),
    };
    vec![read; count]
}

/// The saved validator id, `None` when the key is absent or empty — Java's `null`
/// component after `Component.Serializer.fromJson("")`.
pub fn read_validator(compound: &Compound) -> Option<String> {
    match compound.get(&KEY_VALIDATOR.into()) {
        Some(Tag::String(value)) => {
            let text = value.to_string_lossy();
            if text.is_empty() {
                None
            } else {
                Some(text)
            }
        }
        _ => None,
    }
}

/// The saved priority — `ChatPriority.values()[compound.getInt(TAG_PRIORITY)]`
/// (`:135`), which throws for an index outside the five. [`priority_at`] is the
/// refusal (`crate::misc_api::book`), read here with `0` for a missing key.
pub fn priority(compound: &Compound) -> Result<ChatPriority, Refusal> {
    let index = match compound.get(&KEY_PRIORITY.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    };
    priority_at(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn string(key: &'static str, value: &str) -> Compound {
        Compound::from([(key.into(), Tag::String(value.into()))])
    }

    #[test]
    fn every_kind_carries_the_five_common_keys_and_the_four_server_ones() {
        // `AbstractInteractionResponseHandler` plus `ServerCitizenInteraction`: all
        // seven kinds extend the second (`QuestDialogueInteraction.java:37`), so all
        // seven carry both groups.
        for kind in TypeKey::ALL {
            let all = fields(*kind);
            assert_eq!(&all[..COMMON.len()], COMMON, "{kind:?}");
            assert_eq!(&all[COMMON.len()..COMMON.len() + SERVER.len()], SERVER, "{kind:?}");
            let keys: Vec<&str> = all.iter().map(|field| field.key).collect();
            assert!(keys.contains(&KEY_VALIDATOR), "{kind:?} has a validator id");
            assert!(keys.contains(&KEY_DELAY), "{kind:?} has a delay");
        }
        assert_eq!(fields(TypeKey::Standard).len(), 9);
    }

    #[test]
    fn only_the_three_kinds_with_their_own_state_add_a_key() {
        assert_eq!(fields(TypeKey::Pos).len(), 10);
        assert_eq!(fields(TypeKey::Request).len(), 10);
        assert_eq!(fields(TypeKey::Quest).len(), 12);
        assert_eq!(fields(TypeKey::QuestAction).len(), 12);
        assert_eq!(fields(TypeKey::SimpleNotification).len(), 9);
        assert_eq!(fields(TypeKey::Recruitment).len(), 9);
        assert_eq!(fields(TypeKey::Pos)[9].key, KEY_POS);
        assert_eq!(fields(TypeKey::Quest)[9].key, KEY_QUEST_ID);
    }

    #[test]
    fn a_missing_quest_id_is_the_one_restore_that_throws() {
        // `new ResourceLocation("")` (`:240`) — the empty string is not a path.
        assert_eq!(fatal(TypeKey::Quest, &Compound::new()), Some(KEY_QUEST_ID));
        assert_eq!(fatal(TypeKey::QuestAction, &Compound::new()), Some(KEY_QUEST_ID));
        let empty = string(KEY_QUEST_ID, "");
        assert_eq!(fatal(TypeKey::Quest, &empty), Some(KEY_QUEST_ID));
        // A non-string answers "" through `getString`, the same throw.
        let number = Compound::from([(KEY_QUEST_ID.into(), Tag::Int(3))]);
        assert_eq!(fatal(TypeKey::Quest, &number), Some(KEY_QUEST_ID));
        // And a name resolves: whether that quest still exists is another table.
        let named = string(KEY_QUEST_ID, "minecolonies:supplies");
        assert_eq!(fatal(TypeKey::Quest, &named), None);
        // No other kind can throw on a missing key.
        for kind in [TypeKey::Standard, TypeKey::Pos, TypeKey::Request, TypeKey::Recruitment, TypeKey::SimpleNotification] {
            assert_eq!(fatal(kind, &Compound::new()), None, "{kind:?}");
        }
    }

    #[test]
    fn a_lost_position_points_at_the_origin_instead_of_nowhere() {
        // `BlockPosUtil.readFromNBT` (`:58-65`): three `getInt`s, three zeros.
        assert_eq!(read_pos(&Compound::new()), [0, 0, 0]);
        let partial = Compound::from([(
            KEY_POS.into(),
            Tag::Compound(Compound::from([("x".into(), Tag::Int(12)), ("z".into(), Tag::Int(-4))])),
        )]);
        assert_eq!(read_pos(&partial), [12, 0, -4]);
        // A `pos` that is not a compound is read as a missing one, never as null.
        let wrong = Compound::from([(KEY_POS.into(), Tag::Int(1))]);
        assert_eq!(read_pos(&wrong), [0, 0, 0]);
    }

    #[test]
    fn the_parent_list_is_read_from_the_wrong_compound() {
        // `serializeNBT` writes `parents` as a list of compounds, each holding
        // `parent` (`:184-191`); `deserializeNBT` reads `parent` from the **outer**
        // compound once per element (`:202-206`). A save round trip therefore loses
        // every parent — and the list is never filled anyway (`addParent` has no
        // caller).
        let saved = Compound::from([(
            KEY_PARENTS.into(),
            Tag::List(vec![
                Tag::Compound(string(KEY_PARENT, "first")),
                Tag::Compound(string(KEY_PARENT, "second")),
            ]),
        )]);
        assert_eq!(read_parents(&saved), vec![String::new(), String::new()]);
        // The value it does read is the root's, one copy per element.
        let mut with_root = saved.clone();
        assert!(with_root.insert(KEY_PARENT.into(), Tag::String("root".into())).is_none());
        assert_eq!(read_parents(&with_root), vec!["root".to_owned(), "root".to_owned()]);
        // No list, no parent.
        assert!(read_parents(&Compound::new()).is_empty());
    }

    #[test]
    fn a_missing_validator_reads_as_no_validator_at_all() {
        assert_eq!(read_validator(&Compound::new()), None);
        assert_eq!(read_validator(&string(KEY_VALIDATOR, "")), None);
        let saved = string(KEY_VALIDATOR, "com.minecolonies.coremod.ai.wrongfood");
        assert_eq!(
            read_validator(&saved),
            Some("com.minecolonies.coremod.ai.wrongfood".to_owned())
        );
    }

    #[test]
    fn a_missing_priority_is_hidden_and_an_out_of_range_one_is_a_named_refusal() {
        // `AbstractInteractionResponseHandler.java:135` indexes the enum without a
        // bound check; `priority_at` is the port's refusal.
        assert_eq!(priority(&Compound::new()), Ok(ChatPriority::Hidden));
        let blocking = Compound::from([(KEY_PRIORITY.into(), Tag::Int(4))]);
        assert_eq!(priority(&blocking), Ok(ChatPriority::Blocking));
        let past = Compound::from([(KEY_PRIORITY.into(), Tag::Int(5))]);
        assert!(matches!(priority(&past), Err(Refusal::PriorityIndex { index: 5 })));
        let negative = Compound::from([(KEY_PRIORITY.into(), Tag::Int(-1))]);
        assert!(matches!(priority(&negative), Err(Refusal::PriorityIndex { index: -1 })));
    }

    #[test]
    fn the_table_names_the_default_of_every_key_it_lists() {
        // A row without a default would be a "required key" claim, and Java has none
        // outside `questid`.
        for kind in TypeKey::ALL {
            for field in fields(*kind) {
                assert!(!field.absent.is_empty(), "{} on {kind:?}", field.key);
                assert!(!field.source.is_empty(), "{} on {kind:?}", field.key);
            }
        }
    }
}
