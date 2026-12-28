//! The three arch bridges meet a blue-edged river walk. The pavement is
//! resolved on the source map, so its pattern carries across a route seam.
use super::landscape::{self, Light};
use super::scenery::Field;
use super::{BattleTransitionTile, Palette, ResolvedRenderSource};

mod parks;
mod urban;

pub(super) struct Streets<'a> {
    field: Field<'a>,
    light: Light,
    snow: bool,
    lawn: [BattleTransitionTile; 16],
    small_tree: [BattleTransitionTile; 4],
    oak_valid: Vec<bool>,
    roof_valid: bool,
}

const LIMESTONE: Palette = [
    [255, 236, 196],
    [232, 206, 171],
    [219, 188, 158],
    [185, 155, 140],
];
const BLUESTONE: Palette = [
    [236, 228, 202],
    [196, 194, 181],
    [183, 182, 173],
    [148, 151, 151],
];
const BRICK: Palette = [
    [254, 213, 156],
    [221, 146, 103],
    [203, 125, 92],
    [163, 93, 78],
];
const RIVER: Palette = [
    [255, 236, 182],
    [208, 200, 169],
    [75, 153, 160],
    [50, 98, 122],
];
const OAK: Palette = [
    [255, 213, 141],
    [218, 164, 101],
    [194, 139, 88],
    [138, 90, 69],
];

