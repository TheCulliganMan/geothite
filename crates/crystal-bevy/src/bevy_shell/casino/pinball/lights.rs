//! Each playfield uses the same geometry as the ball simulation.
mod scenery;
mod signs;

use crate::bevy_shell::northstar_lcd::{CREAM, GOLD, Ink, MINT, Screen};

use super::super::{label, rolling};
use super::field::{self, Layout, Point, SLINGS};
use super::{Game, Hunt, Pace, Phase, creatures};

const BLACK: Ink = [10, 10, 32];
const BLUE: Ink = [26, 29, 71];
const LAKE: Ink = [21, 51, 86];
const STEEL: Ink = [81, 126, 173];
const SILVER: Ink = [163, 196, 230];
const BRASS: Ink = [163, 87, 43];
const CORAL: Ink = [254, 83, 112];
const ICE: Ink = [105, 216, 252];
const PEARL: Ink = [255, 255, 255];
const VIOLET: Ink = [188, 120, 248];
const SHADOW: Ink = [18, 24, 55];
const CHROME: Ink = [205, 237, 255];
const OXIDE: Ink = [85, 42, 52];

fn blend(a: Ink, b: Ink, level: usize) -> Ink {
    let t = level.min(16);
    std::array::from_fn(|i| ((usize::from(a[i]) * (16 - t) + usize::from(b[i]) * t) / 16) as u8)
}

fn pixel(lcd: &mut Screen, (x, y): Point, ink: Ink) {
    if (0..160).contains(&x) && (0..144).contains(&y) {
        lcd.rect(x as usize, y as usize, 1, 1, ink);
    }
}

fn disk(lcd: &mut Screen, (x, y): Point, radius: i32, ink: Ink) {
    for dy in -radius..=radius {
        let span = (radius * radius + radius / 2 - dy * dy).isqrt();
        for dx in -span..=span {
            pixel(lcd, (x + dx, y + dy), ink);
        }
    }
}

fn line(lcd: &mut Screen, (x, y): Point, end: Point, radius: i32, ink: Ink) {
    let dx = end.0 - x;
    let dy = end.1 - y;
    let n = dx.abs().max(dy.abs()).max(1);
    for i in 0..=n {
        let p = (x + (dx * i + n / 2).div_euclid(n), y + (dy * i + n / 2).div_euclid(n));
        disk(lcd, p, radius, ink);
    }
}

fn star(lcd: &mut Screen, (x, y): Point, size: i32, ink: Ink) {
    for dy in -size..=size {
        let half = match dy.abs() {
            0 => size,
            1 if size >= 3 => 1,
            _ => 0,
        };
        for dx in -half..=half {
            pixel(lcd, (x + dx, y + dy), ink);
        }
    }
}

fn sky(lcd: &mut Screen, time: usize, active: bool) {
    let horizon = [203, 107, 144];
    let night = [18, 19, 67];
    let dusk = [67, 53, 140];
    for y in 4..52 {
        let shade = if y < 32 {
            blend(night, dusk, (y - 4) / 2)
        } else {
            blend(dusk, horizon, y - 32)
        };
        lcd.rect(3, y, 119, 1, shade);
    }
    // Two undulating curtains have independently drifting luminous edges.
    // Preserve dark sky between the folds so the ball still reads at speed.
    let phase = time as f32 / 76.0;
    for x in 4usize..114 {
        let u = x as f32 / 10.0;
        let high = 21.0 + 4.0 * (u * 1.54 + phase).cos() + 2.0 * (u * 0.7 - phase).sin();
        let low = 30.0 + 5.0 * (u * 1.72 - phase).sin() + 2.0 * (u * 0.86 + phase).cos();
        for (edge, color, tip) in [
            (high, [91, 80, 183], VIOLET),
            (low, [28, 157, 169], MINT),
        ] {
            let y = edge.round() as usize;
            let height = 7 + (x * 17 % 7) + (2.5 + 2.5 * (u * 3.6 + phase).cos()) as usize;
            let shade = blend(dusk, color, if active { 16 } else { 12 });
            for n in 0..height.min(y - 5) {
                let t = (height - n) * 16 / height;
                lcd.rect(x, y - n, 1, 1, blend(night, shade, t));
            }
            let gleam = if active { 15 } else { 10 };
            lcd.rect(x, y, 1, 1, blend(shade, tip, gleam));
            lcd.rect(x, y + 1, 1, 1, blend(dusk, shade, 8));
        }
    }
    for i in 0..26 {
        let x = 12 + (i * 37) % 91;
        let y = 13 + (i * 7 + i * i) % 31;
        if (time / 9 + i) % 19 == 0 {
            star(lcd, (x as i32, y as i32), 1, CREAM);
        } else {
            lcd.rect(x, y, 1, 1, STEEL);
        }
    }
    for p in [(24, 13), (43, 10), (70, 16), (93, 12)] {
        star(lcd, p, 1, SILVER);
    }
    // Warm light above a band of distant clouds. Keep the disc distinct
    // from the three round pop bumpers even when their lamps are flashing.
    disk(lcd, (56, 35), 10, [116, 77, 155]);
    disk(lcd, (56, 35), 9, [229, 106, 131]);
    disk(lcd, (56, 34), 8, [255, 159, 104]);
    disk(lcd, (56, 33), 7, GOLD);
    disk(lcd, (56, 32), 5, [255, 225, 144]);
    lcd.rect(52, 29, 5, 1, CREAM);
    lcd.rect(60, 35, 10, 1, [243, 135, 126]);
    lcd.rect(66, 35, 4, 1, VIOLET);
    lcd.rect(43, 38, 11, 1, [227, 111, 140]);
    lcd.rect(46, 39, 4, 1, VIOLET);
    lcd.rect(54, 41, 13, 1, [115, 73, 146]);
}

