//! The entry: one payload body in, one routed message out.
//!
//! Java reference: `core/network/messages/splitting/SplitPacketMessage.java:85-153`
//! (the fragment is received, cached and reassembled) and `:110-113` (the inner id
//! names the message the body is decoded as); `core/network/NetworkChannel.java:434-479`
//! (the split on the sending side). The pieces already existed — [`Fragment`] reads
//! the five fields Java writes, [`Assembly`] refuses a gap or a duplicate, and
//! [`Channel::receive`] names the row or the reason it may not be treated. What was
//! missing was the one object the engine calls and the one conversion at its edge.
//!
//! **The edge is bytes, the inside is compounds, and the bridge is the SDK's own
//! `Wire`.** A [`mod_api::PayloadBytes`] is opaque (`payload.rs:18`), while
//! [`Fragment::to_compound`] and [`Envelope::to_compound`] speak the port's currency.
//! `Tag` implements the shared Wire form (`crates/horizon-mod-vocab/src/wire/
//! wire_types.rs:1148`) and `Reader::decode` / `Writer::put` are exported to a mod
//! (`surface.json`, `handle:wire::Reader::decode`, `handle:wire::Writer::put`), so the
//! bridge is one call each way and no protocol is invented here: the bytes are the
//! Wire form of the compound the splitter already writes. The fire-and-forget body a
//! client sends is one fragment; a body past [`super::split::MAX_CHUNK`] is several,
//! and each fragment is one payload.
//!
//! **The receiver is injected, not decided.** [`Receiver`] is the trait object the
//! registration supplies; [`Discard`] is the only implementation registered. A later
//! consumer replaces it without touching the assembly, the channel or the SDK call.
//! An `InteractionResponse` is the one routed message this entry resolves itself: it is
//! decoded, answered by [`crate::interaction_registry`] through [`InteractionResolver`]
//! (default [`HostResolver`]: the colony the host's claim index names, the books it was
//! installed with), and the `Answer` or the named `Refusal` goes to the receiver's
//! `answered`/`refused` before the raw [`Routed`] is handed over as every message is.
//!
//! **Where the state lives, in one sentence.** The half-received bodies are a
//! `Mutex<Assembly>` inside the one [`Handler`] the engine holds from
//! `Hooks::register`: `IPayloadHandler::handle(&self, ..)` may be called from the
//! network executor for several connections, so the mutable `Assembly` needs one lock,
//! while the channel and the receiver are immutable and shared by `Arc` — no `static`
//! is needed, and a static would make two tests share half-received bodies.

use std::sync::{Arc, Mutex};

use mod_api::{
    IPayloadContext, IPayloadHandler, LogicalSide, PayloadBytes, PayloadDirection,
    PayloadHandleError, ServerHost, Tag,
};

use crate::colony::Colony;
use crate::interaction_registry::Refusal as InteractionRefusal;
use crate::interaction_registry::{Answer, Holder, Served};
use crate::misc_api::Book;
use crate::network::citizens::InteractionResponse;

use super::Refusal;
use super::route::{Channel, Envelope, Routed};
use super::split::{Assembly, Complete, Fragment};

/// What happens to a message once the channel accepted it.
///
/// One method, no decision: the assembly, the side check and the byte conversion are
/// the handler's; the consumer of a [`Routed`] is supplied at registration. The trait
/// is `Send + Sync + 'static` because the engine shares one handler across calls.
pub trait Receiver: Send + Sync + 'static {
    /// Take one message the channel routed.
    fn receive(&self, routed: Routed);

    /// Take the answer an `InteractionResponse` resolved to, before [`Receiver::receive`]
    /// hands the raw message over. Empty by default: a receiver that only routes never
    /// has to care that a click was also answered.
    fn answered(&self, _answer: Answer) {}

    /// Take why an `InteractionResponse` did not resolve, by its name
    /// (`interaction.refusal.no_colony` and its siblings). Empty by default, like
    /// [`Receiver::answered`].
    fn refused(&self, _refusal: InteractionRefusal) {}
}

