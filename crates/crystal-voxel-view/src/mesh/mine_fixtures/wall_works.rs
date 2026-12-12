//! Fixed equipment between the mine lamps. The public galleries still have
//! timber shoring. Deeper in, the cable drums, ducts and mains let the player
//! recognize which level a shaft has brought them to.

use bevy::math::{IVec2, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{AMBER, COPPER, ENAMEL, IRON, Machine, Paint, RIM, STEEL};
use crate::mesh::modeled_dungeons::cave_hatch;
use crate::mesh::{GridGeometry, TerrainMeshData};
use crate::profile::SOURCE_TILE_HEIGHT;

#[derive(Clone, Copy)]
enum Fitting {
    Timber,
    Rib,
    Winch,
    Duct,
    Drain,
    Feed,
    Intake,
    Vessel,
    Radiator,
}

impl Fitting {
    // Half width in movement squares. Keep small fittings on short returns.
    fn span(self) -> i32 {
        match self {
            Self::Rib | Self::Drain => 1,
            _ => 2,
        }
    }
}

// Midpoints of exposed rock faces in movement squares. The sump intake
// faces west across the pool. All other attachments face south.
fn sites(map: &str) -> &'static [(i32, i32, Fitting)] {
    use Fitting::{Drain, Duct, Feed, Intake, Radiator, Rib, Timber, Vessel, Winch};

    match map {
        "MnR09Cave1F" => &[(10, 2, Timber), (17, 4, Timber), (25, 6, Rib), (5, 12, Rib)],
        "MnIronDrillApproach" => &[(18, 2, Timber), (7, 14, Rib), (19, 16, Rib), (13, 20, Rib)],
        "MnIronHaulage" => &[
            (8, 2, Timber),
            (14, 2, Winch),
            (20, 2, Timber),
            (25, 10, Drain),
            (34, 2, Winch),
            (40, 2, Timber),
        ],
        "MnIronVentilation" => &[
            (9, 2, Duct),
            (15, 2, Rib),
            (22, 8, Duct),
            (15, 14, Rib),
            (19, 18, Drain),
            (21, 22, Rib),
        ],
        "MnIronSump" => &[
            (10, 2, Vessel),
            (14, 11, Intake),
            (24, 4, Feed),
            (25, 12, Drain),
        ],
        "MnIronPumpGallery" => &[
            (8, 2, Feed),
            (14, 8, Feed),
            (21, 8, Vessel),
            (29, 6, Drain),
            (34, 2, Vessel),
            (31, 12, Drain),
            (21, 16, Drain),
        ],
        "MnIronDrillCore" => &[
            (18, 2, Radiator),
            (12, 4, Radiator),
            (7, 8, Rib),
            (25, 10, Rib),
        ],
        _ => &[],
    }
}

