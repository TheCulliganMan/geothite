//! Use the same ball in the Pack, the capture animation and later send-outs.

use crate::RuntimeShellSnapshot;
use crate::core::battle::turn::BattleSide;

use super::{VisibleCaptureAnimation, ball_art};

pub(super) fn send_out_ball(snapshot: &RuntimeShellSnapshot, side: BattleSide) -> &str {
    let Some(battle) = snapshot.battle.as_ref() else {
        return "POKE_BALL";
    };
    match side {
        BattleSide::Enemy => battle.enemy_pokemon.capture_ball_id(),
        BattleSide::Player => battle
            .active_player_party_index
            .and_then(|active| {
                snapshot
                    .party
                    .slots
                    .iter()
                    .find(|slot| slot.index == active)
            })
            .map_or("POKE_BALL", |slot| slot.pokemon.capture_ball_id()),
    }
}

/// Place a ball icon on a 160-pixel-wide Pack page, preserving the row background.
pub(super) fn icon(pixels: &mut [u8], ball: &str, left: usize, top: usize, size: usize) {
    for y in 0..size {
        for x in 0..size {
            let texel = |n| (n * 16 + 8) / size;
            let color = ball_art::shell_pixel(ball, texel(x), texel(y));
            if color[3] != 0 {
                let start = ((top + y) * 160 + left + x) * 4;
                pixels[start..start + 4].copy_from_slice(&color);
            }
        }
    }
}

/// Keep the split shell two pixels above the player name at LCD row 56.
/// The Master Ball follows a lower arc, so use the actual frame bounds
/// once the ball opens. Leave the flight and bounce timing to the VM.
pub(super) fn classic_top(
    capture: &VisibleCaptureAnimation,
    object: &str,
    top: f32,
    height: f32,
) -> f32 {
    let lifted = top - 4.0;
    match object {
        "BATTLE_ANIM_OBJ_POKE_BALL" if capture.frame >= capture.opening_lid_frame() => {
            lifted.min(54.0 - height)
        }
        "BATTLE_ANIM_OBJ_POKE_BALL" | "BATTLE_ANIM_OBJ_MASTER_BALL_SPARKLE" => lifted,
        // The source puff starts at the base. Center it in the open shell.
        "BATTLE_ANIM_OBJ_BALL_POOF" => 32.0 - height * 0.5,
        _ => top,
    }
}

/// The object's tile bank selects a closed, tilted or split shell. Keep the
/// interpreter's actual coordinates, row masks, movement and lid timing.
#[derive(Clone, Copy)]
pub(super) enum Shell {
    Closed,
    Tilted { right: bool },
    Lid,
    Base,
}

impl Shell {
    pub(super) fn from_frame(object: &str, tile_offset: i64, flipped: bool) -> Option<Self> {
        if !matches!(
            object,
            "BATTLE_ANIM_OBJ_POKE_BALL" | "BATTLE_ANIM_OBJ_POKE_BALL_BLOCKED"
        ) {
            return None;
        }
        match tile_offset {
            0 => Some(Self::Closed),
            2 => Some(Self::Tilted { right: flipped }),
            6 => Some(Self::Lid),
            7 => Some(Self::Base),
            _ => None,
        }
    }

    pub(super) fn pixel(self, ball: &str, x: i32, y: i32) -> [u8; 4] {
        let (u, v) = match self {
            Self::Closed => (x + 8, y + 8),
            Self::Lid => (x + 8, y + 4),
            Self::Base => (x + 8, y + 12),
            Self::Tilted { right } => {
                // Rotate around the center between the four middle texels.
                // The opposite wobble keeps asymmetric markings readable.
                let (x, y) = (2 * x + 1, 2 * y + 1);
                let sin = if right { 98 } else { -98 };
                let cos = 237; // cos(22.5°) in 8-bit fixed point
                (
                    (cos * x + sin * y).div_euclid(512) + 8,
                    (cos * y - sin * x).div_euclid(512) + 8,
                )
            }
        };
        if (0..16).contains(&u) && (0..16).contains(&v) {
            ball_art::shell_pixel(ball, u as usize, v as usize)
        } else {
            [0; 4]
        }
    }
}
