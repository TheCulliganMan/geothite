//! Scour and talus below the split falls. The path skirts both banks.
//! The low south wall sheds larger slabs than the two walking edges.

use bevy::math::{IVec2, Vec3};
use crystal_render_api::VisualTile;

use super::{Edge, granite};
use crate::mesh::new_bark::{ledge_finish, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::minnesota::habitat::Habitat;

pub(super) fn bank(wet: &VisualTile, at: IVec2, land: IVec2) -> bool {
    // Only the outer three edges of the receiving pool. Exclude the
    // divider, waterfall lip and submerged southeast tip of the spur.
    let s = &wet.source;
    matches!(s.tileset_id.as_ref(), "mn_north_shore" | "johto")
        && matches!(s.metatile_id, 0x35 | 0x98 | 0x99)
        && [s.subtile_column, s.subtile_row] == at.to_array().map(|x| x.rem_euclid(4) as u8)
        && matches!(
            (at.x, at.y, land.x, land.y),
            (16, 20..=35, 15, _) | (35, 20..=35, 36, _) | (16..=35, 35, _, 36)
        )
}

pub(super) fn append(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    wet: IVec2,
    grid: &GridGeometry,
    origin: IVec2,
    snow: bool,
) {
    let wall = edge.out.z < 0.;
    let x = wet.x as f32 + 0.5;
    let z = wet.y as f32 + 0.5;
    // Two fans, one steep and one broad, curve around the south corners.
    // Ease the west bank back at the mouth of the deep kettle itself.
    let fan = |dx: f32, dz: f32| (1. - dx * dx - dz * dz).clamp(0., 1.);
    let west = fan((x - 16.) * 0.17, (z - 36.) * 0.26);
    let east = fan((36. - x) * 0.31, (z - 36.) * 0.157);
    let toe = west.max(east);
    let outcrop = meadow_noise(0.27 * x - 0.18 * z, 0.36 * z + 33.) + 0.5;
    let flake = meadow_noise(x * 1.46 + 31., z * 1.12) + 0.5;
    let grain = meadow_noise(x - 0.61 * z, 0.85 * z + 0.31 * x) + 0.5;
    let arch = if wall { 0.31 } else { 0.02 };
    let mass = (toe * 0.9 + arch + 0.79 * outcrop + 0.34 * flake - 0.41).clamp(0., 1.);
    if mass < 0.11 {
        return;
    }

    let first = mesh.positions.len();
    let basalt = granite(Habitat::Superior, 0.07 + 0.54 * grain);
    let lichen = Vec3::new(0.34, 0.34, 0.17);
    let crown = if snow {
        Vec3::new(0.75, 0.855, 0.94)
    } else {
        basalt.lerp(lichen, 0.24 * flake) * 1.23
    };
    let reach = 0.19 + 0.49 * mass + 0.29 * toe;
    let height = if wall {
        0.16 + mass * (0.39 + 0.65 * flake)
    } else {
        0.073 + mass * (0.15 + 0.24 * grain)
    };
    // Turn the joint faces across one another. Sink the tall stones
    // into the wall. The low ones end just shy of the first swim center.
    let setback = if wall { 0.23 } else { 0.015 };
    edge.stone(
        mesh,
        [(flake - 0.5) * 0.76, 0.39 * reach - setback],
        [0.31 + 0.69 * mass, 0.61 * reach + setback],
        height,
        grain,
        [basalt, crown],
    );
    if mass > 0.43 {
        edge.stone(
            mesh,
            [(0.5 - flake) * 0.93, 0.73 * reach],
            [0.16 + 0.41 * grain, 0.24 * reach],
            height * (0.26 + 0.18 * grain),
            1. - flake,
            [basalt * 0.63, crown * 0.84],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
}
