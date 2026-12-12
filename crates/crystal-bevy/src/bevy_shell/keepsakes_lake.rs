//! Lake at dusk and the currents under it. All motion is in LCD pixels.
use image::{Rgba, RgbaImage};

pub(super) type Ink = Rgba<u8>;
pub(super) const NIGHT: Ink = Rgba([16, 24, 49, 255]);
pub(super) const PINE: Ink = Rgba([24, 41, 74, 255]);
pub(super) const LAKE: Ink = Rgba([33, 74, 107, 255]);
pub(super) const BLUE: Ink = Rgba([49, 107, 140, 255]);
pub(super) const ICE: Ink = Rgba([99, 206, 222, 255]);
pub(super) const MIST: Ink = Rgba([206, 247, 231, 255]);
const HAZE: Ink = Rgba([74, 74, 132, 255]);
const LILAC: Ink = Rgba([148, 99, 156, 255]);
const PEACH: Ink = Rgba([247, 156, 140, 255]);
const LIGHT: Ink = Rgba([255, 231, 148, 255]);

pub(super) fn put(out: &mut RgbaImage, x: i32, y: i32, c: Ink) {
    if let Some(p) = out.get_pixel_mut_checked(x as u32, y as u32) {
        *p = c;
    }
}
pub(super) fn bar(out: &mut RgbaImage, x: i32, y: i32, len: i32, c: Ink) {
    for i in x.max(0)..(x + len).min(160) {
        put(out, i, y, c);
    }
}
fn wave(v: i32) -> i32 {
    [0, 1, 2, 3, 3, 3, 2, 1, 0, -1, -2, -3, -3, -3, -2, -1][v.rem_euclid(16) as usize]
}
fn pine(out: &mut RgbaImage, x: i32, base: i32, height: i32, c: Ink) {
    for row in 0..=height {
        let tier = (row * 5 / height).min(4);
        let w = (row * 6 / height - (tier + 1) / 2 + i32::from(row * 5 % height >= height * 3 / 4))
            .max(0);
        let y = base - height + row;
        bar(out, x - w, y, 2 * w + 1, c);
        if row > height / 2 && row % 3 == 0 {
            put(out, x + w + 1, y + 1, c);
            put(out, x - w - 1, y + 1, c);
        }
    }
}
pub(super) fn glint(out: &mut RgbaImage, x: i32, y: i32, r: i32) {
    for n in -r..=r {
        let d = n.abs();
        let c = if d * 2 >= r { ICE } else { MIST };
        put(out, x, y + n, c);
        if d <= r * 3 / 4 {
            put(out, x + n, y, c);
        }
        if d * 3 <= r {
            put(out, x + n, y + n, ICE);
            put(out, x - n, y + n, ICE);
        }
        if r >= 7 && d < r / 2 {
            bar(out, x - 1, y + n, 3, c);
        }
    }
    bar(out, x - 1, y, 3, LIGHT);
    put(out, x, y, MIST);
}

