//! Ground-rooted Minnesota fruit trees. A low skirt, an open fork and a taller
//! central spray leave the crop visible both along the road and from above.

use std::f32::consts::TAU;

use bevy::math::Vec3;
use crystal_core::northstar::berries::{Berry, BerryTree};

use super::{SurfaceMeshData, append_quad_colors};
use crate::scenery_finish::ATLAS_PAINT_UV;

type Paint = [f32; 4];

fn paint(rgb: [u8; 3]) -> Paint {
    let [r, g, b] = rgb.map(|c| (f32::from(c) / 255.).powf(2.2));
    [r, g, b, 1.]
}

fn radial(turn: f32) -> Vec3 {
    let (x, z) = (turn * TAU).sin_cos();
    Vec3::new(x, 0., z)
}

fn face(mesh: &mut SurfaceMeshData, points: [Vec3; 4], colors: [Paint; 4]) {
    let normal = (points[2] - points[0])
        .cross(points[3] - points[1])
        .normalize();
    append_quad_colors(
        mesh,
        points.map(|p| p.to_array()),
        normal.to_array(),
        [ATLAS_PAINT_UV; 4],
        colors,
    );
}

// Each ring is a horizontal cross section, from root to tip. Varying the
// center lets the boughs fork away from the trunk without shearing the fruit.
fn rings(mesh: &mut SurfaceMeshData, sides: usize, profile: &[(Vec3, f32, Paint)]) {
    for i in 0..sides {
        let a = radial(i as f32 / sides as f32);
        let b = radial((i + 1) as f32 / sides as f32);
        for band in profile.windows(2) {
            let (base, r, bottom) = band[0];
            let (top, s, upper) = band[1];
            face(
                mesh,
                [base + a * r, base + b * r, top + b * s, top + a * s],
                [bottom, bottom, upper, upper],
            );
        }
    }
}

fn spray(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    radius: f32,
    turn: f32,
    leaves: [Paint; 4],
    snow: bool,
) {
    let [shadow, green, light, gold] = leaves;
    let up = Vec3::Y * radius;
    let top = if snow { paint([247, 254, 255]) } else { gold };
    let rim = if snow { paint([161, 202, 223]) } else { light };
    rings(
        mesh,
        7,
        &[
            (center - up * 0.71, 0., shadow),
            (center - up * 0.16, radius * 0.98, shadow),
            (center + up * 0.34, radius * 0.94, green),
            (center + up * 0.62, radius * 0.70, rim),
            (center + up * 0.81, 0., top),
        ],
    );
    // Fold each ovate leaf down the midrib. The staggered points break up
    // the silhouette even when the branch has already been harvested.
    for i in 0..7 {
        let heading = turn + i as f32 / 7.;
        let out = radial(heading) * radius;
        let side = radial(heading + 0.25) * (radius * 0.32);
        let base = center + up * 0.40 + out * 0.18;
        let shoulder = center + up * 0.53 + out * 0.79;
        let spine = shoulder + up * 0.24;
        let drop = if i % 2 == 0 { 0.14 } else { -0.16 };
        let tip = center + up * drop + out * 1.26;
        face(
            mesh,
            [base, shoulder - side, tip, spine],
            [rim, green, light, rim],
        );
        face(
            mesh,
            [base, spine, tip, shoulder + side],
            [rim, rim, green, light],
        );
    }
    // New growth peeks through the top of each spray.
    for i in 0..3 {
        let heading = turn + i as f32 / 3.;
        let side = radial(heading + 0.25) * (radius * 0.20);
        let out = radial(heading) * radius;
        let base = center + up * 0.76;
        let joint = center + up * 0.80 + out * 0.36;
        let spine = joint + up * 0.16;
        let tip = center + up * (0.99 - i as f32 * 0.15) + out * 0.78;
        face(
            mesh,
            [base, joint - side, tip, spine],
            [green, rim, top, top],
        );
        face(
            mesh,
            [base, spine, tip, joint + side],
            [green, top, rim, green],
        );
    }
}