fn shoreline(lcd: &mut Screen) {
    // Alpenglow faces the center of the table. Snow gives way to distant
    // blue headlands, then a row of individual spruce silhouettes.
    for (peak, top) in [(14, 41), (41, 39), (66, 44), (75, 37), (98, 42)] {
        for x in 4i32..110 {
            let d = (x - peak).abs();
            let y = top + 3 * d / 4 + (d * 5 % 9) / 6;
            if y > 55 {
                continue;
            }
            let east = (peak < 56) == (x > peak);
            let face = if east { [119, 93, 164] } else { [62, 60, 130] };
            let snow = if east { [242, 159, 168] } else { [145, 129, 199] };
            for h in y..=56 {
                let cap = d < 7 && h - y < 1 + (x * 13 % 4);
                pixel(lcd, (x, h), if cap { snow } else { face });
            }
        }
    }
    for x in 3usize..110 {
        let coast = 52 + x.abs_diff(56).abs_diff(34) / 4;
        lcd.rect(x, coast, 1, 69 - coast, [36, 51, 103]);
        let base = 62 + (x * 23 % 11) / 4;
        lcd.rect(x, base, 1, 69 - base, [19, 39, 76]);
    }
    for x in (6usize..109).step_by(6) {
        let height = 6 + (x * 19 % 9) + x.abs_diff(56) / 5;
        let top = 69 - height;
        lcd.rect(x, top, 1, height, BLACK);
        for dy in 1..height {
            let w = ((dy + 1) / 6 + dy % 4 / 2).min(4);
            let glint = if x < 56 { x + w } else { x - w };
            lcd.rect(x - w, top + dy, 2 * w + 1, 1, BLACK);
            if dy % 4 == 2 {
                lcd.rect(glint, top + dy, 1, 1, [71, 99, 141]);
            }
        }
    }
}

fn lake(lcd: &mut Screen, game: &Game) {
    let time = usize::from(game.clock);
    let active = game.aurora != 0;
    lcd.rect(0, 0, 160, 144, BLACK);
    sky(lcd, time, active);
    shoreline(lcd);
    for y in 69usize..132 {
        let shade = blend([33, 96, 137], SHADOW, (y - 69) / 3);
        lcd.rect(4, y, 106, 1, shade);
        if y % 3 == 1 {
            let width = 3 + (y * 17 + time / 8) % 6;
            let tint = blend([242, 146, 135], BLUE, (y - 69) / 2);
            lcd.rect(56 - width, y, 2 * width, 1, tint);
        }
    }
    for i in 0..84 {
        let x = 6 + (i * 23 + time / (6 + i % 5)) % 97;
        let y = 69 + (i * 17 + i / 5) % 53;
        let tint = if i % 3 == 0 { [36, 121, 151] } else { [33, 68, 115] };
        lcd.rect(x, y, 2 + i % 6, 1, blend(tint, SHADOW, (y - 69) / 5));
    }
}

