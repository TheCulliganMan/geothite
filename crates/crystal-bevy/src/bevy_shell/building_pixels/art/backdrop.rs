//! Continue the surrounding terrain through the gaps between gables.
//! A house replaces older wall tiles, so revealing its original rectangle
//! would put pieces of the old roof behind the new one.

use super::super::super::tileset_collision_tokens;
use super::super::{BattleTransitionTile, Street};
use super::{CLEAR, Ink, Kind, PAVING, Plot, Sprite};

pub(super) struct Edge<'a> {
    x: i32,
    y: i32,
    tile: &'a BattleTransitionTile,
    water: bool,
}

impl Edge<'_> {
    // Measure to the nearest pixel of the 16px walking square. At a corner
    // where two surfaces meet, each continues along its own side of the house.
    fn distance_squared(&self, x: i32, y: i32) -> i32 {
        let dx = x - x.clamp(self.x, self.x + 15);
        let dy = y - y.clamp(self.y, self.y + 15);
        dx * dx + dy * dy
    }

    fn ink(&self, x: i32, y: i32) -> Ink {
        // Plot origins are aligned to the map's 8px texture grid.
        let index = self.tile.indices[(y % 8 * 8 + x % 8) as usize];
        let [r, g, b] = self.tile.palette[usize::from(index)];
        Ink::from_be_bytes([0, r, g, b]) | PAVING
    }
}

impl Street<'_> {
    pub(super) fn edges(&self, plot: Plot) -> Vec<Edge<'_>> {
        let (w, h) = (plot.width / 2, plot.height / 2);
        (0..w)
            .map(|x| (x, -1))
            .chain((0..h).flat_map(|y| [(-1, y), (w, y)]))
            .chain((0..w).map(|x| (x, h)))
            .filter_map(|(x, y)| {
                let water = plot.kind == Kind::Beacon && plot.seed != 0;
                let (tile, water) = self.terrain(plot.x / 2 + x, plot.y / 2 + y, water)?;
                Some(Edge {
                    x: x * 16,
                    y: y * 16 + plot.crop,
                    tile,
                    water,
                })
            })
            .collect()
    }

    fn terrain(&self, x: i32, y: i32, water: bool) -> Option<(&BattleTransitionTile, bool)> {
        let stride = i32::from(self.map.attributes.width);
        if x < 0 || x >= stride * 2 || y < 0 {
            return None;
        }
        let block = *self.map.blocks.get((y / 2 * stride + x / 2) as usize)?;
        let quadrant = (y % 2 * 2 + x % 2) as usize;
        let surface = tileset_collision_tokens(self.tileset, block)?.get(quadrant)?;
        if surface != "FLOOR" && !(water && surface == "WATER") {
            return None;
        }
        let first = usize::from(block) * 16;
        let layout = self.layout.get(first..first + 16)?;
        let offset = (y % 2 * 8 + x % 2 * 2) as usize;
        Some((
            repeating_tile(layout, offset, self.tiles)?,
            surface == "WATER",
        ))
    }
}

// A walking square is two rows of two glyphs in a four-wide metatile.
// In a flower bed, one glyph per square is a flower. Carry the grass only
// when it repeats throughout the block, never a sign or a border detail.
fn repeating_tile<'a>(
    layout: &[u8],
    offset: usize,
    tiles: &'a [BattleTransitionTile],
) -> Option<&'a BattleTransitionTile> {
    let &[a, b, _, _, c, d] = layout.get(offset..offset + 6)? else {
        return None;
    };
    let glyph = if a == b && a == c && a == d {
        a
    } else {
        let grass = if a == b || a == c { a } else { b };
        if [a, b, c, d].iter().filter(|&&g| g == grass).count() < 3
            || layout.iter().filter(|&&g| g == grass).count() < 12
        {
            return None;
        }
        grass
    };
    let tile = tiles.get(usize::from(glyph))?;
    (tile.priority_from_row.is_none() && tile.palette != [[0; 3]; 4]).then_some(tile)
}

