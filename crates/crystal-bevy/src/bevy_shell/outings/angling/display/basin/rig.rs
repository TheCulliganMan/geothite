//! The rod, line, float and lure are drawn from the authoritative cast.
//! Bent bamboo and slack use separate curves and meet at the same guide.
use super::{
    BED, Canvas, GOLD, Habitat, Ink, Line, MINT, NAVY, NIGHT, PAPER, Palette, RED, SKY, SURFACE,
    Stage, Tackle, Visit, WHITE, bubble, mix, ripple, schools, wave,
};

pub(super) fn draw(
    c: &mut Canvas,
    v: &Visit,
    line: &Line,
    p: &Palette,
    t: i32,
    hooked: Option<&schools::Subject>,
) {
    if matches!(line.stage, Stage::Landed | Stage::Lost(_)) {
        return;
    }
    let ice = line.water == Habitat::Ice;
    let aim = line.stage == Stage::Aim;
    let flight = line.stage == Stage::Flight;
    let fight = line.stage == Stage::Fight;
    let attached = hooked.is_some();
    let topwater = if attached { line.on_surface() } else { line.y == SURFACE };
    let target = if aim { line.landing_x() } else { line.x };
    if flight && ice && line.age < 29 {
        return;
    }
    let tip = rod(c, line, target, ice);
    if aim {
        if !ice {
            arc(c, tip, (target, SURFACE), -7, PAPER, true);
        }
        if topwater {
            // The broad, flat sight brackets the waterline itself. The
            // underwater target keeps its crosshair and dotted depth guide.
            surface_sight(c, p, target, ice, t);
            return;
        }
        for y in (39..line.y - 5).step_by(4) {
            c.dot(target, y, WHITE);
        }
        let r = 5 + wave(t / 3, 19, 2);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let point = |d: i32| (target + dx * d, (line.y + dy * d).min(BED - 1));
            let (a, b) = point(r);
            let (u, h) = point(r + 3);
            c.line(a, b, u, h, NIGHT);
            c.line(a + 1, b + 1, u + 1, h + 1, GOLD);
        }
        c.star(target, line.y, 3, NIGHT);
        c.star(target, line.y, 2, WHITE);
        return;
    }
    let mut anchor = (target, line.y);
    if let Some(fish) = hooked {
        anchor = fish.anchor(line);
    }
    if flight {
        let f = line.age;
        let hit = if ice { 29 } else { 23 };
        if f < hit {
            let point = |n: i32| {
                let x = tip.0 + (target - tip.0) * n / hit;
                let y = tip.1 + (SURFACE - tip.1) * n / hit - n * (hit - n) / 15;
                (x, y.max(19))
            };
            let (x, y) = point(f);
            if !v.reduced {
                for i in 1..=4 {
                    let (u, h) = point((f - 2 * i).max(0));
                    c.rect(u, h, 2, 1, mix(WHITE, p.glass, i, 6));
                }
            }
            arc(c, tip, (x, y), 2, PAPER, false);
            lure(c, x, y, line.tackle, 1);
            return;
        }
        anchor.1 = SURFACE + (line.y - SURFACE) * (f - hit) / (38 - hit);
        if !v.reduced && !ice {
            splash(c, p, target, (f - hit) * 2);
        }
    }
    let (x, y) = anchor;
    let jumping = fight && line.jumping();
    let surge = fight && line.surging();
    let sway = if ice { 0 } else { line.wind / 3 };
    let buoy = if topwater {
        x
    } else if ice {
        line.x
    } else if fight {
        (x + if line.pull_left() { 5 } else { -5 }).clamp(10, 150)
    } else {
        x - sway
    };
    let depth = match line.stage {
        Stage::Nibble => wave(t, 10, 4),
        Stage::Strike => 5,
        Stage::Fight if surge => 3,
        _ => wave(t / 2, 19, 1),
    };
    let surface = (buoy, if topwater { SURFACE } else { SURFACE + depth });
    let mut slack = if fight {
        (100 - line.tension).clamp(0, 100) / 12
    } else {
        3
    };
    if topwater {
        // The line ends at the lure. Keep even the lowest point of the
        // slack curve above the surface when the rod bends under load.
        slack = slack.min((SURFACE - tip.1).max(0) / 4);
    }
    if !ice {
        let age = if line.stage == Stage::Drift {
            line.age
        } else {
            100
        };
        if age < 19 && !v.reduced {
            splash(c, p, buoy, age + 17);
        }
        for i in 0..2 {
            let f = (t / 2 + i * 18) % 36;
            let radius = 4 + f * if attached { 2 } else { 1 } / 3;
            ripple(c, buoy, radius, mix(p.foam, p.glass, f, 42));
        }
    }
    if surge && !ice {
        let point = if jumping {
            line.fight_position().0
        } else {
            buoy
        };
        for j in 0..if jumping { 2 } else { 1 } {
            splash(c, p, point, (t + j * 13) % 30);
        }
    }
    let taut = if fight && line.tension > 85 {
        RED
    } else if fight && line.warning() {
        GOLD
    } else {
        PAPER
    };
    arc(c, tip, surface, slack, taut, false);
    if topwater {
        skimming(c, line, p, x, t);
        if let Some(fish) = hooked {
            schools::hooked(c, fish, line, p, t);
        }
        // A floating bait is its own indicator. Never hang a second float
        // over the feeder, or send the hook down into the water column.
        surface_lure(c, x, line.tackle);
        return;
    }
    if y > SURFACE {
        let side = if ice {
            0
        } else if fight {
            slack * if line.pull_left() { 1 } else { -1 }
        } else {
            sway
        };
        let len = (y - surface.1).max(1);
        for k in 0..len {
            let pos = |i: i32| buoy + (x - buoy) * i / len + 4 * side * i * (len - i) / (len * len);
            c.line(
                pos(k),
                surface.1 + k,
                pos(k + 1),
                surface.1 + k + 1,
                if k % 6 == 0 { WHITE } else { SKY },
            );
        }
    }
    let h = surface.1;
    c.oval(buoy, h - 1, 3, 4, NIGHT);
    c.rect(buoy - 2, h - 3, 5, 3, RED);
    c.rect(buoy - 2, h, 5, 2, WHITE);
    c.rect(buoy - 1, h - 4, 3, 1, RED);
    c.dot(buoy - 1, h - 3, WHITE);
    if y > 40 {
        let dir = if line.wind < 0 { -1 } else { 1 };
        for j in 0..5 {
            let d = (t / 2 + j * 9) % 29;
            let u = x + dir * d / 5 + wave(t / 4 + j * 15, 9, 4) - 2;
            bubble(c, p, u, y - 4 - d, j == 0);
        }
        if matches!(line.tackle, Tackle::Glow | Tackle::Prism) {
            for i in 0..3 {
                let u = x - 7 + 7 * i;
                let h = y - 6 - wave(t / 3 + 13 * i, 18, 10);
                if h > 39 {
                    c.star(
                        u,
                        h,
                        1 + wave(t / 3 + i * 11, 13, 1),
                        if i == 1 { GOLD } else { MINT },
                    );
                }
            }
        }
    }
    if let Some(fish) = hooked {
        schools::hooked(c, fish, line, p, t);
    }
    lure(c, x, y, line.tackle, 1);
}

