//! Independent budgets keep discovery and chat from consuming gameplay capacity.
use std::time::Instant;

use crystal_web_server::hub::ClientMessage;

use super::public_site::PublicSite;

struct Bucket {
    credit: f64,
    capacity: f64,
    per_second: f64,
    last: Instant,
}

impl Bucket {
    fn new(burst: u32, per_second: f64) -> Self {
        Self {
            credit: burst.into(),
            capacity: burst.into(),
            per_second,
            last: Instant::now(),
        }
    }

    fn take(&mut self, amount: usize) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        self.credit = (self.credit + elapsed * self.per_second).min(self.capacity);
        if self.credit < amount as f64 {
            return false;
        }
        self.credit -= amount as f64;
        true
    }
}

pub(super) struct Traffic {
    messages: Bucket,
    bytes: Bucket,
    chat: Bucket,
    discovery: Bucket,
    contact: Bucket,
    profile: Bucket,
    presence: Bucket,
}

impl Traffic {
    pub(super) fn new() -> Self {
        Self {
            messages: Bucket::new(180, 90.0),
            bytes: Bucket::new(1024 * 1024, 256.0 * 1024.0),
            chat: Bucket::new(8, 1.0),
            discovery: Bucket::new(12, 2.0),
            contact: Bucket::new(5, 0.25),
            profile: Bucket::new(8, 1.0),
            presence: Bucket::new(40, 20.0),
        }
    }

    pub(super) fn frame(&mut self, size: usize) -> bool {
        self.messages.take(1) && self.bytes.take(size)
    }

    pub(super) fn action(
        &mut self,
        message: &ClientMessage,
        site: &PublicSite,
    ) -> Result<(), &'static str> {
        let budget = match message {
            ClientMessage::Chat { .. } | ClientMessage::ChatJoin { .. } => {
                if !site.chat {
                    return Err("Chat is temporarily unavailable.");
                }
                &mut self.chat
            }
            ClientMessage::SocialList { .. }
            | ClientMessage::LinkList { .. }
            | ClientMessage::Leaderboard { .. } => &mut self.discovery,
            ClientMessage::LinkRequest { .. }
            | ClientMessage::LinkOffer { kind: Some(_) }
            | ClientMessage::InteractionRequest { .. }
            | ClientMessage::QueueJoin { .. } => {
                if !site.invites {
                    return Err("Invitations are temporarily unavailable.");
                }
                &mut self.contact
            }
            ClientMessage::SetProfile { .. } | ClientMessage::GameStats { .. } => &mut self.profile,
            ClientMessage::Presence { .. } => &mut self.presence,
            _ => return Ok(()),
        };
        if !budget.take(1) {
            return Err("Too many requests. Please slow down.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_limits_cover_bytes_and_message_count() {
        let mut traffic = Traffic::new();
        assert!(!traffic.frame(1024 * 1024 + 1));
        assert!(traffic.frame(64));
        let mut bucket = Bucket::new(2, 0.0);
        assert!(bucket.take(2));
        assert!(!bucket.take(1));
        assert!(traffic.frame(64));
    }
}