fn bumper(lcd: &mut Screen, game: &Game, i: usize, (x, y): Point) {
    let lit = game.flashes[i + 3] > 0;
    let tint = match game.layout() {
        Layout::Lake | Layout::Rapids => [CORAL, ICE, VIOLET],
        Layout::Foundry | Layout::Forge => [GOLD, CORAL, [255, 140, 57]],
        Layout::Garden => [MINT, [255, 148, 201], VIOLET],
    };
    let wanted = game.wanted(i);
    let lamp = if lit || (game.bonus.is_some() && wanted && game.clock % 24 < 12) {
        GOLD
    } else if wanted || game.hunt == Hunt::Complete && game.bonus.is_none() {
        tint[i]
    } else {
        STEEL
    };
    let edge = blend(BLACK, lamp, 8);
    disk(lcd, (x + 1, y + 2), 11, BLACK);
    disk(lcd, (x, y + 2), 10, STEEL);
    disk(lcd, (x, y + 1), 10, SHADOW);
    disk(lcd, (x, y), 10, edge);
    disk(lcd, (x, y - 1), 9, lamp);
    disk(lcd, (x, y), 8, blend(lamp, PEARL, 8));
    disk(lcd, (x, y), 7, if lit { CREAM } else { BLACK });
    for dx in -3..=2 {
        pixel(lcd, (x + dx, y - 9), PEARL);
        pixel(lcd, (x + dx, y + 9), lamp);
    }
    for side in [-1, 1] {
        for dy in -2..=2 {
            pixel(lcd, (x + side * 10, y + dy), lamp);
        }
        for height in [-1, 1] {
            let screw = (x + side * 7, y + height * 7);
            disk(lcd, screw, 1, SHADOW);
            pixel(lcd, screw, CHROME);
            if lit {
                star(lcd, (x + side * 10, y + height * 10), 2, GOLD);
            }
        }
    }
    let face = if game.bonus.is_some() {
        if wanted { "GO" } else { "--" }
    } else if game.aurora > 0 { "×2" } else { "50" };
    label(lcd, (x - 5) as usize, (y - 3) as usize, face, if lit { BLACK } else { CREAM });
}

fn trim(lcd: &mut Screen, game: &Game) {
    // Pockets outside the actual rails have a dark enamel backing.
    for y in 0..32 {
        let left = 3 + 24usize.saturating_sub(y);
        let right = 104 + y.saturating_sub(4) * 18 / 28;
        lcd.rect(0, y, left, 1, BLACK);
        lcd.rect(right, y, 124 - right, 1, BLACK);
    }
    for y in 85..132 {
        let w = if y < 101 { 3 + (y - 84) / 4 } else { 7 + (y - 101) * 18 / 16 };
        lcd.rect(0, y, w, 1, BLACK);
        lcd.rect(113 - w, y, w - 3, 1, BLACK);
    }
    for (radius, ink) in [(3, BLACK), (2, [40, 64, 114]), (1, STEEL), (0, CHROME)] {
        for &((x, y), (u, v)) in game.layout().rails() {
            let dx = i32::from(radius == 0 && x == u);
            let dy = i32::from(radius == 0 && x != u);
            line(lcd, (x - dx, y - dy), (u - dx, v - dy), radius, ink);
        }
    }
    for (x, y) in [(3, 24), (23, 4), (104, 4), (122, 32), (110, 36), (7, 101), (106, 101)] {
        disk(lcd, (x, y), 2, BLACK);
        disk(lcd, (x, y), 1, SILVER);
        pixel(lcd, (x, y), BLUE);
    }
    for side in [-1, 1] {
        for i in 0..4 {
            let x = if side < 0 { 3 } else { 109 };
            line(lcd, (x, 108 + i * 5), (x - side * (4 + i * 2), 112 + i * 5), 1, BLUE);
            line(lcd, (x, 108 + i * 5), (x - side * (4 + i * 2), 112 + i * 5), 0, STEEL);
        }
    }
    for (i, [a, b, c]) in SLINGS.into_iter().enumerate() {
        let lit = game.flashes[6 + i] > 0;
        let sign = if i == 0 { 1 } else { -1 };
        let glow = if lit { GOLD } else { [CORAL, ICE][i] };
        for j in 0..=16 {
            let shade = blend(BLACK, glow, 3 + (j as usize / 3));
            line(lcd, (a.0, a.1 + j), b, 0, shade);
        }
        for (from, to) in [(b, c), (c, a), (a, b)] {
            line(lcd, from, to, 1, blend(glow, BLACK, 9));
            line(lcd, from, to, 0, glow);
        }
        line(lcd, (a.0 + sign, a.1), (b.0 + sign, b.1), 0, CREAM);
        for p in [a, b, c] {
            disk(lcd, p, 2, BLACK);
            disk(lcd, p, 1, SILVER);
            pixel(lcd, p, STEEL);
        }
        for j in 0..3 {
            let p = (a.0 + sign * (2 + j * 2), 85 + j * 4);
            disk(lcd, p, 1, if lit { PEARL } else { GOLD });
        }
        for j in 0..6 {
            let x = if i == 0 { 1 } else { 110 };
            let ink = if (usize::from(game.clock) / 6) % 6 == j { GOLD } else { BRASS };
            lcd.rect(x, 39 + j * 8, 2, 4, ink);
        }
    }
    for (i, (x, y)) in game.layout().stars().into_iter().enumerate() {
        let lit = match game.bonus {
            Some(stage) => stage.forge && stage.targets == 7,
            None => game.stars & (1 << i) != 0 || game.aurora > 0,
        };
        disk(lcd, (x, y + 1), 7, BLACK);
        disk(lcd, (x, y), 7, if lit { MINT } else { BRASS });
        disk(lcd, (x, y), 6, BLACK);
        disk(lcd, (x, y), 5, if lit { [175, 94, 41] } else { BLUE });
        disk(lcd, (x, y - 1), 4, if lit { GOLD } else { [62, 69, 119] });
        star(lcd, (x, y), 4, if lit { CREAM } else { GOLD });
        if game.flashes[i] > 0 {
            star(lcd, (x, y), 7, PEARL);
        }
    }
    for (i, at) in game.layout().bumpers().into_iter().enumerate() {
        bumper(lcd, game, i, at);
    }
}