/// The receiver this mod registers today: the body is accepted and dropped.
///
/// T-0073 stops at the entry point; the GUI is explicitly out of its scope, and the
/// `answered`/`refused` defaults above drop a click's outcome too — a receiver that
/// speaks to the player is a later consumer's (see `interaction_registry/MANQUANT.md`
/// M-8). The engine still sees a handled payload, so a client that sends the channel is
/// no longer refused as unknown — which is the effect this ticket can prove without a
/// consumer.
pub struct Discard;

impl Receiver for Discard {
    fn receive(&self, _routed: Routed) {}
}

/// What a click is resolved with: the colony lookup and the books, behind one call.
///
/// [`Served::respond`] already takes both answers as arguments — the colony is
/// `IColonyManager.getColonyByDimension`'s (`dispatch.rs:343`), the caller's lookup —
/// so the handler's missing piece was never the resolution, only who asks. A resolver
/// is injected like the [`Receiver`]: [`Handler::new`] installs [`HostResolver`], and a
/// caller with its own colony table supplies its own.
pub trait InteractionResolver: Send + Sync + 'static {
    /// Resolve one click by the registry's own chain, against `host`'s world.
    fn resolve(
        &self,
        click: &InteractionResponse,
        player: u128,
        host: &mut dyn ServerHost,
    ) -> Result<Answer, InteractionRefusal>;
}

/// The resolver [`Handler::new`] installs: the colony the world's claim index names,
/// the books installed here, nothing invented between them.
///
/// The lookup is the two reads `crate::wiring` already makes for a command — the level
/// index (`colony_claims::read`, the level in place's attachment) says where a colony's
/// record stands, and `record_in` reads it back — asked by (dimension, id) the way
/// `getColonyByDimension` asks. A colony the index does not name is `None`, which
/// [`Served::respond`] answers as its named `NoColony`; a record of another id or
/// dimension is refused there too, so a stale index can refuse but never misanswer.
///
/// The books are empty until a caller installs them ([`HostResolver::install`]): no
/// tick feeds a citizen's `Chat` book here yet (`interaction_registry/MANQUANT.md` M-8),
/// so today a click on a present citizen resolves `NoOption`, never a guessed answer.
pub struct HostResolver {
    served: Mutex<Served>,
}

impl HostResolver {
    pub fn new() -> HostResolver {
        HostResolver {
            served: Mutex::new(Served::new()),
        }
    }

    /// Puts a book in the resolver's table, answering the one it replaced — the same
    /// replacement [`Served::install`] promises, for the caller who keeps the `Arc`.
    pub fn install(&self, holder: Holder, id: i32, book: Book) -> Option<Book> {
        self.served
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .install(holder, id, book)
    }
}

impl Default for HostResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl InteractionResolver for HostResolver {
    fn resolve(
        &self,
        click: &InteractionResponse,
        player: u128,
        host: &mut dyn ServerHost,
    ) -> Result<Answer, InteractionRefusal> {
        let colony = colony_at(host, click);
        let served = self
            .served
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        served.respond(click, colony.as_ref(), player)
    }
}

/// The colony a click names, read where `crate::wiring` reads every colony record:
/// the claim index for the position, the block entity there for the record, and
/// `None` when either is absent — Java's `getColonyByDimension` answering `null`, which
/// the registry then refuses by name instead of here guessing a colony.
fn colony_at(host: &mut dyn ServerHost, click: &InteractionResponse) -> Option<Colony> {
    let level = host
        .levels()
        .list_levels()
        .into_iter()
        .find(|level| level.dimension_id() == click.dimension.as_str())?;
    let claims = crate::wiring::colony_claims::read(&mut *host);
    let (main, _) = claims.mains().find(|(_, id)| *id == click.colony_id)?;
    let entity = host.block_entity(level, main)?;
    let data = entity.data(&*host)?;
    crate::wiring::record_in(&data)
}

/// The `IPayloadHandler` for [`super::CHANNEL`].
///
/// Construct one with [`Handler::new`] and register it as the server handler of the
/// bidirectional play channel; every fragment of every message arrives through
/// [`IPayloadHandler::handle`].
pub struct Handler {
    channel: Channel,
    assembly: Mutex<Assembly>,
    receiver: Arc<dyn Receiver>,
    interactions: Arc<dyn InteractionResolver>,
}

