//! Orthographic tiles for the exposed stone, paths and underground rivers.
use super::accents::Accent;
use super::style::Motif;
use super::{BattleTransitionTile, Color, Site, Style, Surface, ice, mix, seed};

pub(super) fn draw(style: Style, site: Site, tile: &BattleTransitionTile) -> [Color; 64] {
    let solid = site.outside || site.surface.solid(style, site.block);
    let accent = if solid && !site.outside {
        Accent::at(
            style,
            site.x.div_euclid(4),
            site.y.div_euclid(4),
            site.block,
            !site.rock[2] && site.surface == Surface::Native,
        )
    } else {
        None
    };
    let inlay = site.surface == Surface::Inlay && !accent.as_ref().is_some_and(Accent::machine);
    let shaft = mine_shaft(style.map, site);
    std::array::from_fn(|i| {
        let x = site.x * 8 + (i % 8) as i32;
        let y = site.y * 8 + (i / 8) as i32;
        let source = tile.palette[tile.indices[i] as usize];
        if solid {
            let color = bedrock(style, site, x, y);
            if inlay {
                // Preserve the authored silhouette of each fossil, lamp
                // and crystal. Let its stone backing join the surrounding
                // strata instead of framing the motif in a square.
                return match tile.indices[i] {
                    0 => mix(style.glow, [255, 249, 222], 22),
                    1 => mix(style.rock, style.glow, 23),
                    2 => mix(color, style.rock, 10),
                    _ => color,
                };
            }
            return accent.as_ref().map_or(color, |a| {
                a.pixel(style, x.rem_euclid(32), y.rem_euclid(32), color)
            });
        }
        if site.surface == Surface::Floor {
            return floor(style, site, x, y);
        }
        if style.motif == Motif::Frost {
            return ice::pixel(style.map, site.block, u16::from(site.tile), x, y, source)
                .unwrap_or(source);
        }
        let u = x.rem_euclid(16);
        let v = y.rem_euclid(16);
        if shaft {
            return hatch(style, u, v, false);
        }
        match site.tile {
            0x01 if site.block == 0x24 && x.rem_euclid(32) >= 16 && y.rem_euclid(32) >= 16 => {
                threshold(style, u, v, floor(style, site, x, y))
            }
            0x1a | 0x1b if matches!(site.block, 0x4c | 0x63) => {
                // Daylight through the narrow opening below the walking tile.
                let edge = u.min(15 - u);
                if edge * 2 < v {
                    ledge(style, 0x26, x, y)
                } else if edge * 2 == v || v == 7 {
                    style.shadow
                } else {
                    mix([255, 249, 207], style.sun, v * 4)
                }
            }
            0x01 | 0x16 => floor(style, site, x, y),
            0x14 => pool(style, site, x, y, source),
            0x0c | 0x0d | 0x1c | 0x1d => boulder(style, x, y),
            // This corner has a solid 16px foot below the left bank. The
            // same numbers in the industrial sheets are machinery instead.
            0x50..=0x53 if site.block == 0x4d && !special(style, site.block) => {
                boulder(style, x, y)
            }
            0x2a | 0x2b | 0x3a | 0x3b if site.block == 7 => hatch(style, u, v, false),
            0x22 | 0x23 | 0x32 | 0x33 if site.block == 0x0b => hatch(style, u, v, true),
            0x05 | 0x07 | 0x0a | 0x0b => {
                let a = if matches!(site.tile, 5 | 10) {
                    x.rem_euclid(8)
                } else {
                    7 - x.rem_euclid(8)
                };
                let b = if matches!(site.tile, 5 | 7) {
                    y.rem_euclid(8)
                } else {
                    7 - y.rem_euclid(8)
                };
                match a + b {
                    0..=3 => style.shadow,
                    4..=6 => mix(style.rock, style.shadow, 14),
                    7..=8 => style.rock,
                    9 => mix(style.ground, style.sun, 8),
                    _ => mix(style.ground, style.rock, 13),
                }
            }
            // Mixed mine blocks still use the standard bank and ledge
            // glyphs alongside their own grilles and machinery.
            // The top edge blocks northward movement only. Carry the path
            // right up to the lip so a lateral route still reads as open.
            0x24 if v >= 4 => floor(style, site, x, y),
            0x15 | 0x17 | 0x24..=0x27 => ledge(style, site.tile, x, y),
            0x36 | 0x37 if !special(style, site.block) => {
                if u == 0 || u == 15 || v % 4 == 3 {
                    style.shadow
                } else if u == 1 || u == 14 {
                    style.rock
                } else if v % 4 == 0 {
                    style.sun
                } else {
                    mix(style.ground, style.sun, 6)
                }
            }
            _ => source,
        }
    })
}