fn target(lcd: &mut Screen, game: &Game) {
    let pose = (game.clock / 18) % 2 == 1;
    let inset = if game.bonus.is_some() { GOLD } else { MINT };
    for (i, side) in [-1, 1].into_iter().enumerate() {
        for j in 0..3 {
            let x = 56 + side * (22 - 3 * j);
            line(lcd, (x, 77 + 4 * j), (56 + side * 11, 82 + 3 * j), 1, OXIDE);
            line(lcd, (x, 76 + 4 * j), (56 + side * 11, 81 + 3 * j), 0, GOLD);
        }
        if game.celebrate > 0 || game.bonus.is_some() {
            star(lcd, (56 + side * 18, 88), if pose == (i == 0) { 3 } else { 2 }, CREAM);
        }
    }
    disk(lcd, (56, 82), 12, BLACK);
    disk(lcd, (56, 82), 11, inset);
    disk(lcd, (56, 82), 10, [50, 66, 121]);
    creatures::paint(lcd, game.species(), 56, 82, pose);
    let caption = if game.celebrate > 35 { "CAUGHT!".into() } else { game.goal() };
    lcd.rect(23, 93, 67, 11, SHADOW);
    lcd.rect(26, 93, 61, 1, inset);
    label(lcd, 57 - caption.len() * 3, 95, &caption, CREAM);
}

