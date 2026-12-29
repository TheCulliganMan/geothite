//! Fixed equipment between the mine lamps. The public galleries still have
//! timber shoring. Deeper in, the cable drums, ducts and mains let the player
//! recognize which level a shaft has brought them to.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{IVec2, Quat, Vec3};
use crystal_render_api::VisualWorldFrame;

use crate::mesh::cave_formations::{Kit, Mount};
use crate::mesh::{GridGeometry, TerrainMeshData};

#[derive(Clone, Copy)]
enum Fitting {
    Timber,
    Crosscut,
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

// Midpoints of exposed rock faces in movement squares. Both intakes
// face west. The timber on the side of the signal shaft faces east.
fn sites(map: &str) -> &'static [(i32, i32, Fitting)] {
    use Fitting::{Crosscut, Drain, Duct, Feed, Intake, Radiator, Rib, Timber, Vessel, Winch};

    match map {
        "MnR09Cave1F" => &[(10, 2, Timber), (17, 4, Timber), (25, 6, Rib), (5, 12, Rib)],
        "MnR10CaveB1F" => &[
            (10, 2, Timber),
            (18, 2, Winch),
            (32, 2, Winch),
            (22, 9, Crosscut),
            (29, 10, Rib),
            (15, 20, Rib),
        ],
        "MnR13CaveB1F" => &[(22, 9, Intake)],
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

impl Fitting {
    fn model(self) -> &'static str {
        match self {
            Self::Timber | Self::Crosscut => "Headframe",
            Self::Rib => "IronRib",
            Self::Winch => "Winch",
            Self::Duct => "Duct",
            Self::Drain => "Drain",
            Self::Feed => "Feed",
            Self::Intake => "Intake",
            Self::Vessel => "Vessel",
            Self::Radiator => "Radiator",
        }
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, frame: &VisualWorldFrame, g: &GridGeometry) {
    if mesh.authored_cells.len() != g.width * g.height {
        return;
    }
    for &(x, z, fitting) in sites(&frame.map_id) {
        let face = IVec2::new(x, z) * 2 - frame.grid_origin;
        let (along, outward, yaw) = match fitting {
            Fitting::Intake => (IVec2::Y, IVec2::NEG_X, -FRAC_PI_2),
            Fitting::Crosscut => (IVec2::Y, IVec2::X, FRAC_PI_2),
            _ => (IVec2::X, IVec2::Y, 0.),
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
            let front = if outward.x < 0 { edge + outward } else { edge };
            rock(front - outward) == Some(true) && rock(front) == Some(false)
        }) {
            continue;
        }
        let (left, _, north, _) = g.bounds(face.x as usize, face.y as usize);
        let (run, depth) = if along == IVec2::Y {
            (g.tile_height, g.tile_width)
        } else {
            (g.tile_width, g.tile_height)
        };
        let mount = Mount {
            root: Vec3::new(left, 0., north),
            scale: Vec3::new(run * 0.978, g.tile_height, depth * 0.96),
            turn: Quat::from_rotation_y(yaw),
            light: Vec3::new(0.73, 0.61, 0.56),
        };
        mount.place(&mut mesh.solid, Kit::Ironworks, fitting.model());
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