// The Iron Range sheets put a shaft in the northeast quadrant, sometimes
// beside a track or a pump. Only its four glyphs get the brass ladder.
fn mine_shaft(map: &str, site: Site) -> bool {
    let first = match (map, site.block) {
        ("MnIronHaulage" | "MnIronPumpGallery", 0x46 | 0x56 | 0x57)
        | ("MnIronVentilation", 0x46) => 0x41,
        ("MnIronSump", 0x46 | 0x4e) => 0x55,
        ("MnIronDrillCore", 0x47) => 0x52,
        _ => return false,
    };
    let col = site.x.rem_euclid(4) as u8;
    let row = site.y.rem_euclid(4) as u8;
    col >= 2 && row < 2 && site.tile == first + 2 * row + col - 2
}

// Two bands of reflected daylight lead down to the matching sill. Keep
// them entirely on the exit square, with a clear tread above the opening.
fn threshold(s: Style, u: i32, v: i32, ground: Color) -> Color {
    let inset = u.min(15 - u);
    let light = mix(s.sun, [255, 254, 222], 23);
    let beam = mix(ground, light, v * 2 - 7);
    if inset < 2 {
        return beam;
    }
    match v - inset / 2 {
        5..=6 => light,
        7 => mix(s.rock, s.ground, 12),
        11 => s.sun,
        _ => beam,
    }
}

// The four boulder quadrants belong to one movement square. A broken
// upper face and scalloped cast shadow separate them from long ledges.
fn boulder(s: Style, x: i32, y: i32) -> Color {
    const STONE: [&[u8; 16]; 16] = [
        b"     ######     ",
        b"   ##++++oo##   ",
        b"  #+**+++ooox#  ",
        b" #+*++++ooxxox# ",
        b" #+++oooxoooxx# ",
        b"#++o+ooxooooxxx#",
        b"#+oo+oxoooooxxx#",
        b"#ooooxooooxxxxx#",
        b"#ooxxooooxxx##x#",
        b"#oxxxooxxxxxx###",
        b" #xxxxxxxxxx### ",
        b" #xx###xx#####. ",
        b"  ###########.. ",
        b"   ...........  ",
        b"     .......    ",
        b"                ",
    ];
    let h = seed(x.div_euclid(16), y.div_euclid(16));
    let u = x.rem_euclid(16) as usize;
    let v = y.rem_euclid(16) as usize;
    let top = if h % 5 == 0 {
        mix(s.sun, s.glow, 11)
    } else {
        s.sun
    };
    match STONE[v][if h % 3 == 0 { 15 - u } else { u }] {
        b'#' => mix(s.shadow, [0; 3], 7),
        b'.' => mix(s.ground, s.shadow, 13),
        b'x' => mix(s.rock, s.shadow, 7),
        b'o' => mix(s.rock, s.ground, 10 + h % 6),
        b'+' => mix(s.ground, top, 6),
        b'*' => top,
        _ => s.ground,
    }
}

