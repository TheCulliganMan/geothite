//! Footprint-bound joinery for the six Northstar street models. Dimensions
//! are in each source model's local space. The lot owns scaling, reflection,
//! terrace attachment and the reveal group, exactly as for the imported shell.

use bevy::prelude::Vec3;

use crate::mesh::modeled_interiors::architecture_box as block;
use crate::mesh::{SurfaceMeshData, append_solid_quad};

type Paint = [f32; 3];
const CREAM: Paint = [1., 0.792, 0.419];
const TIMBER: Paint = [0.153, 0.042, 0.018];
const TEAL: Paint = [0.017, 0.164, 0.152];
const COPPER: Paint = [0.796, 0.254, 0.047];
const SLATE: Paint = [0.027, 0.059, 0.093];
const BRASS: Paint = [1., 0.556, 0.093];
const GLASS: Paint = [0.079, 0.325, 0.411];

pub(super) fn append(out: &mut SurfaceMeshData, key: &str, center: [f32; 3], scale: [f32; 3]) {
    let first = out.positions.len();
    match key {
        "cottage" => {
            porch(out);
            // Leave the chimney and its flashing clear on the east pitch.
            let start = out.positions.len();
            dormer(out, 0.12, 1.34, 1.85, TEAL);
            turn(out, start, -1.);
        }
        "inn" => {
            // Clear the middle of the ridge for the station telescope.
            for x in [-1.16, 1.16] {
                dormer(out, x, 0.75, 2.77, TEAL);
            }
        }
        "boathouse" => cupola(out),
        "market" | "bakery" | "station" => {
            let (half, y, z) = match key {
                "market" => (1.955, 2.777, -0.238),
                "bakery" => (1.955, 2.593, -0.238),
                _ => (2.703, 2.738, -0.301),
            };
            for side in [-1., 1.] {
                let start = out.positions.len();
                vent(out, -z * side, y, half);
                turn(out, start, side);
            }
            if key == "station" {
                for x in [-2.57, -0.82, 0.82, 2.57] {
                    block(out, [x - 0.046, x + 0.046, 1.45, 1.553, 0.91, 1.712], TEAL);
                    block(
                        out,
                        [x - 0.067, x + 0.067, 1.402, 1.481, 1.14, 1.697],
                        BRASS,
                    );
                    brace(out, x, 0.957, 1.053, 0.686, 0.389);
                }
            } else {
                let x = if key == "market" { -1.087 } else { 1.087 };
                for sign in [-1., 1.] {
                    let jamb = x + sign * 0.439;
                    block(
                        out,
                        [jamb - 0.054, jamb + 0.054, 0.11, 1.42, 1.02, 1.162],
                        TIMBER,
                    );
                    for y in [0.14, 1.294] {
                        block(
                            out,
                            [jamb - 0.08, jamb + 0.08, y, y + 0.106, 1.03, 1.188],
                            CREAM,
                        );
                    }
                }
            }
        }
        _ => return,
    }
    let origin = Vec3::from_array(center);
    let scale = Vec3::from_array(scale);
    for i in first..out.positions.len() {
        out.positions[i] = (origin + Vec3::from_array(out.positions[i]) * scale).to_array();
        out.normals[i] = (Vec3::from_array(out.normals[i]) / scale)
            .normalize()
            .to_array();
        out.uvs[i] = crate::scenery_finish::ATLAS_PAINT_UV;
    }
}

// Rotation by a quarter turn, with no change to winding.
fn turn(out: &mut SurfaceMeshData, start: usize, side: f32) {
    for [x, _, z] in out.positions[start..]
        .iter_mut()
        .chain(&mut out.normals[start..])
    {
        (*x, *z) = (*z * side, -*x * side);
    }
}

fn face(out: &mut SurfaceMeshData, points: [[f32; 3]; 4], [r, g, b]: Paint) {
    let [a, b1, c, _] = points.map(Vec3::from_array);
    let n = (b1 - a).cross(c - a).normalize();
    append_solid_quad(out, points, n.to_array(), [r, g, b, 1.]);
}

