//! Each explicit bridge already has a middle layer between Surf and Foot.
//! Dress that exact surface, then put the near timberwork and covered roof
//! on the higher actor-occluding layer. No traversal flags change.
mod craft;
pub(in crate::bevy_shell) use craft::{prairie as prairie_craft, valley as valley_craft};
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
    FrostFootbridge,
}

// Exact known metatile courses at the original authored crossing
// addresses. Preserve the separately validated collision quadrants.
fn native_block(style:Style,u:i32,v:i32)->u16 {
    match style {
        Style::Narrows if v==0=>0xab+(u/2) as u16,
        Style::Narrows if v==5=>[0xaf,0xb0,0xb0,0xb1][(u/2) as usize],
        Style::Narrows=>0x86,
        Style::StoneArch=>0x9a+(v/2) as u16,
        Style::Iron=>0x80+(u/2) as u16,
        Style::Cedar=>0x91+v as u16,
        Style::Valley|Style::FrostFootbridge=>0x83+(u/2) as u16,
    }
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
                        Style::Iron | Style::Valley | Style::FrostFootbridge if u == 0 || u == w - 1 => "BRIDGE_EW_RAIL",
                        Style::Iron | Style::Valley | Style::FrostFootbridge => "BRIDGE_EW_DECK",
                        Style::Cedar => "BRIDGE_NS_DECK",
                        _ if v == 0 || v == h - 1 => "BRIDGE_NS_RAIL",
                        _ => "BRIDGE_NS_DECK",
                    };
                    if field.cell(x + u, y + v) != Some(role)
                        || field.block(x+u,y+v)!=Some(native_block(style,u,v)) {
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
            // Actual Route 5 south footbridge is one native 83/84/85
            // row. The 96x32 rail/deck layer retained the old summer
            // references even in snow. Keep its clear art and exact role.
            ("MnR05C00R02", "mn_headwaters")
                if snow && (map.attributes.width,map.attributes.height)==(32,8)
                    && (10..=12).all(|x|field.block(x*2,12)==Some(0x83+(x-10) as u16))
                    && tileset.palette_map.get(6)==Some(&0) && tileset.palette_map.get(0x4a)==Some(&0) =>
            {
                add(Style::FrostFootbridge,20,12,6,2);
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
                Style::Narrows => p.gallery(self.snow),
                Style::StoneArch => p.limestone(self.snow),
                Style::Iron => p.iron(self.snow),
                Style::Cedar => p.cedar(self.snow),
                Style::Valley => p.valley(self.snow),
                Style::FrostFootbridge => p.frost_footbridge(),
            }
        }
    }

    pub(in crate::bevy_shell) fn overhead(&self, data: &mut [u8]) {
        for span in &self.spans {
            if matches!(span.style, Style::Narrows) {
                let mut p = Brush { window: self.window, origin: span.at, data, overhead: true };
                p.roof(self.snow);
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

    fn gallery(&mut self,snow:bool) {
        // Timber floor in reflected red light with sunlit open ends.
        for u in 0..128 {
            for v in 16i32..80 {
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
                // The enclosed red gallery is sheltered. Only its two
                // windblown open thresholds have a shallow packed apron.
                let edge=u.min(127-u);
                let drift=4+(v*7+v/5).rem_euclid(7);
                let ink=if snow && edge<drift {match (u%8,edge==drift-1){
                    (0,_)=>0x93a9b6,(_,true)=>0xc6dce5,_=>0xe5f2f7
                }}else{ink};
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

    fn roof(&mut self, snow: bool) {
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
                // Accumulation follows the exposed tin slope, never the
                // indoor gallery or bargeboards. Uneven wind-scoured runs
                // leave the lower folded seams visible beneath the snow.
                let tone = if snow {
                    let drift = [15, 18, 16, 13, 17, 19, 14, 16, 20, 17, 13, 16, 18, 15, 12, 15];
                    let i = (x / 8) as usize;
                    let f = x % 8;
                    let edge = (drift[i] * (8 - f) + drift[(i + 1).min(15)] * f) / 8
                        + ((x * 17 + x / 5) % 7 == 0) as i32;
                    match y {
                        0 | 26 => tone,
                        1 => 0xf0f9fc,
                        2..=5 => if (x + y * 3) % 17 == 0 { 0xe0f1f7 } else { 0xf3fafe },
                        6 | 7 => 0xb8d8e4,
                        _ if y < edge - 1 => if (x + y / 2) % 13 == 0 { 0xd3e9f2 } else { 0xeaf5f9 },
                        _ if y == edge - 1 => 0xd2e9f3,
                        _ if y == edge => 0xa9cedd,
                        _ => tone,
                    }
                } else { tone };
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
        self.bands(0, 77, 128, if snow { &[LINE,0xe9f6fb,0xa8c4d0,DARK] } else { &[LINE,MILK,OAK,DARK] });
        self.bands(0, 90, 128, if snow { &[DARK,0xdcebf1,0x91aab8,DARK,LINE,0x1e4552] } else { &[DARK,HONEY,OAK,DARK,LINE,0x1e4552] });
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
            self.bands(50 + 2 * i, 6 - i, 28 - 4 * i,
                if snow { &[0xc6e0eb, 0xf0f9fc] } else { &[LINE, TILE] });
        }
        self.bands(51, 19, 26, &[LINE, MILK, DARK]);
        for x in [16, 110] {
            self.rect(x, 31, 2, 5, DARK);
            self.rect(x - 2, 35, 6, 8, LINE);
            self.rect(x - 1, 36, 4, 5, HONEY);
            self.rect(x, 36, 2, 4, MILK);
        }
    }

    fn limestone(&mut self,snow:bool) {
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
            self.bands(0,y,64,if snow{&[LINE,0xeaf4f9,0xaec8d5,DARK]}else{&[LINE,MILK,0xd9995b,DARK]});
            for x in [2, 30, 58] {
                self.rect(x, y, 4, 15, DARK);
                self.rect(x + 1, y, 2, 13, HONEY);
                self.dot(x + 1, y + 3, if snow {0xeaf5fa}else{MILK});
                if snow {self.bands(x,y,4,&[LINE,0xeaf5fa,0xb8d0dc]);}
            }
        }
        // The river surface stays animated below the deck. Carry the brick
        // and limestone walks over the clipped span in the Foot layer only.
        for v in 16i32..80 {
            for u in 0..64 {
                let ink = match v {
                    32..=63 => {
                        let color = super::minneapolis::brick(u + self.origin[0], v + self.origin[1]);
                        // Snowy masonry seams remain visible; no yellow
                        // summer lane pasted across the snow-covered city.
                        if snow {[0xe3eef3,0xd2e1e8,0xb8ccd8,0x8da6b7][usize::from(color)]}
                        else {[0xfed59c, 0xdd9267, 0xcb7d5c, 0xa35d4e][usize::from(color)]}
                    }
                    16 | 79 => DARK,
                    17 | 78 => if snow{0xf0f7f9}else{MILK},
                    _ if (u + v / 8 * 8) % 16 == 0 || v % 8 == 0 => if snow{0xabc2cf}else{0xb99880},
                    _ => if snow{0xdce9ee}else{0xe8ceab},
                };
                self.dot(u, v, ink);
            }
        }
    }

    fn iron(&mut self,snow:bool) {
        // Along the Saint Paul channel the rails run north/south.
        // Keep the channel on its own layer so Surf still passes below.
        for v in 0..32 {
            for u in 16..80 {
                let shade = masonry::deck(self.origin[0] + u, self.origin[1] + v);
                self.dot(u,v,if snow {[0x738b9a,0xa8bdc9,0xcbdde5,0xe3eef4][usize::from(shade)]}
                    else {[0x404458,0x897266,0xbe9f79,0xe9d4a0][usize::from(shade)]});
            }
        }
        for u in [0, 80] {
            if self.origin[0] == 54 * 16 {
                self.rect(u, 0, 16, 32, LINE);
                for x in [1, 4, 8, 12, 14] {
                    self.rect(u + x, 0, 1, 32, RED);
                }
                for y in [0, 14, 28] {
                    self.bands(u,y,16,if snow {&[LINE,0xe1f0f6,PAINT,LINE]}else{&[LINE,HONEY,PAINT,LINE]});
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
                self.bands(u,v,16,if snow{&[LINE,0xe1f0f6,0x43897e,LINE]}else{&[LINE,0xbbedde,0x43897e,LINE]});
                self.dot(u + 2, v + 2, MILK);
                self.dot(u + 13, v + 2, MILK);
            }
        }
    }

    fn frost_footbridge(&mut self) {
        for v in 0..32 {for u in 0..96 {
            let Some(at)=self.window.offset(self.origin[0]+u,self.origin[1]+v)else{continue;};
            if self.data.get(at+3)!=Some(&255){continue;}
            let source=[self.data[at],self.data[at+1],self.data[at+2]];
            if let Some(ink)=craft::frost_footbridge(u,v,source,self.window.night){self.dot(u,v,ink);}
        }}
    }

    fn valley(&mut self, snow: bool) {
        for v in 0..96 {
            for u in 0..96 {
                // Existing source overlay alpha is the exact bridge boundary.
                self.dot(u,v,valley_craft(u,v,snow));
            }
        }
    }

    fn cedar(&mut self,snow:bool) {
        if snow {
            for y in 0..32 {
                for x in 0..32 {
                    self.dot(x,y,if x%4==0 {0xaac2d0}else if (x+y*3)%13==0 {0xc8dce4}else{0xe1eff5});
                }
            }
        }
        for x in (0..32).step_by(4) {
            self.rect(x,0,1,32,if snow{0x9ab2bf}else{OAK});
            self.rect(x+1,4,1,22,if snow{0xc5dbe5}else{HONEY});
            self.dot(x + 2, 5, DARK);
            self.dot(x + 2, 26, DARK);
        }
        for y in [0, 29] {
            self.bands(0,y,32,if snow{&[DARK,0xe8f4f9,0x9db8c7]}else{&[DARK,HONEY,OAK]});
            for x in [1, 27] {
                self.bands(x,y,4,if snow{&[LINE,0xf0f8fb,DARK]}else{&[LINE,MILK,DARK]});
            }
        }
    }
}


#[cfg(test)]
mod exact_crossing_courses {
    use super::*;
    #[test]
    fn snow_overlays_share_the_original_native_rail_deck_courses() {
        // These are the actual immutable pack's walking-grid receipts,
        // not a generic match on all WALL/FLOOR art or neighboring water.
        let cases=[(Style::Narrows,8,6,vec![0xab,0xac,0xad,0xae,0x86,0xaf,0xb0,0xb1]),
            (Style::StoneArch,4,6,vec![0x9a,0x9b,0x9c]),
            (Style::Iron,6,2,vec![0x80,0x81,0x82]),
            (Style::Cedar,2,2,vec![0x91,0x92]),
            (Style::Valley,6,6,vec![0x83,0x84,0x85]),
            (Style::FrostFootbridge,6,2,vec![0x83,0x84,0x85])];
        for (style,w,h,expected) in cases {
            let found=(0..h).flat_map(|v|(0..w).map(move|u|native_block(style,u,v)))
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(found,expected.into_iter().collect());
        }
    }
}
