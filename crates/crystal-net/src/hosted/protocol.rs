//! Message types shared by the server and game clients.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Version 2 adds channeled chat and explicit invitation cancellation.
pub const PROTOCOL_VERSION: u16 = 2;
pub const MAX_RELAY_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModpackIdentity {
    pub id: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldIdentity {
    pub world_id: String,
    pub modpack: ModpackIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientIdentity {
    pub user_id: String,
    pub display_name: String,
    pub world: WorldIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchMode {
    Battle,
    Trade,
    TimeCapsule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchOutcome {
    Local,
    Remote,
    Draw,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientMessage {
    SetProfile {
        display_name: String,
        player_gender: u8,
    },
    SocialList {
        query: String,
        offset: usize,
    },
    /// Browse trainers in this world who are accepting remote invitations.
    LinkList {
        offset: usize,
    },
    /// Advertise one link mode for five minutes, or withdraw with `None`.
    LinkOffer {
        kind: Option<MatchMode>,
    },
    /// Invite a listed trainer. The server verifies the listing and mode.
    LinkRequest {
        target_user_id: String,
        kind: MatchMode,
    },
    Leaderboard {
        metric: String,
        offset: usize,
    },
    GameStats {
        pve_battles: u64,
        pve_wins: u64,
        party_level: u16,
    },
    TradeCompleted {
        trade_id: String,
    },
    Hello {
        protocol_version: u16,
        identity: ClientIdentity,
    },
    Presence {
        map: String,
        tile_x: i32,
        tile_y: i32,
        direction: String,
    },
    Chat {
        channel: String,
        target_user_id: Option<String>,
        text: String,
    },
    ChatJoin {
        channel: String,
    },
    ChatLeave {
        channel: String,
    },
    QueueJoin {
        mode: MatchMode,
        rating: i32,
        rating_range: u32,
    },
    QueueLeave,
    Relay {
        session_id: Uuid,
        payload: serde_json::Value,
    },
    InteractionRequest {
        target_user_id: String,
        kind: MatchMode,
    },
    InteractionCancel,
    InteractionResponse {
        request_id: Uuid,
        target_user_id: String,
        accepted: bool,
    },
    Result {
        session_id: Uuid,
        outcome: MatchOutcome,
    },
    Ping {
        nonce: u64,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LeaderboardStats {
    pub pvp_battles: u64,
    pub pvp_wins: u64,
    pub pve_battles: u64,
    pub pve_wins: u64,
    pub trades: u64,
    pub party_level: u16,
}
impl LeaderboardStats {
    pub fn score(&self, metric: &str) -> Option<u64> {
        Some(match metric {
            "pvp_wins" => self.pvp_wins,
            "pvp_battles" => self.pvp_battles,
            "pve_wins" => self.pve_wins,
            "pve_battles" => self.pve_battles,
            "trades" => self.trades,
            "party_level" => u64::from(self.party_level),
            _ => return None,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: usize,
    pub user_id: String,
    pub display_name: String,
    pub online: bool,
    pub value: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialUser {
    pub user_id: String,
    pub display_name: String,
    pub online: bool,
}

/// A temporary, opt-in listing. Trainers' locations stay private.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkListing {
    pub user_id: String,
    pub display_name: String,
    pub kind: MatchMode,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Leaderboard {
        metric: String,
        offset: usize,
        total: usize,
        entries: Vec<LeaderboardEntry>,
    },
    SocialUsers {
        query: String,
        offset: usize,
        total: usize,
        users: Vec<SocialUser>,
    },
    /// One page of other trainers' offers and the caller's own advertised mode.
    LinkBoard {
        offset: usize,
        total: usize,
        own: Option<MatchMode>,
        offers: Vec<LinkListing>,
    },
    Welcome {
        protocol_version: u16,
        connection_id: Uuid,
    },
    Presence {
        user_id: String,
        display_name: String,
        #[serde(default)]
        player_gender: u8,
        map: String,
        tile_x: i32,
        tile_y: i32,
        direction: String,
    },
    PresenceLeft {
        user_id: String,
    },
    Chat {
        channel: String,
        from_user_id: String,
        from_display_name: String,
        target_user_id: Option<String>,
        text: String,
    },
    ChatChannels {
        channels: Vec<String>,
    },
    QueueJoined {
        mode: MatchMode,
    },
    QueueLeft,
    MatchFound {
        session_id: Uuid,
        mode: MatchMode,
        opponent_user_id: String,
        opponent_display_name: String,
        is_host: bool,
    },
    Relay {
        session_id: Uuid,
        from_user_id: String,
        payload: serde_json::Value,
    },
    InteractionRequest {
        request_id: Uuid,
        from_user_id: String,
        from_display_name: String,
        kind: MatchMode,
    },
    InteractionResponse {
        request_id: Uuid,
        from_user_id: String,
        accepted: bool,
    },
    ResultPending {
        session_id: Uuid,
    },
    ResultSettled {
        session_id: Uuid,
        winner_user_id: Option<String>,
        ranked: bool,
    },
    Pong {
        nonce: u64,
    },
    Error {
        code: String,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_json_is_stable() {
        let message = ClientMessage::QueueJoin {
            mode: MatchMode::Trade,
            rating: 1000,
            rating_range: 50,
        };
        assert_eq!(
            serde_json::to_value(message).unwrap(),
            serde_json::json!({
                "type": "queue_join",
                "mode": "trade",
                "rating": 1000,
                "rating_range": 50
            })
        );
    }

    #[test]
    fn social_messages_round_trip_and_cannot_forge_sender_identity() {
        let message = ClientMessage::Chat {
            channel: "whisper".into(),
            target_user_id: Some("player-2".into()),
            text: "Hello".into(),
        };
        assert_eq!(
            serde_json::from_str::<ClientMessage>(&serde_json::to_string(&message).unwrap())
                .unwrap(),
            message
        );
        assert!(serde_json::from_str::<ClientMessage>(r#"{"type":"chat","channel":"say","target_user_id":null,"text":"Hello","from_user_id":"someone-else"}"#).is_err());
    }
}
