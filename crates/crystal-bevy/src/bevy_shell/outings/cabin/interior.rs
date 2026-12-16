//! The same floor plan powers collisions, the editor, guest visits and the
//! rendered room. Pets only move on open squares and yield to the player.
use crystal_core::northstar::weather::Sky;
use crystal_core::player_appearance::PlayerAppearance;
use crystal_core::state::{GameState, PLAYER_GENDER_FEMALE};
use crystal_core::world::map::Direction;

use super::super::canvas::{
    Canvas, GOLD, MINT, NAVY, NIGHT, PAPER, RED, SEA, SKY, WHITE, mix, wave,
};
use super::super::scenery;
use super::{Cabin, Home, Mode, Tile, Visit, pieces};

type Ink = [u8; 3];
const PAINT: [Ink; 6] = [
    [184, 95, 56],
    [51, 104, 155],
    [42, 112, 91],
    [119, 76, 132],
    [217, 183, 144],
    [181, 74, 80],
];
const FLOOR: [Ink; 6] = [
    [214, 137, 79],
    [224, 183, 126],
    [146, 86, 68],
    [119, 149, 104],
    [114, 138, 163],
    [181, 83, 72],
];

fn window(c: &mut Canvas, x: i32, plot: u8, sky: Sky, t: i32, light: Ink) {
    c.frame(x, 16, 33, 26, NIGHT, light);
    c.rect(x + 2, 18, 29, 19, if sky.night() { NAVY } else { SKY });
    let disc = if sky.night() { PAPER } else { GOLD };
    c.oval(x + 22, 23, 3, 3, disc);
    if sky.night() {
        c.oval(x + 23, 22, 2, 2, NAVY);
        c.star(x + 9, 21, 1, PAPER);
    }
    for i in 0..29 {
        let y = 26 + (i % 12 - 6_i32).abs() / 2;
        c.rect(x + 2 + i, y, 1, 6, if sky.depth > 0 { PAPER } else { SEA });
    }
    c.rect(x + 2, 31, 29, 7, if sky.frozen() { PAPER } else { SEA });
    for i in 0..6 {
        c.rect(
            x + 3 + (i * 13 + t / 12) % 23,
            32 + i % 5,
            3,
            1,
            if i % 2 == 0 { MINT } else { SKY },
        );
    }
    match plot {
        0 => {
            for (dx, h) in [(6, 14), (10, 10), (24, 7)] {
                scenery::pine(c, x + dx, 33, h, NIGHT, [18, 89, 77], sky.depth > 0);
            }
        }
        1 => {
            c.rect(x + 9, 23, 5, 10, PAPER);
            c.rect(x + 9, 27, 5, 2, RED);
            c.rect(x + 8, 22, 7, 2, RED);
            c.rect(x + 10, 20, 3, 2, GOLD);
            c.rect(x + 4, 32, 12, 2, NAVY);
        }
        _ => {
            let dx = x + 5 + wave(t, 170, 11);
            c.rect(dx, 34, 10, 1, RED);
            c.rect(dx + 4, 26, 1, 8, NIGHT);
            for j in 0..6 {
                c.rect(dx + 5, 27 + j, 1 + j / 2, 1, PAPER);
            }
        }
    }
    if sky.weather.wet() || sky.weather.snowing() {
        for i in 0..12 {
            let j = (7 * i + t / if sky.weather.wet() { 2 } else { 6 }) % 17;
            c.rect(
                x + 2 + (3 * i + t / 18) % 27,
                18 + j,
                1,
                if sky.weather.wet() { 2 } else { 1 },
                WHITE,
            );
        }
    }
    c.rect(x + 15, 17, 2, 22, light);
    c.rect(x + 1, 28, 31, 1, light);
    c.rect(x, 38, 33, 2, NIGHT);
    c.rect(x - 1, 39, 35, 2, light);
    c.rect(x, 41, 33, 1, NAVY);
    for side in [0, 1] {
        for j in 0..20 {
            let w = 1 + (j - 12_i32).abs() / 4;
            c.rect(
                if side == 0 { x + 1 } else { x + 32 - w },
                18 + j,
                w,
                1,
                if j < 12 { PAPER } else { GOLD },
            );
        }
    }
}

