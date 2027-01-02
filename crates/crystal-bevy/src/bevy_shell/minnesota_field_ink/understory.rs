//! Short cast shadows, snag wood, wetland edges and wildflowers.
//! Match the atlas as well as collision. A wall alone could be a sign,
//! an invisible boundary, an occupied plot or a carved trail.
use super::landscape::variation;
use super::scenery::{Field, Pen, Point};
use super::{BattleTransitionTile, PINE};

pub(super) struct Plants {
    trees: Vec<bool>,
    ground: Vec<bool>,
    meadow: Vec<bool>,
    snow: bool,
    morning: bool,
    flowers: [u32; 3],
}

impl Plants {
    pub(super) fn woodland(&self, block: u16) -> bool {
        self.trees.get(usize::from(block)).copied().unwrap_or(false)
    }

    pub(super) fn new(
        field: &Field<'_>,
        layout: &[u8],
        tiles: &[BattleTransitionTile],
        snow: bool,
        morning: bool,
    ) -> Self {
        let mut trees = Vec::new();
        let mut ground = Vec::new();
        let mut meadow = Vec::new();
        let bank = field.tileset.tileset_id.as_str();
        let kanto = matches!(bank, "mn_shiner_narrows" | "mn_prairie_kanto" | "kanto_glacier_rail");
        let pass = !snow && field.map.map_name == "MnElyShorePass" && bank == "mn_winter_north_shore";
        for (id, glyphs) in layout.as_chunks::<16>().0.iter().enumerate() {
            // Full forest variants have staggered upper rows but share
            // the same doubled lower boughs or dedicated three-ink ramps.
            let tree = glyphs == &[
                0x1e, 0x1f, 0x1e, 0x1f, 0x2e, 0x2f, 0x2e, 0x2f,
                0x2e, 0x2f, 0x2e, 0x2f, 0x3e, 0x3f, 0x3e, 0x3f,
            ] || glyphs.iter().all(|&g| {
                tiles.get(usize::from(g)).is_some_and(|t| t.palette[1..] == PINE)
            }) || matches!((bank, &glyphs[8..]),
                ("mn_itasca_thaw", [0x7b, 0x7c, 0x7b, 0x7c, 0x7d, 0x7e, 0x7d, 0x7e])
                | ("mn_north_shore", [0xf3, 0xf2, 0xf3, 0xf2, 0xf1, 0xf0, 0xf1, 0xf0])
                | ("mn_outdoor_johto_stairs", [0xc8, 0x9f, 0xc8, 0x9f, 0x9e, 0x9d, 0x9e, 0x9d])
                | ("mn_outdoor_headwaters_stairs", [0xfb, 0xfa, 0xfb, 0xfa, 0xf9, 0xf8, 0xf9, 0xf8])
            );
            // The pass packs its evergreen drawings in a private bank.
            // Include the isolated stand above the stone, but no mixed
            // rock faces, signs, or banks with borrowed tree corners.
            let pine = pass && matches!(id, 0x8f..=0x92 | 0xa2..=0xa7)
                && glyphs.iter().all(|g| matches!(g, 0xc8..=0xd7));
            trees.push(tree || pine);
            meadow.push(glyphs.iter().all(|&g| if kanto { g == 0x23 } else { g == 5 }));
            let moss = pass && id == 0x83 && *glyphs == super::northern_floor::MEADOW;
            ground.push(moss || glyphs.iter().all(|&g| if kanto {
                matches!(g, 0x23 | 0x39)
            } else {
                matches!(g, 3..=6)
            }));
        }
        let flowers = match field.map.map_name.as_str() {
            // Prairie coneflowers, lake-country lady's slippers, bluebells.
            name if name.starts_with("MnR02") || name.starts_with("MnR03")
                || name.starts_with("MnR04") => [0xffcf3d, 0xed6e28, 0x814032],
            "MnLeechLake" | "MnLakeItasca" | "MnMilleLacs" | "MnBoundaryWaters"
                | "MnBrainerd" | "MnDetroitLakes" => [0xfffbe5, 0xff8ba5, 0xb54071],
            name if name.starts_with("MnR11") || name.starts_with("MnR07")
                || name == "MnGrandMarais" => [0xceeeff, 0x7785ec, 0x5b509e],
            _ => [0xfff6cb, 0xffbb45, 0xc35838],
        };
        Self { trees, ground, meadow, snow, morning, flowers }
    }

