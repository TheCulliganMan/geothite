//! Finish the existing indoor shell after fixtures and contact shadows have
//! settled. Each rail belongs to a real cutaway panel. Missing spans are
//! intentional, including doorways and the return around the Winona stairs.

use bevy::prelude::{Vec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::Room;
use crate::mesh::{SurfaceMeshData, TerrainMeshData, append_quad_colors};

type Paint = [f32; 3];

#[derive(Clone, Copy)]
struct Finish {
    timber: Paint,
    enamel: Paint,
    metal: Paint,
    bounce: Vec3,
}

fn palette(map: &str, sheet: &str) -> Finish {
    if sheet == "pokecenter" || sheet.starts_with("mn_clinic_") || crate::pokecenter::is_lobby(map) {
        // Frosted maple and the red enamel of the healing counter.
        Finish {
            timber: [0.34, 0.22, 0.14],
            enamel: [0.52, 0.075, 0.055],
            metal: [0.91, 0.76, 0.54],
            bounce: Vec3::new(0.055, 0.076, 0.095),
        }
    } else if matches!(
        sheet,
        "mart" | "train_station" | "gate" | "facility" | "lab"
    ) || map.contains("Station")
        || map.contains("Depot")
        || map.contains("Harbor")
    {
        // Painted pine with a narrow brass bead, shared by public buildings.
        Finish {
            timber: [0.135, 0.07, 0.042],
            enamel: [0.036, 0.184, 0.19],
            metal: [0.91, 0.57, 0.19],
            bounce: Vec3::new(0.055, 0.084, 0.076),
        }
    } else if map=="MnLeagueChampion" || map.contains("Gym") || sheet == "elite_four_room" {
        Finish {
            timber: [0.047, 0.072, 0.124],
            enamel: [0.105, 0.205, 0.34],
            metal: [0.84, 0.60, 0.25],
            bounce: Vec3::new(0.046, 0.061, 0.094),
        }
    } else {
        // Warm cherry, honey oak and aged brass in the houses.
        Finish {
            timber: [0.198, 0.067, 0.032],
            enamel: [0.465, 0.195, 0.062],
            metal: [0.91, 0.59, 0.24],
            bounce: Vec3::new(0.11, 0.062, 0.018),
        }
    }
}

#[derive(Clone, Copy)]
struct Panel {
    plane: [f32; 3],
    start: f32,
    end: f32,
    height: f32,
}

impl Panel {
    fn measure(vertices: &[[f32; 3]], plane: [f32; 3], unit: f32) -> Option<Self> {
        let [nx, nz, offset] = plane;
        if !matches!((nx.abs(), nz.abs()), (1., 0.) | (0., 1.)) {
            return None;
        }
        let mut start = f32::INFINITY;
        let mut end = f32::NEG_INFINITY;
        let mut height = 0_f32;
        let mut foot = f32::INFINITY;
        // Glazing, pictures and mounted furniture project from the wall.
        // Only the actual section at its facing plane gives the wall span.
        for &[x, y, z] in vertices {
            if (x * nx + z * nz - offset).abs() > unit * 0.85 {
                continue;
            }
            let u = if nx == 0. { x } else { z };
            start = start.min(u);
            end = end.max(u);
            height = height.max(y);
            foot = foot.min(y);
        }
        if end - start < 6. * unit || foot > 1.5 * unit || height < 12. * unit {
            return None;
        }
        Some(Self {
            plane,
            start,
            end,
            height,
        })
    }

    fn overlap(self, other: &Self) -> bool {
        self.plane == other.plane && self.start < other.end && other.start < self.end
    }

    // Vertices are in (along wall, height, inward distance) coordinates.
    // Reverse the winding on reflected walls, keeping each tint on its corner.
    fn face(
        self,
        mesh: &mut SurfaceMeshData,
        vertices: [[f32; 3]; 4],
        paint: Paint,
        mut gain: [f32; 4],
    ) {
        let [nx, nz, offset] = self.plane;
        let mut points = vertices.map(|[u, y, d]| {
            if nx == 0. {
                Vec3::new(u, y, nz * (offset + d))
            } else {
                Vec3::new(nx * (offset + d), y, u)
            }
        });
        if nz < nx {
            points.swap(1, 3);
            gain.swap(1, 3);
        }
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        let shade = 0.85 + normal.y * 0.15 + normal.z * 0.04;
        append_quad_colors(
            mesh,
            points.map(|p| p.to_array()),
            normal.to_array(),
            [[0.; 2]; 4],
            gain.map(|g| {
                (Vec3::from_array(paint) * (shade * g))
                    .extend(1.)
                    .to_array()
            }),
        );
    }

    // Sweep a single six-point section along the wall. The two end caps
    // close the exposed profile at a door. Its buried back needs no face.
    fn rail(
        self,
        mesh: &mut SurfaceMeshData,
        unit: f32,
        origin: f32,
        profile: [[f32; 2]; 6],
        [body, bevel, lip]: [Paint; 3],
    ) {
        let section = |u| profile.map(|[y, d]| [u, origin + y * unit, d * unit]);
        let a = section(self.start + 0.04 * unit);
        let b = section(self.end - 0.04 * unit);
        for (i, paint) in [body, body, bevel, lip, lip].into_iter().enumerate() {
            // A darker recess under the overhang and a thin highlight
            // along the upper arris, continuous across neighboring spans.
            let gain = match i {
                1 => [0.84, 0.84, 1., 1.],
                2 => [0.85, 0.85, 1.14, 1.14],
                _ => [1.; 4],
            };
            self.face(mesh, [a[i], b[i], b[i + 1], a[i + 1]], paint, gain);
        }
        for ([i, j, k, l], paint) in [([0, 1, 2, 5], body), ([5, 2, 3, 4], lip)] {
            self.face(mesh, [a[i], a[j], a[k], a[l]], paint, [0.82; 4]);
            self.face(mesh, [b[i], b[l], b[k], b[j]], paint, [0.82; 4]);
        }
    }

    fn stud(self, mesh: &mut SurfaceMeshData, x: f32, unit: f32, finish: Finish) {
        let corner = |a: f32, b: f32, d: f32| [x + a * unit, self.height + b * unit, d * unit];
        let rim = |w: f32, b: f32, t: f32, d: f32| {
            [
                corner(-w, b, d),
                corner(w, b, d),
                corner(w, t, d),
                corner(-w, t, d),
            ]
        };
        let base = rim(1.43, -1.61, -0.04, 0.40);
        let top = rim(1.14, -1.43, -0.23, 1.15);
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(
                mesh,
                [base[i], base[j], top[j], top[i]],
                finish.enamel,
                [0.74, 0.74, 1., 1.],
            );
        }
        self.face(mesh, top, finish.enamel, [0.91, 0.91, 1.10, 1.10]);
        // A flush brass lozenge catches the window light across its diagonal.
        let brass = [
            corner(-0.62, -0.83, 1.18),
            corner(0., -1.33, 1.18),
            corner(0.62, -0.83, 1.18),
            corner(0., -0.33, 1.18),
        ];
        self.face(mesh, brass, finish.metal, [0.97, 0.74, 1.07, 1.24]);
    }

    fn trim(self, mesh: &mut TerrainMeshData, unit: f32, finish: Finish) {
        let surface = &mut mesh.solid;
        let first = surface.positions.len();
        self.rail(
            surface,
            unit,
            0.,
            [
                [0.08, -0.85],
                [0.08, 0.58],
                [1.09, 0.58],
                [1.38, 0.78],
                [1.82, 0.78],
                [1.82, -0.85],
            ],
            [finish.timber, finish.enamel, finish.enamel],
        );
        self.rail(
            surface,
            unit,
            self.height,
            [
                [-1.64, -0.85],
                [-1.64, 0.49],
                [-1.35, 0.49],
                [-1.03, 0.86],
                [0.06, 0.86],
                [0.06, -0.85],
            ],
            [finish.metal, finish.enamel, finish.timber],
        );

        let bays = ((self.end - self.start) / (28. * unit))
            .round()
            .clamp(1., 12.) as usize;
        for bay in 0..bays {
            let x = self.start + (self.end - self.start) * (bay as f32 + 0.5) / bays as f32;
            self.stud(surface, x, unit, finish);
        }
        let range = first..surface.positions.len();
        surface.cutaway_ranges.push(range.clone());
        mesh.camera_wall_solid_ranges.push((range, self.plane));
    }
}

