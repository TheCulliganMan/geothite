//! Carry the field's mineral palette and underground landmarks into battle.
use super::super::cave_pixels::{Motif, Style};
use super::{HEIGHT, Ink, Scene, Shore, WIDTH};

fn rgb([r, g, b]: [u8; 3]) -> Ink {
    Ink::from_be_bytes([0, r, g, b])
}

pub(super) fn pool(style: Style) -> bool {
    matches!(style.motif, Motif::Basin | Motif::Frost)
        || matches!(style.map, "MnIronSump" | "MnIronPumpGallery")
}

// Layered light around the opening, with a low reflection on the floor.
fn chamber(s: &mut Scene, dark: Ink, rock: Ink, glow: Ink, floor: Ink) {
    s.band(0, 47, dark);
    s.band(47, HEIGHT - 47, floor);
    for y in 0..47 {
        s.wash(y, 0, WIDTH, rock, 5 + y / 2);
        for (radius, strength) in [(54, 3), (37, 4), (24, 5), (14, 6)] {
            let span = radius * radius - (43 - y) * (43 - y);
            if span > 0 {
                let r = span.isqrt();
                s.wash(y, 67 - r, 2 * r, glow, strength);
            }
        }
    }
    for y in 47..HEIGHT {
        let spread = (y - 47) / 2;
        s.wash(y, 0, WIDTH, dark, (spread / 2).min(18));
        let drift = Scene::orbit(y * 3, 3).0;
        for radius in [5, 12, 22] {
            let r = radius + spread / 2;
            s.wash(y, 67 - r + drift, 2 * r, glow, 5 - spread / 4);
        }
    }
    // Distant pillars sit behind the sharp, near edge of the ceiling.
    for (x, tip, r) in [
        (17, 39, 17),
        (32, 32, 12),
        (44, 28, 5),
        (51, 18, 6),
        (77, 22, 5),
        (89, 31, 9),
        (110, 37, 18),
        (145, 42, 24),
    ] {
        for y in 0..tip {
            let half = (tip - y) * r / tip + 1;
            s.wash(y, x - half, half * 2, dark, 14);
            s.wash(y, x - half, half, dark, 5);
        }
    }
    for x in s.columns() {
        let rise = (x - 67).abs().min(145) / 7 + Scene::orbit(x / 2, 3).1 + Scene::orbit(x, 2).0;
        for y in 42 - rise..47 {
            s.wash(y, x, 1, dark, if y < 45 - rise { 14 } else { 21 });
        }
    }
}

