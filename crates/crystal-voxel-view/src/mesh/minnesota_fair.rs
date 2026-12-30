//! Street fittings in the original Fair footprints. The long avenue is
//! entirely walkable, including where it turns in front of the grandstand.

use crystal_render_api::{VisualTile, VisualWorldFrame};

use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_solid_quad, modeled_interiors};

mod fair_planters;
mod gate_five;
pub(super) use gate_five::{append_gate, append_thresholds, gate_art};
mod seating;
mod star_garden;

type Paint = [f32; 3];
const IRON: Paint = [0.055, 0.106, 0.129];
const CEDAR: Paint = [0.54, 0.235, 0.071];
const CREAM: Paint = [0.896, 0.777, 0.485];

struct Lot<'a> {
    surface: &'a mut SurfaceMeshData,
    x: f32,
    z: f32,
    unit: f32,
}

impl Lot<'_> {
    fn block(&mut self, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], color: Paint) {
        let [cx, cy, cz] = [
            self.x + x * self.unit,
            y * self.unit,
            self.z + z * self.unit,
        ];
        let [a, b, c] = [w, h, d].map(|size| size * self.unit * 0.5);
        modeled_interiors::architecture_box(
            self.surface,
            [cx - a, cx + a, cy - b, cy + b, cz - c, cz + c],
            color,
        );
    }

}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    grid: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    for (i, tile) in cells.iter().enumerate() {
        let source = &tile.source;
        if source.tileset_id.as_ref() != "mn_state_fair_native"
            || !matches!(source.metatile_id, 0x71 | 0x85..=0x87)
            || source.subtile_column != 0
            || source.subtile_row != 0
            || frame.scenery_map_at(tile.column, tile.row) != "MnStateFairgrounds"
        {
            continue;
        }
        let x = i % grid.width;
        let z = i / grid.width;
        if x + 4 > grid.width || z + 4 > grid.height {
            continue;
        }
        let indices = (0..4).flat_map(|row| (0..4).map(move |col| i + row * grid.width + col));
        if indices.clone().any(|j| {
            let s = &cells[j].source;
            claimed[j]
                || reserved[j]
                || mesh.authored_cells[j].is_some()
                || s.tileset_id != source.tileset_id
                || s.metatile_id != source.metatile_id
                || usize::from(s.subtile_column) != j % grid.width - x
                || usize::from(s.subtile_row) != j / grid.width - z
        }) {
            continue;
        }
        let avenue = source.metatile_id == 0x71;
        let origin = frame.scenery_grid_origin_at(tile.column, tile.row);
        let snow = crate::minnesota::frame_snow_cover(
            frame,
            "MnStateFairgrounds",
            [
                (origin.x + tile.column as i32) as f32 + 2.,
                (origin.y + tile.row as i32) as f32 + 2.,
            ],
        );
        let snowy = snow >= 0.5;
        let address = [
            (origin.x + tile.column as i32).div_euclid(2),
            (origin.y + tile.row as i32).div_euclid(2),
        ];
        if matches!(source.metatile_id, 0x86 | 0x87)
            && address != [14, 4]
            && !seating::available()
        {
            continue;
        }
        for j in indices {
            let floor = mesh.solid.positions.len();
            let (w, e, n, s) = grid.bounds(j % grid.width, j / grid.width);
            let points = [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]];
            let local = [origin.x + cells[j].column as i32, origin.y + cells[j].row as i32];
            let [u, v] = local.map(|p| p.div_euclid(2));
            // Continue the actual district paving under the picnic court,
            // and keep the drinking rail and the show-ring seats on grass.
            let plot = match address {
                [42, 48 | 54] | [26 | 34, 42] | [6 | 26, 16] | [42, 30] => 2,
                _ if avenue => 0x71,
                _ => 1,
            };
            let course = crystal_render_api::fair_surface::paving(u, v, plot);
            if let Some(style) = course {
                super::fair_paving::append_course(mesh, frame, cells, grid, j, local, style);
            } else {
                let at = [[0., 0.], [0., 1.], [1., 1.], [1., 0.]]
                    .map(|[dx, dz]| [local[0] as f32 + dx, local[1] as f32 + dz]);
                if plot == 2 {
                    super::append_quad_colors(
                        &mut mesh.solid, points, [0., 1., 0.],
                        at.map(|[x, z]| [66_000. + x, -90_000. + z]),
                        at.map(|p| super::new_bark::regional_lawn_vertex(
                            "MnStateFairgrounds", frame.snow_ground, p,
                        )),
                    );
                } else {
                    super::append_quad_colors(
                        &mut mesh.solid, points, [0., 1., 0.], [[0.; 2]; 4],
                        at.map(|p| super::new_bark::regional_path_vertex(
                            "MnStateFairgrounds", frame.snow_ground, p, grid,
                        )),
                    );
                }
            }
            if avenue && !snowy {
                let bx = local[0].div_euclid(4);
                let bz = local[1].div_euclid(4);
                let lane = local[0].rem_euclid(4);
                if matches!((bx, bz), (24, 17..=19) | (24, 30..=31) | (23, 32))
                    && (lane == 0 || lane == 3)
                {
                    let accent = if bz % 2 == 0 { [0.81, 0.63, 0.22] } else { [0.65, 0.21, 0.14] };
                    for color in &mut mesh.solid.colors[floor..] {
                        for k in 0..3 {
                            color[k] = color[k] * 0.35 + accent[k] * 0.65;
                        }
                    }
                }
            }
            claimed[j] = true;
            mesh.authored_cells[j] = Some(if avenue {
                "northstar/fair-avenue"
            } else {
                "northstar/fair-furniture"
            });
        }
        let (west, _, north, _) = grid.bounds(x, z);
        let raised_start = mesh.solid.positions.len();
        let mut lot = Lot {
            surface: &mut mesh.solid,
            x: west,
            z: north,
            unit: grid.tile_height,
        };
        match (source.metatile_id, address) {
            (0x85, _) => lot.planter(snowy),
            (0x86, _) => {
                if matches!(address, [58 | 64 | 70, 28] | [56 | 64 | 72, 32]) {
                    lot.picnic();
                } else {
                    lot.bench(address);
                }
                if address == [92, 6] {
                    lot.lemonade();
                }
            }
            (0x87, [14, 4]) => lot.star_fountain(snowy),
            (0x87, _) => lot.fountain(snowy),
            _ => {}
        }
        // Dust only upward surfaces: timber, seats and frozen stone bowls.
        // Vertical sides retain their true material, including the Fair colors.
        if snowy {
            for i in raised_start..mesh.solid.positions.len() {
                if mesh.solid.normals[i][1] > 0.7 {
                    for k in 0..3 {
                        let ice = [0.87, 0.93, 0.97][k];
                        mesh.solid.colors[i][k] = mesh.solid.colors[i][k] * 0.29 + ice * 0.71;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{GridGeometry, TerrainMeshData, append};
    use crate::mesh::tests::{frame, source_with_tile};
    use crate::profile::{CellShape, shape_for_source_on_map};

    #[test]
    fn avenue_and_furniture_respect_the_fair_walking_squares() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (block, address) in [
            (0x71, [0, 0]),
            (0x85, [0, 0]),
            (0x86, [0, 0]),
            (0x87, [42, 48]),
            (0x87, [14, 4]),
            (0x86, [92, 6]),
        ] {
            let mut view = frame(
                4,
                4,
                (0..16)
                    .map(|i| {
                        let mut s = source_with_tile(block, i % 4, i / 4, 0x3c);
                        s.tileset_id = "mn_state_fair_native".into();
                        s
                    })
                    .collect(),
            );
            view.map_id = "MnStateFairgrounds".into();
            view.grid_origin = bevy::prelude::IVec2::from_array(address) * 2;
            if block == 0x71 {
                for t in &view.tiles {
                    assert_eq!(
                        shape_for_source_on_map(&view.map_id, &t.source),
                        CellShape::Flat
                    );
                }
            }
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 16],
                ..Default::default()
            };
            let mut claimed = [false; 16];
            let mut reserved = [false; 16];
            let cells = view.tiles.iter().collect::<Vec<_>>();
            reserved[11] = true;
            append(&mut mesh, &view, &cells, &grid, &mut claimed, &reserved);
            assert!(!claimed.contains(&true));
            reserved[11] = false;
            append(&mut mesh, &view, &cells, &grid, &mut claimed, &reserved);
            assert!(!claimed.contains(&false));
            let mut raised = false;
            for &[x, y, z] in &mesh.solid.positions {
                if y < 0.001 {
                    continue;
                }
                raised = true;
                assert!(match block {
                    0x85 => x > 16.,
                    0x86 => z < 16.,
                    0x87 => x < 16. && z < 16.,
                    _ => false,
                });
            }
            assert_eq!(raised, block != 0x71);
            assert!(mesh.solid.normals.iter().flatten().all(|n| n.is_finite()));
            let peak = mesh.solid.positions.iter().map(|p| p[1]).fold(0., f32::max);
            if block == 0x87 {
                assert_eq!(peak > 16., address == [14, 4]);
            }
            if block == 0x86 {
                assert_eq!(peak > 14.5, address == [92, 6]);
            }
        }
    }
    #[test]
    fn native_food_court_picnic_table_keeps_the_south_walking_half_empty() {
        let mut table=super::SurfaceMeshData::default();let mut lot=super::Lot{surface:&mut table,x:0.,z:0.,unit:8.};
        lot.picnic();assert!(table.positions.iter().all(|p|(0. ..=32.).contains(&p[0])&&(0. ..16.).contains(&p[2])));
        assert!(table.positions.iter().any(|p|p[1]>10.));
        assert!(table.normals.iter().all(|n|n.iter().all(|v|v.is_finite())));
    }
    #[test]
    fn fair_native_winter_roads_freeze_and_fountain_stops_without_claim_changes() {
        let grid = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (block, address) in [(0x71, [48, 34]), (0x85, [12, 10]), (0x87, [14, 4])] {
            let mut view = frame(
                4,
                4,
                (0..16)
                    .map(|i| {
                        let mut s = source_with_tile(block, i % 4, i / 4, 0x3c);
                        s.tileset_id = "mn_state_fair_native".into();
                        s
                    })
                    .collect(),
            );
            view.map_id = "MnStateFairgrounds".into();
            view.grid_origin = bevy::prelude::IVec2::from_array(address) * 2;
            let mut render = |winter| {
                view.snow_ground = Some(winter);
                let cells = view.tiles.iter().collect::<Vec<_>>();
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 16],
                    ..Default::default()
                };
                let mut claimed = [false; 16];
                append(&mut mesh, &view, &cells, &grid, &mut claimed, &[false; 16]);
                assert!(claimed.into_iter().all(|c| c));
                mesh
            };
            let summer = render(false);
            let winter = render(true);
            assert_eq!(summer.authored_cells, winter.authored_cells);
            assert_ne!(summer.solid.colors, winter.solid.colors);
            if block == 0x71 {
                assert_eq!(summer.solid.positions, winter.solid.positions);
                assert!(winter.solid.colors.iter().all(|c| c[2] > 0.70));
            } else {
                assert!(
                    winter.solid.positions.len() < summer.solid.positions.len(),
                    "winter planters lose foliage; fountain loses jets"
                );
            }
        }
    }
}
