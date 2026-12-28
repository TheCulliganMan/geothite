//! The bluff, market and landings share a street plan on both sides of a
//! map connection. Work in source coordinates before shadows and street life.
use super::landscape::Light;
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

pub(super) mod masonry;

pub(super) struct Streets<'a> {
    field: Field<'a>,
    light: Light,
    snow: bool,
    midway_open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Finish {
    Brick,
    Flagstone,
    Court,
    Lawn,
    Timber,
    Bridge,
    Rail,
    Bluff,
}

impl<'a> Streets<'a> {
    pub(super) fn new(source: &ResolvedRenderSource<'a>, snow: bool) -> Option<Self> {
        let map = source.map;
        let tileset = source.tileset;
        if map.map_name != "MnStPaul"
            || tileset.tileset_id != "kanto_glacier_rail"
            || (map.attributes.width, map.attributes.height) != (40, 34)
        {
            return None;
        }
        let field = Field { map, tileset };
        Some(Self {
            midway_open: field.cell(18, 24) == Some("FLOOR"),
            field,
            light: Light::for_time(&source.art_key.time_of_day)?,
            snow,
        })
    }

    // Match the installed collision, including the solid outside quarters
    // of the two bridges. Leave the moving water, signs, doors, flowers,
    // Capitol terrace, fair marquee, rail bed and ledges to their owners.
    fn finish(&self, x: i32, y: i32, block: u16) -> Option<Finish> {
        if !(0..80).contains(&x)
            || !(0..68).contains(&y)
            || matches!((x, y), (24..=33, 0..=3) | (32..=45, 12..=17))
        {
            return None;
        }
        match (block, self.field.cell(x, y)?) {
            (0x13, "WALL") => Some(Finish::Bluff),
            (0x1b | 0x5f, "WALL") => Some(Finish::Rail),
            (0x1b | 0x31 | 0x5f, "FLOOR") if (48..=55).contains(&y) && x >= 24 => {
                Some(Finish::Bridge)
            }
            (0x01 | 0x0a | 0x31 | 0x55 | 0x79, "FLOOR") => Some(paving(x, y)),
            _ => None,
        }
    }

    pub(super) fn draw(
        &self,
        [tx, ty]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (tx.div_euclid(2), ty.div_euclid(2));
        // Replace the inherited spherical foliage and the outer masonry
        // frame with the same forest art as Rose Walk. The northern rail
        // bed, Fair gate, and shoreline bluff remain their actual surfaces.
        let wall = self.field.cell(x, y) == Some("WALL");
        let rim = (x < 2 || x >= 78 || y >= 66) && y >= 2;
        // The raised curve sweeps over several otherwise solid foliage
        // squares. Leave its actual backing in place at the bend.
        let rail_curve = (x >= 72 && y < 4) || (x >= 76 && y < 6) || (x >= 78 && y < 8);
        let by_water = [(x - 2, y), (x + 2, y), (x, y - 2), (x, y + 2)]
            .into_iter()
            .any(|(a, b)| {
                self.field
                    .cell(a, b)
                    .is_some_and(|role| role.starts_with("WATER"))
            });
        if wall
            && !self.field.reserved(x, y)
            && !matches!((x, y), (24..=33, 0..=3))
            && !rail_curve
            && (block == 0x0f || (block == 0x13 && rim && !by_water))
        {
            super::city_trees::draw(tile, [tx, ty], self.light, self.snow);
            if self.snow {
                super::winter_streets::coat(
                    tile,
                    self.light,
                    super::winter_streets::Material::Tree,
                );
            }
            return true;
        }
        let Some(finish) = self.finish(x, y, block) else {
            return false;
        };
        let border = |a, b| {
            let neighbor = self.field.block(a, b).and_then(|id| self.finish(a, b, id));
            matches!(neighbor, Some(other) if other != finish)
        };
        // Set the kerb into the walking surface. At junctions the two
        // pieces of brick meet without a painted line across the opening.
        let edges = if matches!(finish, Finish::Brick | Finish::Court | Finish::Timber) {
            [
                border(x - 1, y),
                border(x + 1, y),
                border(x, y - 1),
                border(x, y + 1),
            ]
        } else {
            [false; 4]
        };
        let landing = ty % 2 == 0 && self.field.cell(x, y - 1) == Some("DOOR");
        let inlay = finish == Finish::Brick && x < 30 && y <= 49;
        tile.palette = self.light.illuminate(finish.palette(x, y));
        if matches!(self.light, Light::Night) {
            match finish {
                Finish::Rail => tile.palette[3] = [255, 207, 119],
                Finish::Flagstone => {
                    tile.palette = [
                        [73, 67, 103],
                        [96, 94, 141],
                        [132, 131, 176],
                        [154, 152, 186],
                    ]
                }
                Finish::Brick => tile.palette[3] = [207, 162, 120],
                Finish::Timber => tile.palette[3] = [161, 119, 101],
                _ => {}
            }
        }
        for (i, pixel) in tile.indices.iter_mut().enumerate() {
            let u = tx * 8 + i as i32 % 8;
            let v = ty * 8 + i as i32 / 8;
            *pixel = match finish {
                _ if landing && v % 16 < 5 && (3..=12).contains(&(u % 16)) => {
                    if v % 16 == 4 {
                        0
                    } else if v % 16 == 1 {
                        3
                    } else {
                        1
                    }
                }
                Finish::Brick if inlay && masonry::inlay(u, v, self.midway_open) => 3,
                Finish::Bluff => masonry::bluff(u, v),
                Finish::Rail => masonry::railing(u, v),
                Finish::Bridge => masonry::deck(u, v),
                Finish::Lawn => grass(u, v),
                _ => finish.paver(u, v, edges),
            };
        }
        if self.snow && !matches!(finish, Finish::Rail | Finish::Bluff) {
            use super::winter_streets::{Material, coat};
            coat(
                tile,
                self.light,
                match finish {
                    Finish::Lawn => Material::Lawn,
                    Finish::Timber | Finish::Bridge => Material::Timber,
                    _ => Material::Stone,
                },
            );
        }
        if self.snow && !landing && matches!(finish,Finish::Brick|Finish::Flagstone)
            && !(inlay && (0..64).any(|i|masonry::inlay(tx*8+i%8,ty*8+i/8,self.midway_open)))
        {
            use super::winter_streets::{plow_edges,plowed_pavement};
            plowed_pavement(tile,self.light,[tx,ty],plow_edges(&self.field,x,y),true);
        }
        true
    }
}

