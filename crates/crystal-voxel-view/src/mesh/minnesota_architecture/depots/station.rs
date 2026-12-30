//! The three wide Glacier Line depots. Recess the track wall under the
//! north roof pitch to make a covered platform inside the original drawing.
//! Dimensions are in source cells, measured north from the street.

mod gallery;

use std::f32::consts::PI;

use bevy::math::Vec3;

use self::gallery::Gallery;
use super::super::street_model::Front;
use super::super::{COPPER, CREAM, GOLD, IRON, OXIDE, Paint, SLATE, SPRUCE, STONE, Structure};
use crate::city_lights;
use crate::mesh::{BuildingPlacement, GridGeometry, SurfaceMeshData, atlas_art};
use crate::model_storage::include_model;
use crate::scenery_finish::ATLAS_PAINT_UV;

const TRACK_WALL: f32 = 5.24;
const PLATFORM: f32 = 0.21;

// The clock, envelope and ticket office share a sill on all three drawings.
// Each platform, lift, dormer layout and connection still belongs to its site.
static OFFICE: Front = Front::new(
    include_model!("models/northstar_furnishings/departures.glb"),
    [96., 64.],
)
.clock([24., 33.92, -1.146], 6.529);

struct Station {
    siding: Paint,
    trim: Paint,
    roof: Paint,
    dormers: &'static [f32],
    gallery: Option<Gallery>,
}

pub(in crate::mesh) fn append(
    surface: &mut SurfaceMeshData,
    grid: &GridGeometry,
    site: BuildingPlacement,
    location: (&str, [i32; 2]),
    snowy: bool,
    wall: f32,
    rise: f32,
) -> Option<[f32; 3]> {
    if (site.width, site.height, site.roof_rows) != (12, 8, 4) {
        return None;
    }
    let station = match location {
        ("MnStCloud", [37, 5]) => Station {
            siding: [0.62, 0.51, 0.39],
            trim: SLATE,
            roof: [0.048, 0.188, 0.192],
            dormers: &[6.7, 9.8],
            gallery: Some(Gallery::StCloud),
        },
        ("MnDetroitLakes", [11, 5]) => Station {
            siding: [0.094, 0.27, 0.32],
            trim: CREAM,
            roof: [0.50, 0.109, 0.049],
            dormers: &[8.95],
            gallery: Some(Gallery::DetroitLakes),
        },
        ("MnStaplesRailJunction", [13, 7]) => Station {
            siding: OXIDE,
            trim: SPRUCE,
            roof: [0.077, 0.124, 0.166],
            dormers: &[],
            gallery: None,
        },
        _ => return None,
    };
    let (west, _, _, south) = grid.bounds(site.column, site.row + 7);
    let unit = Vec3::new(grid.tile_width, grid.tile_height, grid.tile_height) / 8.;
    if !OFFICE.place_street(surface, Vec3::new(west, 0., south), unit, snowy) {
        return None;
    }
    let first = surface.positions.len();
    let mut house = Structure {
        surface,
        grid,
        west,
        south,
    };
    house.block(
        [0.24, 11.76],
        [0., wall],
        [0.55, TRACK_WALL],
        station.siding,
    );
    let eave = wall + 0.16;
    station.roof(&mut house, eave, rise, snowy);
    station.platform(&mut house, wall);
    if let Some(gallery) = station.gallery {
        gallery.append(&mut house, &station, wall);
    }
    // Preserve window emission and the Atlas models' own material tags.
    for uv in &mut house.surface.uvs[first..] {
        if *uv == [0.; 2] {
            *uv = ATLAS_PAINT_UV;
        }
    }
    Some([
        west + 6. * grid.tile_width,
        (eave + rise) * grid.tile_height,
        south - 4. * grid.tile_height,
    ])
}

