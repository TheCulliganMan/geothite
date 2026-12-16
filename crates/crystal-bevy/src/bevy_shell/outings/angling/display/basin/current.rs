//! Local currents, underwater light and fixed fishing landmarks. Background
//! colors stay close to the water ramp to keep all three schools readable.
use super::{BED, Canvas, Habitat, Line, Palette, SURFACE, bubble, mix, ripple, wave};

pub(super) fn depths(c: &mut Canvas, line: &Line, p: &Palette, t: i32) {
    let habitat = line.water;
    let dark = habitat == Habitat::Cavern;
    for y in SURFACE..=BED {
        let z = y - SURFACE;
        let base = p.depth(y);
        c.rect(0, y, 160, 1, base);
        for i in 0..5 {
            let x = 8 + 39 * i - z / 3 + wave(t / 4 + 23 * i, 56, 6);
            let w = 6 + z / 7;
            let glow = if dark { 1100 } else { 580 };
            c.rect(x, y, w, 1, mix(base, p.foam, 72 - z, glow));
            c.rect(x + w + 2, y, 2, 1, mix(base, p.foam, 72 - z, glow * 2 / 3));
        }
    }
    // Pools of reflected light slowly split and rejoin beneath the surface.
    for n in 0..15 {
        let y = 39 + n * 31 % 37;
        let w = wave(t / 5 + n * 7, 25, 15) + 3;
        let x = (n * 41 + 5) % 175 - 10 + wave(t / 6 + n * 7, 27, 10);
        let ink = mix(p.depth(y), p.foam, 82 - y, 390);
        c.rect(x, y, w / 2, 1, ink);
        c.rect(x + w / 2, y - 1, w / 2, 1, ink);
    }
    match habitat {
        Habitat::Superior => wreck(c, p),
        Habitat::River => pilings(c, p, t),
        Habitat::Cavern | Habitat::Ice => crystals(c, p, t, habitat == Habitat::Ice),
        Habitat::Lake => cedar(c, p),
        Habitat::Reeds => stems(c, p, t),
    }
    bed(c, p, habitat, t);
    for i in 0..19 {
        let age = (i * 23 + t / (4 + i % 3)).rem_euclid(62);
        let flow = if habitat == Habitat::River {
            age / 3
        } else {
            0
        };
        let x = (3 + i * 67 + flow) % 162 - 2 + wave(t / 3 + 8 * i, 19, 3);
        bubble(c, p, x, 100 - age, i % 6 == 0);
    }
}

// The rusty lake freighter lists to starboard. Brass port rims and the mast
// silhouette remain fixed while beams and bubbles travel over the wreck.
fn wreck(c: &mut Canvas, p: &Palette) {
    let rust = mix(p.kelp, p.trim, 2, 5);
    let light = mix(p.glass, p.foam, 1, 4);
    for x in 0..92 {
        let y = 72 + x / 6;
        let h = (92 - x).min(17);
        c.rect(x, y, 1, h, p.kelp);
        c.dot(x, y, rust);
        if h > 6 {
            c.dot(x, y + 5, p.bottom);
        }
        if x % 10 < 3 && h > 6 {
            c.rect(x, y + 2, 1, 3, p.bottom);
        }
    }
    for i in 0..33 {
        let x = 10 + i;
        let y = 60 + i / 6;
        c.rect(x, y, 1, 14, p.kelp);
        c.dot(x, y, rust);
        if i % 7 < 4 {
            c.rect(x, y + 3, 1, 4, p.bottom);
        }
    }
    for n in 0..3 {
        c.line(55 + n, 81, 63 + n, 46, p.kelp);
    }
    c.line(55, 81, 63, 46, rust);
    c.line(50, 54, 74, 58, p.kelp);
    c.line(62, 49, 26, 63, p.kelp);
    c.line(62, 49, 88, 86, p.kelp);
    c.rect(21, 51, 8, 11, p.kelp);
    c.rect(20, 51, 10, 2, rust);
    c.rect(22, 55, 6, 2, p.bottom);
    c.dot(63, 46, light);
    c.dot(52, 54, light);
}

fn pilings(c: &mut Canvas, p: &Palette, t: i32) {
    for x in [14, 22, 128, 136] {
        c.rect(x, 35, 6, 64, p.kelp);
        c.rect(x, 35, 1, 64, p.bottom);
        c.rect(x + 4, 35, 1, 64, mix(p.trim, p.kelp, 3, 5));
        for y in [41, 45, 82, 85] {
            c.rect(x - 1, y, 8, 2, p.bottom);
            c.rect(x, y, 5, 1, mix(p.kelp, p.foam, 1, 5));
        }
    }
    for i in 0..12 {
        let x = (t / 3 + i * 37) % 180 - 12;
        let y = 43 + i * 13 % 50;
        c.rect(x, y, 4 + i % 10, 1, mix(p.depth(y), p.foam, 1, 5));
        if i % 3 == 0 {
            c.rect(x - 4, y + 1, 2, 1, p.glass);
        }
    }
}

fn crystals(c: &mut Canvas, p: &Palette, t: i32, ice: bool) {
    for i in 0..13 {
        let x = i * 14 - 3;
        let height = 11 + (i * 19) % 26;
        let lean = i % 5 - 2;
        let edge = mix(p.kelp, p.foam, 1, 3);
        let lit = mix(p.bottom, p.trim, 2, 5);
        for j in 0..height {
            let u = x + lean * (height - j) / 8;
            let w = (1 + j / 3).min(4 + i % 4);
            let y = BED - height + j;
            c.rect(u - w, y, w, 1, lit);
            c.rect(u, y, w, 1, p.kelp);
            c.dot(u - w, y, edge);
            if j < height / 4 {
                c.dot(u, y, edge);
            }
        }
        if !ice {
            let n = (t / 5 + i * 11) % 48;
            if n < 10 {
                c.star(
                    x + lean * height / 8,
                    BED - height,
                    1 + wave(n, 5, 2),
                    p.foam,
                );
            }
        }
    }
}

