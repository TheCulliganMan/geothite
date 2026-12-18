//! Northwoods, Split Rock, the eclipse and the amethyst cavern.
//! The horizon stays in the safe center square even on a tall phone.

use super::art::{Canvas, Style};

pub(super) fn draw(canvas: &mut Canvas, style: Style, (cx, cy): (i32, i32), t: f32) {
    let horizon = canvas.height / 2 + 24;
    let sky = match style {
        Style::Aurora => [0x0a1033, 0x241955, 0x523782, 0x4685a3, 0x7fe0bf],
        Style::Beacon => [0x0b1138, 0x20245e, 0x4452a3, 0xee7984, 0xffce7d],
        Style::Geode => [0x150e34, 0x311657, 0x542589, 0x271e5a, 0x120d31],
        Style::Eclipse => [0x240f35, 0x571841, 0xb13b46, 0xfa7341, 0xffd77c],
        Style::Duel(_) => return,
    };
    let bottom = if style == Style::Geode {
        canvas.height
    } else {
        horizon
    };
    for y in 0..canvas.height {
        let altitude = (y - bottom + 104).clamp(0, 103);
        let band = altitude / 26;
        let offset = altitude % 26;
        let ink = mix(sky[band as usize], sky[band as usize + 1], offset / 3, 8);
        canvas.span(0, y, canvas.width, ink);
    }
    match style {
        Style::Aurora => aurora(canvas, horizon, t),
        Style::Beacon => lighthouse(canvas, horizon, t),
        Style::Geode => crystals(canvas, t),
        Style::Eclipse => eclipse(canvas, cx, cy, t),
        Style::Duel(_) => return,
    }
    let limit = if style == Style::Beacon {
        horizon - 44
    } else {
        bottom - 15
    };
    for i in 0..canvas.width * limit / 198 {
        let x = (i * 137 + i * i * 11 + i / 3) % canvas.width;
        let y = (i * 53 + i * i * 7 + i / 5) % limit;
        if (x - cx).abs() < 24 && (y - cy).abs() < 28 {
            continue;
        }
        let sparkle = (t * 6.0 + i as f32 * 2.4).sin();
        if sparkle > 0.83 && i % 3 == 0 {
            canvas.glint(x, y, 2, 0xffecae);
        } else if sparkle > -0.7 {
            canvas.dot(x, y, if i % 2 == 0 { 0xfff2ce } else { 0x9da9eb });
        }
    }
    if matches!(style, Style::Aurora | Style::Eclipse) {
        pines(canvas, horizon, t, style == Style::Eclipse);
    }
}

pub(super) fn mix(a: u32, b: u32, step: i32, total: i32) -> u32 {
    let channel = |shift: i32| {
        let from = (a >> shift) & 255;
        let to = (b >> shift) & 255;
        (from * (total - step) as u32 + to * step as u32) / total as u32
    };
    channel(16) << 16 | channel(8) << 8 | channel(0)
}

fn aurora(canvas: &mut Canvas, horizon: i32, t: f32) {
    for x in 0..canvas.width {
        let u = x as f32 * 0.051;
        let fold = (u + t * 3.0).sin() * 13.0 + (u * 2.1 - t * 2.4).cos() * 6.0;
        let flutter = ((u * 3.5 + t * 5.0).sin() * 7.0) as i32 + x * 23 % 9;
        for (base, length, ink, shadow) in [
            (horizon - 48 - fold as i32, 46, 0xbf83fc, 0x241955),
            (horizon - 27 + fold as i32, 55, 0x6fffcb, 0x31337d),
        ] {
            let height = length + flutter;
            for i in 0..height {
                let tint = mix(ink, shadow, i * 14 / height, 14);
                canvas.dot(x, base - i, tint);
            }
            canvas.dot(x, base + 1, 0xbaffde);
        }
    }
}