impl Station {
    fn roof(&self, house: &mut Structure<'_>, eave: f32, rise: f32, snowy: bool) {
        let peak = eave + rise;
        // The soffit, gutters, snow and folded metal share the same opening.
        // A continuous soffit would draw a stripe through the clock face.
        for (width, start) in [([0.02, 1.86], 0.04), ([1.86, 4.14], 0.5), ([4.14, 11.98], 0.04)] {
            house.block(width, [eave - 0.16, eave], [start, 7.96], self.trim);
        }
        // Each standing seam folds up from both neighboring copper sheets.
        // Shared edges meet exactly. There is no underlying flat roof.
        for (d0, d1, y0, y1) in [(0., 4., eave, peak), (4., 8., peak, eave)] {
            for bay in 0..12 {
                let x = bay as f32;
                // Recess the two sheets behind the clock's projecting case.
                // At the south edge they would intersect its live dial.
                let (d0, y0) = if d0 == 0. && matches!(bay, 2 | 3) {
                    (0.5, eave + rise / 8.)
                } else {
                    (d0, y0)
                };
                let tone = [0.92, 1.07, 0.97, 1.03, 0.86][bay % 5];
                for (a, b, h, k, gain) in [
                    (0., 0.068, 0.085, 0., 1.32),
                    (0.068, 0.932, 0., 0., tone),
                    (0.932, 1., 0., 0.085, 0.64),
                ] {
                    house.panel(
                        [
                            [x + a, y0 + h, d0],
                            [x + b, y0 + k, d0],
                            [x + b, y1 + k, d1],
                            [x + a, y1 + h, d1],
                        ],
                        self.roof.map(|c| c * gain),
                    );
                }
            }
        }
        house.block(
            [0., 12.],
            [peak - 0.09, peak + 0.13],
            [3.83, 4.17],
            self.trim,
        );
        for (width, d) in [([0., 1.86], 0.), ([4.14, 12.], 0.), ([0., 12.], 7.88)] {
            house.block(width, [eave - 0.1, eave + 0.09], [d, d + 0.12], IRON);
        }
        for (x, lip) in [(0.026, 0.), (11.974, 12.)] {
            let end = |mut face: [[f32; 3]; 4]| {
                if lip > 0. {
                    face.reverse();
                }
                face
            };
            house.panel(
                end([
                    [x, eave, 0.],
                    [x, peak, 3.86],
                    [x, peak, 4.14],
                    [x, eave, 8.],
                ]),
                self.siding,
            );
            for d in [0., 8.] {
                let mut rake = [
                    [lip, eave - 0.11, d],
                    [lip, eave + 0.085, d],
                    [lip, peak + 0.085, 4.],
                    [lip, peak - 0.11, 4.],
                ];
                if d > 0. {
                    rake.reverse();
                }
                house.panel(end(rake), CREAM);
            }
            // The slats shorten as they climb into the rake. Each upper
            // edge leans into the wall and catches light from above.
            for course in 0..5 {
                let half = 1.32 - course as f32 * 0.18;
                let y = eave + 0.43 + course as f32 * 0.21;
                house.panel(
                    end([
                        [lip, y, 4. - half],
                        [x, y + 0.17, 4. - half],
                        [x, y + 0.17, 4. + half],
                        [lip, y, 4. + half],
                    ]),
                    self.trim,
                );
            }
        }
        for &x in self.dormers {
            house.dormer(x, 8., eave, rise, self.trim, snowy);
        }
    }

