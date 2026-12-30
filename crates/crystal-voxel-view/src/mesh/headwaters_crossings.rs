//! Actual headwaters causeway rail drawings, not flat donor atlas stamps.
use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_top};
use crate::profile::CellShape;
use bevy::prelude::IVec2;
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

const BANK: &str = "mn_headwaters";
const OWNER: &str = "northstar/headwaters-causeway-timber";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    PostHead,
    PostFoot,
    Fascia,
}

// Raw blocks $82 and $81 have identical two-glyph bollard drawings, but
// on opposite halves. $80's leading $21 is the fascia of the south bank,
// not a dry square: all four source WALK collision quadrants are WATER.
fn raw(s: &VisualTileSource) -> Option<Part> {
    if !matches!(s.tileset_id.as_ref(), BANK | "mn_outdoor_headwaters_stairs")
        || s.subtile_column >= 4
    {
        return None;
    }
    match (s.metatile_id, s.subtile_row, s.tile_index) {
        (0x82, 0, 0x20) | (0x81, 2, 0x20) => Some(Part::PostHead),
        (0x82, 1, 0x30) | (0x81, 3, 0x30) => Some(Part::PostFoot),
        (0x80, 0, 0x21) => Some(Part::Fascia),
        _ => None,
    }
}
pub(crate) fn water_source(s: &VisualTileSource) -> bool {
    // The other three rows of the same authenticated panel sit below
    // the rail. They retain their regional identity for the fascia UVs.
    raw(s) == Some(Part::Fascia)
        || (matches!(s.tileset_id.as_ref(), BANK | "mn_outdoor_headwaters_stairs")
            && s.metatile_id == 0x80
            && s.subtile_column < 4
            && (1..4).contains(&s.subtile_row)
            && s.tile_index == 0x14)
}
fn site(map: &str, p: IVec2, s: &VisualTileSource) -> Option<Part> {
    if s.subtile_column != p.x.rem_euclid(4) as u8
        || s.subtile_row != p.y.rem_euclid(4) as u8
        || !crystal_render_api::winter_scenery::causeway_panel(
            map, &s.tileset_id, p.x, p.y, s.metatile_id, s.tile_index,
        )
    {
        return None;
    }
    raw(s)
}

#[derive(Clone, Copy)]
pub(super) struct Course {
    index: usize,
    donor: usize,
    part: Part,
}

pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) -> Vec<Course> {
    let mut out = Vec::new();
    for (index, t) in cells.iter().enumerate() {
        if reserved[index] {
            continue;
        }
        let map = frame.scenery_map_at(t.column, t.row);
        let p = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let Some(part) = site(map, p, &t.source) else {
            continue;
        };
        // The matching ground or open water is a native donor in this very
        // same 4x4 panel. Cropped streams may use the nearest exact same-map
        // donor, never another bank or a hard-coded green swatch in winter.
        let donor_ok = |other: &VisualTile| {
            frame.scenery_map_at(other.column, other.row) == map
                && match part {
                    Part::Fascia => {
                        other.source.tileset_id == t.source.tileset_id && other.source.tile_index == 0x14
                    }
                    _ => {
                        other.source.tileset_id == t.source.tileset_id && other.source.tile_index == 0x06
                    }
                }
        };
        let same_row = t.row as i32;
        let desired = match t.source.metatile_id {
            0x82 => same_row + 2 - i32::from(t.source.subtile_row),
            0x81 => same_row - i32::from(t.source.subtile_row),
            _ => same_row + 1,
        };
        let donor = if (0..g.height as i32).contains(&desired) {
            let i = desired as usize * g.width + t.column as usize;
            donor_ok(cells[i]).then_some(i)
        } else {
            None
        };
        let Some(donor) = donor.or_else(|| {
            cells
                .iter()
                .enumerate()
                .filter(|(_, v)| donor_ok(v))
                .min_by_key(|(_, v)| v.column.abs_diff(t.column) + v.row.abs_diff(t.row))
                .map(|(i, _)| i)
        }) else {
            continue;
        };
        reserved[index] = true;
        out.push(Course { index, donor, part });
    }
    out
}