fn room(c: &mut Canvas, plan: &Home, room: u8, wall: u8, boards: u8, dim: bool, sky: Sky, t: i32) {
    let light = PAINT[wall as usize];
    let shade = mix(light, NIGHT, 5, 10);
    let wash = mix(light, PAPER, 3, 10);
    c.rect(0, 14, 160, 116, shade);
    for i in 0..6 {
        c.rect(0, 15 + i * 5, 160, 4, light);
        c.rect(0, 15 + i * 5, 160, 1, wash);
    }
    for x in [0, 8, 50, 107, 148, 156] {
        c.rect(x, 14, 4, 32, shade);
        c.rect(x, 14, 1, 32, light);
        c.rect(x, 14, 5, 3, NIGHT);
    }
    c.rect(0, 43, 160, 3, NIGHT);
    for x in [14, 113] {
        window(c, x, plan.plot, sky, t, wash);
    }
    c.frame(62, 17, 36, 24, NIGHT, GOLD);
    c.rect(64, 19, 32, 20, NAVY);
    c.oval(85, 26, 6, 6, if dim { MINT } else { GOLD });
    for i in 0..32 {
        let ridge = 24 + (i % 19 - 9_i32).abs();
        c.rect(64 + i, ridge, 1, 39 - ridge, SEA);
        c.rect(64 + i, ridge, 1, 2, SKY);
    }
    c.rect(64, 33, 32, 6, [27, 77, 92]);
    c.rect(66, 36, 10, 1, MINT);
    c.rect(79, 34, 5, 1, GOLD);
    for x in [55, 101] {
        c.rect(x, 24, 4, 9, NIGHT);
        c.rect(x - 1, 26, 6, 4, GOLD);
        c.rect(x, 26, 4, 3, if dim { LIGHT } else { PAPER });
        c.dot(x + 2, 25, WHITE);
    }
    let wood = FLOOR[boards as usize];
    let floor = if dim || sky.night() {
        mix(wood, NAVY, 4, 10)
    } else {
        wood
    };
    for j in 0..10 {
        let y = 46 + j * 8;
        c.rect(8, y, 144, 8, mix(floor, NIGHT, 4, 10));
        c.rect(8, y, 144, 7, floor);
        c.rect(8, y, 144, 1, mix(floor, PAPER, 2, 10));
        for i in 0..5 {
            let x = 9 + (i * 31 + 14 * j) % 141;
            c.rect(x, y, 1, 7, mix(floor, NIGHT, 3, 10));
            let knot = 10 + (i * 31 + 19 * j) % 132;
            c.rect(knot, y + 2 + j % 4, 4 + i % 3, 1, mix(floor, NIGHT, 1, 10));
        }
    }
    c.rect(8, 46, 144, 3, mix(floor, NIGHT, 4, 10));
    c.rect(8, 49, 144, 2, mix(floor, NIGHT, 2, 10));
    for x in [0, 152] {
        c.rect(x, 46, 8, 80, NIGHT);
        for j in 0..8 {
            c.rect(x + 1, 46 + j * 10, 6, 9, shade);
            c.rect(x + 1, 46 + j * 10, 2, 9, light);
        }
        if plan.rooms > 1 {
            c.rect(x, 92, 8, 18, NIGHT);
            c.rect(x, 107, 8, 3, GOLD);
            c.line(x + 4, 96, x + if x == 0 { 1 } else { 7 }, 100, MINT);
            c.line(x + if x == 0 { 1 } else { 7 }, 100, x + 4, 104, MINT);
        }
    }
    let rug = if room == 0 {
        [134, 48, 57]
    } else if room == 1 {
        SEA
    } else {
        [65, 56, 125]
    };
    c.frame(53, 74, 54, 34, NIGHT, rug);
    c.frame(55, 76, 50, 30, GOLD, rug);
    for dy in [78, 101] {
        for i in 0..8 {
            let x = 58 + i * 6;
            c.rect(x, dy, 4, 1, RED);
            c.rect(x + 1, dy + 1, 2, 1, GOLD);
        }
    }
    for x in [52, 106] {
        for j in 0..13 {
            c.rect(x, 78 + j * 2, 2, 1, GOLD);
        }
    }
    for i in -6_i32..=6 {
        c.rect(80 - (6 - i.abs()), 90 + i, 13 - 2 * i.abs(), 1, GOLD);
        if i.abs() < 5 {
            c.rect(80 - (4 - i.abs()), 90 + i, 9 - 2 * i.abs(), 1, rug);
        }
    }
    c.star(80, 90, 3, PAPER);
    c.rect(0, 126, 160, 4, shade);
    c.rect(67, 120, 26, 9, NIGHT);
    for j in 0..3 {
        c.rect(68, 121 + j * 3, 24, 2, if j == 1 { light } else { wash });
    }
}

