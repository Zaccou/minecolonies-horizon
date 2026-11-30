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
//! registration supplies; this ticket wires no GUI and no `interaction_registry`, so
//! [`Discard`] is the only implementation registered. A later consumer replaces it
//! without touching the assembly, the channel or the SDK call.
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
    PayloadHandleError, Tag,
};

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
}

/// The receiver this mod registers today: the body is accepted and dropped.
///
/// T-0073 stops at the entry point; the GUI and `interaction_registry` are explicitly
/// out of its scope. The engine still sees a handled payload, so a client that sends
/// the channel is no longer refused as unknown — which is the effect this ticket can
/// prove without a consumer.
pub struct Discard;

impl Receiver for Discard {
    fn receive(&self, _routed: Routed) {}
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
}

impl Handler {
    /// A handler that hands every routed message to `receiver`.
    pub fn new(receiver: Arc<dyn Receiver>) -> Handler {
        Handler {
            channel: Channel::new(),
            assembly: Mutex::new(Assembly::new()),
            receiver,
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
    use crate::network::citizens::InteractionResponse;
    use crate::network::common::{Component, Message};
    use mod_api::{
        ClientHost, PayloadAccepted, PayloadContextError, PayloadId, PayloadProtocol,
        PayloadSendError, PayloadToken, PayloadWork, PayloadWorkStatus, PlayerRef, ServerHost,
        Text,
    };

    /// `InteractionResponse`'s row: server-bound, no range (`registry.rs:286`).
    const INTERACTION: MessageId = MessageId::of(66);

    #[derive(Default)]
    struct Recording {
        seen: Mutex<Vec<Routed>>,
    }

    impl Receiver for Recording {
        fn receive(&self, routed: Routed) {
            self.seen.lock().unwrap().push(routed);
        }
    }

    /// The receiving context, with only the two methods this path reads.
    struct Context(PayloadDirection);

    impl IPayloadContext for Context {
        fn player(&self) -> Result<PlayerRef, PayloadContextError> {
            unimplemented!("the handler never asks the context for a player")
        }
        fn flow(&self) -> PayloadDirection {
            self.0
        }
        fn protocol(&self) -> PayloadProtocol {
            PayloadProtocol::Play
        }
        fn server_host(&mut self) -> Result<&mut dyn ServerHost, PayloadContextError> {
            unimplemented!("the handler never touches the world")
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

    #[test]
    fn an_interaction_response_walks_from_payload_bytes_to_a_routed_message() {
        let receiver = Arc::new(Recording::default());
        let handler = Handler::new(receiver.clone());
        let mut context = Context(PayloadDirection::ToServer);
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
        let mut context = Context(PayloadDirection::ToServer);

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
        let mut context = Context(PayloadDirection::ToServer);
        let error = handler
            .handle(PayloadBytes(vec![0xff]), &mut context)
            .err()
            .expect("one byte is not a fragment");
        assert!(
            matches!(&error, PayloadHandleError::Failed(message) if message == "channel.refusal.bytes: fragment"),
            "{error:?}"
        );
    }
}
