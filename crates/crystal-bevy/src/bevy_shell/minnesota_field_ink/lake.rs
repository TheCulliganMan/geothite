//! Long, broken strips of reflected sky on open water. The pack's moving
//! crest still catches light on every frame, with less contrast in the lee.

pub(super) mod boundary;
pub(super) mod superior;

use super::{BattleTransitionTile, Color, Palette, WATER, landscape};

pub(super) const GLYPH: u8 = 0x14;

// Some open-water blocks carry a two-glyph crest on a second blue
// palette. Bind both halves to the same lake, leaving reeds, lilies,
// fish and shoreline drawings on their own sheets.
pub(super) fn water_glyph(
    palette_map: &[u8],
    layout: &[u8],
    block: u16,
    [x, y]: [i32; 2],
    glyph: u8,
) -> bool {
    if glyph == GLYPH {
        return true;
    }
    if !matches!(glyph, 0xe4..=0xe7)
        || palette_map.get(usize::from(glyph)) != Some(&11)
    {
        return false;
    }
    let col = x.rem_euclid(4) as usize;
    let back = usize::from(glyph % 2 == 0);
    if col < back || col - back >= 3 {
        return false;
    }
    let left = usize::from(block) * 16 + y.rem_euclid(4) as usize * 4 + col - back;
    layout.get(left..left + 2) == Some(&[glyph | 1, glyph & !1])
}

pub(super) fn native_water(tile: &BattleTransitionTile) -> bool {
    // Mixed sheets can override the first ink for the clock. Only the
    // standard day and night ramps share this drawing at the lake address.
    tile.palette[1..] == WATER[1..] || tile.palette[1..] == [[41, 41, 140], [24, 24, 82], [0, 0, 0]]
}

// The shoreline clip reserves ink zero for dry pixels, but a moving crest
// can also use zero. Use the same authored mask as the pack builder.
#[derive(Clone, Copy)]
pub(super) struct WaterMask {
    rows: [u8; 8],
    ramp: Option<Palette>,
}

impl WaterMask {
    pub(super) fn ship(wet: u64) -> Self {
        Self { rows: wet.to_le_bytes().map(u8::reverse_bits), ramp: None }
    }

    pub(super) fn shoreline(wet:u64,ramp:Palette)->Self {
        Self{rows:wet.to_le_bytes().map(u8::reverse_bits),ramp:Some(ramp)}
    }

    pub(super) const OPEN: Self = Self {
        rows: [u8::MAX; 8],
        ramp: None,
    };

    pub(super) fn wet(self, x: usize, y: usize) -> bool {
        self.rows[y] & (0x80 >> x) != 0
    }

    pub(super) fn palette<'a>(&'a self, open: &'a Palette) -> &'a Palette {
        self.ramp.as_ref().unwrap_or(open)
    }
}

pub(super) fn mille_lacs_mask(glyph: u8, ramp: Palette) -> Option<WaterMask> {
    #[derive(serde::Deserialize)]
    struct Shore {
        masks: Vec<Mask>,
    }

    #[derive(serde::Deserialize)]
    struct Mask {
        wet: [u8; 8],
    }

    static SHORE: std::sync::OnceLock<Shore> = std::sync::OnceLock::new();
    let index = usize::from(glyph.checked_sub(0x60)?);
    let shore = SHORE.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../planning/minnesota/revisions/shore-watch-v01/route-terrain.json"
        ))
        .expect("embedded Mille Lacs shoreline masks")
    });
    Some(WaterMask {
        rows: shore.masks.get(index)?.wet,
        ramp: Some(ramp),
    })
}