fn hardware(lcd: &mut Screen, game: &Game) {
    let ready = game.phase == Phase::Launch;
    lcd.rect(113, 38, 7, 94, BLUE);
    lcd.rect(114, 38, 5, 94, SHADOW);
    lcd.rect(116, 38, 1, 94, BLUE);
    for i in 0..6 {
        let y = 46 + i * 10;
        let ink = if i < 2 * i32::from(game.power) { GOLD } else { STEEL };
        line(lcd, (113, y + 4), (116, y + 1), 0, blend(ink, BLACK, 8));
        line(lcd, (116, y + 1), (119, y + 4), 0, blend(ink, BLACK, 8));
        line(lcd, (113, y + 3), (116, y), 0, ink);
        line(lcd, (116, y), (119, y + 3), 0, ink);
        pixel(lcd, (116, y + 4), ink);
    }
    let plunger = field::plunger(game.power);
    let height = if ready { plunger.1 + 4 } else { 110 };
    for y in height..131 {
        let x = (y - height) % 4;
        line(lcd, (113 + x, y), (116 + x, y), 0, STEEL);
        pixel(lcd, (114 + x, y), CHROME);
    }
    lcd.rect(112, height as usize, 9, 4, OXIDE);
    lcd.rect(112, height as usize, 9, 2, CORAL);
    lcd.rect(113, height as usize, 6, 1, CREAM);
    if ready {
        rolling::paint(lcd, plunger.0 as usize, plunger.1 as usize, 0);
    } else if !game.ball.in_lane() {
        lcd.rect(111, 36, 10, 1, GOLD);
    }
    for (side, &frame) in game.flippers.iter().enumerate() {
        let (pivot, tip) = field::bat(side, frame);
        let a = (pivot.x.round() as i32, pivot.y.round() as i32);
        let b = (tip.x.round() as i32, tip.y.round() as i32);
        let ink = if side == 0 { CORAL } else { ICE };
        let shade = blend(ink, BLACK, 8);
        line(lcd, (a.0, a.1 + 1), (b.0, b.1 + 1), 3, BLACK);
        line(lcd, a, b, 3, shade);
        line(lcd, (a.0, a.1 - 1), (b.0, b.1 - 1), 2, ink);
        line(lcd, (a.0, a.1 - 2), (b.0, b.1 - 2), 0, PEARL);
        line(lcd, a, b, 0, blend(ink, PEARL, 5));
        disk(lcd, b, 1, CREAM);
        disk(lcd, a, 5, BLACK);
        disk(lcd, a, 4, shade);
        disk(lcd, (a.0, a.1 - 1), 3, ink);
        disk(lcd, a, 2, SHADOW);
        disk(lcd, a, 1, SILVER);
        pixel(lcd, (a.0, a.1 - 1), PEARL);
    }
    if game.phase == Phase::Live {
        let p = game.ball.position();
        let v = game.ball.velocity();
        for i in [3, 2, 1] {
            let dot = p - v * i as f32 * 0.8;
            let ink = if game.aurora > 0 { GOLD } else { STEEL };
            disk(lcd, (dot.x.round() as i32, dot.y.round() as i32), 3 - i, ink);
        }
        rolling::paint(lcd, p.x.round() as usize, p.y.round() as usize, game.ball.angle());
    }
}

fn panel(lcd: &mut Screen, game: &Game, coins: u16, pace: Pace) {
    lcd.rect(124, 0, 36, 144, BLACK);
    lcd.rect(124, 0, 1, 144, OXIDE);
    lcd.rect(125, 0, 1, 144, BRASS);
    lcd.rect(126, 0, 1, 144, GOLD);
    lcd.rect(159, 0, 1, 144, BRASS);
    for i in 0..22 {
        lcd.rect(127, i, 32, 1, blend([100, 43, 88], BLUE, i));
    }
    for top in [26, 50, 74, 98, 122] {
        lcd.rect(127, top, 32, 10, [35, 48, 85]);
        lcd.rect(127, top, 32, 1, [67, 87, 127]);
        lcd.rect(127, top + 10, 32, 1, SHADOW);
        lcd.rect(128, top + 20, 30, 1, BLUE);
    }
    let mut row = |y: usize, text: &str, ink| {
        label(lcd, 142 - text.chars().count() * 3, y, text, ink);
    };
    row(3, "NORTH", GOLD);
    row(12, "STAR", CREAM);
    row(28, "SCORE", SILVER);
    row(38, &format!("{:05}", game.score), MINT);
    row(52, "BALL", SILVER);
    row(62, &format!("{}/3", game.number), CREAM);
    row(76, "PRIZE", SILVER);
    row(86, &format!("+{}", game.due(coins)), GOLD);
    row(100, "COINS", SILVER);
    row(110, &coins.to_string(), CREAM);
    if let Some(stage) = game.bonus {
        let seconds = pace.pin_seconds(stage.time);
        row(124, "TIME", GOLD);
        row(134, &format!("{seconds}S"), if seconds < 6 { CORAL } else { CREAM });
    } else if game.phase == Phase::Launch && !game.paused {
        row(124, "START", GOLD);
        row(134, "PACE", MINT);
    } else if game.aurora > 0 {
        row(124, "×2", MINT);
        row(134, &format!("{}S", pace.pin_seconds(game.aurora)), CREAM);
    } else {
        row(124, "STARS", SILVER);
        for i in 0..3 {
            let ink = if game.stars & (1 << i) != 0 { GOLD } else { LAKE };
            star(lcd, (132 + i * 10, 137), 3, ink);
        }
    }
    lcd.rect(128, 23, 29, 1, BRASS);
    star(lcd, (142, 23), 2, GOLD);
}

