use super::*;

fn validate_channel(channel: &str) -> Result<(), String> {
    if matches!(channel, "say" | "general" | "trade" | "lfg" | "whisper") {
        return Ok(());
    }
    let name = channel
        .strip_prefix("custom:")
        .ok_or("unknown chat channel")?;
    if name.is_empty()
        || name.len() > 24
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(
            "custom channel names must contain 1–24 lowercase letters, digits or hyphens".into(),
        );
    }
    Ok(())
}

impl Hub {
    pub(super) fn chat_membership(
        &mut self,
        id: Uuid,
        channel: String,
        join: bool,
    ) -> Result<Vec<Delivery>, String> {
        validate_channel(&channel)?;
        if matches!(channel.as_str(), "say" | "whisper") {
            return Err("say and whisper do not require channel membership".into());
        }
        let client = self.clients.get_mut(&id).expect("registered client");
        if join {
            if client.chat_channels.len() >= 12 && !client.chat_channels.contains(&channel) {
                return Err("you may join at most 12 channels".into());
            }
            client.chat_channels.insert(channel);
        } else {
            client.chat_channels.remove(&channel);
        }
        let mut channels = client.chat_channels.iter().cloned().collect::<Vec<_>>();
        channels.sort();
        Ok(vec![deliver(id, ServerMessage::ChatChannels { channels })])
    }