pub(super) fn shore(out: &mut RgbaImage, t: i32) {
    for y in 0..144 {
        let c = match y {
            0..=14 => NIGHT,
            15..=34 => PINE,
            35..=47 => HAZE,
            48..=56 => LILAC,
            57..=72 => PEACH,
            73..=85 => BLUE,
            86..=104 => LAKE,
            105..=122 => PINE,
            _ => NIGHT,
        };
        bar(out, 0, y, 160, c);
    }
    // Broken, long horizontal cloud banks at the edge of the afterglow.
    for (x, y, w, c) in [
        (14, 47, 37, LILAC),
        (102, 39, 30, HAZE),
        (55, 54, 47, PEACH),
        (141, 51, 35, PEACH),
        (116, 33, 22, HAZE),
    ] {
        let p = (x + t / 10) % 206 - 32;
        for dx in [p, p - 206] {
            bar(out, dx, y, w, c);
            bar(out, dx + 5, y - 1, w * 2 / 3, c);
            bar(out, dx + w / 3, y - 2, w / 4, c);
            bar(out, dx + w + 3, y, w / 4, c);
        }
    }
    // Constellations are fixed to the sky. Only their brightness changes.
    for (i, (x, y)) in [
        (5, 26),
        (15, 9),
        (24, 20),
        (47, 6),
        (61, 16),
        (56, 40),
        (73, 34),
        (98, 32),
        (110, 26),
        (135, 8),
        (150, 33),
        (129, 36),
        (90, 6),
        (81, 20),
        (10, 39),
        (72, 8),
        (145, 20),
    ]
    .into_iter()
    .enumerate()
    {
        let k = (t / 8 + 7 * i as i32) % 19;
        put(out, x, y, if k < 3 { MIST } else { BLUE });
        if k == 1 {
            bar(out, x - 1, y, 3, ICE);
            put(out, x, y - 1, ICE);
            put(out, x, y + 1, ICE);
        }
    }

    // Far bluffs, then two distinct stands of pines and a low island.
    for x in 0..160 {
        let h = 61 + wave(x / 4) + wave(x / 8 + 2);
        for y in h..73 {
            put(out, x, y, HAZE);
        }
    }
    for i in 0i32..56 {
        let x = i * 3;
        let h = 3 + (i * 13 % 6) + (x - 79).abs() / 10;
        pine(out, x, 70, h, PINE);
    }
    for x in 0..160 {
        let h = 68 + wave(x / 9 + 10) / 2;
        for y in h..=72 {
            put(out, x, y, PINE);
        }
        if !(49..=112).contains(&x) {
            for y in (69 - (x - 80).abs() / 24)..=75 {
                put(out, x, y, NIGHT);
            }
        }
    }
    for (x, h) in [
        (0, 31),
        (9, 25),
        (16, 14),
        (21, 17),
        (31, 10),
        (36, 8),
        (125, 12),
        (132, 16),
        (138, 12),
        (145, 24),
        (154, 36),
        (161, 27),
    ] {
        pine(out, x, 70, h, NIGHT);
    }
    // A single lit cabin on the opposite bank.
    for i in 0..9 {
        let w = (i + 1).min(5);
        bar(out, 109 - w, 61 + i, 2 * w + 1, NIGHT);
    }
    for y in 66..=67 {
        bar(out, 106, y, 2, LIGHT);
        bar(out, 110, y, 2, LIGHT);
    }
    bar(out, 102, 70, 14, NIGHT);
    for i in 0..92 {
        let y = 76 + (i * 29) % 67;
        let x = (i * 71 + t / (7 - i % 6)) % 177 - 16;
        let c = match y {
            76..=85 => LAKE,
            86..=104 => BLUE,
            105..=122 => LAKE,
            _ => PINE,
        };
        bar(out, x, y, 3 + (i * 31) % 12, c);
    }
    for i in 0..18 {
        let y = 76 + i * 3;
        let x = 34 + wave(t / 5 + i * 3) * (i + 6) / 8;
        bar(
            out,
            x - 3 - i / 3,
            y,
            7 + i / 2,
            if i < 11 { ICE } else { BLUE },
        );
        if i < 9 {
            bar(
                out,
                106 + wave(t / 6 + i * 5),
                y,
                5,
                if i < 4 { LIGHT } else { LILAC },
            );
        }
    }
    for i in 0..12 {
        let x = 58 + wave(i * 2 + t / 4) * 2;
        bar(
            out,
            x,
            73 + i * 2,
            28 - 2 * i,
            if i < 3 { PEACH } else { LILAC },
        );
    }
}

// Thin broken ellipses spread at water level, with light on the near edge.
pub(super) fn ring(out: &mut RgbaImage, x: i32, y: i32, r: i32, c: Ink) {
    if r < 2 {
        return;
    }
    let h = 1 + r / 6;
    let mut dy = h;
    for dx in 0..=r {
        while dy > 0 && (dx * h).pow(2) + (dy * r).pow(2) > (h * r).pow(2) {
            dy -= 1;
        }
        for sign in [-1, 1] {
            if dx > r / 3 || dx < r / 6 {
                put(out, x + sign * dx, y - dy, c);
            }
            if dx < r * 2 / 3 || dx > r * 3 / 4 {
                put(out, x + sign * dx, y + dy, c);
            }
        }
    }
}

