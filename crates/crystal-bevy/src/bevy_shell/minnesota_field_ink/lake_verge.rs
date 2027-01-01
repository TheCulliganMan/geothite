//! One continuous trail and meadow beneath the headwaters woods. The same
//! world coordinates select the surface on either side of a prop boundary.
use super::landscape::Light;
use super::{
    BattleTransitionTile, Color, Fill, Palette, ResolvedRenderSource, lakeside, regional_meadows,
    regional_trails, snow_meadow, snow_trail,
};

#[derive(Clone, Copy)]
pub(super) enum Layer {
    Ground(bool),
    Sign(bool),
    Sapling,
    Grove(lakeside::Tile),
}

pub(super) struct Art<'a> {
    blocks: &'a [u16],
    width: i32,
    layout: &'a [u8],
    chart: snow_meadow::Chart,
    light: Light,
    snow: bool,
    meadow: Palette,
    path: Palette,
    gravel: regional_trails::Region,
    salt: i32,
}

impl<'a> Art<'a> {
    pub(super) fn new(
        source: &ResolvedRenderSource<'a>,
        layout: &'a [u8],
        tiles: &[BattleTransitionTile],
        light: Light,
        snow: bool,
    ) -> Option<Self> {
        let map = source.map;
        let name = map.map_name.as_str();
        let width = map.attributes.width;
        if source.tileset.tileset_id != "mn_headwaters"
            || layout.get(16..32)? != [6; 16]
            || layout.get(32..48)? != [5; 16]
        {
            return None;
        }
        // These are mixed lawn/sapling and sand/board blocks. The three
        // uncovered quadrants establish the material under the fourth.
        for (id, quad, base, prop, role) in [
            (0x3c, 0, 5, [0x1e, 0x1f, 0x3e, 0x3f], "HEADBUTT_TREE"),
            (0x3d, 1, 5, [0x1e, 0x1f, 0x3e, 0x3f], "HEADBUTT_TREE"),
            (0x3e, 2, 5, [0x1e, 0x1f, 0x3e, 0x3f], "HEADBUTT_TREE"),
            (0x3f, 3, 5, [0x1e, 0x1f, 0x3e, 0x3f], "HEADBUTT_TREE"),
            (0x45, 0, 6, [0x4e, 0x4f, 0x5e, 0x5f], "WALL"),
            (0x47, 3, 5, [0x4e, 0x4f, 0x5e, 0x5f], "WALL"),
            (0x78, 3, 6, [0x4e, 0x4f, 0x5e, 0x5f], "WALL"),
        ] {
            let roles = super::super::tileset_collision_tokens(source.tileset, id)?;
            let start = usize::from(id) * 16;
            let mut expected = [base; 16];
            let corner = quad / 2 * 8 + quad % 2 * 2;
            for (offset, glyph) in [0, 1, 4, 5].into_iter().zip(prop) {
                expected[corner + offset] = glyph;
            }
            if layout.get(start..start + 16)? != expected || roles.get(quad)? != role {
                return None;
            }
        }
        Some(Self {
            blocks: &map.blocks,
            width: i32::from(width),
            layout,
            chart: snow_meadow::chart(name, width.into(), map.attributes.height.into())?,
            light,
            snow,
            meadow: tiles.get(5)?.palette,
            path: tiles.get(6)?.palette,
            gravel: regional_trails::Region::for_map(name),
            salt: regional_meadows::salt(name),
        })
    }

    fn block(&self, x: i32, y: i32) -> Option<u16> {
        if x < 0 || x >= self.width || y < 0 {
            return None;
        }
        self.blocks.get((y * self.width + x) as usize).copied()
    }

    pub(super) fn layer(
        &self,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        fill: Option<Fill<'_>>,
    ) -> Option<Layer> {
        if self.block(x.div_euclid(4), y.div_euclid(4)) != Some(block)
            || self.layout.get(usize::from(block) * 16 + (y % 4 * 4 + x % 4) as usize) != Some(&glyph)
        {
            return None;
        }
        match (block, glyph, fill) {
            (5, _, Some(Fill::Trees(tree))) => Some(Layer::Grove(tree)),
            (1 | 0x45 | 0x78, 6, _) => Some(Layer::Ground(true)),
            (2 | 0x3c..=0x3f | 0x47, 5, _) => Some(Layer::Ground(false)),
            (0x45 | 0x47 | 0x78, _, Some(Fill::Tile)) => Some(Layer::Sign(block != 0x47)),
            (0x3c..=0x3f, _, _) => Some(Layer::Sapling),
            _ => None,
        }
    }

