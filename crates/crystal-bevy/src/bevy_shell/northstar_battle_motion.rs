//! Native-pixel gestures shared by the 2D battle and painted replay.
//! The graphical client also animates intact Minnesota battler pictures.

mod battler;
mod eyes;
mod impact;
mod poses;

use bevy::prelude::Vec3;

pub(super) use battler::{Battler, animate};
pub(super) use impact::{Element, Impact};

use super::{
    SOURCE_TILE_SIZE, TILE_SIZE, VisibleMoveAnimation, VisibleMoveBgEvent,
    VisibleMoveObjectCommand, target_player_for_effect, visible_battle_anim_sine,
};

const PREFIX: &str = "BATTLE_BG_EFFECT_NORTHSTAR_";

// Equally spaced poses from rest through anticipation, release and recovery.
// Positive X and Y move toward the opponent from the player's side.
fn poses(gesture: &str) -> Option<[(i32, i32); 7]> {
    Some(match gesture {
        "STRIKE" => [(0, 0), (-2, 0), (-2, -1), (4, 2), (5, 2), (2, 0), (0, 0)],
        "CAST" => [(0, 0), (0, 2), (1, 3), (2, 3), (-2, 1), (-1, 0), (0, 0)],
        "PUSH" => [(0, 0), (0, -1), (0, 1), (0, 3), (0, 2), (0, 1), (0, 0)],
        "ARC" => [(0, 0), (-1, -1), (0, 3), (3, 6), (5, 4), (2, 1), (0, 0)],
        "STAMP" => [(0, 0), (-1, 2), (0, 5), (1, 5), (2, -1), (1, 1), (0, 0)],
        "BRACE" => [(0, 0), (-2, 1), (-2, 1), (1, -1), (1, -1), (0, 0), (0, 0)],
        "CALL" => [(0, 0), (-1, 1), (3, 2), (0, 0), (2, 1), (1, 0), (0, 0)],
        "RISE" => [(0, 0), (0, -1), (0, 2), (0, 4), (0, 4), (0, 2), (0, 0)],
        "DRAW" => [(0, 0), (2, 1), (3, 1), (1, 2), (-2, 2), (-1, 1), (0, 0)],
        "SWAY" => [(0, 0), (-2, 1), (-2, 2), (0, 3), (2, 2), (1, 1), (0, 0)],
        _ => return None,
    })
}

fn sample(gesture: &str, age: u16, duration: u16, strength: u8) -> (i32, i32) {
    if age >= duration {
        return (0, 0);
    }
    let Some(track) = poses(gesture) else {
        return (0, 0);
    };
    let at = usize::from(age) * (track.len() - 1);
    let segment = at / usize::from(duration);
    let fraction = (at % usize::from(duration)) as f32 / f32::from(duration);
    let (x, y) = track[segment];
    let (next_x, next_y) = track[segment + 1];
    let interpolate = |a: i32, b: i32| {
        let position = a as f32 + (b - a) as f32 * fraction;
        (position * f32::from(strength.min(4)) / 3.0).round() as i32
    };
    (interpolate(x, next_x), interpolate(y, next_y))
}

// Keep the same presentation through recovery, even after the gesture returns
// to rest. A longer running background effect can still be active then.
pub(super) fn gesture(animation: &VisibleMoveAnimation) -> Option<(&VisibleMoveBgEvent, &str)> {
    animation.bg_events.iter().rev().find_map(|event| {
        let name = event.effect_id.strip_prefix(PREFIX)?;
        (event.frame <= animation.frame && poses(name).is_some()).then_some((event, name))
    })
}

/// Sample a targeted vertical ripple in the receiving battler's picture bank.
/// Keep the authored phase advance per tick and the two-pixel peak. Advancing
/// more than four of the 64 phases per row can stretch one row across five.
pub(super) fn vertical_wave(
    animation: &VisibleMoveAnimation,
    effect: &VisibleMoveBgEvent,
) -> Option<[i8; 0x5f]> {
    gesture(animation)?;
    if !matches!(
        effect.target.as_str(),
        "BG_EFFECT_USER" | "BG_EFFECT_TARGET"
    ) {
        return None;
    }
    let (top, bottom) = if target_player_for_effect(animation, effect) {
        (48, 95)
    } else {
        (0, 55)
    };
    let age = animation.frame.saturating_sub(effect.frame);
    let phase = (age as u8).wrapping_mul(effect.param);
    Some(std::array::from_fn(|line| {
        if !(top..=bottom).contains(&line) {
            return 0;
        }
        // Ease into the fixed edges, including the backpic's last line
        // just outside the scroll buffer. Never sample past either edge.
        let edge = (line - top).min(bottom - line);
        let radius = (edge / 2).min(2) as u8;
        let angle = phase.wrapping_add((line as u8).wrapping_mul(effect.param.min(4)));
        visible_battle_anim_sine(angle, 2).clamp(-i32::from(radius), i32::from(radius)) as i8
    }))
}