    pub(super) fn chat(
        &mut self,
        id: Uuid,
        channel: String,
        target: Option<String>,
        text: String,
    ) -> Result<Vec<Delivery>, String> {
        validate_channel(&channel)?;
        let text = text.trim();
        if text.is_empty() || text.chars().count() > 280 || text.chars().any(char::is_control) {
            return Err("chat must contain 1–280 characters without control characters".into());
        }
        if (channel == "whisper") != target.is_some() {
            return Err("only whispers require a target player ID".into());
        }
        let sender = self.clients.get(&id).expect("registered client");
        if !matches!(channel.as_str(), "say" | "whisper")
            && !sender.chat_channels.contains(&channel)
        {
            return Err("join that channel before speaking".into());
        }
        let whisper = if let Some(user) = &target {
            if !self.listed(&sender.identity.user_id, user) {
                return Err("whisper target is offline".into());
            }
            let peer = self
                .users
                .get(user)
                .copied()
                .ok_or("whisper target is offline")?;
            if self.clients[&peer].identity.world != sender.identity.world {
                return Err("whisper target is in a different world or modpack".into());
            }
            Some(peer)
        } else {
            None
        };
        if matches!(channel.as_str(), "say" | "general") && sender.presence.is_none() {
            return Err("enter the world before using local chat".into());
        }
        let candidates = match channel.as_str() {
            "whisper" => [Some(id), whisper]
                .into_iter()
                .flatten()
                .collect::<HashSet<_>>(),
            "say" => {
                let presence = sender
                    .presence
                    .as_ref()
                    .expect("local chat presence checked");
                let mut candidates =
                    self.presence_candidates(&sender.identity.world, None, presence, id);
                candidates.insert(id);
                candidates
            }
            _ => self.clients.keys().copied().collect(),
        };
        let recipients = candidates
            .into_iter()
            .filter(|peer_id| {
                let peer = &self.clients[peer_id];
                let peer_id = &peer.identity.user_id;
                let from = &sender.identity.user_id;
                if peer.identity.world != sender.identity.world
                    || self.blocked(from, peer_id)
                    || self
                        .privacy
                        .get(peer_id)
                        .is_some_and(|p| p.muted.contains(from))
                {
                    return false;
                }
                match channel.as_str() {
                    "whisper" => true,
                    "say" => sender
                        .presence
                        .as_ref()
                        .zip(peer.presence.as_ref())
                        .is_some_and(|(a, b)| presences_are_visible(a, b)),
                    "general" => {
                        peer.chat_channels.contains(&channel)
                            && sender
                                .presence
                                .as_ref()
                                .zip(peer.presence.as_ref())
                                .is_some_and(|(a, b)| a.map == b.map)
                    }
                    _ => peer.chat_channels.contains(&channel),
                }
            })
            .collect::<Vec<_>>();
        let message = ServerMessage::Chat {
            channel,
            from_user_id: sender.identity.user_id.clone(),
            from_display_name: sender.identity.display_name.clone(),
            target_user_id: target,
            text: text.into(),
        };
        Ok(recipients
            .into_iter()
            .map(|peer| deliver(peer, message.clone()))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (Hub, [Uuid; 4]) {
        let mut hub = Hub::default();
        let ids = std::array::from_fn(|_| Uuid::new_v4());
        for (n, id) in ids.iter().enumerate() {
            hub.connect(
                *id,
                ClientIdentity {
                    user_id: format!("player-{n}"),
                    display_name: format!("Trainer {n}"),
                    world: WorldIdentity {
                        world_id: if n == 3 { "other" } else { "world" }.into(),
                        modpack: ModpackIdentity {
                            id: "core".into(),
                            content_hash: "hash".into(),
                        },
                    },
                },
            )
            .unwrap();
            hub.handle(
                *id,
                ClientMessage::Presence {
                    map: if n == 2 { "elsewhere" } else { "town" }.into(),
                    tile_x: 0,
                    tile_y: 0,
                    direction: "down".into(),
                },
            );
        }
        (hub, ids)
    }

    fn send(
        hub: &mut Hub,
        id: Uuid,
        channel: &str,
        target: Option<&str>,
        text: &str,
    ) -> Vec<Delivery> {
        hub.handle(
            id,
            ClientMessage::Chat {
                channel: channel.into(),
                target_user_id: target.map(str::to_owned),
                text: text.into(),
            },
        )
    }

    #[test]
    fn block_revokes_pending_invitations_and_suppresses_contact_both_ways() {
        let (mut hub, ids) = setup();
        let invite = ClientMessage::InteractionRequest {
            target_user_id: "player-1".into(),
            kind: MatchMode::Battle,
        };
        let initial = hub.handle(ids[0], invite.clone());
        assert!(matches!(
            initial[0].message,
            ServerMessage::InteractionRequest { .. }
        ));
        let privacy = Privacy {
            blocked: HashSet::from(["player-0".to_string()]),
            ..Privacy::default()
        };
        let cancellations = hub.replace_privacy(HashMap::from([("player-1".into(), privacy)]));
        assert!(!cancellations.is_empty());
        assert!(hub.interactions.is_empty());
        assert!(matches!(
            hub.handle(ids[0], invite)[0].message,
            ServerMessage::Error { .. }
        ));
        for (sender, target) in [(0, 1), (1, 0)] {
            let contact = format!("player-{target}");
            let whisper = send(&mut hub, ids[sender], "whisper", Some(&contact), "Hello");
            assert!(matches!(whisper[0].message, ServerMessage::Error { .. }));
            assert!(
                send(&mut hub, ids[sender], "general", None, "Hello")
                    .iter()
                    .all(|delivery| delivery.connection_id != ids[target])
            );
        }
    }

    #[test]
    fn chat_scopes_and_whisper_privacy_are_enforced() {
        let (mut hub, ids) = setup();
        for (channel, expected) in [("say", 2), ("general", 2), ("trade", 3), ("lfg", 3)] {
            let result = send(&mut hub, ids[0], channel, None, "Hello!");
            assert_eq!(result.len(), expected);
            assert!(!result.iter().any(|d| d.connection_id == ids[3]));
            assert!(result.iter().all(|d| matches!(&d.message, ServerMessage::Chat { from_user_id, .. } if from_user_id == "player-0")));
        }
        let whisper = send(&mut hub, ids[0], "whisper", Some("player-2"), "Private");
        assert_eq!(whisper.len(), 2);
        assert!(
            whisper
                .iter()
                .all(|d| [ids[0], ids[2]].contains(&d.connection_id))
        );
        assert!(matches!(
            send(&mut hub, ids[1], "whisper", Some("player-3"), "No")[0].message,
            ServerMessage::Error { .. }
        ));
    }

    #[test]
    fn custom_membership_leave_and_chat_validation_work() {
        let (mut hub, ids) = setup();
        assert!(matches!(
            send(&mut hub, ids[0], "custom:friends", None, "No")[0].message,
            ServerMessage::Error { .. }
        ));
        for id in &ids[..2] {
            hub.handle(
                *id,
                ClientMessage::ChatJoin {
                    channel: "custom:friends".into(),
                },
            );
        }
        assert_eq!(
            send(&mut hub, ids[0], "custom:friends", None, "Hello").len(),
            2
        );
        hub.handle(
            ids[1],
            ClientMessage::ChatLeave {
                channel: "custom:friends".into(),
            },
        );
        assert_eq!(
            send(&mut hub, ids[0], "custom:friends", None, "Hello").len(),
            1
        );
        for n in 0..100 {
            assert!(
                send(&mut hub, ids[0], "say", None, &format!("Burst {n}"))
                    .iter()
                    .all(|delivery| matches!(delivery.message, ServerMessage::Chat { .. }))
            );
        }
        for invalid in ["", " \t ", "hello\nworld", &"a".repeat(281)] {
            assert!(matches!(
                send(&mut hub, ids[1], "say", None, invalid)[0].message,
                ServerMessage::Error { .. }
            ));
        }
    }
    #[test]
    fn local_chat_crosses_spatial_cells_without_rate_limits() {
        let (mut hub, ids) = setup();
        for (id, x) in [(ids[0], -1), (ids[1], 11)] {
            hub.handle(
                id,
                ClientMessage::Presence {
                    map: "town".into(),
                    tile_x: x,
                    tile_y: 0,
                    direction: "down".into(),
                },
            );
        }
        assert_eq!(send(&mut hub, ids[0], "say", None, "At the edge").len(), 2);
        hub.handle(
            ids[1],
            ClientMessage::Presence {
                map: "town".into(),
                tile_x: 12,
                tile_y: 0,
                direction: "down".into(),
            },
        );
        assert_eq!(send(&mut hub, ids[0], "say", None, "Outside").len(), 1);
        for n in 0..100 {
            let deliveries = send(&mut hub, ids[0], "say", None, &format!("Burst {n}"));
            assert_eq!(deliveries.len(), 1);
            assert!(matches!(deliveries[0].message, ServerMessage::Chat { .. }));
        }
        assert_eq!(
            send(&mut hub, ids[0], "whisper", Some("player-0"), "Self").len(),
            1
        );
    }
}