impl Handler {
    /// A handler that hands every routed message to `receiver`, resolving an
    /// `InteractionResponse` against the host's colonies with an empty book table
    /// ([`HostResolver`]).
    pub fn new(receiver: Arc<dyn Receiver>) -> Handler {
        Handler::with_interactions(receiver, Arc::new(HostResolver::new()))
    }

    /// A handler that resolves clicks with `interactions` instead of the default.
    ///
    /// Keep a clone of a concrete resolver (a [`HostResolver`]) to install books after
    /// construction; the handler itself only ever reads them.
    pub fn with_interactions(
        receiver: Arc<dyn Receiver>,
        interactions: Arc<dyn InteractionResolver>,
    ) -> Handler {
        Handler {
            channel: Channel::new(),
            assembly: Mutex::new(Assembly::new()),
            receiver,
            interactions,
        }
    }

    /// Take one payload and, when it completes a message, route it.
    ///
    /// `from` is the side that sent the payload, as [`Channel::receive`] wants it:
    /// the receiving direction is the context's `flow`, and the sender is the other
    /// side. `Ok(None)` is "a fragment arrived, the message is not whole yet".
    fn route(&self, payload: &[u8], from: LogicalSide) -> Result<Option<Routed>, Refusal> {
        // A panic in a caller must not wedge the channel: the assembly is a plain
        // value, so the poisoned guard is still a valid one to keep using.
        let mut assembly = self
            .assembly
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let Some(complete) = assembly.accept(fragment_of(payload)?)? else {
            return Ok(None);
        };
        self.channel.receive(envelope_of(complete)?, from).map(Some)
    }

    /// Resolve a routed click before it is handed over raw, when it is one.
    ///
    /// The row is found in the channel table by its rust type — the table stays the
    /// single source of which id an `InteractionResponse` rides — and a body that does
    /// not decode as one is left to the receiver exactly as before this resolution
    /// existed: only a click that decodes is a click `Served::respond` can refuse or
    /// answer by name. The player is the context's sending player, never a field of
    /// the message; without one (or without its server host) there is no gate to run,
    /// and the message is handed over unresolved rather than refused under a wrong name.
    fn resolve_click(&self, routed: &Routed, context: &mut dyn IPayloadContext) {
        let Some(entry) = self
            .channel
            .registry()
            .of_rust("citizens::InteractionResponse")
        else {
            return;
        };
        if routed.id() != entry.id {
            return;
        }
        let Ok(click) = routed.decode::<InteractionResponse>() else {
            return;
        };
        let Ok(player) = context.player() else {
            return;
        };
        let Ok(host) = context.server_host() else {
            return;
        };
        match self.interactions.resolve(&click, player.uuid(), host) {
            Ok(answer) => self.receiver.answered(answer),
            Err(refusal) => self.receiver.refused(refusal),
        }
    }
}

impl IPayloadHandler for Handler {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        // `flow` is the receiving direction and is never `Bidirectional`
        // (`payload.rs:290`); the side that sent the bytes is the other one.
        let from = match context.flow() {
            PayloadDirection::ToServer => LogicalSide::Client,
            PayloadDirection::ToClient => LogicalSide::Server,
            PayloadDirection::Bidirectional => {
                return Err(PayloadHandleError::Failed(
                    "channel.handler.flow: bidirectional is not a receiving direction".to_owned(),
                ));
            }
        };
        match self.route(&payload.0, from) {
            Ok(Some(routed)) => {
                self.resolve_click(&routed, context);
                self.receiver.receive(routed);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(refusal) => Err(PayloadHandleError::Failed(refusal.to_string())),
        }
    }
}

/// The bytes a client sends for one fragment: the Wire form of the fragment compound.
fn fragment_of(payload: &[u8]) -> Result<Fragment, Refusal> {
    let Tag::Compound(data) = tag_of(payload, "fragment")? else {
        return Err(Refusal::Bytes { stage: "fragment" });
    };
    Fragment::from_compound(&data)
}

/// A reassembled message: the fragment named its id, the body bytes are the Wire form
/// of the message compound `crate::network` reads.
fn envelope_of(complete: Complete) -> Result<Envelope, Refusal> {
    let Tag::Compound(body) = tag_of(&complete.body, "body")? else {
        return Err(Refusal::Bytes { stage: "body" });
    };
    Ok(Envelope::new(complete.id, body))
}