type Strokes = [&'static [u8; 32]; 8];

const SWELL: Strokes = [
    b"....................::::::......",
    b"...............::++****++::.....",
    b"...........::++::..------.......",
    b".......:::++..-----.............",
    b".....::..--..............::.....",
    b".............::::::.............",
    b".............------.............",
    b"................................",
];

const CHOP: Strokes = [
    b".........:::....................",
    b".....::+++::...........:::......",
    b"....::..---.......::++**++:.....",
    b"....-----......:::..-----.......",
    b".................---............",
    b".......:........................",
    b"....::++*++::..........:::......",
    b"......-------...................",
];

const LEE: Strokes = [
    b".........................:......",
    b"....................:::.........",
    b"...............:::...---........",
    b".........:::..------............",
    b".........----...................",
    b"...:::............:::...........",
    b".....-----........---...........",
    b"................................",
];

const GLITTER: Strokes = [
    b"...................::...........",
    b"...................---..........",
    b"......::.................:......",
    b"....:++**+:............:........",
    b".......---..:::++**++:..........",
    b".......:.........---............",
    b"......................::........",
    b"................................",
];

#[derive(Clone, Copy)]
pub(super) struct Ripples {
    strokes: &'static Strokes,
    left: usize,
    top: i32,
    delay: usize,
    sparkle: Option<(usize, usize)>,
    reflected: u64,
    // Tile corners in NW, NE, SW, SE order. Both the native paint
    // and the moving strokes must sample exactly the same depth.
    water: Option<[Color; 4]>,
}

impl Ripples {
    pub(super) fn at([x, y]: [i32; 2]) -> Self {
        // Stagger each strip, then place its crest at a different height.
        // Euclidean division keeps the drawing continuous on negative borders.
        let band = y.div_euclid(2);
        let column = x + (landscape::variation(0, band) % 4) as i32;
        let choice = landscape::variation(column.div_euclid(4), band);
        let (strokes, sparkle) = match choice % 5 {
            0 => (&SWELL, None),
            1 => (&CHOP, Some((22, 2))),
            2 => (&GLITTER, Some((17, 4))),
            _ => (&LEE, None),
        };
        Self {
            strokes,
            sparkle,
            left: column.rem_euclid(4) as usize * 8,
            top: y.rem_euclid(2) * 8 - (choice / 5 % 9) as i32,
            delay: choice / 45 % 32,
            reflected: 0,
            water: None,
        }
    }

    pub(super) fn line(self, y: usize) -> Option<Line> {
        let row = (self.top + y as i32) as usize;
        let strokes = *self.strokes.get(row)?;
        let left = self.left.saturating_sub(3);
        let right = (self.left + 11).min(strokes.len());
        let flash = self
            .sparkle
            .filter(|&(x, y)| x >= left && x < right && y.abs_diff(row) <= 2)
            .map(|(x, y)| (x, y.abs_diff(row)));
        if flash.is_none() && strokes[left..right].iter().all(|&cell| cell == b'.') {
            return None;
        }
        Some(Line {
            strokes,
            flash,
            left: self.left,
            delay: self.delay,
            reflected: (self.reflected >> (y * 8)) as u8,
            water: self.water.map(|c| water_row(c, y)),
        })
    }

    pub(super) fn color(self, x: usize, y: usize, ink: u8, palette: &Palette) -> Color {
        let depth = if self.reflected & (1 << (y * 8 + x)) != 0 { 3 } else { 2 };
        let base = self.water.map_or(palette[depth], |c| interpolate(water_row(c, y), x));
        let Some(strokes) = self.strokes.get((self.top + y as i32) as usize) else {
            return base;
        };
        shade(strokes[self.left + x], ink, palette, 0, base)
    }
}

fn interpolate([a, b]: [Color; 2], offset: usize) -> Color {
    let t = (offset * 2 + 1) as u16;
    std::array::from_fn(|i| ((u16::from(a[i]) * (16 - t) + u16::from(b[i]) * t + 8) / 16) as u8)
}

fn water_row([nw, ne, sw, se]: [Color; 4], y: usize) -> [Color; 2] {
    [interpolate([nw, sw], y), interpolate([ne, se], y)]
}

pub(super) struct Line {
    water: Option<[Color; 2]>,
    strokes: &'static [u8; 32],
    flash: Option<(usize, usize)>,
    reflected: u8,
    left: usize,
    delay: usize,
}

impl Line {
    // The crest rolls in and back. A separate, faster flash crosses the
    // windward face. All four tiles in a strip share its phase and drawing.
    pub(super) fn draw(&self, tick: usize, wet: u8, crest: u8, palette: &Palette, data: &mut [u8]) {
        const DRIFT: [i32; 16] = [0, 1, 2, 3, 3, 3, 2, 1, 0, -1, -2, -3, -3, -3, -2, -1];
        let cycle = tick.wrapping_add(self.delay);
        let drift = DRIFT[cycle % DRIFT.len()];
        for (x, pixel) in data.chunks_exact_mut(4).enumerate() {
            if wet & (1 << x) == 0 {
                continue;
            }
            let col = self.left + x;
            let cell = self
                .strokes
                .get((col as i32 - drift) as usize)
                .copied()
                .unwrap_or(b'.');
            let distance = (cycle % 16 * 2).abs_diff(col);
            let glint = 6_usize.saturating_sub(distance) as u16;
            let ink = if crest & (1 << x) != 0 { 1 } else { 2 };
            let depth = if self.reflected & (1 << x) != 0 { 3 } else { 2 };
            let base = self.water.map_or(palette[depth], |ends| interpolate(ends, x));
            pixel[..3].copy_from_slice(&shade(cell, ink, palette, glint, base));
            // Only the two sharpest crest drawings catch a four-point glint.
            // Keep the moon's reflection cooler than the midday sun.
            if let Some((center, dy)) = self.flash {
                let pulse = (cycle % 32).abs_diff(11);
                let dx = col.abs_diff((center as i32 + drift) as usize);
                if (dx == 0 || dy == 0) && dx + dy + pulse <= 2 {
                    let intensity = 3 - (dx + dy + pulse) as u16;
                    for (c, sky) in pixel.iter_mut().zip(palette[0]) {
                        let white = (u16::from(sky) + 108).min(255);
                        *c = ((u16::from(*c) * (3 - intensity) + white * intensity) / 3) as u8;
                    }
                }
            }
        }
    }
}

fn shade(stroke: u8, ink: u8, palette: &Palette, glint: u16, base: Color) -> Color {
    let moving = matches!(ink, 0 | 1);
    let (light, shade): (u16, u16) = match stroke {
        b'*' => (if moving { 16 } else { 13 }, 0),
        b'+' => (if moving { 13 } else { 9 }, 0),
        b':' => (if moving { 9 } else { 4 }, 0),
        b'-' => (if moving { 3 } else { 0 }, 2),
        _ => return base,
    };
    let light = (light + glint).min(16 - shade);
    std::array::from_fn(|i| {
        let sky = u16::from(palette[0][i]) + glint * 10;
        let depth = u16::from(base[i]);
        ((depth * (16 - light - shade) + sky * light + 8) / 16).min(255) as u8
    })
}