fn cedar(c: &mut Canvas, p: &Palette) {
    for i in 0..94 {
        let x = 67 + i;
        let y = 96 - i / 3;
        c.rect(x, y, 1, 3 + i / 15, p.kelp);
        c.dot(x, y, mix(p.trim, p.kelp, 1, 2));
        if (i + 5) % 23 == 0 {
            let dx = 9 + i / 11;
            c.line(x, y, x - dx, y - 11, p.kelp);
            c.line(x + 1, y, x - dx + 1, y - 11, p.kelp);
            c.line(x - dx, y - 11, x - dx + 1, y - 17, p.kelp);
            c.line(x - dx, y - 11, x - dx - 7, y - 14, p.kelp);
        }
    }
}

fn stems(c: &mut Canvas, p: &Palette, t: i32) {
    for i in 0..8 {
        let x = 8 + i * 21;
        let drift = wave(t / 5 + i * 19, 31, 4) - 2;
        for y in 35..98 {
            let u = x + drift + (y - 35) * (i % 3 - 1) / 6;
            c.dot(u, y, p.kelp);
            if y % 19 == 0 {
                c.line(u, y, u + 5, y - 5, mix(p.kelp, p.trim, 1, 3));
            }
        }
    }
}

fn bed(c: &mut Canvas, p: &Palette, habitat: Habitat, t: i32) {
    // A light gravel shelf catches the swimmers' shadows. Keep stones and
    // stems anchored while the five refracted bands above drift over them.
    let gravel = mix(p.kelp, p.foam, 1, 4);
    let ridge = mix(gravel, p.trim, 1, 3);
    for x in 0..160 {
        let depth = 10 + wave(x + 5, 23, 2) + wave(x, 9, 1);
        c.rect(x, BED - depth, 1, depth + 1, mix(p.bottom, gravel, 2, 3));
        c.rect(x, BED - depth + 1, 1, 8, gravel);
    }
    for i in 0..28 {
        let x = i * 6 - 4;
        let y = BED - 3 - (i * 7 % 9);
        c.rect(x, y, 2 + i % 5, 1, ridge);
        c.dot(x + 3, y + 1, p.kelp);
    }
    for i in 0..5 {
        let x = 8 + 39 * i - (BED - SURFACE) / 3 + wave(t / 4 + 23 * i, 56, 6);
        c.rect(x + 2, BED - 9, 11, 1, mix(gravel, p.foam, 1, 5));
        c.rect(x - 2, BED - 8, 6, 1, ridge);
    }
    for i in 0..18 {
        let x = i * 10 - 4;
        let r = 4 + i * 17 % 4;
        c.oval(x, BED, r, 2, p.bottom);
        c.rect(x - 2, BED - 2, r - 1, 1, p.kelp);
    }
    let leafy = matches!(habitat, Habitat::Lake | Habitat::River | Habitat::Reeds);
    for x in [1, 6, 12, 42, 48, 83, 128, 145, 151, 158] {
        let h = if leafy {
            10 + x * 37 % 20
        } else {
            6 + x * 17 % 8
        };
        for i in 0..h {
            let curve = wave(t / 5 + i + x, 23, 8) - 4;
            let u = x + curve * i / h;
            c.rect(u, BED - i, 2, 1, p.kelp);
            if i % 6 == 3 {
                let dx = if i % 4 == 1 { 4 } else { -4 };
                c.line(u, BED - i, u + dx, BED - i - 4, mix(p.trim, p.kelp, 2, 5));
            }
        }
    }
}

pub(super) fn surface(c: &mut Canvas, line: &Line, p: &Palette, t: i32) {
    let (period, amplitude, spacing) = match line.water {
        Habitat::Superior => (19, 3, 21),
        Habitat::River => (11, 2, 14),
        Habitat::Cavern => (28, 1, 30),
        Habitat::Reeds => (32, 1, 15),
        _ => (24, 2, 18),
    };
    let dir = if line.wind < 0 && line.water != Habitat::River {
        -1
    } else {
        1
    };
    let drift = t * dir / (8 - line.wind.abs().min(11) / 2);
    let blue = mix(p.glass, p.foam, 2, 5);
    for x in 0..160 {
        let phase = x - drift;
        let h = wave(phase, period, amplitude);
        let y = SURFACE - h;
        c.rect(x, y, 1, 2 + h, blue);
        if phase.rem_euclid(spacing) < spacing * 2 / 3 {
            c.dot(x, y, p.foam);
        }
        if (x + drift).rem_euclid(27) < 8 {
            c.dot(x, y + 3, p.glass);
        }
    }
    if line.water == Habitat::Reeds {
        for i in 0..8 {
            let x = 8 + i * 21 + wave(t / 5 + i * 19, 31, 4) - 2;
            let y = 34 + i % 3;
            c.oval(x, y, 7, 2, p.kelp);
            c.rect(x - 4, y - 2, 8, 1, p.trim);
            if i % 3 == 1 {
                c.oval(x, y - 3, 5, 2, [235, 109, 147]);
                c.oval(x, y - 5, 2, 2, [255, 187, 202]);
                c.dot(x, y - 4, p.foam);
            }
        }
    }
    if line.water == Habitat::Cavern {
        for x in [42, 93, 135] {
            let f = (t / 2 + x) % 64;
            if f < 13 {
                c.rect(x, 20 + f, 1, 2, p.foam);
            } else if f < 25 {
                ripple(c, x, f - 12, blue);
            }
        }
    }
}
