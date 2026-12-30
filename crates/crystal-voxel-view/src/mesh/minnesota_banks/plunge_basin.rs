//! Scour and talus along the split falls. The path skirts both banks.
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
    // The contact at z=20 continues up the outside of each chute. Their
    // staggered joints follow the tangent of the water, including the lip.
    let chute = wet.y < 20;
    let fan = |dx: f32, dz: f32| (1. - dx * dx - dz * dz).clamp(0., 1.);
    let west = fan((x - 16.) * 0.17, (z - 36.) * 0.26);
    let east = fan((36. - x) * 0.31, (z - 36.) * 0.157);
    let toe = west.max(east);
    // Leave open water at the west boil and a low patch for the trail
    // opposite it. Let the two fans run into the corners from both sides.
    let shoulder = if wall {
        0.22 + 0.57 * fan((x - 24.) * 0.27, 0.)
    } else if wet.x == 16 {
        fan((z - 20.) * 0.29, 0.)
            .max(0.79 * fan((z - 13.5) * 0.46, 0.))
            .max(0.7 * fan((z - 29.) * 0.42, 0.))
    } else {
        fan((z - 21.5) * 0.24, 0.)
            .max(0.98 * fan((z - 15.) * 0.42, 0.))
            .max(0.59 * fan((z - 27.5) * 0.61, 0.))
    };
    let outcrop = meadow_noise(0.27 * x - 0.18 * z, 0.36 * z + 33.) + 0.5;
    let flake = meadow_noise(x * 1.46 + 31., z * 1.12) + 0.5;
    let grain = meadow_noise(x - 0.61 * z, 0.85 * z + 0.31 * x) + 0.5;
    let mass = (toe * 0.92 + shoulder * 0.9 + 0.71 * outcrop + 0.54 * flake - 0.52).clamp(0., 1.);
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
    // Both the trail and swim centers are one cell from the joint. Only
    // the dry side of the unwalkable south wall can take a deeper footing.
    let reach = 0.16 + 0.62 * mass + 0.19 * toe;
    let (setback, height) = if wall {
        (0.5, 0.21 + mass * (0.51 + 0.92 * flake))
    } else if chute {
        (0.39, 0.15 + mass * (0.56 + 0.46 * grain))
    } else {
        (0.19 + 0.14 * mass, 0.12 + mass * (0.26 + 0.39 * grain))
    };
    edge.stone(
        mesh,
        [(flake - 0.5) * 0.76, 0.39 * reach - setback],
        [0.27 + 0.88 * mass, 0.61 * reach + setback],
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