// A folded pair of standing seams, with returned fascia under both sides.
fn hood(
    out: &mut SurfaceMeshData,
    center: [f32; 3],
    half: f32,
    rise: f32,
    depth: f32,
    paint: Paint,
) {
    let [x, y, z] = center;
    let z0 = z - depth;
    for side in [-1., 1.] {
        let a = x + side * half;
        let upper = y + rise;
        let mut panel = [[x, upper, z0], [x, upper, z], [a, y, z], [a, y, z0]];
        let mut edge = [
            [x, upper - 0.067, z],
            [a, y - 0.067, z],
            [a, y, z],
            [x, upper, z],
        ];
        let mut soffit = [[a, y - 0.067, z0], [a, y, z0], [a, y, z], [a, y - 0.067, z]];
        if side < 0. {
            panel.reverse();
            edge.reverse();
            soffit.reverse();
        }
        face(out, panel, paint);
        panel.reverse();
        face(out, panel.map(|[x, y, z]| [x, y - 0.067, z]), TIMBER);
        face(out, edge, CREAM);
        face(out, soffit, TIMBER);
    }
    block(
        out,
        [
            x - 0.031,
            x + 0.031,
            y + rise - 0.054,
            y + rise + 0.021,
            z0,
            z + 0.016,
        ],
        COPPER,
    );
}

// A bracket has two cheeks and two sloping faces. Its ends go inside
// the eave beam and the upright, so both end caps can be omitted.
fn brace(out: &mut SurfaceMeshData, x: f32, z: f32, y: f32, run: f32, rise: f32) {
    let section = |y: f32, z: f32| {
        [
            [x - 0.034, y, z],
            [x + 0.034, y, z],
            [x + 0.034, y + 0.07, z],
            [x - 0.034, y + 0.07, z],
        ]
    };
    let a = section(y, z);
    let b = section(y + rise, z + run);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(out, [a[i], a[j], b[j], b[i]], TIMBER);
    }
}

fn porch(out: &mut SurfaceMeshData) {
    // Shelter ends above the original step. The two braces spring from
    // the jambs and never cross the door glass or flower boxes.
    hood(out, [0., 1.443, 1.505], 0.62, 0.194, 0.397, TEAL);
    for x in [-0.478, 0.478] {
        block(
            out,
            [x - 0.046, x + 0.046, 1.016, 1.42, 1.103, 1.268],
            TIMBER,
        );
        block(
            out,
            [x - 0.065, x + 0.065, 1.336, 1.419, 1.134, 1.486],
            CREAM,
        );
        block(out, [x - 0.057, x + 0.057, 1.041, 1.13, 1.21, 1.294], BRASS);
        brace(out, x, 1.215, 1.09, 0.253, 0.254);
    }
    face(
        out,
        [
            [-0.484, 1.413, 1.441],
            [0.484, 1.413, 1.441],
            [0., 1.57, 1.441],
            [-0.484, 1.413, 1.441],
        ],
        TEAL,
    );
}

fn dormer(out: &mut SurfaceMeshData, x: f32, z: f32, y: f32, paint: Paint) {
    block(
        out,
        [x - 0.33, x + 0.33, y - 0.186, y + 0.393, z - 0.678, z],
        paint,
    );
    block(
        out,
        [x - 0.27, x + 0.27, y + 0.018, y + 0.373, z, z + 0.024],
        GLASS,
    );
    for u in [x - 0.274, x, x + 0.274] {
        block(
            out,
            [u - 0.023, u + 0.023, y, y + 0.39, z + 0.015, z + 0.061],
            CREAM,
        );
    }
    block(
        out,
        [x - 0.309, x + 0.309, y - 0.025, y + 0.039, z, z + 0.083],
        CREAM,
    );
    block(
        out,
        [
            x - 0.28,
            x + 0.28,
            y + 0.214,
            y + 0.242,
            z + 0.02,
            z + 0.053,
        ],
        CREAM,
    );
    face(
        out,
        [
            [x - 0.33, y + 0.393, z],
            [x + 0.33, y + 0.393, z],
            [x, y + 0.646, z],
            [x - 0.33, y + 0.393, z],
        ],
        paint,
    );
    let back = z - 0.678;
    face(
        out,
        [
            [x + 0.33, y + 0.393, back],
            [x - 0.33, y + 0.393, back],
            [x, y + 0.646, back],
            [x + 0.33, y + 0.393, back],
        ],
        paint,
    );
    hood(out, [x, y + 0.404, z + 0.096], 0.415, 0.299, 0.83, SLATE);
}

