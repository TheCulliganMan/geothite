//! The shared hosted protocol is always available. The default `hosted-client`
//! feature adds outgoing WebSocket connections and link sessions.

#[cfg(feature = "hosted-client")]
mod client;
mod protocol;

#[cfg(feature = "hosted-client")]
pub use client::{
    HostedConnection, HostedConnectionError, HostedLinkSession, HostedLinkSessionEvent,
    HostedLinkTransport,
};
pub use protocol::{
    ClientIdentity, ClientMessage, LeaderboardEntry, LeaderboardStats, LinkListing, MAX_RELAY_BYTES,
    MatchMode, MatchOutcome, ModpackIdentity, PROTOCOL_VERSION, ServerMessage, SocialUser,
    WorldIdentity,
};
