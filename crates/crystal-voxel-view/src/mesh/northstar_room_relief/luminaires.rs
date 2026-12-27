//! Source-authenticated room lamps are published into the existing retained
//! terrain light transport. No separate render pass, light entities, shadow
//! maps or gameplay ownership. Per-fragment incidence/distance gives actual
//! lamp pools on the detailed timber, panelling and ceramic floor.
use super::*;
use crate::city_lights::Emitter;
use bevy::prelude::Vec4;

fn plan(frame: &VisualWorldFrame) -> Option<&'static Plan> {
    let p = plans().iter().find(|p| p.map == frame.map_id.as_ref())?;
    frame
        .source_map_size_core_tiles
        .is_some_and(|s| s.x as usize == p.width && s.y as usize == p.height)
        .then_some(p)
}
pub(crate) fn mode(frame: &VisualWorldFrame) -> Option<f32> {
    match plan(frame)?.style.as_str() {
        "manor" => Some(1.),
        "link-lobby" | "link-trade" | "link-time" | "link-battle" => Some(2.),
        _ => None,
    }
}

/// Require every visible cell in the fixture's complete published source
/// footprint to be claimed by the existing authored room relief. This
/// inherits its exact bank, block and subtile guards and warp exclusions.
fn cable_partition(mesh: &TerrainMeshData, frame: &VisualWorldFrame, source_x: usize) -> bool {
    let width = frame.grid_size.x as usize;
    let height = frame.grid_size.y as usize;
    if mesh.authored_cells.len() != width * height {
        return false;
    }
    // The two source columns are part of the existing exact whole-network
    // fingerprint, not an inferred screen-space location.
    (source_x..source_x + 2).all(|x| {
        (0..6usize).all(|z| {
            let col = x as i32 - frame.grid_origin.x;
            let row = z as i32 - frame.grid_origin.y;
            col >= 0
                && row >= 0
                && (col as usize) < width
                && (row as usize) < height
                && matches!(
                    mesh.authored_cells[row as usize * width + col as usize],
                    Some("pokecenter/cable_club_partition" | "pokecenter/time_capsule")
                )
        })
    })
}

fn owned(mesh: &TerrainMeshData, frame: &VisualWorldFrame, [x, z, w, h]: [usize; 4]) -> bool {
    let width = frame.grid_size.x as usize;
    let height = frame.grid_size.y as usize;
    if mesh.authored_cells.len() != width * height {
        return false;
    }
    (z * 2..(z + h) * 2).all(|sz| {
        (x * 2..(x + w) * 2).all(|sx| {
            let col = sx as i32 - frame.grid_origin.x;
            let row = sz as i32 - frame.grid_origin.y;
            col >= 0
                && row >= 0
                && (col as usize) < width
                && (row as usize) < height
                && mesh.authored_cells[row as usize * width + col as usize]
                    == Some("northstar/room-relief")
        })
    })
}

/// Coordinates are native core tiles, height in 8px tile units. The parent
/// sync applies the very same retained root translation used by the meshes.
fn emitter(
    frame: &VisualWorldFrame,
    [x, y, z]: [f32; 3],
    reach: f32,
    color: [f32; 3],
    kind: f32,
) -> Emitter {
    let tile = frame.tile_size;
    let origin = -frame.grid_size.as_vec2() * tile * 0.5;
    let offset = frame.grid_origin.as_vec2();
    let position = Vec4::new(
        origin.x + (x * 2. - offset.x) * tile.x,
        y * tile.y,
        origin.y + (z * 2. - offset.y) * tile.y,
        reach * tile.y,
    );
    Emitter {
        position,
        direction: Vec3::from_array(color).extend(kind),
    }
}

