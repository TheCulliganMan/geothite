//! Each explicit bridge already has a middle layer between Surf and Foot.
//! Dress that exact surface, then put the near timberwork and covered roof
//! on the higher actor-occluding layer. No traversal flags change.
use super::scenery::{Field, Point, Window};
use super::st_paul::masonry;
use crate::{RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

const LINE: u32 = 0x352a35;
const DARK: u32 = 0x612f32;
const PAINT: u32 = 0xb63c32;
const RED: u32 = 0xe45c39;
const OAK: u32 = 0xa66844;
const HONEY: u32 = 0xffc577;
const MILK: u32 = 0xffe5ae;
const TILE: u32 = 0x315369;

#[derive(Clone, Copy)]
enum Style {
    Narrows,
    StoneArch,
    Iron,
    Cedar,
    Valley,
}

struct Span {
    style: Style,
    at: Point,
}

pub(in crate::bevy_shell) struct Crossings {
    window: Window,
    spans: Vec<Span>,
    snow: bool,
}

impl Crossings {
    pub(in crate::bevy_shell) fn new(
        map: &RuntimeMapCatalogSnapshot,
        tileset: &RuntimeTilesetCatalogSnapshot,
        start: [i16; 2],
        time: &str,
        snow: bool,
    ) -> Self {
        let window = Window::new(start, time);
        let field = Field { map, tileset };
        let mut spans = Vec::new();
        let mut add = |style, x, y, w, h| {
            let at = [x * 16, y * 16];
            if !window.sees(at, w * 16, h * 16) {
                return;
            }
            for v in 0..h {
                for u in 0..w {
                    let role = match style {
                        Style::Iron | Style::Valley if u == 0 || u == w - 1 => "BRIDGE_EW_RAIL",
                        Style::Iron | Style::Valley => "BRIDGE_EW_DECK",
                        Style::Cedar => "BRIDGE_NS_DECK",
                        _ if v == 0 || v == h - 1 => "BRIDGE_NS_RAIL",
                        _ => "BRIDGE_NS_DECK",
                    };
                    if field.cell(x + u, y + v) != Some(role) {
                        return;
                    }
                }
            }
            spans.push(Span { style, at });
        };
        match (map.map_name.as_str(), tileset.tileset_id.as_str()) {
            // Actual north Route 3 crossing in the 2603 native pack: three
            // columns of three metatiles, 0x83 rail/deck, 0x84 deck,
            // 0x85 deck/rail. The underlying raw glyph 0x06 is a pale green
            // lawn even in snow. Authenticate every metatile and all 36
            // traversal quadrants before painting its existing bridge layer.
            ("MnR03C00R00", "mn_outdoor_headwaters_stairs")
                if (map.attributes.width,map.attributes.height)==(24,24)
                    && (1..=3).all(|y|(9..=11).all(|x|
                        field.block(x*2,y*2)==Some(0x83+(x-9) as u16))) =>
            {
                add(Style::Valley,18,2,6,6);
            }
            ("MnR15C00R00", "mn_shiner_narrows") => add(Style::Narrows, 38, 25, 8, 6),
            ("MnMinneapolis", "mn_minneapolis_city") => {
                for y in [12, 34, 54] {
                    add(Style::StoneArch, 32, y, 4, 6);
                }
            }
            ("MnStPaul", "kanto_glacier_rail") => {
                for x in [24, 54] {
                    add(Style::Iron, x, 52, 6, 2);
                }
            }
            ("MnLakeItasca", "mn_headwaters") => add(Style::Cedar, 22, 25, 2, 2),
            _ => {}
        }
        Self { window, spans, snow }
    }

    pub(in crate::bevy_shell) fn active(&self) -> bool {
        !self.spans.is_empty()
    }

    pub(in crate::bevy_shell) fn covered(&self) -> bool {
        self.spans.iter().any(|s| matches!(s.style, Style::Narrows))
    }

    pub(in crate::bevy_shell) fn deck(&self, data: &mut [u8]) {
        for span in &self.spans {
            let mut p = Brush { window: self.window, origin: span.at, data, overhead: false };
            match span.style {
                Style::Narrows => p.gallery(),
                Style::StoneArch => p.limestone(),
                Style::Iron => p.iron(),
                Style::Cedar => p.cedar(),
                Style::Valley => p.valley(self.snow),
            }
        }
    }

    pub(in crate::bevy_shell) fn overhead(&self, data: &mut [u8]) {
        for span in &self.spans {
            if matches!(span.style, Style::Narrows) {
                let mut p = Brush { window: self.window, origin: span.at, data, overhead: true };
                p.roof();
            }
        }
    }
}

struct Brush<'a> {
    window: Window,
    origin: Point,
    data: &'a mut [u8],
    overhead: bool,
}

