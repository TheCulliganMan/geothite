//! Grounded Northstar field props, in walking squares.

use bevy::math::Vec3;
use crystal_core::northstar::field_props::FieldProp;

use super::modeled_dungeons::cave_hatch::beam;
use super::{SurfaceMeshData, append_solid_quad};

type Paint = [f32; 4];
const WOOD: Paint = [0.42, 0.19, 0.06, 1.];
const CREAM: Paint = [0.99, 0.91, 0.71, 1.];
const GOLD: Paint = [0.99, 0.55, 0.05, 1.];
const BLUE: Paint = [0.025, 0.19, 0.83, 1.];
const SKY: Paint = [0.08, 0.65, 1., 1.];
const TEAL: Paint = [0.02, 0.49, 0.42, 1.];

fn fabric(out: &mut SurfaceMeshData, points: [Vec3; 4], color: Paint) {
    let normal = (points[1] - points[0]).cross(points[2] - points[0]).normalize();
    let mut vertices = points.map(|point| point.to_array());
    append_solid_quad(out, vertices, normal.to_array(), color);
    vertices.reverse();
    append_solid_quad(out, vertices, (-normal).to_array(), color);
}

fn kite(out: &mut SurfaceMeshData) {
    let tip = Vec3::new(-0.08, 0.28, -0.34);
    let tail = Vec3::new(-0.08, 0.02, 0.23);
    let left = Vec3::new(-0.39, 0.10, -0.13);
    let right = Vec3::new(0.23, 0.10, -0.13);
    let spine = Vec3::new(-0.08, 0.22, -0.13);
    for (a, b, color) in [(tip, left, SKY), (left, tail, BLUE), (tail, right, SKY), (right, tip, BLUE)] {
        fabric(out, [a, b, spine, a], color);
        beam(out, a, spine, 0.024, 0.024, CREAM);
    }
    let bend = Vec3::new(0.15, 0.02, 0.34);
    let end = Vec3::new(0.39, 0.02, 0.21);
    for (a, b) in [(tail, bend), (bend, end)] {
        beam(out, a, b, 0.022, 0.022, WOOD);
        let mid = (a + b) * 0.5;
        for side in [-0.07, 0.07] {
            beam(out, mid, mid + Vec3::new(0., 0.028, side), 0.066, 0.035, GOLD);
        }
    }
}

fn net(out: &mut SurfaceMeshData) {
    for i in -3..=3 {
        let offset = i as f32 * 0.09;
        let line = [0.19, 0.33, 0.34, 1.];
        beam(out, Vec3::new(offset, 0.28, -0.18), Vec3::new(offset, 0.02, 0.22), 0.022, 0.022, line);
        let t = (i + 3) as f32 / 6.;
        let p = Vec3::new(0., 0.28 - 0.26 * t, -0.18 + 0.40 * t);
        beam(out, p - Vec3::X * 0.28, p + Vec3::X * 0.28, 0.022, 0.022, CREAM);
    }
    for x in [-0.28, 0., 0.28] {
        let float = Vec3::new(x, 0.29, -0.18);
        beam(out, float - Vec3::X * 0.058, float + Vec3::X * 0.058, 0.12, 0.12, [1., 0.14, 0.01, 1.]);
    }
}

fn marker(out: &mut SurfaceMeshData, ribbon: Paint) {
    let post = Vec3::new(-0.12, 0., 0.);
    beam(out, post, post + Vec3::Y * 0.61, 0.066, 0.066, WOOD);
    for height in [0.15, 0.20] {
        let p = post + height * Vec3::Y;
        beam(out, p, p + Vec3::Y * 0.04, 0.12, 0.12, CREAM);
    }
    let base = post + Vec3::Y * 0.52;
    let fold = base + Vec3::new(0.21, 0.03, 0.08);
    let end = base + Vec3::new(0.39, -0.02, 0.);
    let hem = Vec3::Y * 0.16;
    for (a, b) in [(base, fold), (fold, end)] {
        fabric(out, [a, b, b - hem, a - hem], ribbon);
    }
    beam(out, post + Vec3::Y * 0.18, Vec3::new(0.26, 0.016, 0.18), 0.028, 0.028, CREAM);
}

fn case(out: &mut SurfaceMeshData, egg: bool) {
    let shell = if egg { TEAL } else { [0.13, 0.22, 0.32, 1.] };
    let dark = [0.04, 0.06, 0.11, 1.];
    for (bottom, top, paint) in [(0., 0.16, shell), (0.16, 0.19, dark), (0.19, 0.28, shell)] {
        beam(out, Vec3::Y * bottom, Vec3::Y * top, 0.55, 0.38, paint);
    }
    beam(out, Vec3::new(0., 0.12, 0.19), Vec3::new(0., 0.23, 0.19), 0.09, 0.04, GOLD);
    if egg {
        // The egg sits in the carrier, with a tapered crown above the rim.
        for i in 0..10 {
            let angle = |step: i32| {
                let (x, z) = (step as f32 * std::f32::consts::TAU / 10.).sin_cos();
                Vec3::new(x, 0., z)
            };
            let (a, b) = (angle(i), angle(i + 1));
            let profile: [(f32, f32); 5] = [
                (0.28, 0.15), (0.39, 0.14), (0.49, 0.10), (0.55, 0.04), (0.56, 0.),
            ];
            for (row, band) in profile.windows(2).enumerate() {
                let [(y, r), (top, s)] = [band[0], band[1]];
                let base = Vec3::Y * y;
                let tip = Vec3::Y * top;
                let color = if matches!((i, row), (0 | 5, 1) | (2 | 7, 0)) { GOLD } else { CREAM };
                fabric(out, [base + a * r, base + b * r, tip + b * s, tip + a * s], color);
            }
        }
    } else {
        beam(out, Vec3::Y * 0.28, Vec3::Y * 0.30, 0.32, 0.07, GOLD);
    }
}

pub(crate) fn mesh(prop: FieldProp) -> SurfaceMeshData {
    let mut out = SurfaceMeshData::default();
    match prop {
        FieldProp::Kite => kite(&mut out),
        FieldProp::Net => net(&mut out),
        FieldProp::NorthCord => marker(&mut out, [0.9, 0.05, 0.04, 1.]),
        FieldProp::EastCord => marker(&mut out, TEAL),
        FieldProp::MeterCase => case(&mut out, false),
        FieldProp::EggCase => case(&mut out, true),
        FieldProp::Candy => {
            let center = Vec3::Y * 0.12;
            for side in [-1., 1.] {
                let edge = center + Vec3::X * side * 0.12;
                beam(&mut out, center, edge, 0.24, 0.24, BLUE);
                beam(&mut out, edge, edge + Vec3::X * side * 0.08, 0.075, 0.075, CREAM);
                beam(&mut out, edge + Vec3::X * side * 0.08, edge + Vec3::X * side * 0.16, 0.16, 0.16, SKY);
            }
        }
        FieldProp::Ball | FieldProp::CityNote => unreachable!("native props use their existing models"),
    }
    out
}