impl<'a> Streets<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        tiles: &[BattleTransitionTile],
        layout: &[u8],
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        if map.map_name != "MnMinneapolis"
            || source.tileset.tileset_id != "mn_minneapolis_city"
            || (map.attributes.width, map.attributes.height) != (40, 32)
        {
            return None;
        }
        // The installed lawn and one actual small tree from forest block 05.
        let turf = layout.get(0x02 * 16..0x03 * 16)?;
        let trees = layout.get(0x05 * 16..0x06 * 16)?;
        let single = [trees[0], trees[1], trees[4], trees[5]];
        if turf
            .iter()
            .chain(&single)
            .any(|&g| usize::from(g) >= tiles.len())
        {
            return None;
        }
        let light = Light::for_time(&source.art_key.time_of_day)?;
        let mut lawn = std::array::from_fn(|i| tiles[usize::from(turf[i])].clone());
        let mut small_tree = std::array::from_fn(|i| tiles[usize::from(single[i])].clone());
        if snow {
            use super::winter_streets::{Material, coat};
            for tile in &mut lawn {
                coat(tile, light, Material::Lawn)
            }
            for tile in &mut small_tree {
                coat(tile, light, Material::Tree)
            }
        }
        let oak_valid = layout.chunks_exact(16).enumerate().map(|(i,a)|
            crystal_render_api::mill_waterfront::recipe(i as u16).is_some_and(|r|a==r)).collect();
        Some(Self {
            lawn,
            small_tree,
            oak_valid,
            roof_valid:layout.get(5*16..6*16).is_some_and(|r|r==crystal_core::northstar::winter_scenery::METRO_ROOF_DRAWING),
            field: Field {
                map,
                tileset: source.tileset,
            },
            light,
            snow,
        })
    }

    pub(super) fn draw(
        &self,
        [u, v]: [i32; 2],
        block: u16,
        tile: &mut BattleTransitionTile,
    ) -> bool {
        let (x, y) = (u.div_euclid(2), v.div_euclid(2));
        let Some(role) = self.field.cell(x, y) else {
            return false;
        };
        if (block, role) == (5, "WALL") {
            // Keep the blocked city boundary readable as actual forest. The
            // interior service lots and small, open lawns retain their art.
            if parks::draw(tile, u, v, self.light) {
                return true;
            }
            if (x < 6 || x >= 76 || y < 4 || y >= 60)
                && urban::roof_lot(x.div_euclid(2), y.div_euclid(2)).is_none()
                && !self.field.reserved(x, y)
            {
                super::city_trees::draw(tile, [u, v], self.light, self.snow);
                if self.snow {
                    super::winter_streets::coat(
                        tile,
                        self.light,
                        super::winter_streets::Material::Tree,
                    );
                }
                return true;
            }
            urban::draw(
                tile,
                u,
                v,
                &self.field,
                self.light,
                &self.lawn,
                &self.small_tree,
                self.snow&&self.roof_valid,
            );
            return true;
        }
        // Only replace open quarters. The upper halves of the benches,
        // bridge rails and the sign itself remain on their original sheet.
        if role != "FLOOR" || !matches!(block, 1 | 2 | 6 | 0x41 | 0x45 | 0x49 | 0x8e) {
            return false;
        }
        let doorstep = self.field.cell(x, y - 1) == Some("DOOR");
        let (palette, draw): (Palette, fn(i32, i32) -> u8) = match (x, y) {
            _ if doorstep => (threshold(x, y), steps),
            (40..=41, 14..=15 | 36..=37 | 56..=57) => (RIVER, junction),
            (40..=41, _) => (RIVER, river),
            (38..=39, 44..=53) | (28..=29, 44..=55) => (OAK, planks),
            (2..=17, 32..=37) | (2..=3, 38..=45) | (14..=19, 42..=43) => (OAK, planks),
            (4..=29, 12..=13) | (4..=21, 22..=23) | (4..=5, 14..=21) => (BRICK, brick),
            (28..=43, 14..=15) | (18..=79, 36..=37) | (28..=41, 56..=57) => (BRICK, brick),
            (62..=63, 38..=45) => (BRICK, crosswalk),
            (62..=63, 46..=47) => (BRICK, turn),
            (58..=61, 46..=47) => (BRICK, brick),
            (42..=77, 10..=11 | 18..=19) => (LIMESTONE, mosaic),
            (42..=77, 44..=47) => (BLUESTONE, market),
            (42..=77, 52..=53 | 60..=61) => (LIMESTONE, mosaic),
            (0..=29, 46..=59) => (LIMESTONE, garden),
            (_, 20..=35) | (42..=79, 38..=51) => (BLUESTONE, slabs),
            _ => (LIMESTONE, slabs),
        };
        tile.palette = self.light.illuminate(palette);
        if matches!(self.light, Light::Night) && palette == RIVER {
            tile.palette[0] = [253, 207, 112];
        }
        // The verified old oak field has a shared source ledger with the 3D
        // pier. Borrowed glyphs, doorstep art and mixed water never enter it.
        let authored_oak=palette==OAK && !doorstep && tile.priority_from_row.is_none()
            && self.field.block(x,y)==Some(block)
            && self.oak_valid.get(block as usize).copied().unwrap_or(false)
            && crystal_render_api::mill_waterfront::position(u,v,block).is_some();
        tile.indices = std::array::from_fn(|i| {
            let px=u*8+i as i32%8;let py=v*8+i as i32/8;
            if authored_oak{crystal_render_api::mill_waterfront::ink(px,py)}else{draw(px,py)}
        });
        if self.snow {
            use super::winter_streets::{Material, coat};
            coat(
                tile,
                self.light,
                if palette == OAK {
                    Material::Timber
                } else {
                    Material::Stone
                },
            );
        }
        if self.snow && !doorstep && [slabs as fn(i32,i32)->u8,brick,crosswalk]
            .into_iter().any(|lane|std::ptr::fn_addr_eq(draw,lane))
        {
            use super::winter_streets::{plow_edges,plowed_pavement};
            plowed_pavement(tile,self.light,[u,v],plow_edges(&self.field,x,y),false);
        }
        true
    }
}

// Continue the runner one square onto the street, directly below the warp.
// Service entrances have their own colours even when seen from the side.
fn threshold(x: i32, y: i32) -> Palette {
    let accent = match (x, y) {
        (63, 26) | (50, 44) => [213, 54, 71],
        (64, 34) | (70, 46) => [240, 161, 65],
        (54, 36) | (71, 26) | (62, 60) => [56, 114, 163],
        (25, 34) => [129, 65, 73],
        _ => [142, 110, 95],
    };
    [[255, 239, 185], [219, 192, 157], accent, [97, 74, 79]]
}