fn eclipse(canvas: &mut Canvas, x: i32, y: i32, t: f32) {
    // Two arcs of light meet as the shadow crosses the sun.
    for (radius, shade) in [
        (43, 0xdb4e39),
        (38, 0xfa7239),
        (34, 0xffaf46),
        (31, 0xfff6ac),
    ] {
        canvas.disc(x, y, radius, shade);
    }
    for ray in 0..56 {
        let (dy, dx) = (ray as f32 * 2.4 + t * 0.45).sin_cos();
        let reach = 37 + (ray * 17 % 21);
        canvas.line(
            x + (dx * 31.0) as i32,
            y + (dy * 31.0) as i32,
            x + (dx * reach as f32) as i32,
            y + (dy * reach as f32) as i32,
            if ray % 3 == 0 { 0xffed8c } else { 0xff9939 },
        );
    }
    let drift = (21.0 * (1.0 - t * 1.6).max(0.0).powi(2)) as i32;
    canvas.disc(x + drift, y - drift / 2, 28, 0x190e30);
    canvas.disc(x + drift, y - drift / 2, 24, 0x250f37);
}

fn pines(canvas: &mut Canvas, horizon: i32, t: f32, warm: bool) {
    let inks = if warm {
        [0xba4044, 0x77233f, 0x421734, 0x190e2a]
    } else {
        [0x41759a, 0x284a79, 0x182953, 0x090f2e]
    };
    for (depth, ink) in inks.into_iter().enumerate() {
        let step = depth as i32;
        let speed = (t * (step * step + 1) as f32 * 2.0) as i32;
        for x in 0..canvas.width {
            let u = (x + speed + step * 47) as f32;
            let ridge = ((u * 0.047).sin() * 6.0 + (u * 0.09).cos() * 3.0) as i32;
            let edge = (x - canvas.width / 2).abs().min(96);
            let height = horizon + step * 14 + ridge - edge * (step + 1) / 8;
            canvas.line(x, height, x, canvas.height, ink);
            let seed = x + speed + 87 * step;
            if seed % (3 + step * 3) == 0 {
                let length = 6 + seed * 31 % (4 + step * 7) + edge * step / 11;
                pine(canvas, x, height + 3, length, ink);
            }
        }
    }
    for i in 0..24 {
        let x = ((i * 113) as f32 + t * 23.0) as i32 % canvas.width;
        let y = horizon + i * 71 % 62 - (t * 37.0) as i32;
        canvas.glint(x, y, i % 2, 0xffc964);
    }
}

pub(super) fn pine(canvas: &mut Canvas, x: i32, base: i32, height: i32, ink: u32) {
    canvas.line(x, base - height, x, base, ink);
    let branch = (height / 6).max(2);
    for i in 2..height - 2 {
        let r = (i / 2).min((i + 3 * (i % branch)) / 6);
        let y = base - height + i;
        canvas.span(x - r, y, r * 2 + 1, ink);
        if i % branch == branch - 1 {
            canvas.dot(x - r, y + 1, ink);
            canvas.dot(x + r, y + 1, ink);
        }
    }
}