fn banner(lcd: &mut Screen, top: usize, title: &str, rows: &[&str]) {
    let h = 27 + rows.len() * 10;
    for y in 0..h {
        let edge = y.min(h - 1 - y);
        let cut = 5usize.saturating_sub(edge);
        let inset = if y > 21 && rows.len() <= 3 { 4 } else { 0 };
        let x = 3 + cut + inset;
        let width = 113 - x * 2;
        lcd.rect(x, top + y, width, 1, BLACK);
        if edge > 0 {
            lcd.rect(x + 1, top + y, width - 2, 1, BRASS);
            lcd.rect(x + 2, top + y, width - 4, 1, GOLD);
        }
        if edge > 1 {
            let face = if y < 22 { blend([148, 38, 85], OXIDE, y / 2) } else { SHADOW };
            lcd.rect(x + 3, top + y, width - 6, 1, face);
        }
    }
    for x in [10, 102] {
        for y in [6, 11, 16] {
            disk(lcd, (x, top as i32 + y), 1, GOLD);
            pixel(lcd, (x, top as i32 + y), PEARL);
        }
    }
    for (dy, ink) in [(6, BLACK), (5, GOLD), (4, CREAM)] {
        lcd.scaled_text(57 - title.len() * 6, top + dy, title, ink, 2)
            .expect("short pinball heading");
    }
    lcd.rect(7, top + 21, 99, 1, GOLD);
    for (i, &row) in rows.iter().enumerate() {
        let ink = if i == 0 { CREAM } else { MINT };
        label(lcd, 57 - row.chars().count() * 3, top + 25 + i * 10, row, ink);
    }
}

impl Game {
    pub(in crate::bevy_shell::casino) fn render(&self, coins: u16, pace: Pace) -> Vec<u8> {
        let mut lcd = Screen::new(true);
        if self.reading {
            signs::book(&mut lcd, self);
            return lcd.pixels();
        }
        let layout = self.layout();
        if layout == Layout::Lake {
            lake(&mut lcd, self);
        } else {
            lcd.rect(0, 0, 160, 144, BLACK);
            scenery::paint(&mut lcd, layout, self.clock.into(), self.aurora > 0 || self.bonus.is_some());
        }
        trim(&mut lcd, self);
        if self.phase == Phase::Live {
            target(&mut lcd, self);
        }
        hardware(&mut lcd, self);
        panel(&mut lcd, self, coins, pace);
        let due = self.due(coins);
        let actions = if self.paused {
            let remaining;
            let help = if let Some(bonus) = self.bonus {
                remaining = format!("{}S   ONE BALL", pace.pin_seconds(bonus.time));
                let target = if bonus.forge { "3 POPS THEN STAR" } else { "FOLLOW GO LIGHTS" };
                [target, remaining.as_str(), "CLEAR +2000"]
            } else {
                ["CATCH  3 POPS", "EVOLVE  2 POPS", "AND 1 STAR"]
            };
            banner(
                &mut lcd,
                10,
                "PAUSE",
                &[
                    &format!("L/R PACE {}", pace.name()),
                    help[0], help[1], help[2], "B LEFT  A RIGHT", "DOWN BOTH", "SELECT PIN BOOK",
                    "50 PER COIN", &format!("CASH OUT +{due}"),
                ],
            );
            "A RESUME  B CASH OUT"
        } else {
            match self.phase {
                Phase::Launch => signs::launch(&mut lcd, self, coins, pace),
                Phase::Live => {
                    if self.bonus.is_some() {
                        "B< A>   START PAUSE"
                    } else if self.celebrate > 0 {
                        "2 NEW POPS + A STAR"
                    } else if let Hunt::Evolve { star, .. } = self.hunt {
                        if star { "STAR OK  HIT COLORS" } else { "2 COLORS AND A STAR" }
                    } else {
                        "B< A>   START PAUSE"
                    }
                }
                Phase::Return(won) => {
                    let message = if won { "CLEAR" } else { "RETURN" };
                    let points = if won { "+2000 POINTS" } else { "BONUS OVER" };
                    banner(&mut lcd, 70, message, &[points, "BALL HELD"]);
                    "A RETURN  B CASH OUT"
                }
                Phase::Finish => {
                    banner(&mut lcd, 70, "FINISH", &[&format!("SCORE {}", self.score), &format!("PRIZE +{due}")]);
                    "A BANK    B CASH OUT"
                }
            }
        };
        lcd.rect(0, 132, 125, 12, BLACK);
        label(&mut lcd, 63 - actions.len() * 3, 135, actions, CREAM);
        lcd.pixels()
    }
}