pub(super) fn depths(out: &mut RgbaImage, t: i32) {
    // Project the bands of sunlight from a moving ceiling. Adjacent rays
    // share the same refraction so the shafts slide past one another slowly.
    let phase = t as f32 * 0.057;
    let mut shafts = [0.0_f32; 224];
    for (i, light) in shafts.iter_mut().enumerate() {
        let u = i as f32 + 3.5 * (phase + i as f32 * 0.06).sin();
        let wide = (u * 0.143 + phase * 0.4).sin();
        let fine = (u * 0.41 - phase * 0.17).cos();
        *light = 0.64 * wide.max(0.0).powi(3)
            + 0.22 * fine.max(0.0).powi(4)
            + 0.14 * (u * 0.86 + phase).sin().max(0.0);
    }
    for y in 0..144 {
        let depth = y as f32 / 144.0;
        let ceiling = (1.0 - depth).powi(3);
        let shimmer = 2.0 * (depth * 14.0 - phase).sin();
        let light = (1.0 - depth).powi(2);
        for x in 0..160 {
            let u = (x as f32 + 5.0 + depth * 52.0 + shimmer) as usize;
            let shaft = shafts[u] * (0.9 - depth * 0.74);
            let reflection = if y < 28 {
                let v = y as f32
                    + 2.5 * (x as f32 * 0.14 + phase).sin()
                    + 0.8 * (x as f32 * 0.31 - phase).cos();
                let glint = (v * 0.76 - phase * 1.6).sin().max(0.0);
                ((24.0 - v) / 24.0).max(0.0).powi(2) * (0.56 + glint * 0.7)
            } else {
                0.0
            };
            let c = Rgba([
                (8.0 + 14.0 * light + 49.0 * shaft + 83.0 * reflection) as u8,
                (14.0 + 121.0 * ceiling + 95.0 * shaft + 100.0 * reflection) as u8,
                (42.0 + 125.0 * light + 95.0 * shaft + 64.0 * reflection) as u8,
                255,
            ]);
            out.put_pixel(x, y, c);
        }
    }
    // A distant submerged ridge recedes behind the foreground reeds.
    for x in 0i32..160 {
        let dist = (x - 80).abs();
        let ridge = 139 - dist / 3 + wave(x / 7 + 1) * 2 + wave(x / 3);
        for y in ridge..144 {
            let c = if y == ridge {
                LAKE
            } else if y < ridge + 7 {
                PINE
            } else {
                NIGHT
            };
            put(out, x, y, c);
        }
    }
    for i in 0..30 {
        let x = (i * 57 + t / 2) % 184 - 23;
        let y = 3 + (i * 7) % 11 + wave(t / 5 + i);
        bar(
            out,
            x,
            y,
            4 + i * 3 % 17,
            if i % 3 == 0 { MIST } else { BLUE },
        );
    }
    for i in 0..52 {
        let x = (i * 47 + wave(t / 8 + i)) % 160;
        let y = 148 - (i * 53 + t / 3) % 156;
        put(out, x, y, if y > 67 { LAKE } else { ICE });
    }
}
pub(super) fn bubbles(out: &mut RgbaImage, t: i32) {
    for (i, x) in [6, 20, 32, 45, 115, 122, 136, 150, 23, 129, 142, 12]
        .into_iter()
        .enumerate()
    {
        let i = i as i32;
        let y = 154 - ((i * 53 + (t * (i % 3 + 2)) / 3) % 164);
        let x = x + wave(t / 5 + i * 5);
        if i % 3 == 0 {
            bar(out, x, y, 2, ICE);
            put(out, x, y - 1, MIST);
        } else {
            for (dy, w) in [(-2, 1), (-1, 2), (0, 2), (1, 2), (2, 1)] {
                put(out, x - w, y + dy, ICE);
                put(out, x + w, y + dy, BLUE);
            }
            put(out, x, y - 2, ICE);
            put(out, x, y + 2, BLUE);
            put(out, x - 1, y - 1, MIST);
        }
    }
    for (x, h, dir) in [
        (0, 46, 1),
        (7, 25, 1),
        (14, 30, 1),
        (26, 15, 1),
        (155, 46, -1),
        (150, 36, -1),
        (140, 22, -1),
        (136, 15, -1),
    ] {
        for j in 0..h {
            let p = x + dir * (j / 4 + wave(t / 8 + j / 6 + x) * j / h);
            let w = 1 + ((h - j) * 5 / h);
            bar(out, p - w, 143 - j, w * 2, NIGHT);
            put(out, p + dir * w, 143 - j, LAKE);
            if j % 10 < 5 {
                bar(out, p - w - 2, 143 - j, w + 2, NIGHT);
            }
        }
    }
}
