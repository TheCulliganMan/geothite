//! Field fishing uses the player's own clothes and boat. The animation only
//! follows the controller's existing cast, bite, pause and text phases.
use std::collections::HashMap;

use bevy::prelude::{Assets, Image};
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::world::map::Direction;
use image::{Rgba, RgbaImage};

use super::{
    SOURCE_TILE_SIZE, SpriteFrame, TILE_SIZE, VisibleFishingAnimation, VisibleFishingPhase,
    northstar_cast, northstar_opening,
};

const SCALE: f32 = TILE_SIZE / SOURCE_TILE_SIZE as f32;
const DARK: u32 = 0x201830;
const REED: u32 = 0xda7531;
const BRAID: u32 = 0xc5eaf2;
const GLINT: u32 = 0xfff9cf;
const CORK: u32 = 0xf44735;
const BRASS: u32 = 0xffbf42;
type Point = (i32, i32);

#[derive(Clone)]
pub(super) struct Cast {
    pub(super) actor: SpriteFrame,
    pub(super) tackle: SpriteFrame,
}

#[derive(Default)]
pub(super) struct Cache {
    identity: Option<(PlayerAppearance, Direction, bool)>,
    poses: HashMap<i8, SpriteFrame>,
    lines: HashMap<Phase, SpriteFrame>,
}

