//! Glacially rounded bedrock at the foot of the Preserve's pine islands.
//! The dry bank and adjacent open water have already been fitted by the
//! strand pass. Only the exposed rock between those surfaces is drawn here.

use bevy::prelude::{IVec2, Vec3};

use super::Edge;
use crate::mesh::new_bark::{ledge_finish, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData, append_quad_colors};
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
        Habitat::Granite => 0.84,
        Habitat::Pine => 0.57,
        Habitat::Lakes if (120.0..168.0).contains(&x) && z < 128. => 0.75,
        Habitat::Lakes if (180.0..220.0).contains(&x) && z < 180. => 0.67,
        _ => return false,
    };
    // A long diagonal grain carries across the channel. Smaller fractures
    // split the beds into overlapping plates and occasional gravel breaks.
    let grain = 0.8 * x - 0.6 * z;
    let across = 0.6 * x + 0.8 * z;
    let bed = exposure + meadow_noise(grain * 0.08, across * 0.23);
    if bed < 0.37 {
        return false;
    }
    let split = 0.5 + meadow_noise(x * 1.31, z * 1.17);
    let mass = (bed * 0.88 + split * 0.32 - 0.24).clamp(0., 1.);
    let stone = Vec3::new(0.33, 0.36, 0.38)
        .lerp(Vec3::new(0.51, 0.405, 0.351), split * 0.67);
    let wet = stone * 0.26 + Vec3::new(0.009, 0.023, 0.041);
    let moss = (meadow_noise(across * 0.49, grain * 0.37) * 2.1).clamp(0., 0.82);
    let crown = if snow {
        Vec3::new(0.84, 0.905, 0.97)
    } else {
        (stone * 1.12).lerp(Vec3::new(0.19, 0.268, 0.073), moss)
    };
    let vein = if snow {
        crown
    } else {
        stone.lerp(Vec3::new(0.78, 0.726, 0.613), mass * 0.79)
    };

    // Overlap adjacent slabs only along a confirmed run of bank. Both
    // ends dive under the surface, leaving a dark joint between plates.
    let left = edge.span[0].max(-0.66 - 0.48 * split);
    let right = edge.span[1].min(1.09 - 0.36 * split);
    let crest = edge.lip + edge.rise * 0.5;
    let height = crest + 0.063 + 0.21 * mass;
    let length = 0.29 + 0.51 * mass;
    let profile = |t: f32, lift: f32| {
        let along = left + (right - left) * t;
        let reach = length * (0.79 + 0.21 * lift + (t - 0.5) * (split - 0.5) * 0.42);
        let seam = 0.27 + split * 0.15 + t * 0.12;
        let h = |y: f32| y * lift - 0.075 * (1. - lift);
        [
            edge.point(along, -0.09, h(crest * 0.71)),
            edge.point(along, reach * 0.11, h(height)),
            edge.point(along, reach * seam, h(height * 0.91)),
            edge.point(along, reach * (seam + 0.08), h(height * 0.87)),
            edge.point(along, reach * 0.77, h(height * 0.51)),
            edge.point(along, reach * 0.94, h(height * 0.11)),
            edge.point(along, reach, -0.085),
        ]
    };
    let bands = [
        [stone * 0.53, crown],
        [crown, crown * 0.93],
        [vein, vein * 0.92],
        [crown * 0.91, stone],
        [stone * 0.83, wet],
        [wet, wet * 0.56],
    ];
    let mut a = profile(0., 0.);
    for (t, lift) in [(0.14 + split * 0.19, 0.91), (0.76, 1.), (1., 0.)] {
        let b = profile(t, lift);
        for (i, [inner, outer]) in bands.into_iter().enumerate() {
            let face = [a[i], a[i + 1], b[i + 1], b[i]];
            let normal = (face[2] - face[0]).cross(face[3] - face[1]).normalize_or_zero();
            let points = face.map(|p| p.to_array());
            append_quad_colors(
                mesh,
                points,
                normal.to_array(),
                points.map(|p| ledge_finish::cliff_material_uv(p, grid, origin.to_array())),
                [inner, outer, outer, inner].map(|v| v.extend(1.).to_array()),
            );
        }
        a = b;
    }
    true
}
