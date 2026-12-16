//! Outbound WebSocket connections for game clients.

use std::collections::VecDeque;

use crystal_core::multiplayer::{
    LinkHello, LinkMessage, LinkSessionIdentity, SessionSaveCheckpointFrame,
};
use ewebsock::{Options, WsEvent, WsMessage, WsReceiver, WsSender};
use thiserror::Error;
use uuid::Uuid;

use super::protocol::{
    ClientIdentity, ClientMessage, MAX_RELAY_BYTES, MatchMode, MatchOutcome, PROTOCOL_VERSION,
    ServerMessage,
};
use crate::{
    DEFAULT_MAX_FRAME_BYTES, EndpointError, LinkEndpoint, LinkEndpointEvent, LinkFrameCodec,
    LinkTransport, TransportError, validate_local_session_bootstrap,
};

const SESSION_ID_BYTES: usize = 16;
const MAX_PENDING_MESSAGES: usize = 128;
const MAX_PROTOCOL_BYTES: usize = MAX_RELAY_BYTES + 4096;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HostedConnectionError {
    #[error("invalid hosted server URL or token: {0}")]
    InvalidUrl(String),
    #[error("open hosted WebSocket: {0}")]
    Open(String),
    #[error("hosted connection pending queue is full")]
    PendingQueueFull,
    #[error("hosted protocol message is too large")]
    MessageTooLarge,
    #[error("hosted WebSocket closed")]
    Closed,
    #[error("hosted WebSocket error: {0}")]
    Socket(String),
    #[error("decode hosted server message: {0}")]
    Decode(String),
    #[error("hosted server rejected the request ({code}): {message}")]
    Server { code: String, message: String },
}

fn decode_server_message(text: &str) -> Result<ServerMessage, HostedConnectionError> {
    let message: ServerMessage = serde_json::from_str(text)
        .map_err(|error| HostedConnectionError::Decode(error.to_string()))?;
    if let ServerMessage::Error { code, message } = &message
        && !matches!(
            code.as_str(),
            "invalid_request" | "chat_error" | "link_error"
        )
    {
        return Err(HostedConnectionError::Server {
            code: code.clone(),
            message: message.clone(),
        });
    }
    Ok(message)
}

pub struct HostedConnection {
    sender: WsSender,
    receiver: WsReceiver,
    identity: ClientIdentity,
    opened: bool,
    pending: VecDeque<ClientMessage>,
}

impl HostedConnection {
    pub fn connect(
        server_url: impl Into<String>,
        token: Option<&str>,
        identity: ClientIdentity,
    ) -> Result<Self, HostedConnectionError> {
        let url = authenticated_url(server_url.into(), token)?;
        let options = Options {
            max_incoming_frame_size: MAX_RELAY_BYTES + 4096,
            ..Options::default()
        };
        let (sender, receiver) =
            ewebsock::connect(url, options).map_err(HostedConnectionError::Open)?;
        Ok(Self {
            sender,
            receiver,
            identity,
            opened: false,
            pending: VecDeque::new(),
        })
    }

    pub fn send(&mut self, message: ClientMessage) -> Result<(), HostedConnectionError> {
        if !self.opened {
            return enqueue_pending(&mut self.pending, message);
        }
        self.send_now(message)
    }

    pub fn join_queue(
        &mut self,
        mode: MatchMode,
        rating: i32,
        rating_range: u32,
    ) -> Result<(), HostedConnectionError> {
        self.send(ClientMessage::QueueJoin {
            mode,
            rating,
            rating_range,
        })
    }

    pub fn update_presence(
        &mut self,
        map: impl Into<String>,
        tile_x: i32,
        tile_y: i32,
        direction: impl Into<String>,
    ) -> Result<(), HostedConnectionError> {
        self.send(ClientMessage::Presence {
            map: map.into(),
            tile_x,
            tile_y,
            direction: direction.into(),
        })
    }

    pub fn poll(&mut self) -> Result<Vec<ServerMessage>, HostedConnectionError> {
        let mut messages = Vec::new();
        while let Some(event) = self.receiver.try_recv() {
            match event {
                WsEvent::Opened => {
                    self.opened = true;
                    self.send_now(ClientMessage::Hello {
                        protocol_version: PROTOCOL_VERSION,
                        identity: self.identity.clone(),
                    })?;
                    while let Some(message) = self.pending.pop_front() {
                        self.send_now(message)?;
                    }
                }
                WsEvent::Message(WsMessage::Text(text)) => {
                    let message = decode_server_message(&text)?;
                    let matched = matches!(message, ServerMessage::MatchFound { .. });
                    messages.push(message);
                    // The peer can send its binary hello immediately after
                    // MatchFound. Leave subsequent socket events for the link
                    // transport that takes ownership of this exact connection.
                    // Draining them as lobby messages loses the match and
                    // rejects a perfectly valid early handshake.
                    if matched {
                        break;
                    }
                }
                WsEvent::Message(WsMessage::Ping(payload)) => {
                    self.sender.send(WsMessage::Pong(payload));
                }
                WsEvent::Message(WsMessage::Binary(_)) => {
                    return Err(HostedConnectionError::Decode(
                        "received a link frame before a match was established".into(),
                    ));
                }
                WsEvent::Message(_) => {}
                WsEvent::Error(message) => return Err(HostedConnectionError::Socket(message)),
                WsEvent::Closed => return Err(HostedConnectionError::Closed),
            }
        }
        Ok(messages)
    }