    pub(super) fn draw<'a>(
        &self,
        field: &Field<'_>,
        [x, y]: Point,
        cell: &str,
        seed: usize,
        tile_at: impl Fn(i32, i32) -> Option<&'a BattleTransitionTile>,
        put: &mut Pen<'_>,
    ) -> Option<Drift> {
        let id = field.block(x, y)? as usize;
        let on = |mask: &[bool], x, y| field.block(x, y)
            .and_then(|b| mask.get(usize::from(b))).copied().unwrap_or(false);
        let forest = |x, y| on(&self.trees, x, y) && field.cell(x, y) == Some("WALL");
        let bank = |x, y| on(&self.ground, x, y)
            && matches!(field.cell(x, y), Some("FLOOR" | "TALL_GRASS"));
        let (u, v) = (x * 16, y * 16);
        let snow = self.snow;
        let mut drift = false;
        let tree = cell == "WALL" && forest(x, y);
        let ground = cell == "TALL_GRASS" || (cell == "FLOOR" && on(&self.ground, x, y));
        let mut near_trees = false;
        if tree || ground {
            let north = forest(x, y - 1);
            let west = forest(x - 1, y);
            let northwest = forest(x - 1, y - 1);
            near_trees = north || west;
            if tree || near_trees || northwest {
                shade([u, v], [[northwest, north], [west, tree]], self.morning, tile_at, put);
            }
        }
        match cell {
            "WALL" if tree && bank(x, y + 1) && field.map.map_name != "MnElyShorePass" => {
                if x % 2 == 0 && forest(x + 1, y) && !field.reserved(x + 1, y) && seed % 6 == 0 {
                    snag(u + 2, v + 15, snow, put);
                } else if x % 2 == 0 && !snow && seed % 3 == 1 {
                    mushrooms(u + 4, v + 15, put);
                }
            }
            "WATER" if !snow && seed % 3 != 2 && matches!(id, 0x35 | 0x54 | 0x58 | 0x59 | 0x76 | 0x97) => {
                // Match the open-water edge in lake::superior. Each walking
                // square spans two chart cells. The inland ponds stay reedy.
                let map = &field.map.map_name;
                if field.tileset.tileset_id == "mn_north_shore"
                    && map.starts_with("MnR11C")
                    && super::world_art_south::chart_origin(map)[0] + 2 * x >= 84
                {
                    return None;
                }
                let side = if bank(x - 1, y) { 4 } else if bank(x + 1, y) { 11 }
                    else if bank(x, y - 1) { 8 } else { return None };
                cattails(u + side, v + if side == 8 { 8 } else { 13 }, seed, put);
                drift = seed % 5 == 0;
            }
            "FLOOR" | "TALL_GRASS" if ground && !snow => {
                let grass = cell == "TALL_GRASS";
                if !grass && field.map.map_name == "MnMankato" && super::mankato::paved(x, y) {
                    return None;
                }
                if !grass && on(&self.meadow, x, y)
                    && (seed % 13 == 1 || near_trees && seed % 4 == 0)
                {
                    let flower = |x, y, h, put: &mut Pen<'_>| {
                        for i in 0..h {
                            put(x, y - i, 0x286044, 235);
                        }
                        put(x - 2, y - 2, 0x336942, 255);
                        put(x - 1, y - 1, 0x568e42, 255);
                        put(x + 1, y - 2, 0x3c7846, 255);
                        put(x + 2, y - 3, 0x9ad950, 255);
                        let [pale, petal, heart] = self.flowers;
                        for (dx, dy, c) in [(-1, -1, pale), (0, -2, pale), (1, -1, pale),
                            (-1, 0, petal), (0, -1, petal), (1, 0, petal), (0, 0, heart)] {
                            put(x + dx, y - h + dy, c, 255);
                        }
                    };
                    flower(u + 4, v + 11, 4, put);
                    flower(u + 8, v + 13, 6, put);
                    if seed & 2 == 0 {
                        flower(u + 12, v + 10, 5, put);
                    }
                    drift = seed % 3 != 0;
                } else if grass {
                    drift = seed % 39 == 0;
                } else if id == 4 && seed % 6 == 0 {
                    drift = true;
                }
            }
            _ => {}
        }
        drift.then_some(Drift { x: u + 8, y: v + 8, seed })
    }
}

