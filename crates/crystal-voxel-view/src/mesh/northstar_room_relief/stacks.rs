//! Floor-standing cases. The advertised face is the side a reader can
//! stand at. Island shelves have a shared backboard and books on both sides.

use bevy::math::{Quat, Vec3};

use super::{Kit, Paint};
use crate::mesh::housewares::{self, Suite};

const WALNUT: Paint = [0.16, 0.063, 0.035];
const CHERRY: Paint = [0.36, 0.131, 0.048];
const OAK: Paint = [0.54, 0.263, 0.105];
const INK: Paint = [0.046, 0.026, 0.041];
const BRASS: Paint = [0.88, 0.52, 0.139];
const PAPER: Paint = [0.92, 0.835, 0.58];
const LINEN: [Paint; 10] = [
    [0.055, 0.237, 0.236],
    [0.73, 0.286, 0.092],
    [0.56, 0.054, 0.048],
    [0.086, 0.198, 0.335],
    [0.435, 0.125, 0.098],
    [0.152, 0.38, 0.27],
    [0.123, 0.086, 0.231],
    [0.813, 0.52, 0.185],
    [0.06, 0.32, 0.41],
    [0.407, 0.08, 0.15],
];

#[derive(Clone, Copy)]
pub(super) enum Aisle {
    North,
    South,
    East,
    West,
    NorthSouth,
    EastWest,
}

impl Aisle {
    pub(super) fn block(self, k: &mut Kit<'_>, b: [f32; 6], paint: Paint) {
        let [l, r, bottom, top, back, front] = b;
        let bounds = match self {
            Self::South | Self::NorthSouth => b,
            Self::North => [16. - r, 16. - l, bottom, top, 16. - front, 16. - back],
            Self::East | Self::EastWest => [back, front, bottom, top, 16. - r, 16. - l],
            Self::West => [16. - front, 16. - back, bottom, top, l, r],
        };
        k.block(bounds, paint);
    }
}

/// The desk holds two large folios, three letters and a lamp, or four
/// archival documents. Leave the knee space under the desk open.
pub(super) fn manuscripts(k: &mut Kit<'_>, count: usize) {
    for x in [1., 14.] {
        for z in [1.1, 13.9] {
            k.block([x, x + 1., 0., 7.7, z, z + 1.], WALNUT);
            k.block([x, x + 1., 0.3, 0.9, z, z + 1.], BRASS);
        }
    }
    k.block([0.7, 15.3, 6.3, 7.7, 1., 15.], WALNUT);
    k.block([0.4, 15.6, 7.7, 8.25, 0.5, 15.5], CHERRY);
    k.block([0.84, 15.16, 8.25, 8.33, 1., 15.], BRASS);
    k.block([1., 15., 8.33, 8.47, 1.23, 14.77], [0.044, 0.159, 0.151]);
    let columns = if count == 3 { 2 } else { count };
    let w = 13. / columns as f32;
    for i in 0..count {
        let x = 1.5 + (i % columns) as f32 * w;
        let z = if count == 3 && i < 2 { 8.85 } else { 2. };
        let x1 = x + w - 0.38;
        let z1 = z + if count == 3 { 5.1 } else { 10.5 };
        k.block([x, x1, 8.47, 8.85, z, z1], LINEN[i + 2]);
        k.block([x + 0.16, x1 - 0.16, 8.85, 9., z + 0.23, z1 - 0.22], PAPER);
        for j in 1..=4 {
            let line = z + (z1 - z) * j as f32 / 5.;
            k.block([x + 0.36, x1 - 0.41, 9., 9.04, line, line + 0.12], WALNUT);
        }
    }
}

pub(super) fn object(k: &mut Kit<'_>, node: &str, position: [f32; 3], size: f32) {
    let suite = if node == "lamp" {
        Suite::Study
    } else {
        Suite::Library
    };
    let at = Vec3::from_array(k.point(position));
    let scale = housewares::unit(k.grid) * size;
    suite.attach(&mut k.mesh.solid, node, at, scale, Quat::IDENTITY);
}

/// Units are relative to the authenticated footprint, including on the
/// long stacks. The height stays in pixels to meet the existing upper trim.
pub(super) fn case(k: &mut Kit<'_>, aisle: Aisle, height: f32) {
    let depth = if matches!(aisle, Aisle::East | Aisle::West | Aisle::EastWest) {
        0
    } else {
        2
    };
    let axis = depth / 2;
    let old = (k.origin[axis], k.scale[depth]);
    // Split the spare depth between an apron and the reader's toe space.
    // Narrow periodical racks already occupy a single walking square.
    let reduction = (old.1 - k.scale[1] * 1.38).max(0.);
    k.origin[axis] += 8. * reduction;
    k.scale[depth] -= reduction;
    shelves(k, aisle, height);
    (k.origin[axis], k.scale[depth]) = old;
}

