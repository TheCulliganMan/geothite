//! Relief for the two survey benches and Tamarack's choice table. The tank
//! and the river window use the same drawings as their overhead counterparts.

use bevy::prelude::Vec3;

use super::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, VisualTile, VisualWorldFrame, append_quad,
    architecture_box,
};
use crate::mesh::modeled_dungeons::cave_hatch;

const STEEL: [f32; 3] = [0.044, 0.102, 0.151];
const ENAMEL: [f32; 3] = [0.76, 0.88, 0.83];
const BRASS: [f32; 3] = [0.94, 0.53, 0.13];
const GLASS: [f32; 3] = [0.30, 0.80, 0.82];

// All positions are native pixels measured from the northwest room corner.
// Keep each attached group inside its own collision footprint.
fn current_tank(out: &mut SurfaceMeshData) {
    architecture_box(out, [1., 63., 7.5, 20., 97., 126.], [0.04, 0.32, 0.39]);
    for (bottom, top) in [(7.5, 9.), (19.5, 21.)] {
        architecture_box(out, [0.5, 63.5, bottom, top, 96.5, 127.5], STEEL);
    }
    for x in [1., 62.] {
        architecture_box(out, [x - 0.7, x + 0.7, 8., 20., 96.8, 127.], BRASS);
    }
    // Overhead ripples, a shallows tray and sedges beside the depth staff.
    architecture_box(out, [2., 62., 21., 21.2, 98., 126.], [0.08, 0.53, 0.57]);
    for (x, z, length) in [
        (17., 106., 6.),
        (23., 104., 9.),
        (37., 118., 10.),
        (46., 116., 3.),
    ] {
        architecture_box(out, [x, x + length, 21.2, 21.4, z, z + 0.7], GLASS);
    }
    for (x, z, h) in [
        (5., 106., 3.),
        (7., 109., 6.),
        (11., 107., 4.),
        (9., 111., 2.),
    ] {
        architecture_box(
            out,
            [x, x + 1.4, 21.2, 21.2 + h, z, z + 1.3],
            [0.21, 0.48, 0.16],
        );
    }
    architecture_box(out, [56., 59., 21.2, 28., 104., 105.], ENAMEL);
    for h in [22., 24., 26.] {
        architecture_box(out, [56., 58., h, h + 0.8, 105., 105.3], STEEL);
    }
}

fn bench(out: &mut SurfaceMeshData) {
    // The inclined eyepiece bends towards the operator. Keep a clear gap
    // between the objective lens and the slide on the stage.
    let mut tube = |a: [f32; 3], b: [f32; 3], diameter, [r, g, b_color]: [f32; 3]| {
        cave_hatch::beam(
            out,
            Vec3::from(a),
            Vec3::from(b),
            diameter,
            diameter,
            [r, g, b_color, 1.],
        );
    };
    tube([107., 9., 112.], [107., 19., 112.], 3., ENAMEL);
    tube([107., 19., 112.], [114., 19., 112.], 3., ENAMEL);
    tube([114., 16., 112.], [114., 21., 112.], 3., STEEL);
    tube([114., 20., 112.], [118., 24., 115.], 2.7, ENAMEL);
    tube([118., 24., 115.], [119., 25., 115.75], 3.6, STEEL);
    tube([107., 16., 112.], [107., 16., 115.], 3., BRASS);
    architecture_box(out, [101., 123., 7.5, 8.1, 101., 123.], ENAMEL);
    architecture_box(out, [104., 119., 8.1, 9.6, 107., 117.], STEEL);
    architecture_box(out, [106., 119., 12., 13., 108., 116.], STEEL);
    architecture_box(out, [111., 117., 13., 13.4, 111., 113.], GLASS);

    // Three corked samples in a brass rack. Leave the eastern notebook open.
    architecture_box(out, [128., 144., 7.5, 8.4, 107., 115.], STEEL);
    for (x, h, sample) in [
        (131., 11., GLASS),
        (136., 13., [0.32, 0.59, 0.28]),
        (141., 12., BRASS),
    ] {
        architecture_box(out, [x - 1.6, x + 1.6, 8.4, h, 109., 113.], sample);
        architecture_box(out, [x - 1.6, x + 1.6, h, 15., 109., 113.], ENAMEL);
        architecture_box(out, [x - 1., x + 1., 15., 16., 110., 112.], STEEL);
    }
    for x in [128., 143.] {
        architecture_box(out, [x, x + 1., 8.4, 12., 108., 114.], BRASS);
    }
    architecture_box(out, [128., 144., 10., 11., 113., 114.], BRASS);
}