fn vent(out: &mut SurfaceMeshData, x: f32, y: f32, z: f32) {
    block(
        out,
        [
            x - 0.334,
            x + 0.334,
            y - 0.235,
            y + 0.224,
            z - 0.069,
            z + 0.076,
        ],
        CREAM,
    );
    block(
        out,
        [
            x - 0.286,
            x + 0.286,
            y - 0.197,
            y + 0.18,
            z + 0.073,
            z + 0.116,
        ],
        SLATE,
    );
    for h in [-0.157, -0.049, 0.059] {
        block(
            out,
            [
                x - 0.255,
                x + 0.255,
                y + h,
                y + h + 0.043,
                z + 0.101,
                z + 0.161,
            ],
            COPPER,
        );
    }
    hood(out, [x, y + 0.23, z + 0.189], 0.396, 0.14, 0.253, TEAL);
}

fn cupola(out: &mut SurfaceMeshData) {
    // Louvered lantern above the wet slip. Its pyramidal cap and brass
    // finial distinguish the boathouse from the crimson cottages.
    block(out, [-0.37, 0.37, 2.394, 2.89, -0.361, 0.361], TEAL);
    block(out, [-0.405, 0.405, 2.867, 2.941, -0.39, 0.39], CREAM);
    block(out, [-0.292, 0.292, 2.941, 3.266, -0.292, 0.292], SLATE);
    for x in [-0.296, 0.296] {
        for z in [-0.296, 0.296] {
            block(
                out,
                [x - 0.04, x + 0.04, 2.932, 3.302, z - 0.04, z + 0.04],
                CREAM,
            );
        }
    }
    for y in [2.984, 3.079, 3.174] {
        block(out, [-0.312, 0.312, y, y + 0.044, -0.312, 0.312], TEAL);
    }
    block(out, [-0.42, 0.42, 3.246, 3.32, -0.42, 0.42], BRASS);
    let rim = [
        [-0.451, 3.32, 0.451],
        [0.451, 3.32, 0.451],
        [0.451, 3.32, -0.451],
        [-0.451, 3.32, -0.451],
    ];
    for i in 0..4 {
        face(
            out,
            [rim[i], rim[(i + 1) % 4], [0., 3.64, 0.], rim[i]],
            TEAL,
        );
    }
    block(out, [-0.044, 0.044, 3.58, 3.793, -0.044, 0.044], BRASS);
}

#[cfg(test)]
mod tests {
    use super::{SurfaceMeshData, Vec3, append};

    #[test]
    fn trim_and_entrance_fittings_stay_inside_the_original_lots() {
        for (key, width, depth) in [
            ("cottage", 3.6, 3.1),
            ("inn", 4.5, 3.4),
            ("boathouse", 3.6, 3.1),
            ("market", 4.5, 3.4),
            ("bakery", 4.5, 3.4),
            ("station", 6., 3.6),
        ] {
            let mut out = SurfaceMeshData::default();
            let center = [87., 0., -85.];
            let scale = [13., 16., 9.];
            append(&mut out, key, center, scale);
            assert!(!out.positions.is_empty() && out.positions.len() < 4 * 160);
            assert!(
                out.uvs
                    .iter()
                    .all(|&uv| uv == crate::scenery_finish::ATLAS_PAINT_UV),
                "{key}"
            );
            assert_eq!(out.indices.len(), out.positions.len() / 4 * 6);
            for [x, y, z] in &out.positions {
                assert!((x - center[0]).abs() < scale[0] * width * 0.5, "{key}");
                assert!((z - center[2]).abs() < scale[2] * depth * 0.5, "{key}");
                assert!(*y > 0.);
            }
            for (p, n) in out
                .positions
                .as_chunks::<4>()
                .0
                .iter()
                .zip(out.normals.as_chunks::<4>().0.iter())
            {
                let [a, b, c] = [p[0], p[1], p[2]].map(Vec3::from_array);
                let normal = (b - a).cross(c - a).normalize();
                assert!(normal.dot(Vec3::from_array(n[0])) > 0.999, "{key}");
            }
        }
    }
}