// A plaza in front of the door should not extend up behind a roof backed
// by trees or a rail embankment. Prefer the rear, then the side streets.
fn skyline<'a>(edges: &'a [Edge<'a>], height: i32) -> &'a [Edge<'a>] {
    for limit in [height / 2, height] {
        let count = edges.partition_point(|edge| edge.y < limit);
        if count > 0 {
            return &edges[..count];
        }
    }
    edges
}

impl Sprite {
    pub(super) fn paving(&mut self, edges: &[Edge<'_>]) {
        let rear = skyline(edges, self.h);
        if self.kind == Kind::Beacon && self.seed != 0 {
            self.fixtures
                .beacon_water_mask
                .resize(self.pixels.len(), false);
        }
        for (i, pixel) in self.pixels.iter_mut().enumerate() {
            if *pixel != CLEAR {
                continue;
            }
            let (x, y) = (i as i32 % self.w, i as i32 / self.w);
            let candidates = if self.kind != Kind::Beacon && y < self.h / 2 {
                rear
            } else {
                edges
            };
            if let Some(edge) = candidates
                .iter()
                .min_by_key(|edge| edge.distance_squared(x, y))
            {
                *pixel = edge.ink(x, y);
                if edge.water {
                    self.fixtures.beacon_water_mask[i] = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BattleTransitionTile, Edge, PAVING, repeating_tile, skyline};

    fn tile(value: u8) -> BattleTransitionTile {
        BattleTransitionTile {
            priority_from_row: None,
            palette: [[value; 3], [64; 3], [128; 3], [255; 3]],
            indices: [0; 64],
        }
    }

    #[test]
    fn borrow_plain_paving_but_never_a_border_or_priority_tile() {
        let mut tiles = [tile(50)];
        let field = [0, 0, 3, 5, 0, 0];
        assert!(repeating_tile(&field, 0, &tiles).is_some());
        assert!(repeating_tile(&[0, 0, 3, 5, 0, 1], 0, &tiles).is_none());
        assert!(repeating_tile(&[1; 6], 0, &tiles).is_none());
        tiles[0].priority_from_row = Some(4);
        assert!(repeating_tile(&field, 0, &tiles).is_none());
    }

    #[test]
    fn flowers_stay_in_their_bed_beside_the_clinic() {
        let tiles = [tile(50), tile(80)];
        let bed = [0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 1, 0, 0, 0, 0, 0];
        for offset in [0, 2, 8, 10] {
            let ground = repeating_tile(&bed, offset, &tiles).expect("grass around flowers");
            assert_eq!(ground.palette[0], [50; 3]);
        }
    }

    #[test]
    fn winona_station_plaza_does_not_climb_behind_the_roofs() {
        let lawn = tile(50);
        let brick = tile(90);
        let edges = [
            Edge {
                x: -16,
                y: 0,
                tile: &lawn,
                water: false,
            },
            Edge {
                x: 64,
                y: 32,
                tile: &brick,
                water: false,
            },
            Edge {
                x: 48,
                y: 64,
                tile: &brick,
                water: false,
            },
        ];
        assert_eq!(skyline(&edges, 64).len(), 1);
        assert_eq!(skyline(&edges[1..], 64).len(), 1);
    }

    #[test]
    fn lighthouse_water_mask_only_covers_exposed_lake() {
        use super::super::{CLEAR, Kind, LINE, PINE, SLATE, Sprite};
        let sea = tile(70);
        let sand = tile(170);
        let edges = [
            Edge {
                x: -16,
                y: 0,
                tile: &sea,
                water: true,
            },
            Edge {
                x: 16,
                y: 0,
                tile: &sand,
                water: false,
            },
        ];
        let mut sprite = Sprite {
            depth: 0,
            w: 16,
            h: 16,
            door: 8,
            kind: Kind::Beacon,
            double: false,
            seed: 1,
            snow: false,
            night: false,
            roof: SLATE,
            wall: PINE,
            pixels: vec![CLEAR; 256],
            fixtures: Default::default(),
        };
        sprite.rect(5, 0, 6, 16, LINE);
        sprite.paving(&edges);
        for row in 0..16 {
            let start = row * 16;
            assert!(
                sprite.fixtures.beacon_water_mask[start..start + 5]
                    .iter()
                    .all(|v| *v)
            );
            assert!(
                sprite.fixtures.beacon_water_mask[start + 5..start + 16]
                    .iter()
                    .all(|v| !*v)
            );
            assert_eq!(sprite.pixels[start + 7], LINE);
            assert_eq!(sprite.pixels[start + 1], PAVING | 0x464646);
            assert_eq!(sprite.pixels[start + 14], PAVING | 0xaaaaaa);
        }
    }

    #[test]
    fn meeting_surfaces_keep_their_own_edges_and_texture_phase() {
        let mut lawn = tile(50);
        lawn.indices[3] = 2;
        let north = Edge {
            x: 0,
            y: -16,
            tile: &lawn,
            water: false,
        };
        let west = Edge {
            x: -16,
            y: 0,
            tile: &tile(90),
            water: false,
        };
        assert!(north.distance_squared(3, 0) < west.distance_squared(3, 0));
        assert!(north.distance_squared(0, 3) > west.distance_squared(0, 3));
        assert_eq!(north.ink(3, 0), 0x808080 | PAVING);
        assert_eq!(north.ink(11, 8), north.ink(3, 0));
        assert_eq!(west.ink(0, 3), 0x5a5a5a | PAVING);
    }
}