fn hatch(s: Style, x: i32, y: i32, up: bool) -> Color {
    let brass = [255, 196, 87];
    let step = if up { y } else { 15 - y };
    match (x, y) {
        (0 | 15, 0 | 15) => s.ground,
        (0 | 15, _) | (_, 0 | 15) => s.shadow,
        (1 | 14, _) | (_, 1 | 14) => s.rock,
        (3 | 11, _) => brass,
        (4 | 12, _) => [152, 73, 39],
        (5..=10, _) if step % 4 == 0 => [255, 231, 162],
        (5..=10, _) if step % 4 == 1 => [191, 112, 53],
        _ => mix(s.shadow, [0; 3], 17),
    }
}

fn margin(site: Site, x: i32, y: i32) -> i32 {
    let u = x.rem_euclid(8);
    let v = y.rem_euclid(8);
    let mut d = 8;
    // Include the four diagonal cells. Without their contribution each
    // boulder casts a square cross and banks end in a bright right angle.
    let corner = |a: i32, b: i32| a.max(b) + a.min(b) / 2 + 1;
    for (gap, bank) in [
        v,
        7 - u,
        7 - v,
        u,
        corner(u, v),
        corner(7 - u, v),
        corner(7 - u, 7 - v),
        corner(u, 7 - v),
    ]
    .into_iter()
    .zip(site.bank)
    {
        if bank {
            d = d.min(gap);
        }
    }
    d
}

fn special(style: Style, block: u16) -> bool {
    block >= 0x40
        && matches!(
            style.map,
            "MnIronHaulage"
                | "MnIronPumpGallery"
                | "MnIronDrillCore"
                | "MnIronVentilation"
                | "MnIronSump"
        )
}

// The fracture lines of a shelf run across several blocks. Fold their
// ends back on themselves so that the strata break into separate crags.
fn outcrop(s: Style, x: i32, y: i32, base: Color) -> Color {
    let fold = |t: i32, n: i32| (t.rem_euclid(2 * n) - n).abs();
    let level = y + fold(x, 69) / 3 - fold(x + 29, 25) / 3 + fold(x, 11) / 4;
    let layer = level.div_euclid(28);
    let along = x + layer * 39;
    let split = seed(along.div_euclid(83), layer);
    let u = along.rem_euclid(83) - 41;
    let h = level.rem_euclid(28) - 5;
    let span = 23 + split % 17;
    let lip = (u.abs() - span + 11).max(0) / 2;
    let ridge = h - lip;
    if u.abs() >= span || ridge < 0 || ridge > (span - u.abs()).min(16) {
        return base;
    }
    let cut = (u + split + h / 3).rem_euclid(17);
    let tint = match (ridge, cut) {
        (0, 3..=13) if split % 3 == 0 => return mix(s.rock, s.ground, 5),
        (0, 2..=15) => 24,
        (1..=3, 2..=13) => 16,
        (4, 4..=12) | (8, 7..=11) => 12,
        (2.., 0..=1) | (5..=7, _) => return mix(s.shadow, [0; 3], 5),
        (9.., _) => 4,
        _ => 8,
    };
    mix(base, s.rock, tint)
}

// A narrow light-catching lip surrounds the exposed edges of the rock.
fn bedrock(s: Style, site: Site, x: i32, y: i32) -> Color {
    let u = x.rem_euclid(32);
    let v = y.rem_euclid(32);
    let band = y + (x.div_euclid(6) + x.div_euclid(17)).rem_euclid(5);
    let row = band.div_euclid(12);
    let slab = x + row * 11 + band.rem_euclid(12) / 4;
    let hash = seed(slab.div_euclid(27), row);
    let a = slab.rem_euclid(27);
    let b = band.rem_euclid(12);
    let seam = a == 0 || b == 0 || (a < 4 && b + a == 4);
    let base = if seam {
        0
    } else if b == 1 && a < 18 {
        10
    } else if a < 4 {
        8
    } else {
        2 + hash % 5
    };
    let mut depth = 32;
    for (d, wall) in [v, 31 - u, 31 - v, u].into_iter().zip(site.rock) {
        if !wall {
            depth = depth.min(d);
        }
    }
    let dark = mix(s.shadow, s.rock, base + (15 - depth).max(0) / 2);
    if site.outside {
        return mix(s.shadow, dark, 19);
    }
    let dark = mix(dark, outcrop(s, x, y, dark), 16);
    if depth > 9 {
        return dark;
    }
    let edge = if !site.rock[2] && depth == 31 - v || !site.rock[0] && depth == v {
        x
    } else {
        y
    };
    let p = edge.rem_euclid(17);
    let bevel = (p - 8).abs() / 3 + seed(edge.div_euclid(17), 7) % 3;
    let h = depth + bevel;
    match h {
        0..=2 => mix(s.shadow, [0; 3], 8),
        3..=5 if p < 2 => s.shadow,
        3..=5 => mix(s.shadow, s.rock, 17),
        6 if p > 2 => mix(s.rock, s.ground, 14),
        7 if p > 2 => mix(s.rock, s.ground, 4),
        _ => dark,
    }
}