fn shade<'a>(
    [x, y]: Point,
    trees: [[bool; 2]; 2],
    morning: bool,
    tile_at: impl Fn(i32, i32) -> Option<&'a BattleTransitionTile>,
    put: &mut Pen<'_>,
) {
    // The receiving square spans the last two rows and columns of this
    // 3x3 glyph window. One extra glyph up-sun covers the longest cast.
    let mut canopy = [[&[0_u8; 64]; 3]; 3];
    let mut visible = [[false; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            let Some(tile) = tile_at(x + col as i32 * 8 - 8, y + row as i32 * 8 - 8) else {
                continue;
            };
            if trees[usize::from(row > 0)][usize::from(col > 0)] {
                if tile.priority_from_row.is_some() {
                    continue;
                }
                canopy[row][col] = &tile.indices;
            }
            visible[row][col] = true;
        }
    }
    let covered = |u: usize, v: usize| canopy[v / 8][u / 8][v % 8 * 8 + u % 8] != 0;
    // Project the silhouette down and right. Blend once even where two
    // crowns meet, including the exposed lawn between branches and roots.
    let casts = if morning {
        [(1, 1, 10), (3, 2, 18), (5, 3, 22), (7, 4, 16), (8, 5, 8)]
    } else {
        [(1, 1, 10), (2, 1, 18), (3, 2, 22), (4, 3, 16), (5, 4, 8)]
    };
    for v in 8..24 {
        for u in 8..24 {
            if !visible[v / 8][u / 8] || covered(u, v) {
                continue;
            }
            let mut alpha = 0;
            for (dx, dy, weight) in casts {
                if covered(u - dx, v - dy) {
                    alpha += weight;
                }
            }
            if alpha != 0 {
                let (px, py) = (x + u as i32 - 8, y + v as i32 - 8);
                if variation(px.div_euclid(2), py) % 13 == 0 {
                    alpha /= 2;
                }
                put(px, py, 0x173552, alpha);
            }
        }
    }
}

fn snag(x: i32, y: i32, snow: bool, put: &mut Pen<'_>) {
    for (v, row) in [
        "               k   k       ",
        "                kkk        ",
        "     k       kkkbkkkkkkkk  ",
        "      k  kkkksssbssbbbhhhk ",
        "    kkbbbsbbooobbbbbokhbhhk",
        "   khhsbbboobboobbbbokhbhhk",
        "  khbhhboobbbbbkkkookkhhhk ",
        "  khbhhoookkkkkttkkkkkkk   ",
        "   khhkkkkttttt            ",
        "    kk                     ",
    ].iter().enumerate() {
        for (u, mark) in row.bytes().enumerate() {
            // This is the actual fallen-wood crown of the original snag,
            // not new snow particles or a tint over the forest. The previous
            // winter only coated seven moss pixels, leaving the top almost
            // entirely summer-orange. Keep its broken limbs, cut end, deep
            // fissures and exact ten-row silhouette in both seasons.
            let exposed_bark = matches!(mark,b'b'|b'o') && match v {
                2 => u==16,
                3 => (13..=21).contains(&u),
                4 => (7..=19).contains(&u),
                5 => (6..=12).contains(&u),
                _=>false,
            };
            let c = if snow && exposed_bark {
                if v<=3 {0xe1f9fd} else if v==4 {0xd1eaf1} else {0xa0c6d5}
            } else {match mark {
                b'k' => 0x403337,
                b'b' => 0x9c5b35,
                b'o' => 0x694334,
                b'h' => 0xf3bb72,
                b't' => 0x274536,
                b's' if snow => 0xe1f9fd,
                b's' => 0x9ab951,
                _ => continue,
            }};
            put(x + u as i32, y - 9 + v as i32, c, 255);
        }
    }
}

fn mushrooms(x: i32, y: i32, put: &mut Pen<'_>) {
    for (dx, h) in [(0, 2), (5, 4), (9, 2)] {
        for i in 0..h {
            put(x + dx, y - i, 0x764435, 255);
            put(x + dx + 1, y - i, 0xffda94, 255);
        }
        for i in -1..=2 {
            put(x + dx + i, y - h, 0x89362b, 255);
            put(x + dx + i, y - h - 1, 0xff7533, 255);
        }
        put(x + dx, y - h - 2, 0xffdf89, 255);
        put(x + dx + 1, y - h - 2, 0xf05629, 255);
    }
}

