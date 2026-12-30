//! Glacially rounded bedrock at the foot of the Preserve's pine islands.
//! The dry bank and adjacent open water have already been fitted by the
//! strand pass. Only the exposed rock between those surfaces is drawn here.

use bevy::prelude::{IVec2, Vec3};

use super::Edge;
use crate::mesh::new_bark::{ledge_finish, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData};
use crate::minnesota::habitat::Habitat;

/// Return false where the ordinary shore plants and gravel should continue.
pub(super) fn shelf(
    mesh: &mut SurfaceMeshData,
    edge: &Edge,
    [x, z]: [f32; 2],
    area: Habitat,
    snow: bool,
    grid: &GridGeometry,
    origin: IVec2,
) -> bool {
    // Use the full six-section chart. The central island spans the habitat
    // boundary, and Eagle Point stands out from the gentler Quiet Water bay.
    let exposure = match area {
        Habitat::Fen | Habitat::Thicket => 0.39,
        Habitat::Granite => 0.84,
        Habitat::Pine => 0.57,
        Habitat::Lakes if (120.0..168.0).contains(&x) && z < 128. => 0.75,
        Habitat::Lakes if (180.0..220.0).contains(&x) && z < 180. => 0.67,
        Habitat::Lakes => 0.47,
        _ => return false,
    };
    // A long diagonal grain carries across the channel. Smaller fractures
    // split the beds into overlapping plates and occasional gravel breaks.
    let grain = 0.8 * x - 0.6 * z;
    let across = 0.6 * x + 0.8 * z;
    let bed = exposure + meadow_noise(grain * 0.11, across * 0.29);
    let split = 0.5 + meadow_noise(x * 1.31, z * 1.17);
    let chip = 0.5 + meadow_noise(z + 63., x - 21.);
    let offset = 0.68 * (chip - 0.5);
    // The southern approach and west narrows shelter larger stands. Root
    // the blades in the joints, opposite the high shoulder of each stone.
    let shelter = meadow_noise(0.19 * x, 0.23 * z) + 0.61 - exposure;
    if shelter + split * 0.48 > 0.51 {
        let unit = grid.tile_width.min(grid.tile_height);
        let radius = unit * (0.26 + 0.19 * chip);
        let height = unit * (0.61 + 0.53 * split);
        crate::understory::append_native_sedge(
            mesh,
            edge.point(-offset, 0.08 + 0.19 * split, -0.035),
            Vec3::new(radius, height, radius),
            chip * std::f32::consts::TAU,
            snow,
        );
    }
    if bed < 0.18 {
        return false;
    }
    let mass = (bed * 0.79 + split * 0.64 - 0.37).clamp(0., 1.);
    let stone = Vec3::new(0.16, 0.19, 0.225)
        .lerp(Vec3::new(0.42, 0.334, 0.283), chip);
    let moss = (meadow_noise(across * 0.49, grain * 0.37) * 2.1).clamp(0., 0.82);
    let crown = if snow {
        Vec3::new(0.84, 0.905, 0.97)
    } else {
        (stone * 1.27).lerp(Vec3::new(0.19, 0.268, 0.073), moss)
    };
    // Stagger the landward shoulders and the submerged feet independently.
    // Only a confirmed run of bank allows a wider outcrop to cross a joint.
    let first = mesh.positions.len();
    let crest = edge.lip + edge.rise * 0.5;
    edge.stone(
        mesh,
        [offset, 0.24 * chip - 0.065],
        [0.36 + 0.82 * mass, 0.31 + 0.43 * mass],
        crest + 0.047 + 0.48 * mass * mass + 0.13 * split,
        split,
        [stone, crown],
    );
    if chip < 0.62 || mass > 0.68 {
        let quartz = if snow {
            crown
        } else {
            stone.lerp(Vec3::new(0.62, 0.59, 0.53), split * 0.75)
        };
        edge.stone(
            mesh,
            [-offset, 0.29 + 0.28 * split],
            [0.17 + 0.37 * chip, 0.17 + 0.19 * mass],
            crest * (0.42 + 0.48 * chip) + 0.16 * split,
            1. - chip,
            [stone * 0.81, quartz],
        );
    }
    for (p, uv) in mesh.positions[first..].iter().zip(&mut mesh.uvs[first..]) {
        *uv = ledge_finish::cliff_material_uv(*p, grid, origin.to_array());
    }
    true
}