    fn platform(&self, house: &mut Structure<'_>, wall: f32) {
        house.block([0.07, 11.93], [0., PLATFORM], [5.23, 7.91], SLATE);
        house.block([0.07, 11.93], [0.07, PLATFORM], [7.91, 7.98], GOLD);
        house.block([0.13, 11.87], [wall - 0.27, wall], [7.45, 7.8], self.trim);
        for x in [0.53, 5.98, 11.47] {
            house.block(
                [x - 0.11, x + 0.11],
                [PLATFORM, wall - 0.23],
                [7.52, 7.73],
                IRON,
            );
            for y in [PLATFORM, wall - 0.56] {
                house.block([x - 0.18, x + 0.18], [y, y + 0.31], [7.45, 7.8], COPPER);
            }
        }
        for x in [2., 6., 10.] {
            let start = house.surface.positions.len();
            let pane = TRACK_WALL + 0.04;
            house.panel(
                [
                    [x - 1., 1., pane],
                    [x - 1., 3.12, pane],
                    [x + 1., 3.12, pane],
                    [x + 1., 1., pane],
                ],
                [0.109, 0.278, 0.337],
            );
            city_lights::mark_window(house.surface, start..start + 4, start, false);
            for post in [x - 1., x, x + 1.] {
                house.block([post - 0.07, post + 0.07], [0.97, 3.2], [5.2, 5.36], CREAM);
            }
            for y in [0.97, 2.55, 3.12] {
                house.block([x - 1.11, x + 1.11], [y, y + 0.095], [5.22, 5.43], CREAM);
            }
        }
        let (u, v) = (house.grid.tile_width, house.grid.tile_height);
        for (key, x, d, scale) in [("bench", 3.15, 6.06, 1.79), ("lamp", 10.46, 7.21, 1.45)] {
            atlas_art::append(
                house.surface,
                key,
                [house.west + x * u, PLATFORM * v, house.south - d * v],
                [scale * u, scale * v, scale * v],
                PI,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{Vec2, Vec3};
    use crystal_render_api::glacier_line;

    use super::{ATLAS_PAINT_UV, GridGeometry, SurfaceMeshData, append, city_lights};
    use crate::mesh::northstar::{self, Landmark, Paintings};
    use crate::mesh::{BuildingPlacement, TerrainMeshData, modeled_exteriors, tests as fixture};
    use crate::profile::CellShape;

    const GRID: GridGeometry = GridGeometry {
        width: 16,
        height: 12,
        origin_x: -16.,
        origin_z: -16.,
        tile_width: 8.,
        tile_height: 8.,
    };

    #[test]
    fn three_stations_keep_the_doorway_live_dial_and_single_reveal() {
        for (owner, sheet, first, origin) in [
            (
                "MnStCloud",
                "mn_outdoor_modern_stairs_glacier_rail",
                0x86,
                [70, 2],
            ),
            (
                "MnDetroitLakes",
                "mn_detroit_lakes_glacier_rail",
                0x8d,
                [18, 2],
            ),
            ("MnStaplesRailJunction", "johto_modern", 0x82, [22, 6]),
        ] {
            let sources = (0..192)
                .map(|i| {
                    let (x, y) = (i % 16, i / 16);
                    if !(2..14).contains(&x) || !(2..10).contains(&y) {
                        return fixture::source_with_tile(1, 0, 0, 6);
                    }
                    let (x, y) = (x - 2, y - 2);
                    let block = first + x / 4 + 3 * (y / 4);
                    let mut source =
                        fixture::source_with_tile(block, (x % 4) as u8, (y % 4) as u8, 0);
                    source.tileset_id = sheet.into();
                    source
                })
                .collect();
            let frame = fixture::frame(16, 12, sources);
            let cells = frame.tiles.iter().collect::<Vec<_>>();
            let placements = modeled_exteriors::building_placements(owner, &cells, &GRID);
            let [placement] = placements.as_slice() else {
                panic!("expected one complete depot for {owner}");
            };
            let mut mesh = TerrainMeshData {
                authored_cells: vec![None; 192],
                footing_heights: vec![0.75; 192],
                ..Default::default()
            };
            let mut paintings = Paintings::default();
            let mut claimed = [false; 192];
            assert!(northstar::append_landmark(
                &mut mesh,
                &cells,
                &[CellShape::Flat; 192],
                &GRID,
                Landmark {
                    owner,
                    origin,
                    placement: *placement
                },
                &mut claimed,
                &mut paintings,
            ));
            paintings.finish(&mut mesh);
            assert_eq!(mesh.footing_heights, [0.75; 192]);
            assert_eq!(claimed.into_iter().filter(|&b| b).count(), 96);
            assert!(mesh.cutaway_links.is_empty() && mesh.rigid_paint.is_empty());
            assert_eq!(mesh.solid.cutaway_ranges.len(), 1);
            assert_eq!(
                mesh.rigid_buildings[0].vertices,
                0..mesh.solid.positions.len()
            );
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(24., 56.));
            // The hands are driven by local clock coordinates, even under snow.
            assert!(mesh.solid.uvs.iter().any(|&[u, v]| {
                (u - 86_800.).hypot(v - 85_600.) <= 16.1
            }));
            assert!(mesh.solid.uvs.contains(&ATLAS_PAINT_UV));
            let lights = city_lights::collect(&mesh.solid);
            assert!(lights.len() >= 4);
            let raised = owner != "MnStaplesRailJunction";
            let budget = if raised { 19_300 } else { 18_900 };
            assert!(mesh.solid.quad_count() < budget, "{owner} platform budget");
            if raised {
                let index = if owner == "MnDetroitLakes" { 0 } else { 2 };
                let rail = 4. * glacier_line::station_height(index) + 0.14;
                let step = (rail + 0.65) * GRID.tile_height;
                let mut ends = [false; 2];
                for &[x, y, z] in &mesh.solid.positions {
                    if z == -GRID.tile_height && (y - step).abs() < 0.01 {
                        ends[usize::from(x > 48.)] = true;
                    }
                }
                assert!(ends.into_iter().all(|meets| meets), "{owner} boarding edge");
                assert!(
                    lights.iter().any(|light| light.position.y > step),
                    "{owner} lift"
                );
            }
            for surface in [&mesh.solid, &mesh.textured] {
                for &[x, y, z] in &surface.positions {
                    // Only the high platform and its brackets project into
                    // the unoccupied fourth cell, clear of all train poses.
                    let overhang = raised && (-8.0..0.).contains(&z) && (80.0..87.).contains(&y);
                    assert!(
                        (0.0..=96.).contains(&x)
                            && ((0.0..=64.).contains(&z) || overhang)
                            && y >= 0.,
                        "{owner} {x}/{y}/{z}"
                    );
                }
                for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                    let [p, q, r] =
                        [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                    if p == r {
                        continue; // Single Atlas triangle padded to a terrain quad.
                    }
                    let normal = Vec3::from_array(surface.normals[a as usize]);
                    assert!(
                        (q - p).cross(r - p).dot(normal) > 0.,
                        "{owner} winding at {p:?}"
                    );
                }
            }
            let building = &mesh.solid.positions[mesh.solid.cutaway_ranges[0].clone()];
            for face in building.as_chunks::<4>().0 {
                // No roof edge or gutter may touch the front of the dial,
                // even if both ends of a long beam are outside the casing.
                let at_clock = |p: &[f32; 3]| p[2] >= 63.99 && (27.0..41.).contains(&p[1]);
                assert!(
                    !face.iter().any(|p| at_clock(p) && p[0] < 31.9)
                        || !face.iter().any(|p| at_clock(p) && p[0] > 16.1),
                    "{owner} obstructed clock: {face:?}"
                );
            }
            // A physical door and its brass pull sit behind the sill.
            // Only the stone treads can reach the edge of the street.
            assert!(building.iter().any(|&[x, y, z]| {
                (18.0..30.).contains(&x) && (4.0..16.).contains(&y) && z > 60.
            }));
            assert!(building.iter().all(|&[x, y, z]| {
                !(18.0..30.).contains(&x) || z < 63. || y < 1.5 || y > 20.
            }));
            // Both props face the rails, resting on the sheltered platform.
            assert!(
                building
                    .iter()
                    .filter(|&&[x, y, z]| (13.0..37.).contains(&x)
                        && (2.0..15.).contains(&y)
                        && (11.0..19.5).contains(&z))
                    .count()
                    > 80,
                "{owner} bench"
            );
            assert!(
                building
                    .iter()
                    .filter(|&&[x, y, z]| (80.0..87.).contains(&x)
                        && (2.0..32.).contains(&y)
                        && (2.0..10.).contains(&z))
                    .count()
                    > 80,
                "{owner} lamp"
            );
        }
    }

    #[test]
    fn other_addresses_and_partial_drawings_keep_their_own_shell() {
        let site = BuildingPlacement {
            column: 2,
            row: 2,
            width: 12,
            height: 8,
            roof_rows: 4,
            ground_tile_index: 6,
        };
        let mut surface = SurfaceMeshData::default();
        for (location, width) in [
            (("MnWinona", [11, 5]), 12),
            (("MnStCloud", [37, 6]), 12),
            (("MnDetroitLakes", [11, 5]), 8),
        ] {
            assert!(
                append(
                    &mut surface,
                    &GRID,
                    BuildingPlacement { width, ..site },
                    location,
                    false,
                    4.16,
                    2.32
                )
                .is_none()
            );
        }
        assert!(surface.positions.is_empty());
    }
}