fn surface_sight(c: &mut Canvas, p: &Palette, x: i32, ice: bool, t: i32) {
    let radius = if ice { 8 } else { 9 + wave(t / 3, 18, 2) };
    ripple(c, x, radius, p.foam);
    for d in [-1, 1] {
        let edge = x + d * radius;
        c.rect(edge - 1, SURFACE - 3, 3, 7, NIGHT);
        c.rect(edge, SURFACE - 2, 1, 5, GOLD);
        for sign in [-1, 1] {
            let y = SURFACE + sign * 2;
            c.line(edge, y, edge - d * 3, y, GOLD);
        }
        c.line(x, SURFACE + 4, x + d * 3, SURFACE + 7, NIGHT);
        c.line(x, SURFACE + 5, x + d * 3, SURFACE + 8, GOLD);
    }
    c.oval(x, SURFACE, 5, 2, NIGHT);
    c.rect(x - 4, SURFACE, 9, 1, MINT);
    c.star(x, SURFACE, 2, WHITE);
}

fn skimming(c: &mut Canvas, line: &Line, p: &Palette, x: i32, t: i32) {
    let ice = line.water == Habitat::Ice;
    let pulse = match line.stage {
        Stage::Strike => 3,
        Stage::Nibble => wave(t, 9, 3),
        Stage::Fight if line.surging() => 3,
        Stage::Fight => 1,
        _ => 0,
    };
    if ice {
        // Keep surface ripples inside the fixed opening cut by the auger.
        ripple(c, line.x, 4 + wave(t / 2, 14, 4), p.foam);
    }
    for d in [-1, 1] {
        let u = x + d * 5;
        c.line(u, SURFACE, u + d * 2, SURFACE + 1, p.foam);
        if pulse > 0 {
            c.line(u, SURFACE, u + d * pulse, SURFACE - pulse, WHITE);
            c.dot(u + d * 3, SURFACE - pulse - 1, p.foam);
        }
    }
}