fn choice_table(out: &mut SurfaceMeshData) {
    // Edge lighting leaves both the painted emblem and the live ball clear.
    let inlays = [[0.23, 0.74, 0.28], [0.98, 0.23, 0.08], [0.10, 0.52, 0.92]];
    for (x, ink) in [96., 112., 128.].into_iter().zip(inlays) {
        architecture_box(out, [x + 0.4, x + 15.6, 7.5, 10., 48., 49.7], STEEL);
        architecture_box(out, [x + 1., x + 15., 8., 9.7, 49.7, 50.], ink);
        architecture_box(out, [x + 0.6, x + 15.4, 7.5, 8.4, 62.6, 64.], ink);
        for dx in [1., 14.] {
            architecture_box(out, [x + dx, x + dx + 1., 7.5, 8.2, 50., 62.6], BRASS);
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) {
    if frame.map_id.as_ref() != "MnWinonaFieldStation"
        || frame.source_map_size_core_tiles.map(|s| s.to_array()) != Some([10, 12])
    {
        return;
    }
    let (Ok(column), Ok(row)) = (
        usize::try_from(-frame.grid_origin.x),
        usize::try_from(-frame.grid_origin.y),
    ) else {
        return;
    };
    if column + 20 > g.width || row + 24 > g.height || cells.len() != g.width * g.height {
        return;
    }
    // Reject older layouts, clipped rooms and partial replacements. The
    // starter desk already has the right footprint on the earlier sheet.
    for (x, z, id) in [
        (12, 0, 0x5d),
        (16, 0, 0x5e),
        (12, 4, 0x46),
        (16, 4, 0x47),
        (0, 12, 0x59),
        (4, 12, 0x5a),
        (12, 12, 0x5b),
        (16, 12, 0x5c),
    ] {
        for dy in 0..4 {
            for dx in 0..4 {
                let s = &cells[(row + z + dy) * g.width + column + x + dx].source;
                if s.tileset_id.as_ref() != "mn_echo_survey"
                    || s.metatile_id != id
                    || usize::from(s.subtile_column) != dx
                    || usize::from(s.subtile_row) != dy
                {
                    return;
                }
            }
        }
    }

    let (west, _, north, _) = g.bounds(column, row);
    let wall_plane = [0., 1., north + 2. * g.tile_height];
    let solid = &mut mesh.solid;
    let textured = &mut mesh.textured;
    let start = solid.positions.len();
    let painted = textured.positions.len();
    // Stand up the panorama behind the sample drawers. Only this panel
    // follows the north wall when the camera turns behind the room.
    architecture_box(solid, [96., 160., 12., 12.4, 0., 15.], ENAMEL);
    architecture_box(solid, [96., 160., 12.4, 30., 12., 15.], STEEL);
    architecture_box(solid, [96., 160., 12., 13., 15., 16.], BRASS);
    solid.cutaway_ranges.push(start..solid.positions.len());
    mesh.camera_wall_solid_ranges
        .push((start..solid.positions.len(), wall_plane));
    for ([x, z, rows], [left, right, bottom, top, front]) in [
        ([12, 0, 2], [97., 159., 13., 29., 15.2]),
        ([0, 12, 4], [2., 62., 9., 19.5, 126.3]),
    ] {
        let first = textured.positions.len();
        // Keep each quad within a single 8px cell of the live padded atlas.
        let width = (right - left) / 8.;
        let height = (top - bottom) / rows as f32;
        for dy in 0..rows {
            let high = top - dy as f32 * height;
            let low = high - height;
            for dx in 0..8 {
                let a = left + dx as f32 * width;
                let b = a + width;
                let (u, v, s, t) = g.uv(column + x + dx, row + z + dy);
                append_quad(
                    textured,
                    [
                        [a, low, front],
                        [b, low, front],
                        [b, high, front],
                        [a, high, front],
                    ],
                    [0., 0., 1.],
                    [[u, t], [v, t], [v, s], [u, s]],
                    [1.; 4],
                );
            }
        }
        if z == 0 {
            mesh.camera_wall_textured_ranges
                .push((first..textured.positions.len(), wall_plane));
        }
        textured
            .cutaway_ranges
            .push(first..textured.positions.len());
    }
    for build in [current_tank, bench] {
        let first = solid.positions.len();
        build(solid);
        solid.cutaway_ranges.push(first..solid.positions.len());
    }
    choice_table(solid);
    for [x, y, z] in solid.positions[start..]
        .iter_mut()
        .chain(&mut textured.positions[painted..])
    {
        *x = west + *x * g.tile_width / 8.;
        *y *= g.tile_height / 8.;
        *z = north + *z * g.tile_height / 8.;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{IVec2, UVec2};
    use crystal_render_api::VisualTileSource;

    use super::{GridGeometry, TerrainMeshData, VisualTile, VisualWorldFrame};

    #[test]
    fn survey_equipment_uses_the_padded_atlas_and_keeps_the_aisle_open() {
        let frame = VisualWorldFrame {
            map_id: "MnWinonaFieldStation".into(),
            source_map_size_core_tiles: Some(UVec2::new(10, 12)),
            grid_origin: IVec2::splat(-4),
            ..Default::default()
        };
        let g = GridGeometry {
            width: 28,
            height: 32,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let mut tiles: Vec<_> = (0..g.width * g.height)
            .map(|i| {
                let (x, y) = (i % g.width, i / g.width);
                let id = match (x / 4, y / 4) {
                    (4, 1) => 0x5d,
                    (5, 1) => 0x5e,
                    (4, 2) => 0x46,
                    (5, 2) => 0x47,
                    (1, 4) => 0x59,
                    (2, 4) => 0x5a,
                    (4, 4) => 0x5b,
                    (5, 4) => 0x5c,
                    _ => 0x45,
                };
                VisualTile {
                    column: x as u32,
                    row: y as u32,
                    texture: Default::default(),
                    priority: false,
                    animation_frames: None,
                    source: VisualTileSource {
                        tileset_id: "mn_echo_survey".into(),
                        metatile_id: id,
                        subtile_column: (x % 4) as u8,
                        subtile_row: (y % 4) as u8,
                        tile_index: 0,
                    },
                }
            })
            .collect();
        let mut mesh = TerrainMeshData::default();
        super::append(&mut mesh, &frame, &tiles.iter().collect::<Vec<_>>(), &g);
        assert_eq!(mesh.textured.uvs.len(), 48 * 4);
        assert_eq!(mesh.textured.uvs[0], [g.uv(16, 4).0, g.uv(16, 4).3]);
        assert_eq!(mesh.textured.uvs[64], [g.uv(4, 16).0, g.uv(4, 16).3]);
        assert_eq!(mesh.camera_wall_textured_ranges[0].0, 0..64);
        assert!(!mesh.solid.positions.is_empty());
        for &[x, h, z] in mesh.solid.positions.iter().chain(&mesh.textured.positions) {
            assert!(h >= 7.5 && (0.0..=160.0).contains(&x));
            assert!(
                (x >= 96. && (0.0..=16.0).contains(&z))
                    || ((96.0..=144.0).contains(&x) && (48.0..=64.0).contains(&z))
                    || (!(64.0..96.0).contains(&x) && (96.0..=128.0).contains(&z)),
                "equipment outside the survey furniture at {x},{z}"
            );
        }
        // A single remaining stack on the east bench must keep the legacy layout.
        tiles[19 * g.width + 23].source.metatile_id = 4;
        let mut legacy = TerrainMeshData::default();
        super::append(&mut legacy, &frame, &tiles.iter().collect::<Vec<_>>(), &g);
        assert!(legacy.solid.positions.is_empty() && legacy.textured.positions.is_empty());
    }
}