    fn surface(&self, pos: [i32; 2], path: bool, tile: &mut BattleTransitionTile) {
        if self.snow {
            if path {
                snow_trail::paint(tile, self.light, self.chart, pos, snow_trail::Axis::Junction, [false; 4]);
            } else {
                snow_meadow::paint(tile, self.light, self.chart, pos, [false; 4], [false; 4]);
            }
        } else {
            tile.palette = if path { self.path } else { self.meadow };
            tile.indices = std::array::from_fn(|i| {
                let x = pos[0] * 8 + i as i32 % 8;
                let y = pos[1] * 8 + i as i32 / 8;
                if path {
                    regional_trails::gravel(self.gravel, x, y)
                } else {
                    regional_meadows::mark(regional_meadows::Region::Headwaters, self.salt, x, y)
                }
            });
        }
    }

    pub(super) fn project(&self, pos: [i32; 2], layer: Layer, tile: &mut BattleTransitionTile) {
        match layer {
            Layer::Ground(path) => self.surface(pos, path, tile),
            Layer::Sign(path) => {
                let mut ground = tile.clone();
                self.surface(pos, path, &mut ground);
                tile.palette[0] = ground.palette[0];
            }
            Layer::Sapling => {
                // The shared spruce glyph has stippled lawn in inks 0 and 1
                // outside the crown. Clip only that fringe, retaining the
                // light gaps within the branches and the two root pixels.
                const EDGES: [(i32, i32); 16] = [
                    (7,8), (6,9), (6,9), (5,10), (3,12), (2,14), (2,13), (2,13),
                    (0,15), (1,14), (2,13), (3,12), (5,10), (4,11), (5,11), (7,7),
                ];
                for (i, ink) in tile.indices.iter_mut().enumerate() {
                    let x = pos[0] % 2 * 8 + i as i32 % 8;
                    let y = pos[1] % 2 * 8 + i as i32 / 8;
                    let (left, right) = EDGES[y as usize];
                    if x < left || x > right {
                        *ink = 0;
                    }
                }
            }
            Layer::Grove(_) => {}
        }
    }

    pub(super) fn pixels(
        &self,
        pos: [i32; 2],
        layer: Layer,
        tile: &BattleTransitionTile,
    ) -> [Color; 64] {
        let path = matches!(layer, Layer::Sign(true) | Layer::Ground(true));
        let [x, y] = pos.map(|v| v / 4);
        let [dx, dy] = pos.map(|v| if v % 4 < 2 { -1 } else { 1 });
        let material = |u, v| match self.block(u, v) {
            Some(1 | 0x45 | 0x78) => true,
            Some(2 | 5 | 0x3c..=0x3f | 0x47) => false,
            _ => path,
        };
        let sides = [material(x + dx, y), material(x, y + dy), material(x + dx, y + dy)];
        let mut base = tile.clone();
        if !matches!(layer, Layer::Ground(_)) {
            self.surface(pos, path, &mut base);
        }
        let mut other = base.clone();
        let edge = sides != [path; 3];
        if edge {
            self.surface(pos, !path, &mut other);
        }
        std::array::from_fn(|i| {
            let (u, v) = (i % 8, i / 8);
            let (px, py) = (pos[0] * 8 + u as i32, pos[1] * 8 + v as i32);
            let (a, b) = (px % 16, py % 16);
            let shade = match layer {
                Layer::Grove(tree) => match tree.index(u, v) {
                    n @ 0..=2 => n,
                    _ => return tree.color(u, v),
                },
                Layer::Sign(_) | Layer::Sapling if tile.indices[i] != 0 => {
                    return tile.palette[usize::from(tile.indices[i])];
                }
                Layer::Sign(_) if b >= 14 && ((a - 5).abs() < 3 || (a - 12).abs() < 3) => 1,
                Layer::Sapling if (a - 8).pow(2) + 6 * (b - 14).pow(2) < 38 => 2,
                _ => 0,
            };
            let ground = if edge && cross_edge(px, py, sides.map(|p| p != path), path) {
                &other
            } else {
                &base
            };
            let color = ground.palette[usize::from(ground.indices[i])];
            if shade == 0 {
                return color;
            }
            let dark = self.light.illuminate([[40, 73, 83]; 4])[0];
            std::array::from_fn(|c| {
                ((usize::from(color[c]) * (9 - shade) + usize::from(dark[c]) * shade) / 9) as u8
            })
        })
    }
}

// Interpolate the four nearest block centers. A low-frequency displacement
// bends the verge, with a few grain-sized interruptions along the contour.
fn cross_edge(x: i32, y: i32, [east, south, diagonal]: [bool; 3], path: bool) -> bool {
    let weight = |v: i32| (2 * (v % 32) - 31).abs();
    let (u, v) = (weight(x), weight(y));
    let opposite = i32::from(east) * u * (64 - v)
        + i32::from(south) * (64 - u) * v
        + i32::from(diagonal) * u * v;
    if opposite < 1400 {
        return false;
    }
    let bend = (snow_meadow::field(x, y, 10, 8, 0xa2c8) - 128) * 4;
    let grain = snow_meadow::hash(x, y, 0xbda1) - 128;
    opposite + if path { bend + grain } else { -bend - grain } >= 2048
}
