//! Wall reliefs at specific forks, springs and landings. A site spans one
//! complete metatile of solid rock. The room chooses the motif, while the
//! current drawing decides whether there's still a wall to mount it on.
use bevy::math::{Quat, Vec3};
use crystal_render_api::VisualWorldFrame;

use super::{GridGeometry, TerrainMeshData};
use super::cave_formations::{Kit, Mount};

#[derive(Clone, Copy, Debug)]
enum Relief {
    Organ,
    Lens,
    Seep,
    Fault,
    Flint,
    Cedar,
    Granite,
    Geode,
    Fan,
}

// Walking coordinates at the midpoint of the south edge. Keep these away
// from item caches, destructible walls and the live pressure mechanisms.
fn sites(map: &str) -> &'static [(i32, i32, Relief)] {
    use Relief::{Cedar, Fan, Fault, Flint, Geode, Granite, Lens, Organ, Seep};
    match map {
        "MnR01Cave1F" => &[
            (17, 6, Organ),
            (19, 6, Lens),
            (23, 6, Organ),
            (25, 20, Organ),
        ],
        "MnDriftlessLampGallery" => &[(15, 2, Organ), (17, 2, Lens), (19, 2, Organ)],
        "MnR03Cave1F" => &[
            (9, 12, Seep),
            (25, 4, Cedar),
            (27, 4, Seep),
            (33, 14, Cedar),
        ],
        "MnR05RockCut" => &[
            (3, 24, Fault),
            (7, 18, Fault),
            (13, 4, Fault),
            (17, 4, Fault),
        ],
        "MnR12Cave1F" => &[
            (7, 2, Flint),
            (11, 2, Flint),
            (15, 6, Flint),
            (19, 6, Flint),
            (27, 4, Flint),
        ],
        "MnR13Cave1F" => &[
            (7, 14, Cedar),
            (13, 6, Seep),
            (17, 4, Cedar),
            (21, 4, Cedar),
            (23, 4, Seep),
        ],
        "MnR13CaveB1F" => &[
            (9, 2, Cedar), (13, 2, Seep), (19, 2, Cedar), (25, 6, Seep),
            (29, 6, Cedar), (9, 20, Seep),
        ],
        "MnR17CaveB1F" => &[
            (11, 2, Granite), (19, 2, Granite), (27, 4, Geode),
            (31, 4, Granite), (25, 20, Granite), (31, 20, Geode),
        ],
        "MnR17Cave1F" => &[
            (15, 6, Granite),
            (19, 4, Granite),
            (21, 4, Granite),
            (25, 4, Granite),
            (27, 4, Granite),
            (17, 16, Seep),
        ],
        "MnR20Cave1F" => &[
            (15, 4, Geode),
            (19, 2, Granite),
            (23, 2, Geode),
            (33, 4, Geode),
            (39, 6, Granite),
            (43, 8, Geode),
        ],
        "MnInnerBasin" => &[
            (15, 2, Organ),
            (17, 2, Seep),
            (23, 2, Seep),
            (27, 2, Organ),
            (29, 6, Seep),
            (15, 12, Fan),
            (27, 12, Fan),
        ],
        _ => &[],
    }
}

pub(super) fn occupied(map: &str, at: (i32, i32)) -> bool {
    sites(map).iter().any(|&(x, y, _)| (x, y) == at)
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    g: &GridGeometry,
    light: Vec3,
) {
    for &(x, y, relief) in sites(&frame.map_id) {
        let col = 2 * x - frame.grid_origin.x;
        let row = 2 * y - frame.grid_origin.y;
        if col < 2 || row < 4 || col + 2 > g.width as i32 || row >= g.height as i32 {
            continue;
        }
        let i = row as usize * g.width + col as usize - 2;
        let wall = Some("cave:exterior-rock");
        if !mesh.authored_cells[i - g.width..i - g.width + 4]
            .iter()
            .all(|&v| v == wall)
            || mesh.authored_cells[i..i + 4].contains(&wall)
        {
            continue;
        }
        let (west, _, north, _) = g.bounds(col as usize, row as usize);
        let anchor = Vec3::new(west, 0., north);
        let scale = Vec3::new(g.tile_width, g.tile_height, g.tile_height);
        let phase = (x * 13 + y * 5).rem_euclid(23);
        let (kit, name) = match relief {
            Relief::Lens => (Kit::Karst, "LensCast"),
            Relief::Geode => (Kit::Karst, "Geode"),
            Relief::Organ if phase < 10 => (Kit::Karst, "Curtain"),
            Relief::Organ => (Kit::Karst, "PipeOrgan"),
            Relief::Cedar => (Kit::Seeps, "Taproots"),
            Relief::Seep => (Kit::Seeps, "Spring"),
            Relief::Flint => (Kit::Outcrop, "Chert"),
            Relief::Granite => (Kit::Outcrop, "Pegmatite"),
            Relief::Fault => (Kit::Outcrop, "OreFault"),
            Relief::Fan => (Kit::Outcrop, "SevenRays"),
        };
        Mount {
            root: anchor + Vec3::Y * (0.06 * scale.y),
            scale: scale * Vec3::new(0.90, 0.98, 0.87),
            turn: Quat::IDENTITY,
            light,
        }.place(&mut mesh.solid, kit, name);
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::{IVec2, Vec3};
    use crystal_render_api::VisualWorldFrame;

    use super::{append, sites};
    use crate::mesh::{GridGeometry, TerrainMeshData};

    #[test]
    fn reliefs_require_their_wall_and_do_not_reach_the_first_step_center() {
        let g = GridGeometry {
            width: 4,
            height: 5,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -16.,
            origin_z: -32.,
        };
        for map in [
            "MnR01Cave1F",
            "MnDriftlessLampGallery",
            "MnR03Cave1F",
            "MnR05RockCut",
            "MnR12Cave1F",
            "MnR13Cave1F",
            "MnR17Cave1F",
            "MnR20Cave1F",
            "MnInnerBasin",
        ] {
            assert!(!sites(map).is_empty());
            for &(x, y, relief) in sites(map) {
                let frame = VisualWorldFrame {
                    map_id: map.into(),
                    grid_origin: IVec2::new(2 * x - 2, 2 * y - 4),
                    ..Default::default()
                };
                let mut mesh = TerrainMeshData {
                    authored_cells: vec![None; 20],
                    ..Default::default()
                };
                mesh.authored_cells[..16].fill(Some("cave:exterior-rock"));
                let draw = |mesh: &mut TerrainMeshData| {
                    append(
                        mesh,
                        &frame,
                        &g,
                        Vec3::ONE,
                    );
                };
                mesh.authored_cells[13] = None;
                draw(&mut mesh);
                assert!(mesh.solid.positions.is_empty());
                mesh.authored_cells[13] = Some("cave:exterior-rock");
                draw(&mut mesh);
                let surface = mesh.solid;
                assert!(!surface.positions.is_empty(), "{map} {relief:?}");
                assert_eq!(surface.cutaway_ranges.len(), 1);
                assert_eq!(surface.cutaway_ranges[0], 0..surface.positions.len());
                for &[x, y, z] in &surface.positions {
                    assert!(
                        x.abs() <= 16. && (0.0..43.).contains(&y) && z.abs() < 8.,
                        "{map} {relief:?} crosses the wall at {x}, {y}, {z}"
                    );
                }
                assert!(
                    surface
                        .normals
                        .iter()
                        .all(|&n| Vec3::from_array(n).is_normalized())
                );
                assert!(surface.colors.iter().flatten().all(|c| c.is_finite()));
            }
        }
        assert!(sites("UnionCave1F").is_empty());
    }
}