fn steps(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 16, y % 16);
    match (u, v) {
        (0 | 15, _) | (_, 12..=15) => 1,
        (2..=13, 0..=6) => {
            if matches!(u, 3 | 12) || v == 5 {
                0
            } else {
                2
            }
        }
        (_, 7 | 10) => 3,
        (_, 8 | 11) => 0,
        _ => 1,
    }
}

fn slabs(x: i32, y: i32) -> u8 {
    let u = x + (y / 12 % 2) * 10;
    if u % 20 == 0 || y % 12 == 0 {
        3
    } else if y % 12 == 1 || u % 20 == 1 && y % 12 < 7 {
        0
    } else {
        1 + u8::from(landscape::variation(u / 20, y / 12).is_multiple_of(4))
    }
}

pub(super) fn brick(x: i32, y: i32) -> u8 {
    match y % 32 {
        0 | 31 => 3,
        1 | 29 => 0,
        2 | 30 => 2,
        _ => {
            let u = x + (y / 5 % 2) * 6;
            if u % 12 == 0 || y % 5 == 0 {
                3
            } else {
                1 + u8::from(landscape::variation(u / 12, y / 5).is_multiple_of(3))
            }
        }
    }
}

fn crosswalk(x: i32, y: i32) -> u8 {
    brick(y, x)
}

// Join the brick under the East sign to the alley north past the foreman.
fn turn(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    let tip = v - (u - 16).abs() / 2;
    if (u - 16).abs() <= 8 && (8..=11).contains(&tip) {
        if tip == 11 { 3 } else { 0 }
    } else if u > v {
        crosswalk(x, y)
    } else {
        brick(x, y)
    }
}

fn planks(x: i32, y: i32) -> u8 {
    let (u, v) = if x < 20 * 16 && (32..38).contains(&(y / 16)) {
        (y, x)
    } else {
        (x, y)
    };
    match (u % 32, v % 6) {
        (0 | 31, _) | (_, 0) => 3,
        (2 | 29, 2) | (1 | 30, _) => 0,
        (_, 4) if (u + v * 7) % 17 < 10 => 2,
        _ => 1,
    }
}

fn river(x: i32, y: i32) -> u8 {
    let a = x % 32;
    let edge = a.min(31 - a);
    match edge {
        0 | 4 => 3,
        1..=3 => {
            if (y + edge) % 16 < 3 {
                1
            } else {
                2
            }
        }
        // A brass point set into the paving faces upriver toward the Fair.
        _ if (y + 8) % 64 == 10 - edge / 2 && edge >= 8 => 3,
        _ if (y + 8) % 64 == 11 - edge / 2 && edge >= 8 => 0,
        _ if y % 16 == 0 => 2,
        _ => 1,
    }
}

fn junction(x: i32, y: i32) -> u8 {
    let (dx, dy) = ((x % 32 - 16).abs(), (y % 32 - 16).abs());
    match dx + dy {
        10 | 12 => 3,
        11 => 0,
        _ if dx * 2 + dy < 8 || dx + dy * 2 < 8 => 0,
        _ if dx + dy < 10 => 2,
        _ if dx >= 12 && dy >= 12 => 3,
        _ => 1,
    }
}

fn mosaic(x: i32, y: i32) -> u8 {
    let v = y % 32;
    let d = (x % 16 - 8).abs() + (v - 25).abs();
    match (v, d) {
        (_, 0..=1) | (20 | 30, _) => 0,
        (_, 2 | 4) | (19 | 31, _) => 3,
        (21..=29, _) => 2,
        _ => slabs(x, y),
    }
}

fn market(x: i32, y: i32) -> u8 {
    let (u, v) = (x % 32, y % 32);
    if u.min(v).min(31 - u).min(31 - v) < 2 {
        if u.max(v) >= 30 { 0 } else { 3 }
    } else {
        1 + ((u / 8 + v / 8) % 2) as u8
    }
}

fn garden(x: i32, y: i32) -> u8 {
    let (u, v) = ((x + 7 * (y / 8 % 2)) % 14, y % 8);
    if u == 0 || v == 0 || (u == 1 || u == 13) && (v == 1 || v == 7) {
        2
    } else if v == 1 {
        0
    } else {
        1
    }
}