pub(super) fn restore_profile(placements: &[Course], shapes: &mut [CellShape]) {
    for p in placements {
        shapes[p.index] = if p.part == Part::Fascia {
            CellShape::Water
        } else {
            CellShape::Flat
        };
    }
}

fn model(mesh: &mut SurfaceMeshData, b: [f32; 4], part: Part, snow: bool, at: IVec2) {
    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let wood = if snow {
        [0.39, 0.29, 0.18]
    } else {
        [0.52, 0.34, 0.16]
    };
    let end = if snow {
        [0.86, 0.91, 0.93]
    } else {
        [0.73, 0.54, 0.28]
    };
    let dark = [0.23, 0.15, 0.10];
    match part {
        Part::PostHead => {}
        Part::PostFoot => {
            // Octagonal hewn timber retains the actual oval/capped shape of
            // the two-glyph drawing, with grain shadow and pale end grain or
            // a snow cap. All native 16px bollard squares remain WALL.
            let centers = [w + u * 0.5, n + v * 0.5];
            let grain = super::new_bark::lattice(at.x + 27, at.y - 9);
            let tall = at.x.rem_euclid(4) == 0;
            let height = if tall { 1.124 } else { 0.89 + 0.127 * grain };
            let ring = |radius: f32, h: f32| {
                let a = radius * 0.52;
                [
                    [-a, -radius],
                    [a, -radius],
                    [radius, -a],
                    [radius, a],
                    [a, radius],
                    [-a, radius],
                    [-radius, a],
                    [-radius, -a],
                ]
                .map(|p| [centers[0] + u * p[0], h * u * height, centers[1] + v * p[1]])
            };
            let rims = [
                ring(0.29, 0.),
                ring(0.29, 0.07),
                ring(0.25, 0.11),
                ring(0.234, 0.66),
                ring(0.256, 0.68),
                ring(0.256, 0.796),
                ring(0.232, 0.812),
                ring(0.231, 0.934),
                ring(0.202, 1.012),
                ring(0.158, 1.023),
                ring(0.126, 1.027),
                ring(0.095, 1.030),
                ring(0.061, 1.033),
            ];
            let band = if tall { [0.59, 0.308, 0.081] } else { [0.083, 0.144, 0.161] };
            for (course, pair) in rims.windows(2).enumerate() {
                let ink = match course {
                    0 | 3 => dark,
                    4 => band,
                    5 => band.map(|c| c * 1.47),
                    7.. if snow => end,
                    8 | 10 => end.map(|c| c * 0.73),
                    9.. => end,
                    _ => wood.map(|c| c * (0.76 + grain * 0.26)),
                };
                for i in 0..8 {
                    let j = (i + 1) % 8;
                    let dx = pair[0][j][0] - pair[0][i][0];
                    let dz = pair[0][j][2] - pair[0][i][2];
                    let length = (dx * dx + dz * dz).sqrt();
                    let along = bevy::math::Vec3::new(dx / length, 0., dz / length);
                    let up = bevy::math::Vec3::from_array(pair[1][i])
                        - bevy::math::Vec3::from_array(pair[0][i]);
                    let normal = up.cross(along).normalize().to_array();
                    let tone = if course == 2 && (at.x + i as i32).rem_euclid(3) == 1 {
                        0.82
                    } else {
                        1.
                    };
                    let shade = tone * (0.84 + 0.12 * normal[0] + 0.1 * normal[1] - 0.04 * normal[2]);
                    super::append_quad(
                        mesh,
                        [pair[0][i], pair[1][i], pair[1][j], pair[0][j]],
                        normal,
                        [[0.; 2]; 4],
                        [ink[0] * shade, ink[1] * shade, ink[2] * shade, 1.],
                    );
                }
            }
            let t = rims[12];
            for corners in [[0, 7, 2, 1], [7, 6, 3, 2], [6, 5, 4, 3]] {
                super::append_quad(
                    mesh,
                    corners.map(|i| t[i]),
                    [0., 1., 0.],
                    [[0.; 2]; 4],
                    [end[0], end[1], end[2], 1.],
                );
            }
        }
        Part::Fascia => {
            // No bridge/deck extends over the original WATER quadrants.
            // This recessed timber edge only reaches a few pixels south of
            // the shore, down from the native surface to the waterline.
            let mut draw = |y: f32, y2: f32, z: f32, z2: f32, ink| {
                super::modeled_interiors::architecture_box(
                    mesh,
                    [w, e, y * u, y2 * u, n + z * v, n + z2 * v],
                    ink,
                )
            };
            draw(-0.13, 0., 0., 0.09, wood);
            draw(-0.08, -0.035, 0.09, 0.12, dark);
        }
    }
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    placements: &[Course],
    claimed: &mut [bool],
) {
    for p in placements {
        let t = cells[p.index];
        let map = frame.scenery_map_at(t.column, t.row);
        let at = frame.scenery_grid_origin_at(t.column, t.row)
            + IVec2::new(t.column as i32, t.row as i32);
        let snow =
            crate::minnesota::frame_snow_cover(frame, map, [at.x as f32, at.y as f32]) >= 0.5;
        let b = g.bounds(p.index % g.width, p.index / g.width).into();
        let y = if p.part == Part::Fascia {
            CellShape::Water.surface_height(g.tile_height)
        } else {
            0.
        };
        append_top(
            &mut mesh.textured,
            b,
            y,
            g.uv(p.donor % g.width, p.donor / g.width),
        );
        model(&mut mesh.solid, b, p.part, snow, at);
        claimed[p.index] = true;
        mesh.authored_cells[p.index] = Some(OWNER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_native_19_panels_keep_all_walk_and_water_cells_open() {
        for (map, left, right, north) in [
            ("MnR03C00R01", 14, 18, 2),
            ("MnR06C00R01", 13, 19, 8),
            ("MnR07C00R01", 13, 22, 9),
        ] {
            let mut counts = [0; 3];
            for bx in left..right {
                for by in north..north + 4 {
                    for sy in 0..4 {
                        for sx in 0..4 {
                            let b = match by - north {
                                0 => 0x82,
                                1 => 1,
                                2 => 0x81,
                                _ => 0x80,
                            };
                            let glyph = match (b, sy) {
                                (0x82, 0) | (0x81, 2) => 0x20,
                                (0x82, 1) | (0x81, 3) => 0x30,
                                (0x80, 0) => 0x21,
                                (0x80, _) => 0x14,
                                _ => 6,
                            };
                            let s = VisualTileSource {
                                tileset_id: BANK.into(),
                                metatile_id: b,
                                subtile_column: sx as u8,
                                subtile_row: sy as u8,
                                tile_index: glyph,
                            };
                            let q = site(map, IVec2::new(bx * 4 + sx, by * 4 + sy), &s);
                            if let Some(part) = q {
                                counts[part as usize] += 1;
                                let mut mesh = SurfaceMeshData::default();
                                model(&mut mesh, [0., 8., 0., 8.], part, true, IVec2::new(bx, by));
                                assert!(
                                    mesh.positions.iter().all(|p| p[0] >= 0.
                                        && p[0] <= 8.
                                        && p[2] >= 0.
                                        && p[2] <= 8.)
                                );
                                if part == Part::Fascia {
                                    assert!(
                                        mesh.positions.iter().all(|p| p[1] <= 0. && p[2] <= 0.961)
                                    );
                                    assert!(water_source(&s));
                                } else {
                                    assert!(mesh.positions.iter().all(|p| p[1] >= 0.));
                                    assert!(!water_source(&s));
                                }
                                assert!(
                                    site("MnMankato", IVec2::new(bx * 4 + sx, by * 4 + sy), &s)
                                        .is_none()
                                );
                            } else {
                                assert!(glyph == 6 || glyph == 0x14);
                            }
                        }
                    }
                }
            }
            assert_eq!(
                counts,
                [(right - left) * 8, (right - left) * 8, (right - left) * 4]
            );
        }
    }
}
