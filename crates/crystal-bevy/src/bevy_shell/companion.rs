//! A is offered to the companion only after the normal field interaction
//! dispatch. The renderer supplies a contact, never a blocking map object.

mod reactions;

use std::sync::Arc;

use bevy::prelude::Vec2;

use crate::core::models::{Dv, Pokemon};
use crate::core::world::map::{Direction, TilePosition};

use super::{
    BevyRuntimeShell, RuntimeShellSnapshot, mark_runtime_snapshot_dirty, queue_visible_pokemon_cry,
};
use reactions::{Memory, Reaction};

#[derive(Default)]
pub(super) struct Conversation {
    pub(super) contact: Option<Contact>,
    memory: Memory,
    response: Option<Reaction>,
}

pub(super) struct Contact {
    map: Arc<str>,
    tile: TilePosition,
    direction: Direction,
    lead: Identity,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Identity {
    species: u16,
    trainer: u16,
    dvs: Dv,
    egg: bool,
}

impl From<&Pokemon> for Identity {
    fn from(lead: &Pokemon) -> Self {
        Self {
            species: lead.species.int_id,
            trainer: lead.original_trainer_id,
            dvs: lead.dvs,
            egg: lead.is_egg,
        }
    }
}

/// The head of a large model can be within reach while its feet are several
/// tiles away. Require it to be on the trainer's line, even at a path corner.
fn in_reach(direction: Direction, offset: Vec2, step: f32) -> bool {
    let (dx, dy) = direction.delta();
    let forward = Vec2::new(f32::from(dx), -f32::from(dy));
    step > 0. && forward.dot(offset) >= 0.6 * step && forward.perp_dot(offset).abs() < 0.48 * step
}

impl Contact {
    pub(super) fn visible(
        map: &Arc<str>,
        snapshot: &RuntimeShellSnapshot,
        offset: Vec2,
        step: f32,
    ) -> Option<Self> {
        let player = &snapshot.overworld;
        if snapshot.overworld_player_hidden
            || map.as_ref() != player.map_name
            || !in_reach(player.facing, offset, step)
        {
            return None;
        }
        Some(Self {
            map: Arc::clone(map),
            tile: player.tile,
            direction: player.facing,
            lead: Identity::from(&snapshot.party.slots.first()?.pokemon),
        })
    }

    fn matches(&self, snapshot: &RuntimeShellSnapshot, pokemon: &Pokemon) -> bool {
        let player = &snapshot.overworld;
        self.map.as_ref() == player.map_name
            && self.tile == player.tile
            && self.direction == player.facing
            && self.lead == Identity::from(pokemon)
    }
}

pub(super) fn talk(shell: &mut BevyRuntimeShell, snapshot: &RuntimeShellSnapshot) -> bool {
    let (Some(contact), Some(slot)) = (&shell.companion.contact, snapshot.party.slots.first())
    else {
        return false;
    };
    let lead = &slot.pokemon;
    if shell.field_notice.is_some()
        || shell.player_walk_frame_ticks != 0
        || snapshot.overworld_player_hidden
        || snapshot.battle.is_some()
        || !contact.matches(snapshot, lead)
    {
        return false;
    }
    let response = shell.companion.memory.reply(
        lead,
        &snapshot.overworld.map_name,
        snapshot.progression.time.time_of_day.as_key(),
    );
    if response.vocal {
        // A pack without a particular cry must still show an interruptible
        // exchange. Never wait for playback or grant a gameplay reward here.
        if let Err(error) = queue_visible_pokemon_cry(shell, &lead.species.id, "companion") {
            bevy::log::debug!("Companion cry unavailable: {error:#}");
        }
    }
    shell.field_notice = Some(response.text.to_owned());
    shell.companion.response = Some(response);
    mark_runtime_snapshot_dirty(shell);
    true
}

pub(super) fn active_emote(shell: &BevyRuntimeShell) -> Option<&'static str> {
    let response = shell.companion.response.as_ref()?;
    (shell.field_notice.as_deref() == Some(response.text)).then_some(response.emote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn companion_requires_a_real_turn_and_accepts_large_bodies() {
        for (direction, offset) in [
            (Direction::Down, Vec2::NEG_Y),
            (Direction::Up, Vec2::Y),
            (Direction::Left, Vec2::NEG_X),
            (Direction::Right, Vec2::X),
        ] {
            let foot = offset * 64.;
            assert!(in_reach(direction, foot, 64.));
            assert!(in_reach(direction, foot * 3., 64.));
            assert!(!in_reach(direction, -foot, 64.));
            assert!(!in_reach(direction, foot + foot.perp(), 64.));
            assert!(!in_reach(direction, Vec2::ZERO, 64.));
        }
    }
}