pub(super) fn apply(animation: &VisibleMoveAnimation, player: &mut Vec3, enemy: &mut Vec3) {
    let Some((cue, gesture)) = gesture(animation) else {
        return;
    };
    let end = animation.total_frames.saturating_sub(1);
    let remaining = end.saturating_sub(animation.frame);
    if remaining == 0 {
        return;
    }
    let (user, target, facing) = if animation.player_move {
        (player, enemy, 1.0)
    } else {
        (enemy, player, -1.0)
    };
    let scale = TILE_SIZE / SOURCE_TILE_SIZE as f32;
    let (x, y) = sample(
        gesture,
        animation.frame - cue.frame,
        cue.duration.min(end.saturating_sub(cue.frame)),
        cue.param,
    );
    let lakelight = crystal_assets::LAKELIGHT_MOVES.contains(&animation.move_id.as_str());
    *user += facing_offset(x, y, animation.player_move, lakelight) * scale;

    // Respond only to the original script's actual far-side hit stars. A second
    // strike restarts the recoil rather than accumulating displacement. Close
    // with a slight rebound, limited by the time left before anim_ret.
    const RECOIL: [i32; 9] = [1, 3, 3, 2, 1, 0, -1, -1, 0];
    if let Some(age) = hit_age(animation, cue.frame)
        && let Some(&kick) = RECOIL.get(age)
    {
        target.x += kick.min(i32::from(remaining)) as f32 * facing * scale;
    }
}

fn hit_age(animation: &VisibleMoveAnimation, start: u16) -> Option<usize> {
    animation.object_events.iter().rev().find_map(|event| {
        if !(start..=animation.frame).contains(&event.frame) {
            return None;
        }
        match &event.command {
            VisibleMoveObjectCommand::Spawn { object_id, x, .. }
                if *x >= 96 && object_id.starts_with("BATTLE_ANIM_OBJ_HIT") =>
            {
                Some(usize::from(animation.frame - event.frame))
            }
            _ => None,
        }
    })
}

fn facing_offset(x: i32, y: i32, player_move: bool, lakelight: bool) -> Vec3 {
    if player_move {
        Vec3::new(x as f32, y as f32, 0.0)
    } else if !lakelight {
        // Existing gestures only mirror their horizontal displacement.
        Vec3::new(-x as f32, y as f32, 0.0)
    } else {
        // The front portrait starts at the top edge. Mirror the forward
        // arc into the field and keep its anticipation on that baseline.
        Vec3::new(-x as f32, -y.max(0) as f32, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{facing_offset, sample};

    #[test]
    fn gestures_recover_and_stay_within_one_tile() {
        for gesture in [
            "STRIKE", "CAST", "PUSH", "ARC", "STAMP", "BRACE", "CALL", "RISE", "DRAW", "SWAY",
        ] {
            assert_eq!(sample(gesture, 0, 0, 4), (0, 0));
            for strength in 2..=4 {
                let track = (0..=18)
                    .map(|age| sample(gesture, age, 18, strength))
                    .collect::<Vec<_>>();
                assert_eq!(track[0], (0, 0));
                assert_eq!(track[18], (0, 0));
                assert!(track.iter().any(|&pose| pose != (0, 0)), "{gesture}");
                for &(x, y) in &track {
                    let front = facing_offset(x, y, false, true);
                    assert!((-8.0..=0.0).contains(&front.y), "{gesture}");
                    assert_eq!(front.x, -facing_offset(x, y, true, true).x);
                }
                assert!(
                    track
                        .iter()
                        .all(|(x, y)| x.abs() <= 7 && (-1..=8).contains(y))
                );
            }
        }
    }
}