fn lighthouse(canvas: &mut Canvas, sea: i32, t: f32) {
    let x = canvas.width / 2 + 42;
    let lamp = sea - 51;
    let sweep = ((t - 0.55) * 1.8).sin();
    for i in 0..=x {
        let y = lamp + (sweep * i as f32 * 0.63) as i32;
        let r = 1 + i / 8;
        let light = mix(0xffed99, 0x815dac, i.min(120), 120);
        canvas.line(x - i, y - r, x - i, y + r, light);
        canvas.dot(x - i, y - r, 0xffd688);
    }
    for y in lamp + 4..sea - 14 {
        let r = 4 + (y - lamp) / 11;
        canvas.span(x - r, y, 2 * r + 1, 0x291a48);
        canvas.span(x - r + 1, y, r + 1, 0xb55553);
        canvas.span(x - r + 1, y, r - 1, 0xffcf82);
        if (y - lamp) % 10 < 4 {
            canvas.dot(x - 1, y, 0x281738);
        }
    }
    for y in -10..=5 {
        let r = match y {
            ..=-5 => y + 10,
            -4 | 4 | 5 => 7,
            _ => 4,
        };
        canvas.span(x - r, lamp + y, 2 * r + 1, 0x151333);
    }
    canvas.disc(x, lamp, 3, 0xfa9b3b);
    canvas.glint(x, lamp, 7, 0xfffcb5);
    for i in 0..canvas.width {
        let distance = (i - x).abs();
        let rock = if i < x {
            (24 - distance * 3 / 4).max(0)
        } else {
            24 + distance / 6
        };
        let top = sea - rock - (i / 4 * 13 % 4);
        canvas.line(i, top, i, sea, 0x101436);
        if i % 7 < 4 {
            canvas.line(i, top, i, top + rock * 2 / 3, 0x352253);
        }
        if i > x + 10 && i % 6 == 0 {
            pine(canvas, i, top + 4, 9 + i * 31 % 17, 0x131637);
        }
    }
    for y in sea..canvas.height {
        let d = y - sea;
        let ink = mix(0x6064bc, 0x0b1947, d.min(36) / 3, 12);
        canvas.span(0, y, canvas.width, ink);
        let ripple = (((d * 27) as f32 + t * 8.0).sin() * 6.0) as i32;
        for i in 0..canvas.width / 24 {
            let start = (i * 69 + d * 41 + ripple) % canvas.width;
            canvas.span(
                start,
                y,
                4 + (i * d) % 14,
                if d % 4 == 1 { 0x56afe0 } else { 0x283978 },
            );
        }
        if d % 3 != 1 {
            let r = (15 - d / 3).max(2);
            canvas.span(x - r + ripple, y, 2 * r, 0xf88866);
            canvas.span(x + ripple - r / 2, y, r, 0xffdb86);
            canvas.span(canvas.width / 2 + ripple * 2 - r, y, r + 4, 0x96efff);
        }
    }
}

fn crystals(canvas: &mut Canvas, t: f32) {
    // A long bank of pale quartz behind a shorter, faster row of amethyst.
    for layer in [0, 1] {
        for sign in [-1, 1] {
            let mut x = -36;
            let mut seed = 73 + sign * 13 + layer * 23;
            while x < canvas.width + 36 {
                seed = (seed * 173 + 139) % 32749;
                let r = 6 + seed % 12;
                let lean = seed / 37 % 11 - 5;
                let rise = ((t * 2.4 - (seed % 7) as f32 * 0.046).clamp(0.0, 1.0) * 20.0) as i32;
                let length = (canvas.height / 2 - 67).max(0) + 9 + seed % 29 + rise - layer * 21;
                let edge = if sign == 1 { 0 } else { canvas.height - 1 };
                let cut = (t * canvas.height as f32) as i32 - seed % 63;
                let [lit, mid, tip, facet, rim] = match (layer, seed % 3) {
                    (1, _) => [0x472984, 0x261947, 0x8b4bc1, 0x5532a9, 0xb886ff],
                    (_, 0) => [0x435ac5, 0x2c2d79, 0x99f4ff, 0x638aff, 0xbbfbff],
                    _ => [0x7944bc, 0x452f88, 0xe69eff, 0x9a57e8, 0x88e8ff],
                };
                for i in 0..length {
                    let y = edge + i * sign;
                    let half = r.min((length - i) / 2);
                    let left = x - half + lean * i / 14;
                    let shine = (i - cut).abs() < 3;
                    canvas.span(left, y, 2 * half + 1, 0x1c103b);
                    canvas.span(left + 1, y, half, if shine { tip } else { lit });
                    canvas.span(left + half + 1, y, half / 2, mid);
                    if half < r {
                        canvas.span(left, y, half + 1, tip);
                        canvas.span(left + half + 1, y, half, facet);
                    }
                    canvas.dot(left, y, rim);
                }
                if seed % 3 == 1 {
                    canvas.glint(x + lean * length / 14, edge + length * sign, 3, 0x87efff);
                }
                x += r + 4;
            }
        }
    }
}