const LIGHT: Ink = [213, 129, 60];

fn feet(from: Tile, at: Tile, left: u8) -> (i32, i32) {
    let (a, b) = from.pixels();
    let (x, y) = at.pixels();
    (
        x + (a - x) * i32::from(left) / 7,
        y + (b - y) * i32::from(left) / 7,
    )
}

fn player(c: &mut Canvas, state: &GameState, ui: &Cabin) {
    let (x, y) = feet(ui.from, ui.player, ui.stride);
    c.oval(x, y - 1, 6, 2, NAVY);
    let design = state.player_appearance.unwrap_or_else(|| {
        PlayerAppearance::field_lead(state.player_gender == PLAYER_GENDER_FEMALE)
    });
    let facing = [
        Direction::Down,
        Direction::Up,
        Direction::Left,
        Direction::Right,
    ][ui.dir as usize];
    let rgba = design.sprite(facing, ui.stride > 1);
    for (i, p) in rgba.chunks_exact(4).enumerate() {
        if p[3] > 0 {
            c.dot(
                x + i as i32 % 16 - 8,
                y + i as i32 / 16 - 16,
                [p[0], p[1], p[2]],
            );
        }
    }
}

impl Cabin {
    pub(super) fn advance_pets(&mut self, state: &GameState, dt: u8) {
        for pet in &mut self.pets {
            pet.stride = pet.stride.saturating_sub(dt);
        }
        let old = self.beat / 32;
        self.beat = self.beat.wrapping_add(u32::from(dt));
        if self.pets.is_empty() || self.beat / 32 == old {
            return;
        }
        let i = old as usize % self.pets.len();
        let pet = &self.pets[i];
        let dir = ((old / 3 + (pet.slot as u32) * 9 + old / 7) % 4) as u8;
        let dest = pet.at.offset(dir).filter(|&next| {
            next != self.player
                && next != self.from
                && next.piece(self.home(state), self.room).is_none()
                && !self.pets.iter().any(|other| other.at == next)
        });
        let pet = &mut self.pets[i];
        pet.facing = dir;
        if let Some(next) = dest {
            pet.from = pet.at;
            pet.at = next;
            pet.stride = 10;
        }
    }

    pub(super) fn interior(&self, c: &mut Canvas, state: &GameState, v: &Visit) {
        if c.0.pixels.is_empty() {
            return;
        }
        let plan = self.home(state);
        let sky = Sky::at(
            &state.time,
            ["MnBemidji", "MnDuluth", "MnBrainerd"][plan.plot as usize],
        );
        let t = v.time();
        let (wall, boards) = if self.mode == Mode::Finish {
            (self.wall, self.boards)
        } else {
            (
                plan.walls[self.room as usize],
                plan.boards[self.room as usize],
            )
        };
        room(c, plan, self.room, wall, boards, self.dim, sky, t);
        for (i, p) in plan
            .floor
            .iter()
            .enumerate()
            .filter(|(_, piece)| piece.room == self.room)
        {
            if self.mode == Mode::Edit && self.moving == Some(i) {
                continue;
            }
            let (x, y) = Tile { x: p.x, y: p.y }.pixels();
            pieces::paint(c, x, y, p.kind, p.rotation, 1, t);
        }
        if self.mode == Mode::Edit {
            let (x, y) = self.cursor.pixels();
            let blocked = Home::doorway(self.cursor.x, self.cursor.y)
                || self.held.is_some()
                    && self
                        .cursor
                        .piece(plan, self.room)
                        .is_some_and(|i| self.moving != Some(i));
            let ink = if blocked { RED } else { MINT };
            if let Some(item) = self.held {
                pieces::paint(c, x, y, item.kind, item.rotation, 1, t);
            }
            for dx in [-9, 9] {
                for dy in [-9, 9] {
                    c.line(x + dx, y - 8 + dy, x + dx / 2, y - 8 + dy, ink);
                    c.line(x + dx, y - 8 + dy, x + dx, y - 8 + dy / 2, ink);
                }
            }
        } else {
            for pet in &self.pets {
                if let Some(mon) = &state.storage.party.pokemon[pet.slot] {
                    let (x, y) = feet(pet.from, pet.at, pet.stride.min(7));
                    c.oval(x, y - 1, 6, 2, NAVY);
                    c.walker(
                        v.art.partner(mon),
                        x,
                        y,
                        1,
                        pet.facing,
                        if pet.stride > 0 { 1 } else { t / 25 },
                    );
                }
            }
            player(c, state, self);
        }
    }
}