impl Cache {
    pub(super) fn pose(
        &mut self,
        look: PlayerAppearance,
        facing: Direction,
        seated: bool,
        animation: VisibleFishingAnimation,
        images: &mut Assets<Image>,
    ) -> Cast {
        let id = (look, facing, seated);
        if self.identity != Some(id) {
            self.poses.clear();
            self.lines.clear();
            self.identity = Some(id);
        }
        let phase = Phase::at(animation, northstar_opening::prefers_reduced_motion());
        let actor = self
            .poses
            .entry(phase.lean())
            .or_insert_with(|| {
                let rgba = look.angler_sprite(facing, seated, phase.lean());
                let pixels = RgbaImage::from_raw(16, 16, rgba.to_vec()).expect("16 by 16 angler");
                northstar_cast::upload(pixels, SCALE, images)
            })
            .clone();
        let tackle = self
            .lines
            .entry(phase)
            .or_insert_with(|| northstar_cast::upload(draw(facing, phase), SCALE, images))
            .clone();
        Cast { actor, tackle }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Phase {
    Cast(i32),
    Wait(i32),
    Hook(i32),
    Landed,
}

impl Phase {
    fn at(a: VisibleFishingAnimation, still: bool) -> Self {
        let frame = i32::from(a.frame);
        match a.phase {
            VisibleFishingPhase::Cast if !still && frame < 20 => Self::Cast(frame / 2),
            VisibleFishingPhase::Cast if !still => Self::Wait((frame - 20) / 3),
            VisibleFishingPhase::Hook if !still => Self::Hook(frame / 2),
            VisibleFishingPhase::Hook | VisibleFishingPhase::Pause => Self::Landed,
            VisibleFishingPhase::AwaitText if a.bite => Self::Landed,
            _ => Self::Wait(0),
        }
    }

    fn lean(self) -> i8 {
        match self {
            Self::Cast(0..=2) | Self::Landed | Self::Hook(2..=7 | 11..=14) => -1,
            Self::Cast(4..=9) | Self::Hook(_) => 1,
            _ => 0,
        }
    }
}

struct Rig(RgbaImage);

impl Rig {
    fn dot(&mut self, (x, y): Point, ink: u32, alpha: u8) {
        if let Some(pixel) = self
            .0
            .get_pixel_mut_checked((32 + x) as u32, (32 + y) as u32)
        {
            let [_, r, g, b] = ink.to_be_bytes();
            *pixel = Rgba([r, g, b, alpha]);
        }
    }
    fn line(&mut self, (x, y): Point, (u, v): Point, color: u32) {
        let count = (x - u).abs().max((y - v).abs()).max(1);
        for t in 0..=count {
            self.dot(
                (x + (u - x) * t / count, y + (v - y) * t / count),
                color,
                255,
            );
        }
    }
    fn ring(&mut self, (x, y): Point, r: i32) {
        for side in [-1, 1] {
            for i in -r..=r {
                let dy = (r * r - i * i).isqrt() / 3;
                if (i + side * r).rem_euclid(7) != 0 {
                    self.dot(
                        (x + i, y + dy * side),
                        if side > 0 { 0x247ba7 } else { 0xc0faff },
                        194,
                    );
                }
            }
        }
    }
}

fn draw(facing: Direction, phase: Phase) -> RgbaImage {
    let mut r = Rig(RgbaImage::new(64, 64));
    let lean = i32::from(phase.lean());
    let (grip, axis, water) = match facing {
        Direction::Left => ((-6 - lean, 3), (-1, 0), (-18, 4)),
        Direction::Right => ((5 + lean, 3), (1, 0), (17, 4)),
        Direction::Up => ((-6, 1 + lean), (0, -1), (0, -14)),
        Direction::Down => ((-2, 3 + 2 * lean), (0, 1), (1, 20)),
    };
    // The first ten drawings carry the cork up and forward. Only the Hook
    // phase can reveal a shadow. Nothing predicts a bite during the cast.
    let (reach, rise, bend, bob) = match phase {
        Phase::Cast(i) => {
            let k = (i - 2).max(0);
            let dx = water.0 - grip.0;
            let dy = water.1 - grip.1;
            // Cast over the outside shoulder. Keep the float and the line
            // clear of the face, even when the player wears a wide hat.
            let swing = if axis.0 == 0 { -10 } else { axis.0 * 6 };
            let tip = (
                grip.0 + dx * k / 7 + swing * (7 - k) / 7,
                grip.1 + dy * k / 7 - (7 - k) * (k + 2) / 2,
            );
            (
                [5, 4, 4, 5, 7, 9, 11, 12, 12, 11][i as usize],
                [10, 12, 14, 15, 14, 11, 7, 5, 4, 6][i as usize],
                1,
                tip,
            )
        }
        Phase::Wait(i) => (11, 7, 1, (water.0, water.1 + i / 3 % 2)),
        Phase::Hook(i) => {
            let pull = [0, 2, 4, 2, 1, 1, 0, 2][i as usize % 8];
            let dx = (7 - i).clamp(0, 7);
            for col in -4_i32..=4 {
                let h = (5 - col.abs()) / 2;
                for row in -h..=h {
                    r.dot((water.0 + dx + col, water.1 + row + 1), 0x103a60, 130);
                }
            }
            r.ring(water, 4 + i % 8);
            for s in [-1, 1] {
                r.dot((water.0 + s * (pull + 2), water.1 - 2 - pull), GLINT, 255);
                r.dot((water.0 + s * (pull + 3), water.1 - 1 - pull), BRAID, 255);
            }
            (10, 11 - pull, 3 + pull, (water.0, water.1 + pull / 2))
        }
        Phase::Landed => (8, 12, 4, water),
    };
    if let Phase::Wait(i) = phase {
        r.ring(water, 3 + i % 8);
        // The flash at the eye of the float migrates along the first
        // little wave. A second, smaller ring appears as the cork settles.
        if i % 8 >= 4 {
            r.ring(bob, 1 + i % 4);
        }
    }
    let sideways = match facing {
        Direction::Up => -5,
        Direction::Down => -11,
        _ => 0,
    };
    let tip = (
        grip.0 + axis.0 * reach + sideways,
        grip.1 + axis.1 * reach - rise,
    );
    let mut last = grip;
    for j in 1..=14 {
        let x = grip.0 + (tip.0 - grip.0) * j / 14;
        let y = grip.1 + (tip.1 - grip.1) * j / 14 - bend * j * (14 - j) / 49;
        r.line((last.0, last.1 + 1), (x, y + 1), DARK);
        r.line(last, (x, y), if j < 5 { BRASS } else { REED });
        if matches!(j, 5 | 10 | 14) {
            r.dot((x, y), DARK, 255);
        }
        last = (x, y);
    }
    // The line bows under the moving float, goes slack as it settles,
    // then straightens immediately when the player sets the hook.
    let slack = match phase {
        Phase::Cast(i) => (6 - (i - 4).abs()).max(1),
        Phase::Wait(_) => 2,
        Phase::Hook(_) | Phase::Landed => 0,
    };
    let mut previous = tip;
    for j in 1..=12 {
        let curve = slack * j * (12 - j) / 36;
        let next = (
            tip.0 + (bob.0 - tip.0) * j / 12 + curve * axis.1,
            tip.1 + (bob.1 - tip.1) * j / 12 + curve * axis.0.abs(),
        );
        r.line(previous, next, BRAID);
        previous = next;
    }
    for (dx, dy, c) in [
        (0, 1, DARK),
        (-1, 0, DARK),
        (1, 0, DARK),
        (0, 0, GLINT),
        (-1, -1, CORK),
        (0, -1, CORK),
        (1, -1, CORK),
        (0, -2, GLINT),
    ] {
        r.dot((bob.0 + dx, bob.1 + dy), c, 255);
    }
    r.dot(grip, DARK, 255);
    r.dot((grip.0, grip.1 + 1), BRASS, 255);
    if let Phase::Hook(i) = phase {
        let (dx, dy) = [(0, 1), (-1, 0), (0, -1), (1, 0)][i as usize % 4];
        r.dot((grip.0 + dx, grip.1 + 1 + dy), GLINT, 255);
    }
    r.0
}