fn ledge(s: Style, id: u8, x: i32, y: i32) -> Color {
    let (along, high) = match id {
        0x15 => (y, x.rem_euclid(16)),
        0x17 => (y, 15 - x.rem_euclid(16)),
        0x24 => (x, y.rem_euclid(8)),
        _ => (x, 15 - y.rem_euclid(16)),
    };
    let seam = (along + high.div_euclid(6) * 5).rem_euclid(13);
    let slope = (seam - 6).abs() / 3;
    let edge = high - slope;
    let face = mix(s.shadow, s.rock, 16 + seed(along.div_euclid(13), 4) % 16);
    match edge {
        ..=0 => s.shadow,
        1 if seam > 4 => mix(s.rock, s.ground, 13),
        2..=4 if seam > 1 => face,
        5 if seam > 1 => mix(s.rock, s.ground, 24),
        6 if seam > 1 => mix(s.ground, s.sun, 11),
        7..=12 if seam > 1 => mix(s.rock, s.ground, 8),
        13.. => mix(s.rock, s.ground, 21),
        _ => mix(s.shadow, s.rock, 6),
    }
}

// Keep the centre of each walking lane clear. Only the surrounding bank
// casts shade here. The placed fossils and mineral seams supply the detail.
fn floor(s: Style, site: Site, x: i32, y: i32) -> Color {
    let u = x.rem_euclid(32);
    let v = y.rem_euclid(32);
    let mut edge = 32;
    for (d, rock) in [v, 31 - u, 31 - v, u].into_iter().zip(site.rock) {
        if rock {
            edge = edge.min(d);
        }
    }
    mix(
        s.ground,
        s.rock,
        ((10 - edge).max(0) * 2).max((6 - margin(site, x, y)).max(0) * 3),
    )
}

fn pool(s: Style, site: Site, x: i32, y: i32, source: Color) -> Color {
    let edge = margin(site, x, y);
    let row = y.div_euclid(9);
    let ripple = (x + seed(row, 37) % 41).rem_euclid(41);
    let glint = source[0].max(source[1]) > 104;
    let current = match (ripple, y.rem_euclid(9)) {
        (1..=5, 2) | (6..=10, 1) | (25..=28, 6) => 7,
        (11..=12, 1) | (21..=24, 7) | (15, 3) => 13,
        (1..=6, 3) | (22..=25, 8) => -3,
        _ => 0,
    };
    let shine = if glint {
        if ripple < 11 { 5 } else { 2 }
    } else {
        0
    };
    let deep = mix(
        s.water,
        s.shadow,
        if (x.div_euclid(9) + y.rem_euclid(34)).rem_euclid(19) < 5 {
            7
        } else {
            1
        },
    );
    let shallow = mix(s.water, [78, 222, 224], 14);
    let rim = mix(s.glow, [137, 232, 255], 22);
    mix(
        mix(deep, shallow, (8 - edge) * 3),
        rim,
        current + shine + if edge == 1 { 10 } else { 0 },
    )
}