/// One value in the SDK's shared Wire form, refusing what the peer did not encode.
fn tag_of(bytes: &[u8], stage: &'static str) -> Result<Tag, Refusal> {
    mod_api::wire::Reader::decode::<Tag>(bytes).map_err(|_| Refusal::Bytes { stage })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::Dimension;
    use crate::channel::registry::MessageId;
    use crate::channel::split::{MAX_CHUNK, Splitter};
    use crate::colony::Citizen;
    use crate::harness::FakeHost;
    use crate::misc_api::Chat;
    use crate::network::citizens::InteractionResponse;
    use crate::network::common::{Component, Message};
    use crate::ui_window_05::interaction::ChatPriority;
    use mod_api::prelude::{ModStateHost, ServicesServerHost};
    use mod_api::{
        ClientHost, Compound, PayloadAccepted, PayloadContextError, PayloadId, PayloadProtocol,
        PayloadSendError, PayloadToken, PayloadWork, PayloadWorkStatus, PlayerRef, Players,
        ServerHost, Text,
    };

    /// `InteractionResponse`'s row: server-bound, no range (`registry.rs:286`).
    const INTERACTION: MessageId = MessageId::of(66);

    #[derive(Default)]
    struct Recording {
        seen: Mutex<Vec<Routed>>,
        answered: Mutex<Vec<Answer>>,
        refused: Mutex<Vec<InteractionRefusal>>,
    }

    impl Receiver for Recording {
        fn receive(&self, routed: Routed) {
            self.seen.lock().unwrap().push(routed);
        }

        fn answered(&self, answer: Answer) {
            self.answered.lock().unwrap().push(answer);
        }

        fn refused(&self, refusal: InteractionRefusal) {
            self.refused.lock().unwrap().push(refusal);
        }
    }

    /// The receiving context. `plain` has no player and no world — the paths that
    /// never resolve a click; `with_world` carries both, for the ones that do.
    struct Context {
        direction: PayloadDirection,
        player: Option<PlayerRef>,
        host: Option<FakeHost>,
    }

    impl IPayloadContext for Context {
        fn player(&self) -> Result<PlayerRef, PayloadContextError> {
            self.player.ok_or(PayloadContextError::NoPlayer)
        }
        fn flow(&self) -> PayloadDirection {
            self.direction
        }
        fn protocol(&self) -> PayloadProtocol {
            PayloadProtocol::Play
        }
        fn server_host(&mut self) -> Result<&mut dyn ServerHost, PayloadContextError> {
            self.host
                .as_mut()
                .map(|host| host as &mut dyn ServerHost)
                .ok_or(PayloadContextError::WrongSide)
        }
        fn client_host(&mut self) -> Result<&mut dyn ClientHost, PayloadContextError> {
            unimplemented!("the handler never touches the world")
        }
        fn reply(
            &mut self,
            _id: &PayloadId,
            _bytes: PayloadBytes,
        ) -> Result<PayloadAccepted, PayloadSendError> {
            unimplemented!("the handler never answers")
        }
        fn check_payload_token(&self, _token: &PayloadToken) -> Result<(), PayloadSendError> {
            unimplemented!("the handler never sends a typed payload")
        }
        fn disconnect(&mut self, _reason: Text) {
            unimplemented!("the handler never disconnects a session")
        }
        fn enqueue_work(
            &mut self,
            _work: Arc<dyn PayloadWork>,
        ) -> Result<PayloadWorkStatus, PayloadContextError> {
            unimplemented!("the declaration already asks for the main thread")
        }
    }

    /// The bytes a peer sends for one fragment: the Wire form of its five-key compound.
    fn bytes_of(compound: &mod_api::Compound) -> Vec<u8> {
        let mut out = mod_api::wire::Writer::new();
        out.put(&Tag::Compound(compound.clone()));
        assert!(out.error().is_none(), "the test body fits the Wire bounds");
        out.into_bytes()
    }

    /// One message split, then each fragment encoded as the payload it travels in.
    fn fragments(id: MessageId, body: &mod_api::Compound) -> Vec<Vec<u8>> {
        Splitter::new()
            .split(id, &bytes_of(body))
            .expect("the test body fits the fragment bounds")
            .iter()
            .map(|fragment| bytes_of(&fragment.to_compound()))
            .collect()
    }

    fn answer() -> InteractionResponse {
        InteractionResponse {
            colony_id: 2,
            dimension: Dimension::new("minecraft:overworld"),
            citizen_id: 9,
            key: Component::translatable("com.minecolonies.coremod.dialog.student"),
            response_id: 2,
        }
    }

    const OWNER: u128 = 42;
    const STRANGER: u128 = 7;
    const MAIN: [i32; 3] = [10, 64, 10];

    fn plain(direction: PayloadDirection) -> Context {
        Context {
            direction,
            player: None,
            host: None,
        }
    }

    fn with_world(direction: PayloadDirection, mut host: FakeHost, uuid: u128) -> Context {
        host.join(uuid);
        let player = host.players().acting_player().expect("the player joined");
        Context {
            direction,
            player: Some(player),
            host: Some(host),
        }
    }

    /// A host whose claim index names `colony` at `MAIN` and whose block entity
    /// there holds its record — the two reads `colony_at` makes, seeded.
    fn world_with(colony: &Colony) -> FakeHost {
        let mut host = FakeHost::new();
        host.level.put_data(
            MAIN,
            Compound::from([(
                crate::wiring::KEY_RECORD.into(),
                Tag::Compound(colony.to_compound()),
            )]),
        );
        assert!(
            crate::wiring::colony_claims::remember(host.attachments(), MAIN, colony.id),
            "the index takes the colony"
        );
        host
    }

    fn click_colony(citizens: Vec<Citizen>) -> Colony {
        let mut colony = Colony::new(2, "Test", "minecraft:overworld", MAIN, OWNER);
        colony.citizens.extend(citizens);
        colony
    }

    /// Citizen 9's book under the key `answer()` clicks, three answers deep.
    fn student_book() -> Book {
        let mut book = Book::new();
        book.trigger(
            Chat::new(
                Text::translate("com.minecolonies.coremod.dialog.student", Vec::new()),
                true,
                ChatPriority::ChitChat,
                ["okay", "later", "done"]
                    .into_iter()
                    .map(Text::literal)
                    .collect(),
            ),
            true,
            Vec::new(),
        )
        .expect("a fresh book takes its first option");
        book
    }

    /// Send `answer()` through `handler` on a `ToServer` context, as a peer does.
    fn send_answer(handler: &Handler, context: &mut Context) {
        let sent = fragments(INTERACTION, &answer().to_compound());
        assert_eq!(sent.len(), 1, "one fragment is one payload");
        handler
            .handle(PayloadBytes(sent[0].clone()), context)
            .expect("the fragment is accepted");
    }

    #[test]
    fn an_interaction_response_walks_from_payload_bytes_to_a_routed_message() {
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = with_world(PayloadDirection::ToServer, FakeHost::new(), OWNER);
        let sent = fragments(INTERACTION, &answer().to_compound());
        assert_eq!(sent.len(), 1, "one fragment is one payload");

        handler
            .handle(PayloadBytes(sent[0].clone()), &mut context)
            .expect("the fragment is accepted");
        let seen = receiver.seen.lock().unwrap();
        assert_eq!(seen.len(), 1, "one message, delivered once");
        assert_eq!(seen[0].id(), INTERACTION);
        assert_eq!(
            seen[0].entry.rust_type(),
            Some("citizens::InteractionResponse")
        );
        assert_eq!(seen[0].from, LogicalSide::Client);
        assert_eq!(seen[0].decode::<InteractionResponse>(), Ok(answer()));
    }

    #[test]
    fn a_body_past_one_chunk_is_assembled_before_it_is_routed() {
        // Past `MAX_CHUNK` but under `MAX_PAYLOAD`: several fragments, one message.
        // The Wire form of a Java string is UTF-16, so half as many characters.
        let long = "x".repeat(MAX_CHUNK / 2 + 100);
        let body =
            mod_api::Compound::from([("payload".into(), crate::network::common::text(&long))]);
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = plain(PayloadDirection::ToServer);

        let sent = fragments(INTERACTION, &body);
        assert!(sent.len() > 1, "the body is cut into several payloads");
        for (index, fragment) in sent.iter().enumerate() {
            handler
                .handle(PayloadBytes(fragment.clone()), &mut context)
                .unwrap_or_else(|error| panic!("fragment {index}: {error:?}"));
        }
        assert_eq!(
            receiver.seen.lock().unwrap().len(),
            1,
            "only the last fragment routes"
        );
    }

    #[test]
    fn bytes_that_are_not_a_fragment_are_refused_by_name() {
        let handler = Handler::new(Arc::new(Discard));
        let mut context = plain(PayloadDirection::ToServer);
        let error = handler
            .handle(PayloadBytes(vec![0xff]), &mut context)
            .err()
            .expect("one byte is not a fragment");
        assert!(
            matches!(&error, PayloadHandleError::Failed(message) if message == "channel.refusal.bytes: fragment"),
            "{error:?}"
        );
    }

    #[test]
    fn a_click_on_an_unknown_colony_is_refused_by_name_not_dropped() {
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = with_world(PayloadDirection::ToServer, FakeHost::new(), OWNER);

        send_answer(&handler, &mut context);

        let refused = receiver.refused.lock().unwrap();
        assert_eq!(refused.len(), 1, "one click, one named refusal");
        assert_eq!(refused[0].name(), "interaction.refusal.no_colony");
        assert!(matches!(
            refused[0],
            InteractionRefusal::NoColony { colony: 2, .. }
        ));
        assert!(
            receiver.answered.lock().unwrap().is_empty(),
            "no colony, no answer"
        );
        assert_eq!(
            receiver.seen.lock().unwrap().len(),
            1,
            "the raw message is still handed over"
        );
    }

    #[test]
    fn a_click_by_a_player_without_the_gate_is_refused_by_name() {
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = with_world(
            PayloadDirection::ToServer,
            world_with(&click_colony(vec![Citizen::new(9, "Anselme")])),
            STRANGER,
        );

        send_answer(&handler, &mut context);

        let refused = receiver.refused.lock().unwrap();
        assert_eq!(refused.len(), 1, "one click, one named refusal");
        assert_eq!(refused[0].name(), "interaction.refusal.no_permission");
        assert!(matches!(
            refused[0],
            InteractionRefusal::NoPermission { .. }
        ));
        assert!(receiver.answered.lock().unwrap().is_empty());
    }

    #[test]
    fn a_click_on_an_absent_citizen_is_refused_by_name() {
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = with_world(
            PayloadDirection::ToServer,
            world_with(&click_colony(Vec::new())),
            OWNER,
        );

        send_answer(&handler, &mut context);

        let refused = receiver.refused.lock().unwrap();
        assert_eq!(refused.len(), 1, "one click, one named refusal");
        assert_eq!(refused[0].name(), "interaction.refusal.no_citizen");
        assert_eq!(refused[0], InteractionRefusal::NoCitizen { citizen: 9 });
        assert!(receiver.answered.lock().unwrap().is_empty());
    }

    #[test]
    fn a_click_that_resolves_reads_back_its_answer() {
        let interactions = Arc::new(HostResolver::new());
        assert!(
            interactions
                .install(Holder::Civilian, 9, student_book())
                .is_none()
        );
        let receiver = Arc::new(Recording::default());
        let handler = Handler::with_interactions(receiver.clone(), interactions);
        let mut context = with_world(
            PayloadDirection::ToServer,
            world_with(&click_colony(vec![Citizen::new(9, "Anselme")])),
            OWNER,
        );

        send_answer(&handler, &mut context);

        assert_eq!(
            *receiver.answered.lock().unwrap(),
            vec![Answer {
                holder: Holder::Civilian,
                citizen: 9,
                index: 2,
                response: Text::literal("done"),
            }],
            "response 2 of the clicked option, answered"
        );
        assert!(
            receiver.refused.lock().unwrap().is_empty(),
            "the happy path refuses nothing"
        );
        assert_eq!(
            receiver.seen.lock().unwrap().len(),
            1,
            "the raw message is still handed over"
        );
    }
}