impl Brush<'_> {
    fn dot(&mut self, u: i32, v: i32, ink: u32) {
        let [x, y] = self.origin;
        let Some(at) = self.window.offset(x + u, y + v) else { return };
        if !self.overhead && self.data[at + 3] == 0 {
            return;
        }
        let color = if self.window.night && ink == MILK { 0xffcd6b } else { self.window.tint(ink) };
        let [_, r, g, b] = color.to_be_bytes();
        // Cut away the lower roof slope over the path. Full-opacity
        // near posts still pass in front of walkers.
        let alpha = if self.overhead && (16..34).contains(&v) {
            139
        } else {
            255
        };
        self.data[at..at + 4].copy_from_slice(&[r, g, b, alpha]);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: u32) {
        for v in y..y + h {
            for u in x..x + w {
                self.dot(u, v, ink);
            }
        }
    }

    fn bands(&mut self, x: i32, y: i32, w: i32, colors: &[u32]) {
        for (i, &color) in colors.iter().enumerate() {
            self.rect(x, y + i as i32, w, 1, color);
        }
    }

    fn gallery(&mut self) {
        // Timber floor in reflected red light with sunlit open ends.
        for u in 0..128 {
            for v in 16..80 {
                let sun = u.min(127 - u) < 9 || (v >= 56 && (u + v / 2) % 32 < 17);
                let grain = (v + 3 * u + u / 8 * 29) % 41;
                let ink = match (u % 8, grain, sun) {
                    (0, _, _) => DARK,
                    (1, 0..=28, true) => HONEY,
                    (2..=5, 0..=3, _) => 0x885039,
                    (_, _, true) => 0xe8a064,
                    (_, _, false) if v < 34 => 0x795041,
                    (1, _, false) => 0xcf8552,
                    _ => OAK,
                };
                self.dot(u, v, ink);
            }
        }
        for x in (2..128).step_by(8) {
            for y in [36, 73] {
                self.dot(x, y, DARK);
                self.dot(x, y - 1, HONEY);
            }
        }
        for x in (0..128).step_by(32) {
            self.rect(x, 0, 32, 16, DARK);
            self.rect(x + 3, 3, 26, 9, 0x387b8b);
        }
    }

    fn roof(&mut self) {
        // Blue-green folded tin across the ridge, cream bargeboards,
        // alternating timber bays and a small ventilator with a finial.
        for x in 0..128 {
            let inset = (6 - x.min(127 - x)).max(0);
            for y in inset..=26 {
                let tone = match (y, (x + y / 4) % 9) {
                    (0 | 7 | 26, _) => LINE,
                    (1 | 8, _) => 0xb0dde1,
                    (2..=6, _) => TILE,
                    (_, 0) => 0x203848,
                    (_, 1) => 0x80b0b2,
                    (23..=25, _) => TILE,
                    _ => 0x49788a,
                };
                self.dot(x, y, tone);
            }
        }
        self.bands(0, 27, 128, &[MILK, HONEY, LINE, DARK, PAINT, RED, LINE]);
        for x in [1, 32, 63, 94, 124] {
            self.rect(x, 34, 4, 51, LINE);
            self.rect(x + 1, 34, 2, 50, PAINT);
            self.rect(x + 1, 34, 1, 48, RED);
            for dir in [-1, 1] {
                for k in 0..13 {
                    let u = x + 1 + dir * k;
                    if (0..128).contains(&u) {
                        self.bands(u, 43 - k, 1, &[LINE, HONEY, OAK, LINE]);
                        self.bands(u, 69 + k, 1, &[LINE, RED, PAINT, LINE]);
                    }
                }
            }
            self.dot(x + 1, 44, MILK);
            self.dot(x + 1, 72, HONEY);
        }
        self.rect(0, 80, 128, 16, DARK);
        for u in (0..128).step_by(4) {
            self.rect(u + 1, 80, 3, 11, PAINT);
            self.rect(u + 1, 80, 1, 11, RED);
        }
        self.bands(0, 77, 128, &[LINE, MILK, OAK, DARK]);
        self.bands(0, 90, 128, &[DARK, HONEY, OAK, DARK, LINE, 0x1e4552]);
        for u in [1, 32, 63, 94, 124] {
            self.rect(u, 79, 4, 14, LINE);
            self.rect(u + 1, 80, 2, 12, HONEY);
            self.dot(u + 1, 83, DARK);
        }
        self.rect(53, 7, 22, 14, LINE);
        self.rect(54, 8, 20, 12, PAINT);
        for u in [56, 62, 68] {
            self.rect(u, 10, 4, 8, DARK);
            self.rect(u + 1, 11, 2, 5, MILK);
        }
        self.bands(51, 6, 26, &[LINE, MILK, OAK]);
        for i in 0..6 {
            self.bands(50 + 2 * i, 6 - i, 28 - 4 * i, &[LINE, TILE]);
        }
        self.bands(51, 19, 26, &[LINE, MILK, DARK]);
        for x in [16, 110] {
            self.rect(x, 31, 2, 5, DARK);
            self.rect(x - 2, 35, 6, 8, LINE);
            self.rect(x - 1, 36, 4, 5, HONEY);
            self.rect(x, 36, 2, 4, MILK);
        }
    }

    fn limestone(&mut self) {
        // Twin Cities stone parapets with keystones and recessed arches.
        for y in [0, 80] {
            self.rect(0, y, 64, 16, LINE);
            for x in 0..64 {
                let edge = (x % 32 - 16_i32).abs();
                let curve = (edge * edge / 17).min(11);
                let cap = if edge < 3 { MILK } else if x % 6 == 0 { OAK } else { 0xd7a771 };
                self.rect(x, y + 4, 1, curve + 1, 0x996552);
                self.rect(x, y + 4 + curve, 1, (12 - curve).min(4), cap);
                if curve < 6 {
                    self.rect(x, y + 10 + curve, 1, 6 - curve, 0x286584);
                }
            }
            self.bands(0, y, 64, &[LINE, MILK, 0xd9995b, DARK]);
            for x in [2, 30, 58] {
                self.rect(x, y, 4, 15, DARK);
                self.rect(x + 1, y, 2, 13, HONEY);
                self.dot(x + 1, y + 3, MILK);
            }
        }
        // The river surface stays animated below the deck. Carry the brick
        // and limestone walks over the clipped span in the Foot layer only.
        for v in 16..80 {
            for u in 0..64 {
                let ink = match v {
                    32..=63 => {
                        let color = super::minneapolis::brick(u + self.origin[0], v + self.origin[1]);
                        [0xfed59c, 0xdd9267, 0xcb7d5c, 0xa35d4e][usize::from(color)]
                    }
                    16 | 79 => DARK,
                    17 | 78 => MILK,
                    _ if (u + v / 8 * 8) % 16 == 0 || v % 8 == 0 => 0xb99880,
                    _ => 0xe8ceab,
                };
                self.dot(u, v, ink);
            }
        }
    }

    fn iron(&mut self) {
        // Along the Saint Paul channel the rails run north/south.
        // Keep the channel on its own layer so Surf still passes below.
        for v in 0..32 {
            for u in 16..80 {
                let shade = masonry::deck(self.origin[0] + u, self.origin[1] + v);
                self.dot(u, v, [0x404458, 0x897266, 0xbe9f79, 0xe9d4a0][usize::from(shade)]);
            }
        }
        for u in [0, 80] {
            if self.origin[0] == 54 * 16 {
                self.rect(u, 0, 16, 32, LINE);
                for x in [1, 4, 8, 12, 14] {
                    self.rect(u + x, 0, 1, 32, RED);
                }
                for y in [0, 14, 28] {
                    self.bands(u, y, 16, &[LINE, HONEY, PAINT, LINE]);
                    self.dot(u + 3, y + 2, MILK);
                    self.dot(u + 12, y + 2, MILK);
                }
                continue;
            }
            self.rect(u, 0, 16, 32, 0x204965);
            for j in 0..32 {
                let a = (j % 16 - 8_i32).abs();
                self.rect(u + 3 + a, j, 3, 1, LINE);
                self.dot(u + 4 + a, j, 0x79c5bf);
            }
            for x in [u, u + 12] {
                self.rect(x, 0, 4, 32, LINE);
                self.rect(x + 1, 0, 2, 32, 0x38827d);
                self.rect(x + 1, 0, 1, 32, 0xa7ded1);
            }
            for v in [0, 14, 28] {
                self.bands(u, v, 16, &[LINE, 0xbbedde, 0x43897e, LINE]);
                self.dot(u + 2, v + 2, MILK);
                self.dot(u + 13, v + 2, MILK);
            }
        }
    }

    fn valley(&mut self, snow: bool) {
        // The 64px walking deck and 16px no-walk side strips already
        // exist. Staggered limestone slabs, dry kerbs, compacted winter
        // snow on the walking lane and snow caps on the railing posts.
        // Brush::dot refuses transparent pixels, retaining every source
        // bridge mask and Surf/Foot depth boundary.
        for v in 0..96_i32 {
            for u in 0..96_i32 {
                let side = u.min(95-u);
                let stagger = (v/8 % 2)*8;
                let mortar = v%8==0 || (u+stagger)%16==0;
                let grain = (u*11+v*17+(u/16)*29+(v/8)*37).rem_euclid(47);
                let stone = ((u+stagger)/16+v/8*3).rem_euclid(3) as usize;
                let ink = if side < 8 {
                    // Each railing is a narrow recessed iron member, not
                    // an additional traversable or collision-bearing tile.
                    if side==0 || side==7 {0x344657}
                    else if v%24<4 {if snow {0xe8f3f7} else {0xd5c6a2}}
                    else if side<=2 {if snow {0x9cadbd} else {0x8f978e}}
                    else if side==3 || side==5 {0x57646c}
                    else {0x7d8990}
                } else if side < 16 {
                    if side==8 || side==15 {if snow {0x718b9e} else {0x9f927e}}
                    else if v%16==0 {if snow {0xa3bdcb} else {0xa69a84}}
                    else if snow {0xe8f3f7} else {0xd5c6a2}
                } else if snow {
                    if mortar {0xb7cbd6}
                    else if side<23 || grain==0 {0xe8f3f7}
                    else {[0xdceaf0,0xd4e4eb,0xe0edf1][stone]}
                } else if mortar {0xada692}
                else if grain==0 {0xe4dac2}
                else {[0xd0c4aa,0xc7bcaa,0xd8ccb3][stone]};
                self.dot(u,v,ink);
            }
        }
    }

    fn cedar(&mut self) {
        for x in (0..32).step_by(4) {
            self.rect(x, 0, 1, 32, OAK);
            self.rect(x + 1, 4, 1, 22, HONEY);
            self.dot(x + 2, 5, DARK);
            self.dot(x + 2, 26, DARK);
        }
        for y in [0, 29] {
            self.bands(0, y, 32, &[DARK, HONEY, OAK]);
            for x in [1, 27] {
                self.bands(x, y, 4, &[LINE, MILK, DARK]);
            }
        }
    }
}
