//! Lake Superior's long, wind-exposed east reach on the North Shore Trail.
//! Keep the chart continuous past Split Rock and across the offshore reefs.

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
        if self.field.block(col, row)? != block
            || self.layout.get(usize::from(block) * 16 + sub)? != &glyph
        {
            return None;
        }
        let [left, top] = self.origin;
        let chart = [left + x, top + y];
        let role = self.field.cell(col, row)?;
        if frame.priority_from_row.is_some() && glyph != GLYPH {
            return None;
        }
        if self.field.map.map_name == "MnR11C00R01"
            && matches!(block, 1 | 0x45)
            && matches!((col, row), (50..=53, 14..=15) | (50..=55, 16..=17))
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
        if chart[0] >= 84 && (water || super::native_water(frame)) {
            let depth = self.depth(x, y);
            let wave = self.swell(chart, depth, frame);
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
        let wet = x >= 106 || y < 30;
        let margin = x == 100 || y == 35;
        let colors = if self.snow {
            [[245, 248, 248], [193, 210, 222], [101, 117, 138], [48, 56, 70]]
        } else if margin {
            [[144, 184, 122], [125, 130, 105], [72, 69, 82], [43, 42, 59]]
        } else if wet {
            [[175, 199, 204], [98, 101, 121], [56, 62, 81], [29, 38, 57]]
        } else {
            [[218, 174, 136], [103, 94, 101], [68, 68, 82], [38, 41, 57]]
        };
        frame.palette = self.light.illuminate(colors);
        frame.indices = std::array::from_fn(|i| {
            let u = x * 8 + (i % 8) as i32 - 800;
            let v = y * 8 + (i / 8) as i32 - 224;
            let fleck = hash(u, v);
            let shingle = hash(u.div_euclid(3), v.div_euclid(2));
            let tide = v - u / 3 - u * u / 270 + (contour(u, v, 12, 17, 21) / 41) as i32;
            if self.snow && tide > 1 {
                return u8::from(fleck % 6 == 0);
            }
            if margin {
                let distance = u.min(63 - v);
                let edge = (contour(u, v, 11, 19, 31) / 44) as i32;
                if distance < edge + (fleck % 3) as i32 {
                    return if fleck % 5 == 0 { 1 } else { 0 };
                }
                if distance <= edge + 2 && fleck % 3 != 1 {
                    return 1;
                }
            } else if v <= 1 + (u / 5) % 2 && u >= 24 && fleck % 3 != 1 {
                return if v == 0 { 0 } else { 1 };
            }
            match (tide, fleck % 47) {
                (..=-6, 0) | (18.., 1) => 0,
                (..=-4, _) => 3,
                (-3..=-1, _) | (_, 2..=5) => 1,
                _ if shingle % 13 == 0 && u % 3 != 0 => if v % 2 == 0 { 1 } else { 3 },
                (_, 6..=10) => 3,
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
        let band = contour(x + y / 3, y, 25, 13, 192) as i32;
        let wind = contour(x - (wave.left / 8) as i32, y.div_euclid(2), 18, 7, 91);
        let shallows = (13 - depth).pow(2) / 5;
        let far = (x - 118).clamp(0, 90) / 5;
        let light = (band - 128) / 10;
        let water = [
            (31 + light + shallows / 3 - far / 2) as u8,
            (111 + light + shallows - far) as u8,
            (171 + light + shallows / 4 - far) as u8,
        ];
        frame.palette = self.light.illuminate([
            if depth <= 4 { [214, 237, 227] } else { [145, 202, 222] },
            [76, 157, 191],
            water,
            [19, 66, 112],
        ]);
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