// Addresses are 16-pixel walking squares. The two river streets bend at
// different points so the through walk meets the mouth of each bridge.
fn paving(x: i32, y: i32) -> Finish {
    // The brick route from R04 runs up the gap between the bakery and
    // clinic, turns east to the Midway, then forks to the depot and Gate 5.
    if matches!(y, 48..=49) && x < 12
        || (10..=11).contains(&x) && (36..=47).contains(&y)
        || (4..=29).contains(&x) && (36..=37).contains(&y)
        || (18..=19).contains(&x) && (18..=35).contains(&y)
        || (4..=29).contains(&x) && (16..=17).contains(&y)
        || (8..=9).contains(&x) && (10..=15).contains(&y)
        || (28..=29).contains(&x) && (4..=15).contains(&y)
    {
        return Finish::Brick;
    }
    match (x, y) {
        // Head house apron, Midway kiosks and gardens.
        (2..=15, 8..=9) | (10..=21, 10..=11) => Finish::Court,
        (28..=29, 18..=27) | (6..=7, 24..=27) | (6..=29, 28..=29) => Finish::Brick,
        (2..=3, 10..=29)
        | (9..=15, 25..=27)
        | (20..=27, 17..=19)
        | (12..=16, 30..=33)
        | (25..=29, 30..=34) => Finish::Lawn,
        // Summit ridge and the two descents around the museum square.
        (46..=71, 12..=13)
        | (34..=35, 18..=23)
        | (34..=57, 24..=25)
        | (56..=57, 17..=23)
        | (56..=57, 26..=31)
        | (42..=43, 26..=39) => Finish::Brick,
        (44..=45, 18..=23) | (58..=61, 18..=19) | (44..=65, 32..=33) => Finish::Court,
        (46..=47, 2..=9)
        | (58..=61, 20..=25)
        | (62..=63, 2..=9)
        | (36..=39, 26..=29)
        | (52..=53, 34..=39)
        | (66..=67, 34..=39) => Finish::Lawn,
        // A common forecourt around West Seventh and the Exchange plaza.
        (4..=21, 34..=35) | (4..=17, 38..=42) | (30..=39, 40..=43) => Finish::Court,
        (28..=29, 38..=45) | (23..=24, 43..=45) => Finish::Brick,
        (2..=3, 34..=45) | (18..=21, 38..=41) | (25..=27, 38..=42) => Finish::Lawn,
        // The bluff promenade meets the two bridges at different heights.
        (4..=27, 46..=47)
        | (25..=27, 44..=45)
        | (30..=53, 44..=45)
        | (40..=73, 40..=41)
        | (54..=55, 42..=45)
        | (54..=73, 46..=47)
        | (56..=57, 48..=49) => Finish::Brick,
        (28..=31, 46) | (54..=55, 48..=49) | (58..=59, 48..=49) => Finish::Flagstone,
        (28..=33, 47) | (48..=53, 47) | (60..=75, 48..=49) | (42..=53, 56..=57) => Finish::Timber,
        (12..=13, 48..=49) | (60..=75, 43..=45) | (68..=75, 42) => Finish::Lawn,
        // West Side, rowing club, South Landing and the confluence overlook.
        (6..=15, 60..=61) | (41..=49, 62..=64) | (68..=71, 56..=58) => Finish::Court,
        (26..=27, 56..=61)
        | (56..=57, 56..=61)
        | (7..=40, 62..=63)
        | (50..=70, 62..=63)
        | (69..=70, 59..=61) => Finish::Brick,
        (2..=5, 56..=65)
        | (10..=15, 56..=58)
        | (16..=25, 64..=65)
        | (30..=35, 64..=65)
        | (50..=53, 64..=65)
        | (58..=65, 64..=65)
        | (66..=67, 56..=59)
        | (71..=73, 60..=65) => Finish::Lawn,
        _ => Finish::Flagstone,
    }
}