fn bunch(mesh: &mut SurfaceMeshData, tree: BerryTree, at: Vec3, heading: f32) {
    let side = radial(heading + 0.25);
    if !tree.ripe {
        rings(
            mesh,
            5,
            &[
                (at - Vec3::Y * 0.037, 0., paint([88, 119, 46])),
                (at, 0.033, paint([153, 187, 66])),
                (at + Vec3::Y * 0.05, 0., paint([239, 249, 162])),
            ],
        );
        return;
    }

    let [glint, skin, shade] = tree.fruit.colors().map(paint);
    let mut fruit = |center: Vec3, radius: f32, height: f32| {
        let up = Vec3::Y * height;
        rings(
            mesh,
            6,
            &[
                (center - up, 0., shade),
                (center - up * 0.52, radius * 0.89, shade),
                (center + up * 0.36, radius, skin),
                (center + up * 0.82, radius * 0.61, skin),
                (center + up, 0., glint),
            ],
        );
    };
    match tree.fruit {
        Berry::Haskap => {
            fruit(at - side * 0.057 - Vec3::Y * 0.041, 0.062, 0.134);
            fruit(at + side * 0.057, 0.064, 0.110);
        }
        Berry::Thimbleberry | Berry::Raspberry | Berry::Cloudberry
        | Berry::BlackRaspberry | Berry::ArcticRaspberry | Berry::Blackberry | Berry::Dewberry => {
            // A broad, shallow cap of small rounded drupelets.
            fruit(at + Vec3::Y * 0.042, 0.081, 0.077);
            for i in 0..5 {
                fruit(at + radial(i as f32 / 5.) * 0.058, 0.061, 0.068);
            }
            if tree.fruit == Berry::Raspberry {
                fruit(at - Vec3::Y * 0.064, 0.071, 0.052);
            }
        }
        Berry::Blueberry | Berry::Juneberry | Berry::BlackCurrant | Berry::RedCurrant
        | Berry::Buffaloberry | Berry::Nannyberry | Berry::Bunchberry | Berry::Chokeberry => {
            fruit(at - side * 0.073, 0.077, 0.077);
            fruit(at + side * 0.065 + Vec3::Y * 0.025, 0.081, 0.081);
            fruit(at + radial(heading) * 0.036 - Vec3::Y * 0.079, 0.068, 0.068);
        }
        Berry::Gooseberry | Berry::Cranberry | Berry::WildStrawberry | Berry::Lingonberry
        | Berry::Hackberry | Berry::Bearberry | Berry::Wintergreen | Berry::Partridgeberry => {
            fruit(at - side * 0.067, 0.086, 0.093);
            fruit(at + side * 0.074 + Vec3::Y * 0.029, 0.074, 0.081);
        }
    }
}

pub(crate) fn mesh(tree: BerryTree) -> SurfaceMeshData {
    let mut mesh = SurfaceMeshData::default();
    let (height, spread) = match tree.fruit {
        Berry::Blueberry | Berry::Cranberry | Berry::Cloudberry => (0.58, 0.29),
        Berry::Dewberry | Berry::Bearberry | Berry::Partridgeberry => (0.36, 0.40),
        Berry::WildStrawberry | Berry::Bunchberry | Berry::Lingonberry | Berry::ArcticRaspberry
        | Berry::Wintergreen => (0.40, 0.28),
        Berry::Hackberry | Berry::Nannyberry | Berry::BlackCurrant | Berry::RedCurrant => (0.88, 0.28),
        Berry::Haskap | Berry::Juneberry => (0.82, 0.24),
        _ => (0.69, 0.32),
    };
    let leaves = match tree.fruit {
        _ if tree.snow => [[26, 70, 77], [44, 105, 97], [81, 155, 133], [178, 214, 205]],
        Berry::Haskap | Berry::Blueberry | Berry::Cranberry => {
            [[17, 76, 67], [38, 130, 84], [85, 171, 93], [182, 225, 112]]
        }
        _ => [[32, 78, 53], [63, 135, 64], [130, 183, 61], [218, 233, 112]],
    }
    .map(paint);
    let bark = paint([99, 54, 44]);
    let wood = paint([172, 96, 48]);
    let fork = Vec3::new(-0.036, height * 0.47, 0.021);
    let crown = Vec3::new(0.026, height + 0.31, -0.04);
    rings(
        &mut mesh,
        7,
        &[
            (Vec3::ZERO, 0.151, bark),
            (Vec3::Y * 0.09, 0.097, wood),
            (fork, 0.072, wood),
            (crown, 0.045, bark),
        ],
    );
    let angle = match tree.fruit {
        Berry::Cranberry | Berry::Raspberry | Berry::Juneberry => 0.12,
        Berry::Blueberry | Berry::Thimbleberry => 0.04,
        _ => 0.0,
    };
    for i in 0..6 {
        let heading = i as f32 / 6. + angle;
        let out = radial(heading);
        if i % 2 == 0 {
            rings(
                &mut mesh,
                5,
                &[
                    (out * 0.15, 0.064, bark),
                    (out * 0.065 + Vec3::Y * 0.095, 0.051, wood),
                    (Vec3::Y * 0.183, 0.038, wood),
                ],
            );
        }
        let branch = out * spread + Vec3::Y * (height + (i % 3) as f32 * 0.065);
        rings(
            &mut mesh,
            5,
            &[
                (fork - Vec3::Y * 0.062, 0.049, bark),
                (branch - Vec3::Y * 0.145 - out * 0.052, 0.046, wood),
                (branch, 0.034, bark),
            ],
        );
        let radius = if i % 2 == 0 { 0.263 } else { 0.238 };
        spray(&mut mesh, branch, radius, heading, leaves, tree.snow);
        bunch(
            &mut mesh,
            tree,
            branch + out * 0.245 + Vec3::Y * 0.055,
            heading,
        );
    }
    spray(&mut mesh, crown, 0.342, 0.09 + angle, leaves, tree.snow);
    for i in 0..3 {
        let heading = i as f32 / 3. + 0.92 + angle;
        bunch(
            &mut mesh,
            tree,
            crown + radial(heading) * 0.305 + Vec3::Y * 0.139,
            heading,
        );
    }
    mesh
}