pub(super) fn draw(s: &mut Scene, style: Style, doubles: bool) {
    let [dark, rock, dust, rim, glow, water] = [
        style.shadow,
        style.rock,
        style.ground,
        style.sun,
        style.glow,
        style.water,
    ]
    .map(rgb);
    let ice = style.motif == Motif::Frost;
    let pool = pool(style);
    chamber(s, dark, rock, glow, if pool { water } else { rock });
    for x in s.repeats(15).filter(|x| !(0..160).contains(x)) {
        let height = 18 + (x * 7).rem_euclid(26);
        for y in 0..height {
            let r = 1 + (height - y) / 3;
            s.span(x - r, y, 2 * r, dark);
            s.span(x - r, y, r, rock);
            s.wash(y, x - r, 1, glow, 7 + y / 2);
        }
        s.glow(x, 43, 11, glow);
    }
    s.reflect(47, pool);
    // Hanging columns and long broken facets. The widest opening sits
    // over the crystals, cart or mushrooms in the gap between portraits.
    for (x, height, width) in [
        (0, 35, 15),
        (12, 25, 6),
        (20, 31, 8),
        (28, 20, 5),
        (34, 24, 8),
        (47, 16, 10),
        (55, 8, 6),
        (62, 11, 3),
        (74, 6, 9),
        (85, 12, 6),
        (96, 19, 11),
        (110, 13, 6),
        (119, 22, 8),
        (130, 15, 8),
        (141, 27, 10),
        (149, 19, 5),
        (158, 36, 12),
    ] {
        for y in 0..height {
            let pointed = width * (height - y) / height;
            let flat = (pointed + width / 4).min(width);
            s.span(x - flat, y, flat + pointed + 1, dark);
            let side = if x < 67 { pointed } else { -flat };
            s.wash(y, x.min(x + side), side.abs(), rock, 14);
            let edge = x + side;
            s.wash(
                y,
                edge,
                1,
                if ice { glow } else { dust },
                5 + 12 * y / height,
            );
        }
    }
    for (x, y, width) in [
        (0, 42, 24),
        (20, 40, 15),
        (42, 43, 28),
        (15, 46, 19),
        (60, 45, 23),
        (8, 53, 11),
        (43, 58, 18),
        (61, 51, 7),
        (76, 62, 14),
        (0, 66, 18),
        (52, 72, 8),
        (87, 76, 17),
        (125, 71, 12),
        (143, 46, 18),
        (135, 94, 23),
    ] {
        if pool && y >= 47 {
            let gleam = 9 + Scene::orbit(s.1 + y, 3).0;
            s.wash(y, x, width, glow, gleam);
            s.wash(y + 2, x - 3, width / 2, rim, 14 - gleam);
        } else {
            s.wash(y, x + 2, width, dark, 21);
            s.wash(y - 1, x, width - 2, dust, 8);
            s.wash(y - 2, x + 2, width / 2, dust, 7);
        }
    }
    match style.motif {
        Motif::Lamps => {
            // Parallel timber sets, drop lights and a mine cart on the rails.
            for x in s.repeats(26) {
                s.post(x, 4, 7, 41, dark);
                s.post(x + 1, 4, 4, 41, rock);
                s.post(x + 1, 4, 1, 41, dust);
                for h in 0..8 {
                    s.span(x + 5 + h, 23 - h, 3, dark);
                }
                s.post(x + 13, 13, 1, 13, dust);
                s.oval(x + 13, 26, 4, 5, dark);
                s.oval(x + 13, 26, 2, 4, glow);
                s.span(x + 12, 25, 2, rim);
            }
            s.band(11, 4, rock);
            s.band(14, 1, dust);
            s.band(43, 3, dark);
            s.band(43, 1, rim);
            for i in 0..7 {
                s.oval(
                    54 + i * 3,
                    35 - i % 3,
                    3,
                    3,
                    if i % 2 == 0 { glow } else { dark },
                );
            }
            for row in 0..7 {
                s.span(50 + row / 2, 35 + row, 27 - row, dark);
                s.span(
                    52 + row / 2,
                    35 + row,
                    23 - row,
                    if row == 0 { rim } else { dust },
                );
            }
            for x in [56, 69] {
                s.oval(x, 42, 3, 3, dark);
                s.oval(x, 42, 1, 1, glow);
            }
        }
        Motif::Mushrooms => {
            for (x, y, r) in [
                (8, 49, 10),
                (18, 47, 6),
                (47, 42, 6),
                (59, 41, 11),
                (70, 44, 6),
                (81, 44, 11),
                (151, 48, 10),
            ] {
                s.post(x - 2, y - r - 4, 5, r + 5, dark);
                s.post(x - 1, y - r - 3, 2, r + 3, rim);
                s.oval(x, y - r - 4, r, r / 2, glow);
                s.oval(x, y - r - 2, r, 2, dark);
                s.span(x - r + 1, y - r - 2, r * 2 - 2, dust);
                s.span(x - r / 2, y - r - 6, 3, rim);
                s.span(x + 1, y - r - 5, 2, rim);
            }
        }
        Motif::Agate | Motif::Ore => {
            for x in s.columns() {
                let y = 34 + (x.rem_euclid(37) - 18).abs() / 3 + x.rem_euclid(10) / 4;
                for (dy, c) in [
                    (0, dark),
                    (1, glow),
                    (2, rim),
                    (3, rock),
                    (5, dust),
                    (6, dark),
                ] {
                    s.span(x, y + dy, 1, c);
                }
            }
        }
        Motif::Basin | Motif::Frost | Motif::Calcite => {
            for (x, h, lean) in [
                (6, 20, 2),
                (14, 13, 6),
                (40, 8, -2),
                (57, 14, -6),
                (67, 22, 1),
                (74, 14, 5),
                (62, 9, -1),
                (84, 7, 2),
                (148, 17, -2),
                (155, 11, 5),
            ] {
                for row in 0..h {
                    let w = row.min(4).min(1 + h / 6);
                    let u = x + lean * (h - row) / h;
                    let v = 46 - h + row;
                    s.span(u - w, v, w * 2 + 1, dark);
                    s.span(u - w, v, w * 2, dust);
                    s.span(u - w, v, w, glow);
                    s.span(u - w, v, if row < 4 { w + 1 } else { 1 }, rim);
                    if row >= 5 {
                        s.wash(v, u, w, rock, row * 2);
                    }
                }
                s.span(x - 6, 46, 12, dark);
                s.span(x - 4, 45, 4, rock);
                s.span(x - 3, 44, 2, dust);
            }
        }
    }
    let far = if doubles {
        (119, 48, 44)
    } else {
        (124, 54, 36)
    };
    let shore = if ice { Shore::Snow } else { Shore::Rock };
    for (x, y, r) in [far, (40, 93, 54)] {
        s.bank(x, y, r, shore, [dark, rock, dust, rim]);
    }
}