// Project a broad gradient from actual boundary exits into the entrance.
// Interpolation is shared by existing paint, planks and inlays. No raised
// floor decals, new lights or additional per-frame work are necessary.
fn reflected_light(room: &mut Room, frame: &VisualWorldFrame, finish: Finish) {
    let width = room.width as f32;
    let height = room.height as f32;
    for (i, column) in room.light.iter_mut().enumerate() {
        let x = (i % (room.width + 1)) as f32;
        let z = (i / (room.width + 1)) as f32;
        let side = x.min(width - x).min(z.min(height - z));
        let rim = (1. - side / 2.6).max(0.);
        let warm = finish.bounce;
        column[0] += warm * (1. - rim) - Vec3::new(0.119, 0.11, 0.084) * rim * rim;
        column[1] += warm * (0.32 + 0.63 * rim);
        column[2] -= Vec3::new(0.08, 0.086, 0.076) * rim;
    }
    for exit in frame.boundary_warps.iter() {
        let center = exit.as_vec2() * 2. + Vec2::ONE;
        if center.x < 0. || center.y < 0. || center.x >= width || center.y >= height {
            continue;
        }
        let inward = if center.y == height - 1. {
            -Vec2::Y
        } else if center.x == 1. {
            Vec2::X
        } else if center.x == width - 1. {
            -Vec2::X
        } else if center.y == 1. {
            Vec2::Y
        } else {
            continue;
        };
        room.illuminate(center, 5., |p, path| {
            let travel = Vec2::new(p.x, p.z);
            let depth = travel.dot(inward);
            let across = travel.perp_dot(inward).abs();
            let distance = (1. - depth.abs() / 4.8).max(0.);
            let spread = (1. - across / (1.35 + depth.max(0.) * 0.38)).max(0.);
            let visible = 0.45 + 0.55 * path.visibility(p, Vec3::Y * 2.5);
            Vec3::new(0.12, 0.162, 0.205) * distance * spread * (1. - p.y * 0.35) * visible
        });
    }
}

