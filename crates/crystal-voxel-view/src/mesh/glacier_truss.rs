//! Riveted pony trusses beside the Glacier Line. All members are part of
//! the owning deck's reveal range. Nothing crosses above the running rails.

use super::{Section, SurfaceMeshData};

// One lattice panel between each pair of stiffeners on the plate girders.
pub(super) const PITCH: f32 = 3.;
const OXIDE: [f32; 3] = [0.64, 0.115, 0.058];
const CORAL: [f32; 3] = [0.94, 0.245, 0.088];
const BRASS: [f32; 3] = [1., 0.62, 0.14];
const SLATE: [f32; 3] = [0.048, 0.132, 0.17];

fn crown(at: Section) -> Section {
    // Shorten the end panels into the masonry on the approach.
    let height = ((at.rise() - super::BANK_HEIGHT) * 0.86).clamp(0., 2.46);
    Section {
        center: at.at(0., height + 0.12),
        ..at
    }
}

// The truss pitch follows the length of the entire railway. A platform can
// cut a diagonal anywhere between regular posts. Seat the cut chord and its
// brace on an end post on the bridge side of the joint.
pub(super) fn end_post(out: &mut SurfaceMeshData, joint: Section, span: Section, snow:bool) {
    let top = crown(joint);
    let [x, y, z] = joint.center.to_array();
    let width = (span.center.x - x).clamp(-0.27 * joint.up.y, 0.27 * joint.up.y);
    let (w, e) = (x.min(x + width), x.max(x + width));
    let h = top.center.y;
    let unit = joint.up.y;
    for side in [-1., 1.] {
        let center = z + 1.4 * side * unit;
        let mut plate = |bottom, cap, depth, color| {
            let d = depth * unit;
            super::block(out, [w, e, bottom, cap, center - d, center + d], color);
        };
        plate(y + 0.068 * unit, y + 0.38 * unit, 0.098, SLATE);
        plate(y + 0.38 * unit, h - 0.29 * unit, 0.088, OXIDE);
        plate(h - 0.29 * unit, h - 0.16 * unit, 0.099, BRASS);
        plate(h - 0.16 * unit, h + 0.145 * unit, 0.099, OXIDE);
        if snow {plate(h+0.145*unit,h+0.177*unit,0.095,[0.84,0.91,0.95]);}
    }
}

// Closed underside, open joints. Insets keep the inner face outside the
// sleepers and the outside face within the original three-cell deck.
fn member(out: &mut SurfaceMeshData, a: Section, b: Section, bounds: [f32; 4], paint: [f32; 3]) {
    super::beam(out, a, b, bounds, paint);
    let [left, right, low, _] = bounds;
    super::face(
        out,
        [
            b.at(left, low),
            b.at(right, low),
            a.at(right, low),
            a.at(left, low),
        ],
        paint,
        0.48,
    );
}

pub(super) fn append(out: &mut SurfaceMeshData, a: Section, b: Section, distance: [f32; 2],snow:bool) {
    let [start, end] = distance;
    let (top_a, top_b) = (crown(a), crown(b));
    let at = |s: f32| a.between(b, (s - start) / (end - start));
    let top = |s: f32| top_a.between(top_b, (s - start) / (end - start));
    for side in [-1., 1.] {
        let edge = 1.4 * side;
        member(
            out,
            top_a,
            top_b,
            [edge - 0.095, edge + 0.095, -0.1, 0.09],
            OXIDE,
        );
        // A continuous highlight along the rolled upper flange.
        super::beam(
            out,
            top_a,
            top_b,
            [edge - 0.1, edge + 0.1, 0.09, 0.14],
            CORAL,
        );
        // Thin settled cap on the upper flange only; vertical oxide and
        // the open lattice retain their original warm painted steel.
        if snow {super::beam(out,top_a,top_b,[edge-0.092,edge+0.092,0.14,0.174],[0.83,0.91,0.95]);}

        // Evaluate both ends of each diagonal in *line* distance. Split
        // exactly at the posts even when a worker sees only half a panel.
        let mut panel = (start / PITCH - 0.5).floor() as i32;
        loop {
            let left = (panel as f32 + 0.5) * PITCH;
            let right = left + PITCH;
            let diagonal = |s: f32| {
                let t = (s - left) / PITCH;
                let t = if panel % 2 == 0 { t } else { 1. - t };
                let base = at(s);
                let foot = base.at(0., 0.06);
                Section {
                    center: foot + (top(s).center - foot) * t,
                    ..base
                }
            };
            if right > start {
                member(
                    out,
                    diagonal(left.max(start)),
                    diagonal(right.min(end)),
                    [edge - 0.047, edge + 0.047, -0.106, 0.106],
                    CORAL,
                );
            }
            if right >= end {
                break;
            }
            panel += 1;
        }

        let half_post = 0.105;
        super::strips(a, b, distance, PITCH, half_post, |p, q, n, head, tail| {
            // Intersect the actual chord even where the approach switches
            // from a tapered truss to a full-height one within a segment.
            let center = (n as f32 + 0.5) * PITCH;
            let (r, s) = (top(center - half_post), top(center + half_post));
            let lo = edge - 0.075;
            let hi = edge + 0.075;
            for (x, p, q, r, s) in [(hi, p, q, r, s), (lo, q, p, s, r)] {
                super::face(
                    out,
                    [p.at(x, 0.), q.at(x, 0.), s.at(x, 0.), r.at(x, 0.)],
                    OXIDE,
                    0.81,
                );
            }
            for (emit, foot, tip, x, y) in [(head, p, r, lo, hi), (tail, q, s, hi, lo)] {
                if emit {
                    super::face(
                        out,
                        [foot.at(x, 0.), foot.at(y, 0.), tip.at(y, 0.), tip.at(x, 0.)],
                        OXIDE,
                        0.59,
                    );
                }
            }
            // A brass pin plate sits proud of the web and below the top cap.
            let x = side * 1.498;
            let (r, s) = if side > 0. { (r, s) } else { (s, r) };
            super::face(
                out,
                [
                    r.at(x, -0.093),
                    s.at(x, -0.093),
                    s.at(x, 0.08),
                    r.at(x, 0.08),
                ],
                BRASS,
                1.,
            );
        });
    }
}

// Splayed iron knees under the two bearing pads carry the outer loads
// back to the neck of the pier. Keep the base entirely inside its plinth.
pub(super) fn knee_braces(out: &mut SurfaceMeshData, seat: Section) {
    let along = bevy::math::Vec3::Y.cross(seat.across) * 0.32;
    for side in [-1., 1.] {
        let joint = |x, y| Section {
            center: seat.at(side * x, y),
            across: -along * side,
            ..seat
        };
        let bottom = joint(0.43, -1.82);
        let top = joint(1.37, -0.33);
        member(out, bottom, top, [-1., 1., -0.18, 0.18], SLATE);
        let forward = Section {
            center: seat.center - along,
            ..seat
        };
        let back = Section {
            center: seat.center + along,
            ..seat
        };
        let x = side * 1.3;
        let bounds = [x - 0.17, x + 0.17, -0.56, -0.32];
        member(out, forward, back, bounds, OXIDE);
        super::cap(out, forward, bounds, OXIDE, false);
        super::cap(out, back, bounds, OXIDE, true);
    }
}