fn shelves(k: &mut Kit<'_>, aisle: Aisle, height: f32) {
    let double = matches!(aisle, Aisle::NorthSouth | Aisle::EastWest);
    let back = if double { 7.7 } else { 1. };
    let span = if matches!(aisle, Aisle::East | Aisle::West | Aisle::EastWest) {
        k.scale[2]
    } else {
        k.scale[0]
    };
    let bays = (span / k.scale[1]).round().clamp(1., 8.) as usize;
    let rows = if height > 16. { 3 } else { 2 };
    aisle.block(k, [0.35, 15.65, 0., 0.85, 0.45, 15.55], WALNUT);
    aisle.block(k, [0.55, 15.45, 0.85, 1.27, 0.6, 15.4], OAK);
    aisle.block(k, [0.76, 15.24, 1.25, height - 1., back, back + 0.6], INK);
    // Raised end panels with a pair of recessed, brass-lined fields.
    for x in [0.63, 14.8] {
        aisle.block(k, [x, x + 0.57, 1.25, height - 1., 0.82, 15.18], CHERRY);
        for (a, b) in [(1.65, 7.62), (8.38, 14.35)] {
            aisle.block(k, [x - 0.1, x + 0.67, 2., height - 1.8, a, b], WALNUT);
            aisle.block(
                k,
                [x - 0.15, x + 0.72, 2.35, height - 2.15, a + 0.28, b - 0.28],
                OAK,
            );
        }
    }
    if !double {
        aisle.block(k, [1.2, 14.8, 1.25, height - 1., 0.8, 1.], WALNUT);
        for bay in 0..bays {
            let l = 1.2 + 13.6 * bay as f32 / bays as f32;
            let r = l + 13.6 / bays as f32;
            aisle.block(k, [l + 0.13, r - 0.13, 1.8, height - 1.6, 0.67, 0.8], OAK);
            aisle.block(
                k,
                [l + 0.24, r - 0.24, 2., height - 1.8, 0.62, 0.67],
                CHERRY,
            );
        }
    }
    let seed = 7 * k.plot.x + 13 * k.plot.z;
    let pitch = (height - 2.35) / rows as f32;
    for face in [
        Some(aisle),
        match aisle {
            Aisle::NorthSouth => Some(Aisle::North),
            Aisle::EastWest => Some(Aisle::West),
            _ => None,
        },
    ]
    .into_iter()
    .flatten()
    {
        for bay in 0..bays {
            let l = 1.15 + 13.7 * bay as f32 / bays as f32;
            let r = 1.15 + 13.7 * (bay + 1) as f32 / bays as f32;
            if bay > 0 {
                face.block(
                    k,
                    [l - 0.2, l + 0.2, 1.25, height - 1., back + 0.6, 15.22],
                    CHERRY,
                );
            }
            for row in 0..rows {
                let y = 1.26 + row as f32 * pitch;
                face.block(k, [l, r, y, y + 0.42, back + 0.6, 15.11], OAK);
                let key = seed + bay * 11 + row * 5;
                let mut x = l + 0.33;
                let mut volume = 0;
                while x + 0.45 < r - 0.18 {
                    let i = key + volume;
                    let w = [0.64, 0.88, 0.73, 1.05, 0.56][i % 5];
                    let end = (x + w).min(r - 0.24);
                    let top = y + pitch - 0.22 - (i * 3 % 5) as f32 * 0.23;
                    let z = 14.47 - (i % 3) as f32 * 0.17;
                    let dye = LINEN[(key + volume / 2 + 3 * (volume % 2)) % LINEN.len()];
                    face.block(k, [x, end, y + 0.42, top, 8.55, z], dye);
                    face.block(
                        k,
                        [x + 0.05, end - 0.05, top - 0.75, top - 0.46, z, z + 0.05],
                        PAPER,
                    );
                    if i % 3 != 1 {
                        face.block(k, [x, end, y + 0.78, y + 0.95, z, z + 0.04], BRASS);
                    }
                    x = end + 0.072;
                    volume += 1;
                }
            }
            let mid = (l + r) * 0.5;
            face.block(
                k,
                [
                    mid - 0.82,
                    mid + 0.82,
                    height - 1.,
                    height - 0.45,
                    15.3,
                    15.44,
                ],
                BRASS,
            );
            face.block(
                k,
                [
                    mid - 0.56,
                    mid + 0.56,
                    height - 0.88,
                    height - 0.57,
                    15.44,
                    15.5,
                ],
                PAPER,
            );
        }
    }
    aisle.block(
        k,
        [0.44, 15.56, height - 1.1, height - 0.39, 0.7, 15.3],
        WALNUT,
    );
    aisle.block(k, [0.26, 15.74, height - 0.39, height, 0.4, 15.6], CHERRY);
    // Raised mahogany edging surrounds inset boards, with brass keys at
    // the corners. These remain visible when looking down the aisles.
    aisle.block(k, [0.56, 15.44, height, height + 0.08, 0.83, 15.17], WALNUT);
    for bay in 0..bays {
        let l = 0.68 + 14.64 * bay as f32 / bays as f32;
        let r = l + 14.64 / bays as f32;
        let stain = if (seed + bay) % 3 == 0 {
            [0.34, 0.148, 0.064]
        } else {
            [0.3, 0.105, 0.04]
        };
        aisle.block(
            k,
            [
                l + 0.035,
                r - 0.035,
                height + 0.08,
                height + 0.16,
                1.33,
                14.67,
            ],
            stain,
        );
        for x in [l + 0.12, r - 0.32] {
            for z in [1.62, 13.95] {
                aisle.block(
                    k,
                    [x, x + 0.2, height + 0.16, height + 0.2, z, z + 0.43],
                    BRASS,
                );
            }
        }
    }
}