pub(super) fn finish(
    room: &mut Room,
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    sheet: &str,
) {
    let unit = room.scale.y.recip() / 8.;
    let mut panels = Vec::new();
    for (surface, ranges) in [
        (&mesh.solid, &mesh.camera_wall_solid_ranges),
        (&mesh.textured, &mesh.camera_wall_textured_ranges),
    ] {
        for (range, plane) in ranges {
            let Some(vertices) = surface.positions.get(range.clone()) else {
                continue;
            };
            if let Some(panel) = Panel::measure(vertices, *plane, unit)
                && !panels.iter().any(|p| panel.overlap(p))
            {
                panels.push(panel);
            }
        }
    }
    // A custom room can have modeled cabinets but no repeatable perimeter.
    // Its floor still receives reflected light. Never invent a wall there.
    if panels.is_empty() && !mesh.authored_cells.iter().any(Option::is_some) {
        return;
    }
    let mut finish = palette(&frame.map_id, sheet);
    if let Some(size) = frame.source_map_size_core_tiles
        && let Some(home) = crystal_render_api::household::find(
            &frame.map_id, [size.x as usize, size.y as usize],
        )
    {
        // Pick up the household dyes on real bevelled rails and let the
        // colour of the enamel contribute to the existing bounced light.
        let [_, enamel, thread, brass, _] = home.linear_palette();
        finish.enamel = enamel;
        finish.metal = brass;
        finish.bounce = Vec3::new(0.06, 0.036, 0.016) + Vec3::from_array(thread) * 0.11;
    }
    reflected_light(room, frame, finish);
    for panel in panels {
        panel.trim(mesh, unit, finish);
    }
}

#[cfg(test)]
mod tests {
    use super::{Panel, TerrainMeshData, palette};
    use bevy::prelude::Vec3;

    #[test]
    fn profiled_rails_keep_winding_on_all_four_walls_with_fewer_faces() {
        let paint = palette("MnWinonaHome1F", "mn_echo_kitchen");
        for plane in [
            [0., 1., 16.],
            [1., 0., 0.],
            [-1., 0., -160.],
            [0., -1., -128.],
        ] {
            for (span, bays) in [(16., 1), (144., 5)] {
                let mut mesh = TerrainMeshData::default();
                Panel {
                    plane,
                    start: 0.,
                    end: span,
                    height: 32.,
                }
                .trim(&mut mesh, 1., paint);
                let surface = &mesh.solid;
                let old_quads = (4 + 2 * bays) * 6;
                assert_eq!(surface.positions.len(), 4 * (18 + 6 * bays));
                assert!(surface.positions.len() * 3 <= 4 * old_quads * 2);
                assert_eq!(surface.indices.len(), 6 * (18 + 6 * bays));
                assert_eq!(surface.cutaway_ranges.len(), 1);
                assert_eq!(surface.cutaway_ranges[0], 0..surface.positions.len());
                let inward = Vec3::new(plane[0], 0., plane[1]);
                let mut bevel = false;
                for triangle in surface.indices.as_chunks::<3>().0 {
                    let [a, b, c] =
                        triangle.map(|i| Vec3::from_array(surface.positions[i as usize]));
                    let normal = Vec3::from_array(surface.normals[triangle[0] as usize]);
                    let actual = (b - a)
                        .cross(c - a)
                        .try_normalize()
                        .expect("non-degenerate rail face");
                    assert!(
                        normal.dot(actual) > 0.9999,
                        "both triangles face the same way"
                    );
                    assert!(inward.dot(normal) >= -0.0001, "no buried back faces");
                    bevel |= normal.y.abs() > 0.1 && inward.dot(normal) > 0.1;
                }
                assert!(bevel, "sloped edges catch light");
            }
        }
    }
}