    fn send_now(&mut self, message: ClientMessage) -> Result<(), HostedConnectionError> {
        let text = encode_client_message(&message)?;
        self.sender.send(WsMessage::Text(text));
        Ok(())
    }
}

fn encode_client_message(message: &ClientMessage) -> Result<String, HostedConnectionError> {
    let text = serde_json::to_string(message)
        .map_err(|error| HostedConnectionError::Decode(error.to_string()))?;
    if text.len() > MAX_PROTOCOL_BYTES {
        return Err(HostedConnectionError::MessageTooLarge);
    }
    Ok(text)
}

fn enqueue_pending(
    queue: &mut VecDeque<ClientMessage>,
    message: ClientMessage,
) -> Result<(), HostedConnectionError> {
    encode_client_message(&message)?;
    // Consecutive position updates during connection startup only need the
    // newest location. Never discard commands or reorder them around presence.
    if matches!(&message, ClientMessage::Presence { .. })
        && matches!(queue.back(), Some(ClientMessage::Presence { .. }))
    {
        *queue.back_mut().expect("checked presence") = message;
        return Ok(());
    }
    if queue.len() >= MAX_PENDING_MESSAGES {
        return Err(HostedConnectionError::PendingQueueFull);
    }
    queue.push_back(message);
    Ok(())
}

pub struct HostedLinkTransport {
    sender: WsSender,
    receiver: WsReceiver,
    session_id: Uuid,
    codec: LinkFrameCodec,
    server_messages: VecDeque<ServerMessage>,
    connected: bool,
}

impl HostedLinkTransport {
    fn from_connection(
        connection: HostedConnection,
        session_id: Uuid,
        session: LinkSessionIdentity,
    ) -> Result<Self, TransportError> {
        Ok(Self {
            sender: connection.sender,
            receiver: connection.receiver,
            session_id,
            codec: LinkFrameCodec::for_session(DEFAULT_MAX_FRAME_BYTES, session)?,
            server_messages: VecDeque::new(),
            connected: true,
        })
    }

    fn send_protocol(&mut self, message: ClientMessage) -> Result<(), TransportError> {
        if !self.connected {
            return Err(TransportError::NotConnected);
        }
        let text = encode_client_message(&message)
            .map_err(|error| hosted_transport_error(error.to_string()))?;
        self.sender.send(WsMessage::Text(text));
        Ok(())
    }

    fn drain_server_messages(&mut self) -> Vec<ServerMessage> {
        self.server_messages.drain(..).collect()
    }

    pub fn disconnect(&mut self) {
        self.connected = false;
        self.sender.close();
    }
}

impl LinkTransport for HostedLinkTransport {
    fn send(&mut self, message: LinkMessage) -> Result<(), TransportError> {
        if !self.connected {
            return Err(TransportError::NotConnected);
        }
        let frame = self.codec.encode(&message)?;
        let mut envelope = Vec::with_capacity(SESSION_ID_BYTES + frame.len());
        envelope.extend_from_slice(self.session_id.as_bytes());
        envelope.extend_from_slice(&frame);
        self.sender.send(WsMessage::Binary(envelope));
        Ok(())
    }