fn cattails(x: i32, y: i32, seed: usize, put: &mut Pen<'_>) {
    for dx in -4..=4 {
        put(x + dx, y + 2, 0x1f6573, 168);
        put(x + dx, y + 3, 0xb2eed7, 135);
    }
    for dir in [-1, 1] {
        let h = if dir == -1 { 8 } else { 5 + (seed % 3) as i32 };
        for i in 0..h {
            put(x + dir * (1 + i / 6), y - i, 0x295b41, 255);
            if i <= 5 {
                put(x + dir * (1 + i / 2), y - i + 1, 0x62983c, 255);
            }
        }
        for i in 0..4 {
            put(x + dir * 2, y - h - i, 0x6d412d, 255);
            put(x + dir * 2 - 1, y - h - i, 0xbd7132, 255);
        }
        put(x + dir * 2, y - h - 4, 0xffdc83, 255);
    }
}

pub(super) struct Drift {
    x: i32,
    y: i32,
    seed: usize,
}

impl Drift {
    pub(super) fn translated(mut self, dx: i32, dy: i32) -> Self {
        self.x += dx;
        self.y += dy;
        self
    }

    pub(super) fn paint(&self, tick: usize, night: bool, put: &mut Pen<'_>) {
        let t = tick + self.seed;
        let phase = (t % 96) as f32 * std::f32::consts::TAU / 96.0;
        if night {
            // Stagger the starlight on the reeds and flowers.
            for i in 0..3 {
                let cycle = 33 + i * 7;
                let age = (t + i * 19) % cycle;
                if age >= 20 {
                    continue;
                }
                let x = self.x + [-7, 4, 8][i];
                let y = self.y - [3, 10, 1][i];
                let power = 10 - (age as i32 - 10).abs();
                for offset in [-1, 1] {
                    put(x + offset, y, 0x79efda, (power * 15) as u8);
                    put(x, y + offset, 0x79efda, (power * 15) as u8);
                }
                put(x, y, 0xfdffb7, (power * 25) as u8);
            }
        } else {
            // A sunlit tuft of seed fluff drifts up from the flower heads.
            let age = (t % 96) as i32;
            let x = self.x - 12 + age / 4;
            let y = self.y - age / 8 + (2.0 * (phase * 2.0).sin()).round() as i32;
            let alpha = (age.min(96 - age).min(10) * 24) as u8;
            let tilt = phase.cos().round() as i32;
            for dx in -2i32..=2 {
                put(x + dx, y - 2 - dx.abs() / 2, 0xfffada, alpha);
            }
            put(x, y - 3, 0xffffff, alpha);
            put(x, y - 1, 0xffdf85, alpha);
            put(x + tilt, y, 0xaa5837, alpha);
        }
    }
}

#[cfg(test)]
#[test]
fn native_fallen_snag_snow_preserves_shape_endgrain_and_every_clear_ink(){
    use std::collections::BTreeMap;
    let paint=|snow|{let mut out=BTreeMap::new();snag(2,15,snow,&mut|x,y,c,a|{assert_eq!(a,255);out.insert((x,y),c);});out};
    let clear=paint(false);let snow=paint(true);
    assert!(clear.keys().eq(snow.keys()));
    let mut changed=0;let mut powder=0;let mut endgrain=0;
    for (&p,&c) in &clear {
        let b=snow[&p];
        if matches!(c,0x403337|0xf3bb72|0x274536) {assert_eq!(b,c);}
        if c==0xf3bb72 {endgrain+=1;}
        if c!=b {assert!(p.1<=11);assert!(matches!(b,0xe1f9fd|0xd1eaf1|0xa0c6d5));changed+=1;}
        if matches!(b,0xe1f9fd|0xd1eaf1|0xa0c6d5) {powder+=1;}
    }
    assert_eq!(endgrain,22);assert_eq!(clear.values().filter(|&&c|c==0x9ab951).count(),7);
    assert!(changed>=30 && powder>=30,"real exposed snag powder {changed} {powder}");
}
