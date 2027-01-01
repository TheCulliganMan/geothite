//! Baptism River cabin furniture, also used in homes that share individual
//! drawings. Never lift a partial fixture, or flatten a protected section
//! into the ordinary table or shelves underneath.

use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualTileSource;
use crystal_render_api::timber::{self, Fixture, Pane};

use super::{Joinery, Part, rooms, windows};
use crate::mesh::append_quad;
use crate::mesh::housewares::{self, Suite};
use crate::scenery_finish::ATLAS_VIEW_UV;

/// Local offsets in source pixels from the center of the first row.
pub(super) struct Prop(Suite, &'static str, [f32; 3], f32, f32);

#[derive(Clone, Copy)]
pub(super) enum Arrangement {
    Window(windows::Opening),
    Set(&'static [Prop]),
}

fn arrangement(map: &str, fixture: Fixture) -> Option<Arrangement> {
    use Suite::{Galley, Hearth, Library, Parlor, Stoneware};

    let models: &'static [Prop] = match fixture {
        Fixture::Window | Fixture::ReadingWindow => {
            let view = if fixture == Fixture::Window { "lakeView2x1" } else { "woodView2x0" };
            let pane = Pane { view, width: 2, column: 0 };
            return windows::assemble(pane).map(Arrangement::Window);
        }
        // The front half of this drawing is open. Ryan's room already has
        // a broad woven rug on the next row.
        Fixture::Sofa if map == "MnRyansHouse" => &[Prop(Parlor, "Baptism", [0.; 3], 0., 1.)],
        Fixture::Sofa => &[
            Prop(Parlor, "Northwood", [0.; 3], 0., 1.),
            Prop(Parlor, "Runner", [0., 0., 16.], 0., 1.),
        ],
        Fixture::Kitchen => &[
            Prop(Galley, "Kitchen", [0., 0., 8.], 0., 1.),
            Prop(Stoneware, "kettle", [-11.846, 13.493, 6.894], 0.312, 0.873),
        ],
        Fixture::Bar => &[
            Prop(Galley, "Bar", [0.; 3], 0., 1.),
            Prop(Galley, "Stool", [-8., 0., 16.], -0.119, 1.),
            Prop(Galley, "Stool", [8., 0., 16.], 0.111, 1.),
        ],
        Fixture::Hearth => &[
            Prop(Hearth, "Hearth", [0.; 3], 0., 1.),
            Prop(Hearth, "Coals", [0.; 3], 0., 1.),
        ],
        Fixture::Chandelier => &[Prop(Hearth, "Chandelier", [0.; 3], 0., 1.)],
        Fixture::WindowSeat => &[
            Prop(Parlor, "Seat", [0.; 3], 0., 1.),
            Prop(Library, "stack", [-6., 10.541, 0.], -0.156, 1.),
        ],
    };
    models.iter().all(|p| p.0.has(p.1)).then_some(Arrangement::Set(models))
}

pub(super) fn part(map: &str, cell: &VisualTileSource) -> Option<Part> {
    match timber::section(cell.tile_index) {
        // The two openings share a single horizon over the lake.
        Some((Fixture::ReadingWindow, 0, 0)) if map == "MnRyansHouse" => {
            let pane = Pane { view: "lakeView4x1", width: 4, column: 0 };
            windows::assemble(pane).map(Part::Panorama)
        }
        Some((Fixture::Window, ..)) if map == "MnRyansHouse" => None,
        Some((Fixture::Kitchen, 0, 0)) if map == "MnNorthShoreSmokehouse" => {
            arrangement(map, Fixture::Kitchen).map(Part::WestKitchen)
        }
        Some((fixture, 0, 0)) => Some(Part::Cabin(fixture, arrangement(map, fixture)?)),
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

/// Continue the Sawtooth carving on the porch across the four lake panes.
/// Both distant shores sit between the sky and the boats, so orbiting the
/// room still moves the sails, light and pines in front of the ridges.
pub(super) fn panorama(bay: &mut Joinery<'_>, opening: windows::Opening) {
    windows::install(bay, opening);
    let unit = housewares::unit(&bay.grid);
    let at = Vec3::from_array(bay.point([4., 0., 1.]));
    let out = &mut bay.mesh.solid;
    let first = out.positions.len();
    let mut ridge = |profile: &[f32; 17], depth: f32, color: [f32; 4]| {
        let point = |x, y| (at + Vec3::new(x, y, depth) * unit).to_array();
        for (i, edge) in profile.windows(2).enumerate() {
            let x = i as f32 * 4. - 32.;
            append_quad(
                out,
                [
                    point(x, 14.6),
                    point(x + 4., 14.6),
                    point(x + 4., edge[1]),
                    point(x, edge[0]),
                ],
                Vec3::Z.to_array(),
                [ATLAS_VIEW_UV; 4],
                color,
            );
        }
    };
    ridge(
        &[18., 19., 22., 21., 22.3, 24., 22., 19., 21., 22., 21., 22., 22., 19., 18., 18., 17.],
        -4.15,
        [0.105, 0.24, 0.34, 1.],
    );
    ridge(
        &[20., 19., 17., 19., 21., 19., 17.5, 18., 19., 17., 17., 19., 17., 17., 16., 17., 19.],
        -3.92,
        [0.019, 0.093, 0.106, 1.],
    );
    out.cutaway_ranges.push(first..out.positions.len());
}

impl Arrangement {
    // The smokehouse has a single-cell-deep service bay. Mount the flue
    // against the west wall and keep the kettle round on the front burner.
    pub(super) fn west_kitchen(self, bench: &mut Joinery<'_>) {
        let Self::Set(models) = self else { return };
        bench.floor(2, 4);
        let unit = housewares::unit(&bench.grid);
        let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let depth = 0.64;
        let at = Vec3::from_array(bench.point([2. * depth, 0., 2.]));
        let out = &mut bench.mesh.solid;
        let first = out.positions.len();
        for &Prop(suite, name, [x, y, z], angle, scale) in models {
            let offset = Vec3::new(x, y, (z - 8.) * depth);
            let size = if name == "Kitchen" { Vec3::new(1., 1., depth) } else { Vec3::ONE };
            suite.attach(
                out,
                name,
                at + unit * (turn * offset),
                unit * size * scale,
                turn * Quat::from_rotation_y(angle),
            );
        }
        out.cutaway_ranges.push(first..out.positions.len());
    }

    pub(super) fn install(self, bench: &mut Joinery<'_>, depth: usize) {
        match self {
            Self::Window(opening) => windows::install(bench, opening),
            Self::Set(models) => {
                bench.floor(4, depth);
                let unit = housewares::unit(&bench.grid);
                let at = Vec3::from_array(bench.point([2., 0., 1.]));
                let out = &mut bench.mesh.solid;
                for &Prop(suite, name, offset, angle, scale) in models {
                    let first = out.positions.len();
                    suite.attach(
                        out,
                        name,
                        at + unit * Vec3::from_array(offset),
                        unit * scale,
                        Quat::from_rotation_y(angle),
                    );
                    if name != "Runner" {
                        out.cutaway_ranges.push(first..out.positions.len());
                    }
                }
            }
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
                [0, 0],
                None,
                &tiles.iter().collect::<Vec<_>>(),
                &grid,
                &mut claimed,
                &reserved,
            );
            super::super::tests::assert_surfaces(&mesh);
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