    fn poll(&mut self) -> Result<Vec<LinkMessage>, TransportError> {
        if !self.connected {
            return Err(TransportError::NotConnected);
        }
        let mut messages = Vec::new();
        while let Some(event) = self.receiver.try_recv() {
            match event {
                WsEvent::Message(WsMessage::Binary(envelope)) => {
                    if envelope.len() <= SESSION_ID_BYTES {
                        return Err(hosted_transport_error("binary relay frame is truncated"));
                    }
                    let relayed_session = Uuid::from_slice(&envelope[..SESSION_ID_BYTES])
                        .map_err(|error| hosted_transport_error(error.to_string()))?;
                    if relayed_session != self.session_id {
                        return Err(hosted_transport_error(
                            "binary relay session does not match",
                        ));
                    }
                    messages.push(self.codec.decode(&envelope[SESSION_ID_BYTES..])?);
                }
                WsEvent::Message(WsMessage::Text(text)) => {
                    let message = decode_server_message(&text)
                        .map_err(|error| hosted_transport_error(error.to_string()))?;
                    if self.server_messages.len() >= MAX_PENDING_MESSAGES {
                        return Err(hosted_transport_error(
                            "undrained hosted server message queue is full",
                        ));
                    }
                    self.server_messages.push_back(message);
                }
                WsEvent::Message(WsMessage::Ping(payload)) => {
                    self.sender.send(WsMessage::Pong(payload));
                }
                WsEvent::Error(message) => return Err(hosted_transport_error(message)),
                WsEvent::Closed => {
                    self.connected = false;
                    return Err(TransportError::NotConnected);
                }
                _ => {}
            }
        }
        Ok(messages)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostedLinkSessionEvent {
    Endpoint(LinkEndpointEvent),
    GameplayReady,
}

pub struct HostedLinkSession {
    endpoint: LinkEndpoint<HostedLinkTransport>,
    local_checkpoint: SessionSaveCheckpointFrame,
    checkpoint_sent: bool,
    gameplay_ready_emitted: bool,
}

impl HostedLinkSession {
    pub fn new(
        connection: HostedConnection,
        server_session_id: Uuid,
        local_hello: LinkHello,
        local_checkpoint: SessionSaveCheckpointFrame,
    ) -> Result<Self, EndpointError> {
        validate_local_session_bootstrap(&local_hello, &local_checkpoint)?;
        let transport = HostedLinkTransport::from_connection(
            connection,
            server_session_id,
            local_hello.session().clone(),
        )?;
        let mut endpoint = LinkEndpoint::new(transport, local_hello)?;
        endpoint.send_hello()?;
        Ok(Self {
            endpoint,
            local_checkpoint,
            checkpoint_sent: false,
            gameplay_ready_emitted: false,
        })
    }

    pub fn is_ready_for_gameplay(&self) -> bool {
        self.endpoint.is_ready_for_gameplay()
    }

    pub fn send(&mut self, message: LinkMessage) -> Result<(), EndpointError> {
        self.endpoint.send(message)
    }

    pub fn update_presence(
        &mut self,
        map: impl Into<String>,
        tile_x: i32,
        tile_y: i32,
        direction: impl Into<String>,
    ) -> Result<(), TransportError> {
        self.endpoint
            .transport_mut()
            .send_protocol(ClientMessage::Presence {
                map: map.into(),
                tile_x,
                tile_y,
                direction: direction.into(),
            })
    }

    pub fn send_social(&mut self, message: ClientMessage) -> Result<(), TransportError> {
        if !matches!(
            &message,
            ClientMessage::SocialList { .. }
                | ClientMessage::LinkList { .. }
                | ClientMessage::Leaderboard { .. }
                | ClientMessage::GameStats { .. }
                | ClientMessage::TradeCompleted { .. }
                | ClientMessage::Chat { .. }
                | ClientMessage::ChatJoin { .. }
                | ClientMessage::ChatLeave { .. }
        ) {
            return Err(hosted_transport_error(
                "only chat messages may use the social transport",
            ));
        }
        self.endpoint.transport_mut().send_protocol(message)
    }

    pub fn drain_server_messages(&mut self) -> Vec<ServerMessage> {
        self.endpoint.transport_mut().drain_server_messages()
    }

    pub fn report_result(&mut self, outcome: MatchOutcome) -> Result<(), TransportError> {
        let session_id = self.endpoint.transport().session_id;
        self.endpoint
            .transport_mut()
            .send_protocol(ClientMessage::Result {
                session_id,
                outcome,
            })
    }

    pub fn poll(&mut self) -> Result<Vec<HostedLinkSessionEvent>, EndpointError> {
        let mut events = self
            .endpoint
            .poll()?
            .into_iter()
            .map(HostedLinkSessionEvent::Endpoint)
            .collect::<Vec<_>>();
        if self.endpoint.is_ready() && !self.checkpoint_sent {
            self.endpoint.send(LinkMessage::SessionSaveCheckpoint(
                self.local_checkpoint.clone(),
            ))?;
            self.checkpoint_sent = true;
        }
        if self.endpoint.is_ready_for_gameplay() && !self.gameplay_ready_emitted {
            self.gameplay_ready_emitted = true;
            events.push(HostedLinkSessionEvent::GameplayReady);
        }
        Ok(events)
    }

    pub fn disconnect(&mut self) {
        self.endpoint.transport_mut().disconnect();
    }
}

fn authenticated_url(
    mut url: String,
    token: Option<&str>,
) -> Result<String, HostedConnectionError> {
    if !url.starts_with("ws://") && !url.starts_with("wss://") {
        return Err(HostedConnectionError::InvalidUrl(
            "URL must start with ws:// or wss://".into(),
        ));
    }
    let authority = url
        .split_once("://")
        .expect("scheme checked")
        .1
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    if authority.is_empty()
        || authority.contains('@')
        || url.contains('#')
        || url.chars().any(char::is_whitespace)
    {
        return Err(HostedConnectionError::InvalidUrl(
            "URL must have a host and no embedded credentials, fragment or whitespace".into(),
        ));
    }
    if let Some(token) = token.filter(|value| !value.is_empty()) {
        if !token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~'))
        {
            return Err(HostedConnectionError::InvalidUrl(
                "token contains characters that require URL encoding".into(),
            ));
        }
        if url.split_once('?').is_some_and(|(_, query)| {
            query
                .split('&')
                .any(|part| part.split('=').next() == Some("token"))
        }) {
            return Err(HostedConnectionError::InvalidUrl(
                "URL already contains an authentication token".into(),
            ));
        }
        url.push(if url.contains('?') { '&' } else { '?' });
        url.push_str("token=");
        url.push_str(token);
    }
    Ok(url)
}

fn hosted_transport_error(message: impl Into<String>) -> TransportError {
    TransportError::Hosted {
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_safe_browser_authentication_token() {
        assert_eq!(
            authenticated_url("ws://localhost/v1/ws".into(), Some("abc-123")).unwrap(),
            "ws://localhost/v1/ws?token=abc-123"
        );
        assert!(authenticated_url("http://localhost".into(), None).is_err());
        assert!(authenticated_url("wss://example/ws".into(), Some("bad token")).is_err());
    }

    #[test]
    fn rejects_ambiguous_authentication_urls() {
        for url in [
            "wss://",
            "wss://?token=x",
            "wss://user:secret@host/ws",
            "wss://host/ws#token",
            "wss://host/ white",
        ] {
            assert!(
                authenticated_url(url.into(), Some("safe-token")).is_err(),
                "{url}"
            );
        }
        assert!(authenticated_url("wss://host/ws?token=old".into(), Some("new")).is_err());
        assert_eq!(
            authenticated_url("wss://host/ws?world=main".into(), Some("new")).unwrap(),
            "wss://host/ws?world=main&token=new"
        );
    }

    #[test]
    fn startup_buffer_coalesces_positions_without_losing_commands() {
        let mut queue = VecDeque::new();
        let presence = |x| ClientMessage::Presence {
            map: "town".into(),
            tile_x: x,
            tile_y: 0,
            direction: "down".into(),
        };
        enqueue_pending(&mut queue, presence(0)).unwrap();
        enqueue_pending(&mut queue, presence(1)).unwrap();
        assert_eq!(queue.len(), 1);
        enqueue_pending(&mut queue, ClientMessage::QueueLeave).unwrap();
        enqueue_pending(&mut queue, presence(2)).unwrap();
        enqueue_pending(&mut queue, presence(3)).unwrap();
        assert_eq!(queue.len(), 3);
        assert!(matches!(
            queue[0],
            ClientMessage::Presence { tile_x: 1, .. }
        ));
        assert!(matches!(queue[1], ClientMessage::QueueLeave));
        assert!(matches!(
            queue[2],
            ClientMessage::Presence { tile_x: 3, .. }
        ));
        while queue.len() < MAX_PENDING_MESSAGES {
            enqueue_pending(&mut queue, ClientMessage::Ping { nonce: 1 }).unwrap();
        }
        assert!(matches!(
            enqueue_pending(&mut queue, ClientMessage::QueueLeave),
            Err(HostedConnectionError::PendingQueueFull)
        ));
        assert_eq!(queue.len(), MAX_PENDING_MESSAGES);
    }

    #[test]
    fn oversized_commands_are_rejected_before_buffering_or_sending() {
        let mut queue = VecDeque::new();
        let oversized = ClientMessage::Chat {
            channel: "say".into(),
            target_user_id: None,
            text: "x".repeat(MAX_PROTOCOL_BYTES),
        };
        assert!(matches!(
            enqueue_pending(&mut queue, oversized),
            Err(HostedConnectionError::MessageTooLarge)
        ));
        assert!(queue.is_empty());
    }

    #[test]
    fn routine_rejections_are_delivered_without_tearing_down_the_connection() {
        for code in ["invalid_request", "chat_error", "link_error"] {
            let message = ServerMessage::Error {
                code: code.into(),
                message: "try again".into(),
            };
            assert_eq!(
                decode_server_message(&serde_json::to_string(&message).unwrap()).unwrap(),
                message
            );
        }
        assert!(
            decode_server_message(
                r#"{"type":"error","code":"identity_mismatch","message":"denied"}"#
            )
            .is_err()
        );
    }
}
