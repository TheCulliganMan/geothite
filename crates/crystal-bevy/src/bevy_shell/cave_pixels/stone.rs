//! Orthographic tiles for the exposed stone, paths and underground rivers.
use super::super::minnesota_field_ink::stone_steps;
use super::accents::Accent;
use super::style::Motif;
use super::{BattleTransitionTile, Color, Site, Style, Surface, daylight, ice, mix, seed, strata};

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
    let inlay = site.surface == Surface::Inlay && !accent.as_ref().is_some_and(Accent::covers_inlay);
    let ledge = strata::wall_glyph(style, site.block, site.tile, site.x, site.y);
    let shaft = mine_shaft(style.map, site);
    let feature = super::spring::detail(style.map, site);
    let gravel = crystal_render_api::minnesota_places::iron_gravel(
        style.map,
        site.block,
        site.x.rem_euclid(4) as u8,
        site.y.rem_euclid(4) as u8,
        u16::from(site.tile),
    );
    std::array::from_fn(|i| {
        let x = site.x * 8 + (i % 8) as i32;
        let y = site.y * 8 + (i / 8) as i32;
        let source = tile.palette[tile.indices[i] as usize];
        if let Some(color) = super::equipment::pixel(style, site, x, y) {
            return color;
        }
        if let Some(feature) = feature {
            let base = if feature == crystal_render_api::minnesota_places::spring::Detail::Bench {
                strata::floor(style, site, x, y)
            } else {
                pool(style, site, x, y, style.water)
            };
            return super::spring::paint(feature, style, x, y, base);
        }
        if solid {
            let color = strata::wall(style, site, x, y);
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
            return strata::floor(style, site, x, y);
        }
        if style.motif == Motif::Frost {
            return ice::pixel(style.map, site.block, u16::from(site.tile), x, y, source)
                .unwrap_or(source);
        }
        let u = x.rem_euclid(16);
        let v = y.rem_euclid(16);
        if gravel {
            let dust = strata::floor(style, site, x, y);
            let iron = mix(style.rock, [144, 67, 49], 15);
            return match (u, v) {
                (4..=6, 5) | (10..=11, 9) | (8, 12) => mix(iron, style.sun, 15),
                (3..=6, 6) | (9..=11, 10) | (8..=9, 13) | (12, 3) | (2, 10) => iron,
                (4..=7, 7) | (10..=12, 11) | (7..=9, 14) => mix(dust, style.shadow, 12),
                _ => dust,
            };
        }
        if shaft {
            return hatch(style, u, v, false);
        }
        if ledge {
            return strata::wall(style, site, x, y);
        }
        match site.tile {
            0x01 if site.block == 0x24 && x.rem_euclid(32) >= 16 && y.rem_euclid(32) >= 16 => {
                daylight::descent(style, u, v, strata::floor(style, site, x, y))
            }
            0x1a | 0x1b if matches!(site.block, 0x4c | 0x63) => {
                daylight::descent(style, u, v + 16, style.rock)
            }
            0x01 | 0x16 => strata::floor(style, site, x, y),
            0x14 => pool(style, site, x, y, source),
            0x0c | 0x0d | 0x1c | 0x1d => boulder(style, site, x, y),
            // This corner has a solid 16px foot below the left bank. The
            // same numbers in the industrial sheets are machinery instead.
            0x50..=0x53 if site.block == 0x4d && !style.industrial_sheet(site.block) => {
                boulder(style, site, x, y)
            }
            0x2a | 0x2b | 0x3a | 0x3b if site.block == 7 => hatch(style, u, v, false),
            0x22 | 0x23 | 0x32 | 0x33 if site.block == 0x0b => hatch(style, u, v, true),
            // A north-facing lip blocks only upward travel. Leave the lateral
            // route open, even where the neighboring glyph is another lip.
            0x24 if !site.bank[0] && v % 8 < 3 => match v % 8 {
                0 => style.shadow,
                1 => mix(style.rock, style.ground, 10),
                _ => mix(style.ground, style.rock, 12),
            },
            0x24 => strata::floor(style, site, x, y),
            0x36 | 0x37 if !style.industrial_sheet(site.block) => {
                // These two squares end at a bank. The Route 10 lookout
                // is level. The pump room has a half landing to turn west.
                let landing = match (style.map, site.block, x.div_euclid(16), y.div_euclid(16)) {
                    ("MnR10Cave1F", 0x12, 25, 9) => true,
                    ("MnIronPumpGallery", 0x30, 16, 11) => v >= 8,
                    _ => false,
                };
                if landing && site.south[1] {
                    return strata::floor(style, site, x, y);
                }
                let colors = [
                    style.sun,
                    mix(style.ground, style.sun, 8),
                    style.rock,
                    style.shadow,
                ];
                colors[stone_steps::shade(u as usize, v as usize)]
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

// The four boulder quadrants belong to one movement square. A broken
// upper face and scalloped cast shadow separate them from long ledges.
fn boulder(s: Style, site: Site, x: i32, y: i32) -> Color {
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
    const SLAB: [&[u8; 16]; 16] = [
        b"                ",
        b"      ######    ",
        b"    ##++++oo#   ",
        b"  ##+***++ooo#  ",
        b" #++++++ooxoo#  ",
        b" #+ooooooxxxox# ",
        b"#oooooxxx##xxx# ",
        b"#ooxxxxoooxxxxx#",
        b"#xxxooooxxxx#xx#",
        b" #oooooxxxx###x#",
        b" #xxooxxxx####. ",
        b"  #xxxxx####... ",
        b"  ########....  ",
        b"   .........    ",
        b"      ....      ",
        b"                ",
    ];
    const SPLIT: [&[u8; 16]; 16] = [
        b"     ####       ",
        b"    #+++o#      ",
        b"  ##+**+oo###   ",
        b" #++++oox#++o#  ",
        b" #+o+oox#++oox# ",
        b"#+oo+ox#oooxxx# ",
        b"#ooooxxooxxxxo# ",
        b"#oooxoxxxxxxoxx#",
        b" #oxxxx##xxooxx#",
        b" #oxx##xxooxxx#.",
        b" #xx##oxxxxxx##.",
        b"  ##xoxxxxx###..",
        b"  #xx#####..... ",
        b"   ###.......   ",
        b"    ......      ",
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
    let shape = match h % 3 {
        0 => SLAB,
        1 => SPLIT,
        _ => STONE,
    };
    match shape[v][u] {
        b'#' => mix(s.shadow, [0; 3], 7),
        b'.' => mix(strata::floor(s, site, x, y), s.shadow, 14),
        b'x' => mix(s.rock, s.shadow, 7),
        b'o' => mix(s.rock, s.ground, 10 + h % 6),
        b'+' => mix(s.ground, top, 6),
        b'*' => top,
        _ => strata::floor(s, site, x, y),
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
    // Round the waterline around corners of the bank.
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