// Low-profile versions of the five tackle sprites. The colored body rides
// just above the water while only the point of the hook breaks the film.
fn surface_lure(c: &mut Canvas, x: i32, kind: Tackle) {
    let (body, accent) = match kind {
        Tackle::Spoon => (GOLD, PAPER),
        Tackle::Berry => (RED, MINT),
        Tackle::Jig => (SKY, GOLD),
        Tackle::Glow => (MINT, WHITE),
        Tackle::Prism => ([217, 112, 244], SKY),
    };
    c.oval(x, SURFACE - 1, 4, 2, NIGHT);
    c.rect(x - 2, SURFACE - 2, 5, 2, body);
    c.rect(x - 1, SURFACE - 2, 2, 1, WHITE);
    match kind {
        Tackle::Berry => c.line(x, SURFACE - 3, x + 2, SURFACE - 4, accent),
        Tackle::Jig => {
            c.dot(x + 3, SURFACE - 1, RED);
            c.line(x + 3, SURFACE - 2, x + 4, SURFACE - 3, accent);
        }
        Tackle::Glow => c.star(x, SURFACE - 2, 1, accent),
        Tackle::Prism => c.rect(x - 2, SURFACE, 5, 1, accent),
        Tackle::Spoon => c.dot(x - 3, SURFACE - 1, accent),
    }
    c.rect(x, SURFACE + 1, 1, 2, PAPER);
    c.dot(x - 1, SURFACE + 2, PAPER);
}

fn rod(c: &mut Canvas, line: &Line, target: i32, ice: bool) -> (i32, i32) {
    let fight = line.stage == Stage::Fight;
    let load = if fight { line.tension.clamp(0, 100) } else { 0 };
    let dir = if ice && target < 32 { -1 } else { 1 };
    let base = if ice { target - dir * 19 } else { 6 };
    let tip = if ice { target } else { 25 + load / 20 };
    let h = if ice { 23 } else { 19 };
    let height = h + load / 9;
    let end = (tip, height.min(31));
    let color = if fight && load > 85 {
        RED
    } else if fight && line.counter > 0 {
        MINT
    } else {
        GOLD
    };
    let dx = (tip - base).abs();
    for i in 0..=dx {
        let x = base + dir * i;
        let y = 29 + (end.1 - 29) * i / dx - 4 * i * (dx - i) * (5 + load / 30) / (dx * dx);
        c.rect(x, y, 1, 2, NIGHT);
        if i < dx - 2 {
            c.dot(x, y, if i % 6 == 0 { WHITE } else { color });
        }
    }
    c.line(base - dir * 4, 32, base + dir * 2, 27, NIGHT);
    c.oval(base, 29, 3, 3, NIGHT);
    c.oval(base, 29, 2, 2, color);
    c.dot(base, 29, NAVY);
    let (a, b) = [(1, 0), (0, 1), (-1, 0), (0, -1)][if fight {
        ((line.distance.max(0) / 3) % 4) as usize
    } else {
        0
    }];
    c.dot(base + 2 * a, 29 + 2 * b, PAPER);
    c.dot(end.0, end.1, WHITE);
    end
}

