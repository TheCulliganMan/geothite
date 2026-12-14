//! Baptism River cabin furniture, also used in homes that share individual
//! drawings. Never lift a partial fixture, or flatten a protected section
//! into the ordinary table or shelves underneath.

use crystal_render_api::VisualTileSource;
use crystal_render_api::timber::{self, Fixture};

use super::{BRASS, CEDAR, CREAM, HONEY, Joinery, Part, WALNUT, Wood, rooms};

const IRON: Wood = [0.046, 0.035, 0.052];
const STONE: Wood = [0.225, 0.189, 0.215];

pub(super) fn part(cell: &VisualTileSource) -> Option<Part> {
    match timber::section(cell.tile_index) {
        Some((fixture, 0, 0)) => Some(Part::Cabin(fixture)),
        Some(_) => None,
        None => rooms::part(cell),
    }
}

pub(super) fn matches(fixture: Fixture, cell: &VisualTileSource, x: usize, z: usize) -> bool {
    let row = z / 2;
    let column = if fixture == Fixture::Bar && row == 1 {
        // The same woven stool drawing occurs under each half of the counter.
        0
    } else {
        x / 2
    };
    timber::section(cell.tile_index) == Some((fixture, column, row))
}

impl Joinery<'_> {
    pub(super) fn cabin(&mut self, fixture: Fixture) {
        match fixture {
            Fixture::Sofa => self.cabin_sofa(),
            Fixture::Kitchen => self.range(),
            Fixture::Bar => self.breakfast_bar(),
            Fixture::WindowSeat => self.window_seat(),
            Fixture::Window | Fixture::Hearth | Fixture::Chandelier => {
                // Keep the entire two-panel illustration together behind the
                // joinery. Lower hearth glow and sunbeams belong to the floor.
                self.timber([2., 1.92, 0.62], [4., 3.84, 1.23], WALNUT);
                self.panel(
                    [0., 0., 4., 2.],
                    [
                        [0., 3.8, 1.25],
                        [0., 0., 1.72],
                        [4., 0., 1.72],
                        [4., 3.8, 1.25],
                    ],
                );
                self.timber([2., 3.86, 0.78], [4., 0.16, 1.55], CEDAR);
                self.timber([2., 3.8, 1.55], [4., 0.1, 0.1], HONEY);
                if fixture == Fixture::Hearth {
                    self.fireplace();
                } else if fixture == Fixture::Chandelier {
                    self.chandelier();
                } else {
                    self.casement();
                }
            }
        }
    }

    fn casement(&mut self) {
        for x in [0.1, 3.9] {
            self.rail([x, 0.18, 1.75], [x, 3.78, 1.3], 0.18, CEDAR);
        }
        self.rail([2., 0.18, 1.71], [2., 3.78, 1.27], 0.085, WALNUT);
        self.timber([2., 0.19, 1.71], [4., 0.24, 0.57], CEDAR);
        self.timber([2., 0.32, 1.71], [4., 0.06, 0.58], HONEY);
        self.timber([2., 0.57, 1.75], [0.23, 0.13, 0.11], BRASS);
    }

    fn window_seat(&mut self) {
        self.floor(4, 2);
        self.timber([2., 0.52, 0.88], [3.88, 1.04, 1.72], CEDAR);
        self.mat([0., 0., 4., 1.74], 1.06, [0., 0., 4., 0.94]);
        self.panel(
            [0., 0.94, 4., 2.],
            [
                [0., 1.06, 1.74],
                [0., 0.06, 1.96],
                [4., 0.06, 1.96],
                [4., 1.06, 1.74],
            ],
        );
        for x in [0.1, 3.9] {
            self.rail([x, 0.04, 1.9], [x, 1.22, 1.9], 0.19, WALNUT);
            self.timber([x, 1.23, 0.98], [0.2, 0.11, 1.96], HONEY);
        }
    }

    fn fireplace(&mut self) {
        // Staggered stone cheeks and an inset firebox. The flower painting
        // remains the native image above the projecting mantel.
        self.timber([2., 1.84, 1.62], [4., 0.23, 0.73], WALNUT);
        self.timber([2., 1.97, 1.61], [4., 0.09, 0.76], CEDAR);
        for (course, shade) in [STONE, [0.158, 0.13, 0.151], STONE].into_iter().enumerate() {
            let y = 0.28 + course as f32 * 0.56;
            let width = if course == 1 { 0.56 } else { 0.82 };
            for x in [width / 2., 4. - width / 2.] {
                self.timber([x, y, 1.68], [width, 0.52, 0.52], shade);
            }
        }
        self.rail([0.9, 0.15, 1.8], [3.1, 0.15, 1.8], 0.18, WALNUT);
        for x in [1.11, 2.89] {
            self.rail([x, 0., 1.89], [x, 0.52, 1.89], 0.12, IRON);
            self.timber([x, 0.52, 1.89], [0.16, 0.13, 0.16], BRASS);
        }
    }

    fn chandelier(&mut self) {
        self.rail([2., 3.83, 1.86], [2., 0.46, 1.86], 0.13, HONEY);
        self.timber([2., 3.79, 1.65], [0.45, 0.18, 0.66], WALNUT);
        for x in [0.96_f32, 1.5, 2., 2.5, 3.04] {
            let y = 1.82 + (x - 2.).abs() * 0.55;
            if x != 2. {
                self.rail([2., 0.96, 1.85], [x, y - 0.14, 1.85], 0.089, BRASS);
            }
            self.timber([x, y, 1.85], [0.23, 0.16, 0.23], HONEY);
            self.rail([x, y + 0.07, 1.85], [x, y + 0.55, 1.85], 0.135, CREAM);
            self.rail(
                [x, y + 0.55, 1.85],
                [x + 0.02, y + 0.8, 1.85],
                0.099,
                [1., 0.79, 0.21],
            );
        }
        self.timber([2., 0.45, 1.86], [0.21, 0.21, 0.21], BRASS);
    }

    fn cabin_sofa(&mut self) {
        self.floor(4, 4);
        self.timber([2., 0.33, 2.], [3.94, 0.66, 3.86], CEDAR);
        self.timber([2., 1.38, 0.21], [3.98, 2.72, 0.38], HONEY);
        self.timber([2., 0.86, 2.31], [3.78, 0.52, 3.16], WALNUT);
        self.panel(
            [0., 0., 4., 2.],
            [
                [0., 2.72, 0.42],
                [0., 1.14, 1.46],
                [4., 1.14, 1.46],
                [4., 2.72, 0.42],
            ],
        );
        let side = [
            [0., 2.72, 0.42],
            [0., 2.72, 0.38],
            [0., 1.12, 0.38],
            [0., 1.12, 1.47],
        ];
        // The unprinted swatch above the cushion is cobalt in Ryan’s home
        // and forest green in the lake cabins. Sample the actual room.
        let fabric = [0.56, 0.46, 1.48, 0.86];
        self.panel(fabric, side);
        let mut other = side.map(|[_, y, z]| [4., y, z]);
        other.reverse();
        self.panel(fabric, other);
        self.mat([0., 1.46, 4., 3.92], 1.14, [0., 2., 4., 3.]);
        self.panel(
            [0., 3., 4., 4.],
            [
                [0., 1.14, 3.92],
                [0., 0.14, 3.99],
                [4., 0.14, 3.99],
                [4., 1.14, 3.92],
            ],
        );
        self.rail([0.03, 2.76, 0.27], [3.97, 2.76, 0.27], 0.18, CEDAR);
        for x in [0.16, 3.84] {
            self.timber([x, 0.8, 2.06], [0.3, 1.56, 3.67], CEDAR);
            self.timber([x, 1.61, 2.06], [0.32, 0.08, 3.69], HONEY);
            self.rail([x, 0.03, 3.8], [x, 1.73, 3.8], 0.27, WALNUT);
            self.timber([x, 1.74, 3.8], [0.25, 0.07, 0.25], BRASS);
        }
    }

    fn range(&mut self) {
        self.floor(4, 4);
        let enamel = [0.5, 0.016, 0.039];
        // Keep the range hood, cooktop and oven window on distinct planes.
        self.timber([1., 2., 0.55], [2., 4., 1.09], IRON);
        self.panel(
            [0., 0., 2., 1.83],
            [
                [0., 4., 1.11],
                [0., 1.91, 1.34],
                [2., 1.91, 1.34],
                [2., 4., 1.11],
            ],
        );
        self.rail([1.37, 2.87, 1.32], [1.37, 3.75, 1.32], 0.28, STONE);
        self.rail([1.37, 3.72, 1.32], [0.14, 3.72, 1.32], 0.28, STONE);
        self.timber([1., 0.94, 1.47], [1.98, 1.88, 2.91], IRON);
        self.mat([0., 1.34, 2., 2.98], 1.91, [0., 1.83, 2., 2.6]);
        self.panel(
            [0., 2.6, 2., 4.],
            [
                [0., 1.91, 2.98],
                [0., 0., 3.03],
                [2., 0., 3.03],
                [2., 1.91, 2.98],
            ],
        );
        self.rail([0.26, 1.54, 3.04], [1.74, 1.54, 3.04], 0.13, CREAM);
        // Two projecting red doors with a reveal and separate pull handles.
        self.timber([3., 2., 1.23], [1.99, 4., 2.44], enamel);
        for y in [0., 2.] {
            self.panel(
                [2., y, 4., y + 2.],
                [
                    [2., 4. - y, 2.47],
                    [2., 2. - y, 2.59],
                    [4., 2. - y, 2.59],
                    [4., 4. - y, 2.47],
                ],
            );
        }
        self.timber([3., 2., 2.53], [2., 0.08, 0.14], IRON);
        for h in [1.61, 2.32] {
            self.rail([2.24, h, 2.59], [3., h, 2.59], 0.14, CREAM);
        }
    }

    fn breakfast_bar(&mut self) {
        self.floor(4, 4);
        self.timber([2., 0.8, 0.87], [3.86, 1.6, 1.6], CEDAR);
        self.timber([2., 1.63, 0.96], [4., 0.14, 1.92], WALNUT);
        self.mat([0., 0., 4., 1.92], 1.71, [0., 0., 4., 1.5]);
        self.rail([0.1, 0.54, 1.74], [3.9, 0.54, 1.74], 0.15, BRASS);
        for left in [0., 2.] {
            for x in [left + 0.36, left + 1.64] {
                for z in [2.12, 3.48] {
                    self.timber([x, 0.55, z], [0.14, 1.1, 0.14], WALNUT);
                }
                self.timber([x, 0.53, 2.8], [0.08, 0.11, 1.36], HONEY);
            }
            self.timber([left + 1., 1.07, 2.8], [1.61, 0.18, 1.58], HONEY);
            self.timber([left + 1., 1.64, 3.48], [1.65, 1.22, 0.16], WALNUT);
            self.panel(
                [left + 0.14, 1.61, left + 1.86, 3.12],
                [
                    [left + 0.16, 2.26, 3.58],
                    [left + 0.16, 1., 3.69],
                    [left + 1.84, 1., 3.69],
                    [left + 1.84, 2.26, 3.58],
                ],
            );
            self.rail(
                [left + 0.14, 2.28, 3.53],
                [left + 1.86, 2.28, 3.53],
                0.11,
                CEDAR,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crystal_assets::timber_interiors;
    use crystal_render_api::{VisualTile, VisualTileSource, timber};

    use super::super::{GridGeometry, TerrainMeshData, append};

    // Exercise the real four-block couch seam and the two different 0x1a
    // furnishings with no controller, actor simulation or save data.
    #[test]
    fn cabin_furniture_requires_the_timber_sheet_and_whole_footprints() {
        const MAP: &str = "MnRyansHouse";
        let native = [
            2, 8, 20, 8, 26, 27, 28, 32, 32, 26, 24, 25, 32, 32, 32, 32, 32, 33, 34, 32,
        ];
        let room = timber_interiors::resolve(MAP, "traditional_house", 5, &native, &[])
            .expect("valid timber drawings")
            .expect("Ryan's cabin has a native match");
        let sheet = room.sheet.as_deref().expect("private home sheet");
        let grid = GridGeometry {
            width: 20,
            height: 16,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let build = |name: &str, blocked: Option<usize>| {
            let tiles: Vec<_> = (0..320)
                .map(|i| {
                    let (x, z) = (i % 20, i / 20);
                    let cell = room.cells[z / 2 * 10 + x / 2].expect("full room drawing");
                    VisualTile {
                        column: x as u32,
                        row: z as u32,
                        source: VisualTileSource {
                            tileset_id: Arc::from(name),
                            metatile_id: cell.block,
                            subtile_column: (x % 4) as u8,
                            subtile_row: (z % 4) as u8,
                            tile_index: timber::furniture(cell.name).unwrap_or(0),
                        },
                        texture: Default::default(),
                        animation_frames: None,
                        priority: false,
                    }
                })
                .collect();
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 320],
                ..Default::default()
            };
            let mut claimed = [false; 320];
            let mut reserved = [false; 320];
            if let Some(i) = blocked {
                reserved[i] = true;
            }
            append(
                &mut mesh,
                MAP,
                &tiles.iter().collect::<Vec<_>>(),
                &grid,
                &mut claimed,
                &reserved,
            );
            for surface in [&mesh.solid, &mesh.textured] {
                assert!(surface.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(surface.normals.iter().flatten().all(|v| v.is_finite()));
                assert!(
                    surface
                        .uvs
                        .iter()
                        .flatten()
                        .all(|v| (0.0..=1.0).contains(v))
                );
            }
            claimed
        };
        let sofa_corner = Some(9 * 20 + 5);
        let kitchen_corner = Some(19);
        for blocked in [None, sofa_corner, kitchen_corner] {
            let claimed = build(sheet, blocked);
            for (i, &occupied) in claimed.iter().enumerate() {
                let (x, z) = (i % 20, i / 20);
                let sofa = (2..6).contains(&x) && (6..10).contains(&z);
                let kitchen = x >= 16 && z < 4;
                let bar = x >= 16 && (4..8).contains(&z);
                let rear = x < 16 && (z < 2 || (x < 4 && z < 4));
                assert_eq!(
                    occupied,
                    rear || bar
                        || (sofa && blocked != sofa_corner)
                        || (kitchen && blocked != kitchen_corner)
                );
            }
        }
        assert!(!build("traditional_house", None).into_iter().any(|c| c));
    }
}