pub(crate) fn collect(mesh: &TerrainMeshData, frame: &VisualWorldFrame) -> Vec<Emitter> {
    let Some(p) = plan(frame) else {
        return vec![];
    };
    let Some(mode) = mode(frame) else {
        return vec![];
    };
    let mut out = Vec::new();
    if mode == 1. {
        for z in (0..p.height).step_by(2) {
            for x in (0..p.width).step_by(2) {
                let role = p.role(x, z);
                if !matches!(role, b'm' | b'v')
                    || !(z..z + 2).all(|zz| (x..x + 2).all(|xx| p.role(xx, zz) == role))
                    || !owned(mesh, frame, [x, z, 2, 2])
                {
                    continue;
                }
                // The candle model's central flame rises to 20px for rear
                // appliques and 13px for floor candelabra. Glass sits on
                // the south face of its own 2-by-2 oak wall footprint.
                let (y, d, reach, color, kind) = if role == b'm' {
                    (
                        if z == 0 { 2.55 } else { 1.63 },
                        if z == 0 { 1.66 } else { 1.0 },
                        8.2,
                        [1.0, 0.58, 0.25],
                        1.,
                    )
                } else {
                    (1.9, 2.04, 10.0, [0.40, 0.68, 1.0], 2.)
                };
                out.push(emitter(
                    frame,
                    [x as f32 + 1., y, z as f32 + d],
                    reach,
                    color,
                    kind,
                ));
            }
        }
    } else {
        let (x, w) = if p.style == "link-lobby" {
            (16, 10)
        } else {
            (10, 12)
        };
        if owned(mesh, frame, [x, 0, w, 2]) {
            // Segmented illuminated screen strips, aligned to the actual
            // modeled service wall. Soft white/cyan task lighting washes the
            // surrounding floor; it does not paint the actor or console HUD.
            for i in 0..4 {
                out.push(emitter(
                    frame,
                    [x as f32 + (i as f32 + 0.5) * w as f32 / 4., 2.02, 2.04],
                    8.5,
                    [0.66, 0.88, 1.0],
                    3.,
                ));
            }
        }
        if p.style == "link-lobby" {
            // Each historical network partition was already fingerprinted
            // by the Cable Club renderer. Add a modest warm-white task wash
            // at each confirmed booth, complementing the cool network desk.
            for (x, light_x) in [(6, 2.3), (14, 6.3), (22, 10.3)] {
                if cable_partition(mesh, frame, x) {
                    out.push(emitter(
                        frame,
                        [light_x, 2.35, 1.35],
                        8.0,
                        [0.95, 0.83, 0.64],
                        3.,
                    ));
                }
            }
        }
        // Original downstairs/Link layouts with different room dimensions
        // never receive these lights.
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_room_ownership_is_required_and_classic_dimension_is_not_relit() {
        use bevy::prelude::{UVec2, Vec2};
        let mut frame = VisualWorldFrame {
            map_id: "MnDuluthManorHall".into(),
            source_map_size_core_tiles: Some(UVec2::new(26, 20)),
            grid_size: UVec2::new(52, 40),
            tile_size: Vec2::splat(8.),
            ..Default::default()
        };
        let mut mesh = TerrainMeshData::default();
        mesh.authored_cells = vec![None; 52 * 40];
        assert!(collect(&mesh, &frame).is_empty());
        // Native rear candelabrum at core x10,z0 occupies 4x4 render cells.
        for row in 0..4 {
            for col in 20..24 {
                mesh.authored_cells[row * 52 + col] = Some("northstar/room-relief");
            }
        }
        let lights = collect(&mesh, &frame);
        assert_eq!(lights.len(), 1);
        assert_eq!(lights[0].direction.w, 1.);
        mesh.authored_cells[20] = None;
        assert!(collect(&mesh, &frame).is_empty());
        frame.map_id = "Pokecenter2F".into();
        frame.source_map_size_core_tiles = Some(UVec2::new(16, 8));
        assert_eq!(mode(&frame), None);
    }

    #[test]
    fn lamp_position_follows_native_source_not_the_visible_crop() {
        let mut f = VisualWorldFrame {
            grid_size: bevy::prelude::UVec2::new(52, 40),
            tile_size: bevy::prelude::Vec2::splat(8.),
            ..Default::default()
        };
        let a = emitter(&f, [10., 2., 1.6], 8., [1., 0.5, 0.2], 1.);
        f.grid_origin.x += 2;
        let b = emitter(&f, [10., 2., 1.6], 8., [1., 0.5, 0.2], 1.);
        assert_eq!(a.position.x - b.position.x, 16.);
        assert_eq!(a.position.y, b.position.y);
        assert_eq!(a.position.w, 64.);
    }
}
