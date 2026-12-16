//! Short-lived, opt-in invitations between trainers in the same hosted world.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crystal_net::hosted::{LinkListing, MatchMode, ServerMessage};
use uuid::Uuid;

use super::{ClientRecord, Delivery, Hub, InvitationSource};

const OFFER_LIFETIME: Duration = Duration::from_secs(5 * 60);
const PAGE_SIZE: usize = 100;

#[derive(Debug, Clone, Copy)]
pub(super) struct LinkOffer {
    kind: MatchMode,
    posted: Instant,
}

impl ClientRecord {
    pub(super) fn live_offer(&self) -> Option<MatchMode> {
        let offer = self.link_offer?;
        (offer.posted.elapsed() < OFFER_LIFETIME).then_some(offer.kind)
    }
}

impl Hub {
    pub(super) fn set_link_offer(
        &mut self,
        player: Uuid,
        kind: Option<MatchMode>,
    ) -> Result<Vec<Delivery>, String> {
        if kind.is_some() {
            if self.clients[&player].presence.is_none() {
                return Err("Enter the world before posting a Link Club offer.".into());
            }
            if self.active_session_for(player).is_some()
                || self
                    .queues
                    .values()
                    .flatten()
                    .any(|entry| entry.connection_id == player)
            {
                return Err("Leave matchmaking or finish your link session first.".into());
            }
        }
        let mut output = Vec::new();
        if let Some((&id, request)) = self
            .interactions
            .iter()
            .find(|(_, request)| request.from == player || request.target == player)
        {
            // Revoking an offer cannot cancel an unrelated local or outgoing invitation.
            if request.target == player
                && request.source == InvitationSource::LinkClub
                && (kind.is_none() || kind != self.clients[&player].live_offer())
            {
                output = self.cancel_interaction(id);
            } else if kind.is_some() {
                return Err("Finish your current invitation before posting a new offer.".into());
            }
        }
        let client = self.clients.get_mut(&player).expect("registered player");
        client.link_offer = kind.map(|kind| LinkOffer {
            kind,
            posted: Instant::now(),
        });
        output.push(self.link_board(player, 0));
        Ok(output)
    }

