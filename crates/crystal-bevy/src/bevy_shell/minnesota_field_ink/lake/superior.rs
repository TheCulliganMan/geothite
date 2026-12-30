//! Lake Superior's long, wind-exposed east reach on the North Shore Trail.
//! Keep the chart continuous past Split Rock and across the offshore reefs.

use crystal_core::northstar::agatot::black_sand;

use super::super::landscape::Light;
use super::super::northern_floor::{contour, hash};
use super::super::scenery::Field;
use super::super::{BattleTransitionTile, Fill, ResolvedRenderSource, world_art_south};
use super::{CHOP, GLYPH, LEE, Ripples, SWELL, WaterMask};

pub(in crate::bevy_shell::minnesota_field_ink) struct Coast<'a> {
    field: Field<'a>,
    layout: &'a [u8],
    origin: [i32; 2],
    light: Light,
    snow: bool,
}

impl<'a> Coast<'a> {
    pub(in crate::bevy_shell::minnesota_field_ink) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        snow: bool,
    ) -> Option<Self> {
        let map = &source.map.map_name;
        if !map.starts_with("MnR11C")
            || source.tileset.tileset_id != "mn_north_shore"
            || layout.get(0x350..0x360)? != [GLYPH; 16]
        {
            return None;
        }
        Some(Self {
            field: Field {
                map: source.map,
                tileset: source.tileset,
            },
            layout,
            origin: world_art_south::chart_origin(map),
            light: Light::for_time(&source.art_key.time_of_day)?,
            snow,
        })
    }

    pub(in crate::bevy_shell::minnesota_field_ink) fn draw(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        frame: &mut BattleTransitionTile,
    ) -> Option<Fill<'static>> {
        let (col, row) = (x.div_euclid(2), y.div_euclid(2));
        let sub = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
        if self.field.block(col, row)? != block {
            return None;
        }
        let role = self.field.cell(col, row)?;
        // The shore painter resolves a mixed rock tile to animated water
        // first. Its dry pixels are composited back after this pass. Tint
        // that backing too, or each bank gets a square of stock blue.
        let authored = self.layout.get(usize::from(block) * 16 + sub)?;
        if *authored != glyph && !(glyph == GLYPH && role == "WATER") {
            return None;
        }
        let [left, top] = self.origin;
        let chart = [left + x, top + y];
        let lake_drawing = role == "WATER"
            && matches!((block, glyph),
                (0x97, 0xee..=0xef) | (0x98, 0x75..=0x76)
                | (0x99, 0xec..=0xed) | (0x9a, 0x77..=0x7c));
        if frame.priority_from_row.is_some() && glyph != GLYPH && !lake_drawing {
            return None;
        }
        if self.field.map.map_name == "MnR11C00R01"
            && matches!(block, 1 | 0x45)
            && black_sand(col, row)
            && role == "FLOOR"
            && (block == 1 || glyph == 6)
        {
            self.black_beach(x, y, frame);
            return Some(Fill::Tile);
        }
        // Shore blocks share a movement square between rock and water.
        // Use the actual drawing on each half, including paired crests.
        let water = super::water_glyph(&self.field.tileset.palette_map, self.layout, block, [x, y], glyph);
        if self.field.map.map_name == "MnR11C00R00"
            && let Some(fill) = self.baptism(chart, block, water, role, frame)
        {
            return Some(fill);
        }
        if block == 1 && glyph == 6 && role == "FLOOR"
            && self.layout.get(16..32)? == [6; 16]
            && self.headland(chart, frame)
        {
            return Some(Fill::Tile);
        }
        // The little fish, ducks and wake drawings have opaque blue
        // backings. Match their water ink to the depth here, retaining
        // every pixel of the drawing instead of painting waves over it.
        if chart[0] >= 84 && (water || lake_drawing || super::native_water(frame)) {
            let depth = self.depth(x, y);
            let wave = self.swell(chart, depth, frame);
            if lake_drawing {
                // The water key is on the outer edge of the drawing. Read
                // the resolved ink, since the clock can remap a blank tile.
                let key = frame.indices[if matches!(glyph, 0x77..=0x79) { 63 } else { 0 }];
                let mut wet = 0;
                for (i, ink) in frame.indices.iter().enumerate() {
                    if *ink == key {
                        wet |= 1_u64 << i;
                    }
                }
                return Some(Fill::Lake(wave, WaterMask::ship(wet)));
            }
            return Some(if water { Fill::Lake(wave, WaterMask::OPEN) } else { Fill::Tile });
        }
        if !matches!(block, 0x0a | 0x68..=0x72 | 0x83 | 0x88 | 0xf0..=0xf2)
            || !matches!(role, "WALL" | "FLOOR" | "UP_WALL")
            || !matches!(glyph, 0x21 | 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d)
            || self.field.tileset.palette_map.get(usize::from(glyph))? & 7 != 5
        {
            return None;
        }
        self.basalt(chart, glyph, frame);
        Some(Fill::Tile)
    }

    // Silver Bay. Leave a charcoal apron of wet sand at the waterline
    // with small rounded gravel above the curved reach of the last waves.
    fn black_beach(&self, x: i32, y: i32, frame: &mut BattleTransitionTile) {
        let edge = |dx: i32, dy: i32| {
            let a = (x + dx).div_euclid(2);
            let b = (y + dy).div_euclid(2);
            if black_sand(a, b) { return 0; }
            if a == 64 || self.field.cell(a, b) == Some("WATER") { 1 } else { 2 }
        };
        let around = [edge(0, -1), edge(1, 0), edge(0, 1), edge(-1, 0)];
        let wash = around.contains(&1);
        let rim = !wash && around.contains(&2);
        frame.palette = self.light.illuminate(if self.snow {
            [[239, 246, 249], [177, 200, 216], [79, 100, 120], [32, 43, 57]]
        } else if wash {
            [[201, 230, 222], [67, 111, 129], [27, 32, 42], [10, 16, 24]]
        } else if rim {
            [[136, 171, 116], [89, 94, 79], [35, 36, 44], [17, 20, 28]]
        } else {
            [[158, 134, 117], [66, 65, 74], [33, 34, 41], [16, 19, 26]]
        });
        frame.indices = std::array::from_fn(|i| {
            let (u, v) = ((i % 8) as i32, (i / 8) as i32);
            let (a, b) = (x * 8 + u, y * 8 + v);
            let grain = hash(a, b);
            let drift = (contour(a, b, 19, 11, 29) / 38) as i32;
            let swash = (contour(a, b, 9, 8, 17) / 66) as i32;
            let mut depth = 12;
            for (border, distance) in around.into_iter().zip([v, 7 - u, 7 - v, u]) {
                if border == (if wash { 1 } else { 2 }) {
                    depth = depth.min(distance);
                }
            }
            if self.snow && (!wash || depth > 4) {
                return u8::from(grain % 7 == 0);
            }
            if wash {
                if depth < swash { return 1; }
                if depth == swash { return if grain % 6 == 0 { 1 } else { 0 }; }
                if depth < swash + 4 { return if grain % 17 == 0 { 1 } else { 3 }; }
            } else if rim && depth < drift + (grain % 3) as i32 {
                return if depth + 1 < drift { 0 } else { 1 };
            }
            // Follow the two turns with a ribbon of heavy, darker grains.
            let line = if a < 960 { b - 216 - (a - 791) * 5 / 9 } else { b + (a - 960) / 2 - 348 };
            match (line + drift, grain % 79) {
                (_, 0) if !wash && !rim => 0,
                (-2..=1, _) | (_, 1..=10) => 3,
                (_, 11..=14) if !wash => 1,
                _ => 2,
            }
        });
    }

    // On the Baptism the dark river above the lip gives way to a cooler
    // aerated pool. Skip the shoreline masks and both moving sheets.
    fn baptism(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        water: bool,
        role: &str,
        frame: &mut BattleTransitionTile,
    ) -> Option<Fill<'static>> {
        let point = (x / 2, y / 2);
        if matches!(point, (18..=19, 16..=19) | (18..=21, 26..=29))
            && (water || super::native_water(frame))
        {
            let mut wave = Ripples::at([x, y]);
            let colors = if y < 40 {
                wave.strokes = &SWELL;
                [[228, 228, 205], [154, 156, 134], [73, 92, 99], [55, 49, 51]]
            } else {
                wave.strokes = if y < 55 { &CHOP } else { &LEE };
                [[220, 246, 235], [104, 176, 174], [41, 112, 130], [31, 64, 85]]
            };
            frame.palette = self.light.illuminate(colors);
            return Some(if water { Fill::Lake(wave, WaterMask::OPEN) } else { Fill::Tile });
        }
        if !matches!(point, (16..=17 | 20..=21, 16..=23))
            || !matches!(block, 0x68 | 0x6c | 0x6d | 0x6f | 0xf1)
            || !matches!(role, "FLOOR" | "WALL" | "UP_WALL")
        {
            return None;
        }
        // Lead the eye down the joints, with an irregular band of buff
        // weathering and a shadow under each shelf. Keep the floor above
        // the right-hand pitch distinct from the vertical wall below it.
        let cap = role == "FLOOR";
        let rim = if self.snow { [224, 236, 241] } else { [207, 167, 135] };
        frame.palette = self.light.illuminate(if cap {
            [rim, [159, 134, 117], [119, 101, 102], [70, 63, 78]]
        } else {
            [rim, [145, 106, 89], [93, 75, 80], [49, 48, 65]]
        });
        frame.indices = std::array::from_fn(|i| {
            let u = x * 8 + (i % 8) as i32;
            let v = y * 8 + (i / 8) as i32;
            let shift = (contour(u, v, 16, 27, 51) / 43) as i32;
            let vein = (u + shift - v / 9).rem_euclid(13);
            let shelf = (v + u / 4 - shift).rem_euclid(23);
            let wet = (u - 304).abs() < 21 + shift || v > 379 - shift;
            match (vein, shelf) {
                (0, _) | (_, 0) => 3,
                (1, _) | (_, 1) if !wet => 0,
                (10.., _) | (_, 21..) if wet => 3,
                _ if wet || vein >= 9 || shift <= 1 => 2,
                _ if hash(u, v) % 19 == 0 => 0,
                _ => 1,
            }
        });
        Some(Fill::Tile)
    }

    // The two outer walking squares of the lighthouse point are exposed
    // bedrock. Feather the inland edge into the original gravel, including
    // its day or snow color. Leave the approach and the door apron clear.
    fn headland(&self, [x, y]: [i32; 2], frame: &mut BattleTransitionTile) -> bool {
        if !matches!((x / 2, y / 2), (54..=55, 90..=105) | (46..=53, 104..=105)) {
            return false;
        }
        // At this point the underlying tile still has the mint-green
        // transparent key. Match the finished trail ink on the inland side.
        let bias = (contour(x, y, 11, 7, 43) as i32 - 128) / 9;
        let sand = [226, 204, 163].map(|ink| (ink + bias) as u8);
        frame.palette = self.light.illuminate(if self.snow {
            [[235, 245, 251], [197, 219, 229], [134, 165, 186], [74, 101, 128]]
        } else {
            [sand, [197, 159, 131], [142, 118, 114], [82, 75, 86]]
        });
        frame.indices = std::array::from_fn(|i| {
            let u = x * 8 + (i % 8) as i32;
            let v = y * 8 + (i / 8) as i32;
            let distance = (56 * 16 - u).min(106 * 16 - v);
            let grain = hash(u, v);
            let width = 8 + (contour(u, v, 27, 23, 32) / 14) as i32;
            let joint = (u - v / 2 + (contour(u, v, 17, 18, 94) / 41) as i32)
                .rem_euclid(23);
            if distance <= width {
                match joint {
                    0 | 22 => 3,
                    1..=3 => 1,
                    _ if distance < 4 || grain % 17 == 0 => 3,
                    _ if distance + 2 >= width => 1,
                    _ => 2,
                }
            } else if distance < width + 5 || distance < width + 8 && grain % 4 == 0 {
                if grain % 6 == 0 { 2 } else { 1 }
            } else {
                0
            }
        });
        true
    }

    // Turquoise over submerged ledges, dark cobalt offshore. An absent
    // neighbor at a map join is never a headland.
    fn depth(&self, x: i32, y: i32) -> i32 {
        // Measure in half steps so the crests fade as they leave a beach.
        for d in 1..=12 {
            let offset = (d * 3 + 2) / 4;
            for (dx, dy) in [
                (-d, 0), (0, d), (0, -d), (d, 0),
                (-offset, offset), (-offset, -offset), (offset, offset), (offset, -offset),
            ] {
                let col = (x + dx).div_euclid(2);
                let row = (y + dy).div_euclid(2);
                if matches!(
                    self.field.cell(col, row),
                    Some("WALL" | "FLOOR" | "UP_WALL" | "TALL_GRASS")
                ) {
                    return d;
                }
            }
        }
        13
    }

    fn swell(&self, [x, y]: [i32; 2], depth: i32, frame: &mut BattleTransitionTile) -> Ripples {
        let mut wave = Ripples::at([x, y]);
        let wind = contour(x - (wave.left / 8) as i32, y.div_euclid(2), 18, 7, 91);
        let [ox, oy] = self.origin;
        let corner = |a: i32, b: i32, d: i32| {
            let shoal = (13 - d).pow(2) / 7;
            let far = (a - 118).clamp(0, 90) / 6;
            let light = (contour(a + b / 3, b, 25, 13, 192) as i32 - 128) / 14;
            let pigment = [
                (31 + light + shoal / 3 - far / 2) as u8,
                (111 + light + shoal - far) as u8,
                (171 + light + shoal / 4 - far) as u8,
            ];
            self.light.illuminate([pigment; 4])[2]
        };
        let sample = |a, b| corner(a, b, self.depth(a - ox, b - oy));
        let corners = [
            corner(x, y, depth), sample(x + 1, y),
            sample(x, y + 1), sample(x + 1, y + 1),
        ];
        wave.water = Some(corners);
        frame.palette = self.light.illuminate([
            [181, 220, 226], [76, 157, 191], [0; 3], [19, 66, 112],
        ]);
        frame.palette[2] = super::interpolate(super::water_row(corners, 4), 4);
        // Breakers follow the shelves. Give the open lake broad patches
        // of calm and a few bright lines where the gusts touch down.
        if depth <= 4 || wind > 164 {
            wave.strokes = if depth <= 2 { &CHOP } else { &SWELL };
            wave.sparkle = None;
        } else if wind < 109 {
            wave.strokes = &LEE;
            wave.sparkle = None;
        }
        wave
    }

    fn basalt(&self, [x, y]: [i32; 2], glyph: u8, frame: &mut BattleTransitionTile) {
        let cap = matches!(glyph, 0x3c | 0x21);
        let warm = contour(x, y, 8, 11, 62) > 128;
        let mut rock = if warm {
            [[215, 184, 154], [162, 126, 110], [107, 84, 88], [53, 47, 62]]
        } else {
            [[194, 182, 167], [133, 126, 126], [86, 84, 99], [42, 46, 66]]
        };
        if self.snow {
            rock[0] = [238, 248, 251];
            rock[1] = if cap { [179, 205, 219] } else { [141, 153, 172] };
        }
        frame.palette = self.light.illuminate(rock);
        for (i, ink) in frame.indices.iter_mut().enumerate() {
            let u = x * 8 + (i % 8) as i32;
            let v = y * 8 + (i / 8) as i32;
            let grain = hash(u, v);
            if cap {
                // Diagonal fractures and short cross-joints divide slabs
                // of different sizes. Use the brighter side as a thin rim.
                let fracture = contour(u + v / 2, v, 21, 15, 83);
                let seam = (v - u / 5 + (fracture / 31) as i32).rem_euclid(19);
                *ink = match (fracture, seam) {
                    (116..=122, _) | (0..=108, 0) => 2,
                    (123..=130, _) | (0..=108, 1) => 0,
                    (202.., _) if grain % 3 != 0 => 0,
                    (_, _) if grain % 43 == 0 => 2,
                    _ => 1,
                };
            } else if matches!(*ink, 1 | 2) {
                // Keep the native rim and foot of each cliff legible.
                let split = (u + v / 7 + (contour(u, v, 16, 24, 92) / 48) as i32)
                    .rem_euclid(11);
                *ink = match split {
                    0 => 3,
                    1 if grain % 4 != 0 => 0,
                    8..=10 => 2,
                    _ => *ink,
                };
            }
        }
    }
}