impl Machine<'_> {
    fn shoring(&mut self, timber: bool) {
        let (edge, beam, cap) = if timber {
            (25., [0.38, 0.16, 0.066], [0.56, 0.29, 0.11])
        } else {
            (10., STEEL, IRON)
        };
        for x in [-edge, edge] {
            self.plate([x, 16., 0.], [4.5, 32., 8.], beam);
            self.plate([x, 4., 0.], [6., 8., 9.], IRON);
            self.plate([x, 7., 0.], [6.5, 1., 10.], COPPER);
            self.plate([x, 29., 0.], [5., 6., 10.], IRON);
            self.plate([x, 29., 5.4], [1.6, 1.6, 1.], RIM);
        }
        self.plate([0., 33., 0.], [edge * 2. + 8., 4., 9.], cap);
        // A continuous cross brace keeps this legible as a retaining wall.
        if timber {
            self.pipe([-25., 7., 2.], [25., 29., 2.], 3.8, beam);
            self.pipe([25., 7., 4.], [-25., 29., 4.], 3.8, cap);
            self.plate([0., 18., 5.5], [5., 5., 1.5], IRON);
            self.plate([0., 18., 6.4], [2., 2., 0.6], RIM);
        } else {
            for x in [-8., 8.] {
                self.pipe([x, 8., 3.], [-x, 27., 3.], 2.8, STEEL);
            }
            self.plate([0., 17.5, 4.], [5., 4., 2.], COPPER);
        }
    }

    fn winch(&mut self) {
        self.plate([0., 19., -1.], [54., 19., 8.], IRON);
        for sign in [-1., 1.] {
            self.plate([19. * sign, 19., 1.], [7., 24., 6.], STEEL);
            for y in [9., 29.] {
                self.plate([19. * sign, y, 4.], [6., 2., 1.5], AMBER);
            }
        }
        self.pipe([-29., 19., 4.], [29., 19., 4.], 2.2, RIM);
        self.pipe([0., 19., -2.], [0., 19., 5.2], 28., COPPER);
        self.pipe([0., 19., 5.], [0., 19., 5.6], 23., IRON);
        for axis in [[10., 0.], [7., 7.], [0., 10.], [-7., 7.]] {
            let [x, y] = axis;
            self.pipe([x, 19. + y, 5.6], [-x, 19. - y, 5.6], 1.8, STEEL);
        }
        self.pipe([0., 19., 5.], [0., 19., 6.9], 8., RIM);
    }

    fn duct(&mut self, radiator: bool) {
        let (trim, core) = if radiator {
            (COPPER, [0.72, 0.125, 0.055])
        } else {
            ([0.23, 0.48, 0.59], IRON)
        };
        self.plate([0., 20., 0.], [54., 24., 8.], STEEL);
        for x in [-12., 12.] {
            self.plate([x, 20., 4.], [21., 19., 1.], core);
            if radiator {
                for dx in -2..=2 {
                    self.plate([x + dx as f32 * 4., 20., 5.], [2.6, 19., 3.], IRON);
                }
            } else {
                for y in [13., 17., 21., 25., 29.] {
                    self.plate([x, y, 5.], [21., 1.8, 3.], trim);
                }
            }
        }
        for x in [-26., 26.] {
            self.plate([x, 20., 1.], [4., 27., 9.], trim);
            for y in [10., 30.] {
                self.plate([x, y, 5.8], [2., 2., 1.], RIM);
            }
        }
    }

    // Bent returns at both ends bury the ends of the pipes in the cliff.
    // The collar sits on the same centreline as the pipe it secures.
    fn main_pipe(&mut self, half: f32, y: f32, diameter: f32, paint: Paint) {
        self.pipe([-half, y, 3.], [half, y, 3.], diameter, paint);
        for x in [-half, half] {
            self.pipe([x, y, -5.], [x, y, 3.], diameter, paint);
            let clamp = 0.63 * x;
            self.pipe(
                [clamp - 1.5, y, 3.],
                [clamp + 1.5, y, 3.],
                diameter + 1.6,
                RIM,
            );
        }
    }

    fn plumbing(&mut self, fitting: Fitting) {
        let half = if matches!(fitting, Fitting::Drain) {
            10.
        } else {
            26.
        };
        let paint = if matches!(fitting, Fitting::Feed | Fitting::Vessel) {
            COPPER
        } else {
            ENAMEL
        };
        for x in [-half * 0.63, half * 0.63] {
            self.plate([x, 21., -1.], [5., 25., 7.], IRON);
        }
        self.main_pipe(half, 26.5, 5.5, paint);
        self.main_pipe(half, 16.5, 3.5, STEEL);
        if matches!(fitting, Fitting::Intake) {
            self.plate([0., 6., 0.], [28., 12., 8.], IRON);
            for i in -3..=3 {
                self.plate([i as f32 * 4., 6., 4.], [1.6, 12., 2.], ENAMEL);
            }
        } else if matches!(fitting, Fitting::Vessel) {
            // A riveted receiver interrupts both lines. Flatten the jacket
            // against the rock so its belly stays behind the rail centre.
            for (low, high, width, depth, color) in [
                (9., 34., 18., 12., ENAMEL),
                (11., 14., 21., 13.5, IRON),
                (29., 32., 21., 13.5, IRON),
                (34., 36., 11., 8., STEEL),
            ] {
                cave_hatch::beam(
                    self.out,
                    self.center + Vec3::Y * low * self.scale.y,
                    self.center + Vec3::Y * high * self.scale.y,
                    width * self.scale.x,
                    depth * self.scale.z,
                    [color[0], color[1], color[2], 1.],
                );
            }
            for y in [12.5, 30.5] {
                for x in [-4., 4.] {
                    self.plate([x, y, 6.8], [1.6, 1.6, 0.8], RIM);
                }
            }
        }
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    if mesh.authored_cells.len() != g.width * g.height {
        return;
    }
    for &(x, z, fitting) in sites(&frame.map_id) {
        let face = IVec2::new(x, z) * 2 - frame.grid_origin;
        let west = matches!(fitting, Fitting::Intake);
        let (along, outward) = if west {
            (IVec2::Y, IVec2::NEG_X)
        } else {
            (IVec2::X, IVec2::Y)
        };
        let extent = fitting.span() * 2;
        // The enclosure has already authenticated the whole 4x4 block.
        // Check every supporting cell and reject changes or cropped faces.
        let rock = |p: IVec2| {
            if p.x < 0 || p.y < 0 || p.x as usize >= g.width || p.y as usize >= g.height {
                return None;
            }
            Some(
                mesh.authored_cells[p.y as usize * g.width + p.x as usize]
                    == Some("cave:exterior-rock"),
            )
        };
        if !(-extent..extent).all(|offset| {
            let edge = face + along * offset;
            let front = if west { edge + outward } else { edge };
            rock(front - outward) == Some(true) && rock(front) == Some(false)
        }) {
            continue;
        }
        let (left, _, north, _) = g.bounds(face.x as usize, face.y as usize);
        let center = Vec3::new(left, 0., north);
        let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height) / SOURCE_TILE_HEIGHT;
        let start = mesh.solid.positions.len();
        let mut kit = Machine {
            out: &mut mesh.solid,
            center,
            scale,
        };
        match fitting {
            Fitting::Timber => kit.shoring(true),
            Fitting::Rib => kit.shoring(false),
            Fitting::Winch => kit.winch(),
            Fitting::Duct => kit.duct(false),
            Fitting::Radiator => kit.duct(true),
            Fitting::Feed | Fitting::Drain | Fitting::Intake | Fitting::Vessel => {
                kit.plumbing(fitting)
            }
        }
        let end = kit.out.positions.len();
        if west {
            for p in &mut kit.out.positions[start..end] {
                let local = Vec3::from_array(*p) - center;
                *p = (center + Vec3::new(-local.z, local.y, local.x)).to_array();
            }
            for n in &mut kit.out.normals[start..end] {
                *n = [-n[2], n[1], n[0]];
            }
        }
        kit.out.cutaway_ranges.push(start..end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fittings_need_an_intact_wall_and_leave_the_adjacent_lane_clear() {
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        for map in [
            "MnR09Cave1F",
            "MnIronDrillApproach",
            "MnIronHaulage",
            "MnIronVentilation",
            "MnIronSump",
            "MnIronPumpGallery",
            "MnIronDrillCore",
        ] {
            assert!(!sites(map).is_empty());
            for &(x, z, fitting) in sites(map) {
                let frame = VisualWorldFrame {
                    map_id: map.into(),
                    grid_origin: IVec2::new(2 * x - 4, 2 * z - 4),
                    ..Default::default()
                };
                let west = matches!(fitting, Fitting::Intake);
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 64],
                    footing_heights: vec![6.; 64],
                    ..Default::default()
                };
                for (i, slot) in mesh.authored_cells.iter_mut().enumerate() {
                    let backing = if west { i % 8 >= 4 } else { i / 8 < 4 };
                    if backing {
                        *slot = Some("cave:exterior-rock");
                    }
                }
                let anchor = if west { 4 * 8 + 4 } else { 3 * 8 + 4 };
                let block = mesh.authored_cells[anchor].take();
                append(&mut mesh, &frame, &grid);
                assert!(mesh.solid.positions.is_empty(), "{map} missing support");
                mesh.authored_cells[anchor] = block;
                append(&mut mesh, &frame, &grid);
                let out = &mesh.solid;
                assert_eq!(out.cutaway_ranges.len(), 1, "{map} at {x},{z}");
                assert_eq!(out.cutaway_ranges[0], 0..out.positions.len());
                assert!(!out.indices.is_empty());
                assert!(
                    out.indices
                        .iter()
                        .all(|&i| (i as usize) < out.positions.len())
                );
                assert!(out.normals.iter().flatten().all(|a| a.is_finite()));
                for &[a, height, b] in &out.positions {
                    let (along, depth) = if west { (b, -a) } else { (a, b) };
                    assert!(
                        along.abs() < fitting.span() as f32 * 16.,
                        "{map} at {x},{z}"
                    );
                    assert!((0.0..=36.).contains(&height), "{map} vertical limit");
                    assert!((-8.0..8.).contains(&depth), "{map} wall clearance");
                    if matches!(
                        (map, x, z),
                        ("MnIronHaulage", 25, 10) | ("MnIronVentilation", 19, 18)
                    ) {
                        assert!(height > 8., "{map} keep the rails unobstructed");
                    }
                }
                assert_eq!(mesh.footing_heights, [6.; 64]);
            }
        }
        assert!(sites("UnionCave1F").is_empty());
    }
}
