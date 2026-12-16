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
    s.band(0, HEIGHT, dark);
    for x in 0..WIDTH {
        let ridge = 21 + (x % 22 - 10).abs() / 2 + (x % 35 - 16).abs() / 2;
        for y in ridge..HEIGHT {
            let floor = if pool && y > 47 { water } else { rock };
            s.span(x, y, 1, if y < ridge + 2 { dust } else { floor });
        }
        let tip = 6 + (x % 17 - 8).abs() + ((x / 17) * 7) % 11;
        for y in 0..tip {
            s.span(
                x,
                y,
                1,
                if x % 17 < 5 {
                    rock
                } else if ice {
                    water
                } else {
                    dark
                },
            );
        }
        if ice {
            s.span(x, tip, 1, glow);
        }
    }
    for i in 0..68 {
        let y = 46 + i * 13 % 54;
        let x = (i * 47) % WIDTH;
        if pool {
            let off = s.drift(y);
            s.span(x + off, y, 4 + i % 9, rock);
            s.span(x + off, y - 1, 2 + i % 5, dust);
            if i % 4 == 0 {
                s.span(x + off + 1, y - 1, 2, glow);
            }
        } else {
            s.span(x, y, 2 + i % 5, dark);
            s.span(x, y - 1, 2, dust);
        }
    }
    match style.motif {
        Motif::Lamps => {
            // Parallel timber sets, drop lights and a mine cart on the rails.
            for x in (0..WIDTH).step_by(26) {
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
            for x in 0..WIDTH {
                let y = 34 + (x % 37 - 18).abs() / 3 + (x % 10) / 4;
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
            for (x, h) in [
                (6, 20),
                (14, 13),
                (40, 8),
                (57, 14),
                (67, 22),
                (74, 11),
                (84, 7),
                (148, 17),
                (155, 11),
            ] {
                for row in 0..h {
                    let w = (row / 2).min(4);
                    let u = x + row / 6;
                    let v = 46 - h + row;
                    s.span(u - w, v, w * 2 + 1, dark);
                    s.span(u - w, v, w, glow);
                    s.span(u - w, v, 1, rim);
                    s.span(u, v, w / 2, dust);
                }
            }
        }
    }
    let far = if doubles {
        (119, 48, 44)
    } else {
        (124, 54, 36)
    };
    for (x, y, r) in [far, (40, 94, 54)] {
        s.oval(x, y + 3, r, r / 4, dark);
        s.oval(x, y + 1, r, r / 4, glow);
        s.oval(x, y, r, r / 4, rim);
        s.oval(x, y, r - 3, r / 4 - 1, dust);
        s.oval(x, y + 1, r / 2, r / 8, rock);
    }
    s.foreground(if ice { Shore::Snow } else { Shore::Rock });
}