fn arc(c: &mut Canvas, (a, b): (i32, i32), (x, y): (i32, i32), bend: i32, ink: Ink, dashed: bool) {
    let len = (x - a).abs().max((y - b).abs()).max(1);
    let point = |k: i32| {
        (
            a + (x - a) * k / len,
            (b + (y - b) * k / len + 4 * bend * k * (len - k) / (len * len)).max(15),
        )
    };
    for i in 0..len {
        if dashed && i % 5 > 1 {
            continue;
        }
        let (u, h) = point(i);
        let (v, j) = point(i + 1);
        c.line(u, h, v, j, ink);
    }
}

fn splash(c: &mut Canvas, p: &Palette, x: i32, f: i32) {
    ripple(c, x, 4 + f * 2 / 3, p.foam);
    if f >= 24 {
        return;
    }
    for i in 0..8 {
        let n = (f + i * 3 % 9).min(24);
        let u = x + if i % 2 == 0 { -1 } else { 1 } * (2 + n * (i % 4 + 1) / 5);
        let h = SURFACE - n * (24 - n) / (13 + i % 4 * 5);
        c.rect(u, h, 1, 2, p.foam);
        if i % 3 == 0 {
            c.dot(u + 1, h, WHITE);
        }
    }
}

/// Hand-drawn tackle shares the exact same native footprint in the journal
/// and on the line. Its longest hook is four pixels below the lure center.
pub(super) fn lure(c: &mut Canvas, x: i32, y: i32, kind: Tackle, size: i32) {
    let icon = match kind {
        Tackle::Spoon => [
            "...###...",
            "..#wwa#..",
            "..#wga#..",
            "..#gga#..",
            "..#ga#...",
            "...##....",
            "....w....",
            "..w.w....",
            "...w.....",
        ],
        Tackle::Berry => [
            "....ttt..",
            "..##v##..",
            ".#wwrrr#.",
            ".#wrrrp#.",
            ".#rrrpp#.",
            "..#####..",
            "....w....",
            "..w.w....",
            "...w.....",
        ],
        Tackle::Jig => [
            "...###...",
            "..#wwb#..",
            "..#wbb#..",
            "...###..r",
            "...aggrr.",
            "....rrga.",
            "....w..gg",
            "..w.w....",
            "...w.....",
        ],
        Tackle::Glow => [
            "....#....",
            "...#t#...",
            "..#twt#..",
            ".#twwtt#.",
            "..#ttt#..",
            "...###...",
            "....w....",
            "..w.w....",
            "...w.....",
        ],
        Tackle::Prism => [
            "....#....",
            "...#w#...",
            "..#wtb#..",
            ".#wbbbm#.",
            "..#ggm#..",
            "...#m#...",
            "....w....",
            "..w.w....",
            "...w.....",
        ],
    };
    for (j, row) in icon.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            let color = match ch {
                b'#' => NIGHT,
                b'w' => WHITE,
                b'g' => GOLD,
                b'a' => [211, 116, 43],
                b'b' => SKY,
                b't' => MINT,
                b'v' => [39, 129, 86],
                b'r' => RED,
                b'p' => [178, 47, 76],
                b'm' => [217, 112, 244],
                _ => continue,
            };
            c.rect(
                x + (i as i32 - 4) * size,
                y + (j as i32 - 4) * size,
                size,
                size,
                color,
            );
        }
    }
}
