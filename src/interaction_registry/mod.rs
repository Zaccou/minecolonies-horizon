//! The interaction registry: what a saved response type expects, which predicate
//! validates an inquiry, and who answers a click.
//!
//! Java reference: `core/colony/interactionhandling/registry/` — three files,
//! 66 lines, `IInteractionResponseHandlerRegistry.java` (13), `InteractionResponseHandlerManager.java`
//! (49) and `package-info.java` (4) — read against the classes they serve:
//! `api/colony/interactionhandling/{AbstractInteractionResponseHandler,IInteractionResponseHandler,
//! InteractionValidatorRegistry,ModInteractionResponseHandlers}.java`, the seven
//! `core/colony/interactionhandling/*Interaction.java`, and the 54 registrations of
//! `apiimp/initializer/InteractionValidatorInitializer.java`.
//!
//! | File | Question | Java |
//! | --- | --- | --- |
//! | [`data`] | what each of the seven kinds expects as data, key by key, and what a missing key becomes | `AbstractInteractionResponseHandler.java:102-136`, `ServerCitizenInteraction.java:38-41`, `:180-209`, the three subclasses |
//! | [`validators`] | which truth keeps an option alive, in which of three maps, and who reads the job, the building and the distance | `InteractionValidatorRegistry.java`, `InteractionValidatorInitializer.java:52-375` |
//! | [`dispatch`] | which colony, citizen and option a click resolves to, and what the tick removes | `InteractionResponse.java:89-102`, `AbstractColonyServerMessage.java:115-149`, `CitizenData.java:367-375`, `:1672-1724` |
//!
//! # The 66 lines are a table and a reader, and both were already here
//!
//! The registry package holds **no resolution logic at all**: an interface giving
//! access to a Forge registry (`IInteractionResponseHandlerRegistry.java:9-12`) and
//! a `createFrom` that rebuilds one handler from a compound
//! (`InteractionResponseHandlerManager.java:22-48`). Two ports of `createFrom`
//! already exist and are **not repeated here**:
//!
//! | Already ported | Where | What it covers |
//! | --- | --- | --- |
//! | the seven saved kinds, the bare path, the `simplenotification` quirk | `crate::manager_03::interaction` | `createFrom` as a reader: kind, `StateLost`, `NoProducer` |
//! | the same seven as entries, with `DuplicateType` and `create_from` | `crate::colony_modules::interaction` | the registry table and its lookups |
//! | the client's order, the tick's clock, `triggerInteraction` | `crate::misc_api::book` | `Book`, `Chat`, the priority sort, the snooze delays |
//! | the dialogue window and its cursor | `crate::ui_window_05::interaction` | `ChatPriority`, `WindowInteraction` |
//! | the two messages on the wire | `crate::network::citizens` | `InteractionResponse`, `InteractionClose` |
//!
//! What none of them carries is the three things below: the **payload** of each
//! kind, the **validator maps** and their 54 registrations, and the **click
//! resolution with the tick's sweep**.
//!
//! # Four premises of the brief, checked against the source
//!
//! 1. **"la résolution : à qui revient une interaction selon l'entité, le métier, le
//!    bâtiment et la distance — avec l'ordre de priorité explicite que la source
//!    donne"** — the registry resolves by **nothing but a key**. `onExecute` asks
//!    the colony, the citizen then the visitor, and a map `containsKey`
//!    (`InteractionResponse.java:92-101`, `CitizenData.java:370-375`). The entity,
//!    the job, the building and the distance are read by the **54 validator
//!    predicates** (`InteractionValidatorInitializer.java`), three of which take a
//!    position and one a distance (`:184-189`, twelve blocks). The "priority order"
//!    is the ordinal of `ChatPriority` (`ChatPriority.java:8-23`), and the only
//!    order it produces is the **client's sort** (`CitizenDataView.java:378-379`,
//!    ported in `crate::misc_api::book`) — a click names its option, so priority
//!    never decides who answers ([`dispatch`] pins that in a test).
//! 2. **"ce qui est refusé : doublon"** — refused where it is a Forge registry
//!    (`ModInteractionsInitializer.java:12`, a `DeferredRegister`), **replaced**
//!    where it is the validator map: `registerStandardPredicate` is a `map.put`
//!    (`InteractionValidatorRegistry.java:75`) and the mod does it twice,
//!    `FURNACE_USER_NO_FUEL` at `:54` and `:190`, `BAKER_HAS_NO_FURNACES_MESSAGE` at
//!    `:57` and `:221`. 54 registrations, 52 keys, and the second body wins.
//!    [`validators::Registry::install`] returns the value it replaced; Java drops it.
//! 3. **"ce qui est refusé : type inconnu"** — never refused at registration. It is
//!    a `null` at lookup, dereferenced at `InteractionResponseHandlerManager.java:28`
//!    (the `NullPointerException` both `manager_03` and `colony_modules` name), or an
//!    unanswered key at `CitizenData.java:370`.
//! 4. **"ce qui est refusé : gestionnaire sans entité compatible"** — no such rule
//!    exists. `InteractionResponseHandlerEntry.Builder.createEntry` checks exactly
//!    two things, `Validate.notNull(producer)` and `Validate.notNull(registryName)`
//!    (`:60-61`), and the producer is a `Function<ICitizen, IInteractionResponseHandler>`
//!    (`:17`): any entry takes any citizen. The port keeps the two null checks and
//!    says so in `RAPPORT.md` instead of inventing a compatibility test.
//!
//! # The cleanup is one sweep, and half of it is dead code
//!
//! `CitizenData.tick` removes every option whose `isValid` answers false — or
//! throws — and then tries to unlink it from the child its answers lead to
//! (`:1672-1701`). Nothing in the mod fills that graph: `addParent` has no caller,
//! `genChildInteractions` returns `Collections.emptyList()` in all seven classes,
//! and `getResponseResult` answers `null` for every standard answer. So the sweep is
//! real and the unlink is unreachable; [`dispatch::Record::sweep`] does the first and
//! proves the second empty.
//!
//! The one link that *does* bite is the validator: `loadValidator` installs the
//! map's answer, `null` included (`ServerCitizenInteraction.java:214-217`), and
//! `isValid` is `validator == null && !parents.isEmpty() || validator.test(...)`
//! (`:104-107`). A saved inquiry that carries **arguments** can never match a
//! registration (`validators::key`), so it reloads without a validator and dies on
//! the next tick — silently, one option at a time.

pub mod data;
pub mod dispatch;
pub mod validators;

pub use data::{Field, fatal, fields, read_parents, read_pos, read_validator};
pub use dispatch::{
    Answer, Holder, Living, Record, Refusal, Served, Sweep, Verdict, DIRTY_DELAY,
    DENY_MESSAGE, GATE, NO_COLONY_MESSAGE,
};
pub use validators::{Fact, Map, Registration, Registry, map_for, REGISTRATIONS};