    pub(super) fn link_board(&self, player: Uuid, offset: usize) -> Delivery {
        let viewer = &self.clients[&player];
        // Queuing and starting a session consume offers. Pending invitations only
        // hide the participants until they decline, cancel or time out.
        let pending: HashSet<_> = self
            .interactions
            .values()
            .flat_map(|request| [request.from, request.target])
            .collect();
        let mut offers = Vec::new();
        for (id, client) in &self.clients {
            let Some(kind) = client.live_offer() else {
                continue;
            };
            if *id == player
                || client.identity.world != viewer.identity.world
                || self.blocked(&viewer.identity.user_id, &client.identity.user_id)
                || pending.contains(id)
            {
                continue;
            }
            offers.push(LinkListing {
                user_id: client.identity.user_id.clone(),
                display_name: client.identity.display_name.clone(),
                kind,
            });
        }
        offers.sort_by(|a, b| {
            a.display_name
                .to_lowercase()
                .cmp(&b.display_name.to_lowercase())
                .then_with(|| a.user_id.cmp(&b.user_id))
        });
        let total = offers.len();
        let offset = offset.min(total.saturating_sub(1) / PAGE_SIZE * PAGE_SIZE);
        super::deliver(
            player,
            ServerMessage::LinkBoard {
                offset,
                total,
                own: viewer.live_offer(),
                offers: offers.into_iter().skip(offset).take(PAGE_SIZE).collect(),
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_net::hosted::{ClientIdentity, ClientMessage, ModpackIdentity, WorldIdentity};

    fn join(hub: &mut Hub, name: &str, hash: &str) -> Uuid {
        let id = Uuid::new_v4();
        let identity = ClientIdentity {
            user_id: name.into(),
            display_name: name.into(),
            world: WorldIdentity {
                world_id: "main".into(),
                modpack: ModpackIdentity {
                    id: "core".into(),
                    content_hash: hash.into(),
                },
            },
        };
        hub.connect(id, identity).expect("valid trainer");
        id
    }

    fn presence(map: &str) -> ClientMessage {
        ClientMessage::Presence {
            map: map.into(),
            tile_x: 2,
            tile_y: 3,
            direction: "down".into(),
        }
    }

    fn pair() -> (Hub, Uuid, Uuid) {
        let mut hub = Hub::default();
        let a = join(&mut hub, "A", "hash");
        let b = join(&mut hub, "B", "hash");
        hub.handle(a, presence("north"));
        hub.handle(b, presence("south"));
        (hub, a, b)
    }

    fn post(kind: MatchMode) -> ClientMessage {
        ClientMessage::LinkOffer { kind: Some(kind) }
    }

    fn request(kind: MatchMode) -> ClientMessage {
        ClientMessage::LinkRequest {
            target_user_id: "B".into(),
            kind,
        }
    }

    fn invite(hub: &mut Hub, player: Uuid, kind: MatchMode) -> Uuid {
        let sent = hub.handle(player, request(kind));
        assert_eq!(sent.len(), 1);
        let ServerMessage::InteractionRequest { request_id, .. } = sent[0].message else {
            panic!("expected invitation, got {sent:?}");
        };
        request_id
    }

    fn accept(request_id: Uuid) -> ClientMessage {
        ClientMessage::InteractionResponse {
            request_id,
            target_user_id: "A".into(),
            accepted: true,
        }
    }

    #[test]
    fn only_live_matching_offers_allow_remote_invitations() {
        for kind in [MatchMode::Battle, MatchMode::Trade, MatchMode::TimeCapsule] {
            let (mut hub, a, b) = pair();
            let other = join(&mut hub, "C", "different");
            hub.handle(other, presence("south"));
            let missing = hub.handle(a, request(kind));
            assert!(matches!(
                &missing[0].message,
                ServerMessage::Error { code, .. } if code == "invalid_request"
            ));
            hub.handle(b, post(kind));
            let nearby = ClientMessage::InteractionRequest {
                target_user_id: "B".into(),
                kind,
            };
            for (id, message) in [(a, nearby), (b, request(kind)), (other, request(kind))] {
                assert!(matches!(
                    hub.handle(id, message)[0].message,
                    ServerMessage::Error { .. }
                ));
            }
            assert!(matches!(
                hub.link_board(other, 0).message,
                ServerMessage::LinkBoard { total: 0, .. }
            ));
            let board = hub.handle(a, post(kind));
            let ServerMessage::LinkBoard {
                own, total, offers, ..
            } = &board[0].message
            else {
                panic!("expected Link Club board");
            };
            assert_eq!(*own, Some(kind));
            assert_eq!(*total, 1);
            assert_eq!(offers[0].user_id, "B");
            assert_eq!(offers[0].kind, kind);
            let id = invite(&mut hub, a, kind);
            assert!(hub.sessions.is_empty(), "no automatic match");
            assert!(hub.handle(a, presence("west")).is_empty());
            assert!(matches!(
                hub.link_board(a, 0).message,
                ServerMessage::LinkBoard { total: 0, .. }
            ));
            let matched = hub.handle(b, accept(id));
            let session = hub.active_session_for(a).expect("accepted match");
            for player in [a, b] {
                assert!(matched.iter().any(|delivery| {
                    delivery.connection_id == player
                        && matches!(
                            delivery.message,
                            ServerMessage::MatchFound { mode, session_id, .. }
                                if mode == kind && session_id == session
                        )
                }));
            }
            assert_eq!(hub.active_session_for(b), Some(session));
            assert!(!hub.sessions[&session].ranked);
            assert!(hub.clients[&a].live_offer().is_none());
            assert!(hub.clients[&b].live_offer().is_none());
            assert!(matches!(
                &hub.handle(b, post(kind))[0].message,
                ServerMessage::Error { code, .. } if code == "link_error"
            ));
        }
    }

    #[test]
    fn changes_withdrawal_and_expiry_revoke_pending_consent() {
        let (mut hub, a, b) = pair();
        hub.handle(b, post(MatchMode::Trade));
        assert!(matches!(
            hub.handle(a, request(MatchMode::Battle))[0].message,
            ServerMessage::Error { .. }
        ));
        for action in [
            post(MatchMode::Battle),
            ClientMessage::LinkOffer { kind: None },
        ] {
            let kind = hub.clients[&b].live_offer().expect("published offer");
            let id = invite(&mut hub, a, kind);
            let revoked = hub.handle(b, action);
            for player in [a, b] {
                assert!(revoked.iter().any(|delivery| {
                    delivery.connection_id == player
                        && matches!(
                            delivery.message,
                            ServerMessage::InteractionResponse { request_id, accepted: false, .. }
                                if request_id == id
                        )
                }));
            }
            assert!(matches!(
                hub.handle(b, accept(id))[0].message,
                ServerMessage::Error { .. }
            ));
            assert!(hub.sessions.is_empty());
        }
        hub.handle(b, post(MatchMode::Trade));
        let id = invite(&mut hub, a, MatchMode::Trade);
        let client = hub.clients.get_mut(&b).expect("trainer B");
        client.link_offer.as_mut().expect("trade offer").posted -= OFFER_LIFETIME;
        assert_eq!(hub.handle(b, accept(id)).len(), 2);
        assert!(hub.sessions.is_empty());
        assert!(matches!(
            hub.link_board(b, 0).message,
            ServerMessage::LinkBoard { own: None, .. }
        ));
        assert!(matches!(
            hub.handle(a, request(MatchMode::Trade))[0].message,
            ServerMessage::Error { .. }
        ));
    }

    #[test]
    fn queue_and_disconnect_consume_offers_but_local_invitations_are_independent() {
        let (mut hub, a, b) = pair();
        let c = join(&mut hub, "C", "hash");
        assert!(matches!(
            &hub.handle(c, post(MatchMode::Trade))[0].message,
            ServerMessage::Error { code, .. } if code == "link_error"
        ));
        hub.handle(b, post(MatchMode::Trade));
        hub.handle(a, presence("south"));
        hub.handle(
            a,
            ClientMessage::InteractionRequest {
                target_user_id: "B".into(),
                kind: MatchMode::Battle,
            },
        );
        hub.handle(b, ClientMessage::LinkOffer { kind: None });
        assert_eq!(hub.interactions.len(), 1);
        assert_eq!(
            hub.handle(a, presence("east")).len(),
            4,
            "two departures and two cancellations"
        );
        hub.handle(b, post(MatchMode::Trade));
        hub.join_queue(b, MatchMode::Battle, 1000, 100)
            .expect("queued");
        assert!(hub.clients[&b].live_offer().is_none());
        assert!(matches!(
            hub.handle(b, post(MatchMode::Trade))[0].message,
            ServerMessage::Error { .. }
        ));
        hub.handle(b, ClientMessage::QueueLeave);
        hub.handle(b, post(MatchMode::Trade));
        let id = invite(&mut hub, a, MatchMode::Trade);
        hub.interactions.get_mut(&id).expect("invitation").created -= Duration::from_secs(31);
        assert_eq!(hub.expire_interactions().len(), 2);
        invite(&mut hub, a, MatchMode::Trade);
        hub.disconnect(b);
        assert!(hub.interactions.is_empty());
        assert!(matches!(
            hub.link_board(a, 0).message,
            ServerMessage::LinkBoard { total: 0, .. }
        ));
    }

    #[test]
    fn board_is_stable_paged_and_excludes_self() {
        let mut hub = Hub::default();
        for i in (0..102).rev() {
            let id = join(&mut hub, &format!("trainer-{i:03}"), "hash");
            hub.handle(id, presence(&format!("map-{i}")));
            hub.handle(id, post(MatchMode::Battle));
        }
        let first = hub.users["trainer-000"];
        for (offset, start, len) in [(0, 0, 100), (100, 100, 1), (usize::MAX, 100, 1)] {
            let page = hub.handle(first, ClientMessage::LinkList { offset });
            let ServerMessage::LinkBoard {
                offset,
                total,
                offers,
                ..
            } = &page[0].message
            else {
                panic!("expected Link Club board");
            };
            assert_eq!(*offset, start);
            assert_eq!(*total, 101);
            assert_eq!(offers.len(), len);
            assert_eq!(offers[0].user_id, format!("trainer-{:03}", start + 1));
        }
    }
}