impl Finish {
    fn palette(self, x: i32, y: i32) -> Palette {
        match self {
            Self::Brick if y < 30 && x < 31 => [
                [151, 83, 73],
                [210, 126, 86],
                [226, 150, 94],
                [255, 219, 150],
            ],
            Self::Brick if y >= 56 => [
                [86, 77, 92],
                [158, 115, 99],
                [179, 139, 111],
                [243, 208, 151],
            ],
            Self::Brick => [
                [120, 68, 79],
                [183, 95, 76],
                [207, 121, 88],
                [254, 208, 137],
            ],
            Self::Flagstone => [
                [144, 124, 117],
                [209, 182, 149],
                [232, 211, 173],
                [255, 239, 202],
            ],
            Self::Court if y < 14 => [
                [43, 82, 91],
                [68, 147, 143],
                [207, 218, 185],
                [255, 230, 159],
            ],
            Self::Court => [
                [85, 92, 112],
                [131, 155, 154],
                [205, 203, 175],
                [255, 227, 166],
            ],
            Self::Lawn => [
                [53, 117, 85],
                [106, 167, 94],
                [144, 193, 103],
                [195, 222, 125],
            ],
            Self::Timber => [[96, 61, 61], [162, 97, 73], [198, 141, 93], [248, 202, 138]],
            Self::Bluff => [
                [61, 57, 74],
                [116, 91, 88],
                [174, 147, 115],
                [235, 206, 162],
            ],
            Self::Rail if x >= 54 => [[63, 36, 57], [137, 64, 65], [211, 105, 71], [255, 220, 151]],
            Self::Rail => [[35, 45, 68], [45, 92, 104], [88, 163, 147], [255, 237, 168]],
            Self::Bridge => [
                [64, 68, 88],
                [137, 114, 102],
                [190, 159, 121],
                [233, 212, 160],
            ],
        }
    }

    fn paver(self, u: i32, v: i32, edges: [bool; 4]) -> u8 {
        let (x, y) = (u % 16, v % 16);
        let [left, right, top, bottom] = edges;
        if (left && x == 0) || (right && x == 15) || (top && y == 0) || (bottom && y == 15) {
            return 0;
        }
        if (left && x == 1) || (right && x == 14) || (top && y == 1) || (bottom && y == 14) {
            return 3;
        }
        match self {
            Self::Brick => {
                let joint = (u + v / 5 * 5) % 10;
                match (joint, v % 5) {
                    (0, _) | (_, 4) => 1,
                    _ => 2,
                }
            }
            Self::Timber => match (x, y % 4) {
                (_, 3) | (1 | 14, 1) => 0,
                (_, 0) => 3,
                (0, _) => 1,
                _ => 2,
            },
            Self::Court => {
                // One compass rose in the centre of the Exchange plaza.
                let (a, b) = ((u - 35 * 16).abs(), (v - 42 * 16).abs());
                let r = a * a + b * b;
                if (484..=576).contains(&r) {
                    1
                } else if a.max(b) + a.min(b) * 3 < 22 {
                    if (u < 35 * 16) == (v < 42 * 16) { 0 } else { 3 }
                } else if (x + y) % 16 == 0 || x == y {
                    1
                } else {
                    2
                }
            }
            _ => match ((u + 8 * (v / 8)) % 16, y % 8) {
                (0, _) | (_, 7) => 1,
                (1..=8, 0) => 3,
                _ => 2,
            },
        }
    }
}

fn grass(u: i32, v: i32) -> u8 {
    let shift = (v / 9 * 13 + u / 17 * 3) % 7;
    match ((u + shift) % 17, v % 9) {
        (3 | 7, 5) | (5, 4..=6) => 1,
        (4..=6, 7) => 0,
        (4 | 6, 5) | (12, 1) => 3,
        _ => 2,
    }
}
