//! Three original Winona neighborhood identities, using exact source plans.
pub(super) use crystal_core::northstar::winona_lots::BANK;
pub(super) fn source(x: usize, y: usize) -> (u16, u16) {
    crystal_core::northstar::winona_lots::house(x, y).expect("native house phase")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Net,
    Quilt,
    Bird,
}
pub(super) fn home(door: [i32; 2]) -> Option<Kind> {
    match door {
        [19, 13] => Some(Kind::Net),
        [7, 15] => Some(Kind::Quilt),
        [21, 7] => Some(Kind::Bird),
        _ => None,
    }
}
pub(super) const SNOW: [f32; 3] = [0.88, 0.94, 0.98];
pub(super) type Face = ([[f32; 3]; 4], [f32; 3]);
pub(super) fn roof_y(kind: Kind, d: f32) -> f32 {
    let rise = match kind {
        Kind::Net => 1.04,
        Kind::Quilt => 0.64,
        Kind::Bird => 2.06,
    };
    3.46 + rise * (1. - ((d - 4.) / 3.59).abs()).max(0.)
}
pub(super) fn colour(k: Kind) -> [f32; 3] {
    match k {
        Kind::Net => [0.045, 0.20, 0.24],
        Kind::Quilt => [0.23, 0.12, 0.26],
        Kind::Bird => [0.035, 0.21, 0.19],
    }
}
// The bird house has a complete broad front-cross gable, whose ridge meets
// the main ridge at the same height. The union is one continuous shell:
// the old little dormer did not replace or join the large roof underneath.
pub(super) const BIRD_GABLE: [f32; 3] = [2.12, 4.64, 7.18];
pub(super) fn bird_gable_y(x: f32) -> f32 {
    let [l, c, r] = BIRD_GABLE;
    let span = if x < c { c - l } else { r - c };
    3.46 + 2.06 * (1. - ((x - c) / span).abs()).max(0.)
}
pub(super) fn bird_roof_y(x: f32, d: f32) -> f32 {
    let main = roof_y(Kind::Bird, d);
    if d <= 4. {
        main.max(bird_gable_y(x))
    } else {
        main
    }
}
fn bird_roof(snow: bool) -> Vec<Face> {
    // Global lattice includes every ridge/eave break; triangles share all
    // world coordinates, including the cross-wing valley. The snow follows
    // that exact same continuous topology rather than separate roof tiles.
    let mut out = vec![];
    let mut xs = (0..=24)
        .map(|i| 0.09 + 7.82 * i as f32 / 24.)
        .collect::<Vec<_>>();
    xs.extend(BIRD_GABLE);
    xs.sort_by(f32::total_cmp);
    let ds = (0..=24)
        .map(|i| 0.41 + 7.18 * i as f32 / 24.)
        .collect::<Vec<_>>();
    for (i, x) in xs.windows(2).enumerate() {
        for (j, d) in ds.windows(2).enumerate() {
            let [a, b] = [x[0], x[1]];
            let [l, r] = [d[0], d[1]];
            let p = |x: f32, d: f32| [x, bird_roof_y(x, d), d];
            let q = [p(a, l), p(b, l), p(b, r), p(a, r)];
            let tint = 0.88 + 0.032 * ((i * 13 + j * 7) % 7) as f32;
            let color = colour(Kind::Bird).map(|v| v * tint);
            for tri in [[q[0], q[1], q[2], q[2]], [q[0], q[2], q[3], q[3]]] {
                out.push((tri, color));
                if snow {
                    out.push((tri.map(|[x, y, d]| [x, y + 0.075, d]), SNOW));
                }
            }
        }
    }
    out
}
pub(super) fn net_roof_y(x: f32, d: f32) -> f32 {
    let side = (x - 0.09).min(7.91 - x) / 1.45;
    3.46 + 1.04 * ((1. - ((d - 4.) / 3.59).abs()).max(0.)).min(side.clamp(0., 1.))
}
fn net_roof(snow: bool) -> Vec<Face> {
    // The whole roof hips down at the eaves. Its dark green tiles have
    // coherent staggered patches; every snow face uses the same geometry.
    let mut out = vec![];
    let mut xs = (0..=20)
        .map(|i| 0.09 + 7.82 * i as f32 / 20.)
        .collect::<Vec<_>>();
    xs.extend([1.54, 6.46]);
    xs.sort_by(f32::total_cmp);
    let ds = (0..=16)
        .map(|i| 0.41 + 7.18 * i as f32 / 16.)
        .collect::<Vec<_>>();
    for (i, x) in xs.windows(2).enumerate() {
        for (j, d) in ds.windows(2).enumerate() {
            let p = |x, d| [x, net_roof_y(x, d), d];
            let q = [p(x[0], d[0]), p(x[1], d[0]), p(x[1], d[1]), p(x[0], d[1])];
            let tint = 0.74 + 0.045 * ((i * 19 + j * 7) % 9) as f32;
            let color = colour(Kind::Net).map(|v| v * tint);
            for q in [[q[0], q[1], q[2], q[2]], [q[0], q[2], q[3], q[3]]] {
                out.push((q, color));
                if snow {
                    out.push((q.map(|[x, y, d]| [x, y + 0.075, d]), SNOW));
                }
            }
        }
    }
    out
}
/// Thin diagonal cords clipped to the real wide upper net frame; no chord
/// stretches across the door or beyond the native facade.
pub(super) fn net_lattice() -> Vec<[[f32; 3]; 4]> {
    let mut out = vec![];
    let (l, r, b, t) = (0.78f32, 6.45f32, 2.70f32, 3.25f32);
    for dir in [-1., 1.] {
        for i in -2..17 {
            let x = l + i as f32 * 0.43;
            let dx = dir * (t - b) * 0.82;
            let low = ((l + 0.04 - x) / dx).min((r - 0.04 - x) / dx).max(0.);
            let high = ((l + 0.04 - x) / dx).max((r - 0.04 - x) / dx).min(1.);
            if high - low < 0.02 {
                continue;
            }
            let a = [x + dx * low, b + (t - b) * low];
            let z = [x + dx * high, b + (t - b) * high];
            let depth = if dir > 0. { 0.23 } else { 0.225 };
            out.push([
                [a[0] - 0.035, a[1], depth],
                [a[0] + 0.035, a[1], depth],
                [z[0] + 0.035, z[1], depth],
                [z[0] - 0.035, z[1], depth],
            ]);
        }
    }
    out
}
/// The native red door is a rounded panel with a substantial warm carved
/// border. Rings and center fan share a true semicircular doorway silhouette.
pub(super) fn net_arch(c: f32) -> Vec<Face> {
    let mut out = vec![];
    let (y, r, outer) = (1.78, 0.70, 0.91);
    let p = |i: usize, a: f32, d: f32| {
        let theta = i as f32 * std::f32::consts::PI / 16.;
        [c + a * theta.cos(), y + a * theta.sin(), d]
    };
    for i in 0..16 {
        out.push((
            [
                p(i, outer, 0.27),
                p(i + 1, outer, 0.27),
                p(i + 1, r, 0.27),
                p(i, r, 0.27),
            ],
            [0.80, 0.59, 0.29],
        ));
        out.push((
            [
                [c, y, 0.31],
                p(i, r, 0.31),
                p(i + 1, r, 0.31),
                p(i + 1, r, 0.31),
            ],
            [0.57, 0.09, 0.055],
        ));
    }
    out
}
/// Native front planter shrub: overlapping small leafy boughs, not a second
/// tree. Snow caps only the upper faces; the evergreen form remains.
pub(super) fn net_shrub(snow: bool) -> Vec<Face> {
    let mut out = vec![];
    for (i, [x, y, d, r]) in [
        [6.94, 0.66, 0.50, 0.48],
        [6.70, 1.02, 0.50, 0.40],
        [7.12, 1.04, 0.51, 0.38],
        [6.92, 1.38, 0.51, 0.43],
        [6.79, 1.69, 0.50, 0.33],
        [7.04, 1.94, 0.51, 0.30],
    ]
    .into_iter()
    .enumerate()
    {
        let center = [x, y, d];
        let n = 8;
        let rim = |j: usize| {
            let a = j as f32 * std::f32::consts::TAU / n as f32;
            [
                center[0] + r * a.cos(),
                center[1],
                center[2] + r * 0.67 * a.sin(),
            ]
        };
        let top = [x, y + r * 0.84, d];
        let bottom = [x, y - r * 0.84, d];
        for j in 0..n {
            let a = rim(j);
            let b = rim((j + 1) % n);
            let tint = 0.85 + 0.04 * ((i + j) % 5) as f32;
            let leaf = [0.09 * tint, 0.29 * tint, 0.13 * tint];
            out.push(([top, a, b, b], leaf));
            out.push(([bottom, b, a, a], leaf.map(|v| v * 0.66)));
            if snow {
                let u = top;
                let a = std::array::from_fn(|k| top[k] * 0.46 + a[k] * 0.54);
                let b = std::array::from_fn(|k| top[k] * 0.46 + b[k] * 0.54);
                out.push(([u, a, b, b].map(|[x, y, d]| [x, y + 0.025, d]), SNOW));
            }
        }
    }
    out
}
pub(super) fn quilt_roof_y(x: f32, d: f32) -> f32 {
    // Shallow aubergine roof over two full timber storeys; the ridge is
    // deliberately lower and broader than Bird's taller pointed gable.
    let cross = ((x - 0.09).min(7.91 - x) / 1.0).clamp(0., 1.);
    let long = ((d - 0.41).min(7.59 - d) / 2.1).clamp(0., 1.);
    4.44 + 0.68 * cross.min(long)
}
fn quilt_roof(snow: bool) -> Vec<Face> {
    let mut out = vec![];
    let mut xs = (0..=20)
        .map(|i| 0.09 + 7.82 * i as f32 / 20.)
        .collect::<Vec<_>>();
    xs.extend([1.09, 6.91]);
    xs.sort_by(f32::total_cmp);
    let mut ds = (0..=16)
        .map(|i| 0.41 + 7.18 * i as f32 / 16.)
        .collect::<Vec<_>>();
    ds.extend([2.51, 5.49]);
    ds.sort_by(f32::total_cmp);
    for (i, x) in xs.windows(2).enumerate() {
        for (j, d) in ds.windows(2).enumerate() {
            let p = |x, d| [x, quilt_roof_y(x, d), d];
            let q = [p(x[0], d[0]), p(x[1], d[0]), p(x[1], d[1]), p(x[0], d[1])];
            let tint = 0.82 + 0.035 * ((i * 13 + j * 3) % 9) as f32;
            let color = colour(Kind::Quilt).map(|v| v * tint);
            for q in [[q[0], q[1], q[2], q[2]], [q[0], q[2], q[3], q[3]]] {
                out.push((q, color));
                if snow {
                    out.push((q.map(|[x, y, d]| [x, y + 0.075, d]), SNOW));
                }
            }
        }
    }
    out
}
/// The actual quilt is a cream-bordered red and blue compass-star sampler,
/// not a horizontal red checkerboard. Each stitch panel is a square with
/// two differently dyed triangular fabric pieces at the four points.
pub(super) fn quilt_sampler() -> Vec<Face> {
    const C: [f32; 3] = [0.88, 0.78, 0.56];
    const R: [f32; 3] = [0.61, 0.13, 0.20];
    const B: [f32; 3] = [0.045, 0.22, 0.32];
    let mut out = vec![];
    let pattern = [
        [C, C, B, C, C],
        [C, R, B, R, C],
        [B, B, R, B, B],
        [C, R, B, R, C],
        [C, C, B, C, C],
    ];
    for y in 0..5 {
        for x in 0..5 {
            let l = 4.72 + x as f32 * 0.42;
            let b = 2.34 + y as f32 * 0.42;
            let p = |x: f32, y: f32| {
                [
                    x,
                    y,
                    0.21 + 0.018 * ((x - 5.77) * 5.).cos() + 0.012 * ((y - 3.4) * 3.).cos(),
                ]
            };
            let q = [
                p(l, b),
                p(l + 0.42, b),
                p(l + 0.42, b + 0.42),
                p(l, b + 0.42),
            ];
            let color = pattern[y][x];
            if matches!((x, y), (1, 1) | (1, 3) | (3, 1) | (3, 3)) {
                let (a, k) = if x == y { (B, R) } else { (R, B) };
                out.push(([q[0], q[1], q[2], q[2]], a));
                out.push(([q[0], q[2], q[3], q[3]], k));
            } else {
                out.push((q, color));
            }
        }
    }
    out
}
pub(super) fn quilt_arch(c: f32) -> Vec<Face> {
    let mut out = vec![];
    let (y, r, outer) = (1.62, 0.78, 1.03);
    let p = |i: usize, a: f32, d: f32| {
        let theta = i as f32 * std::f32::consts::PI / 20.;
        [c + a * theta.cos(), y + a * theta.sin(), d]
    };
    for i in 0..20 {
        out.push((
            [
                p(i, outer, 0.25),
                p(i + 1, outer, 0.25),
                p(i + 1, r, 0.25),
                p(i, r, 0.25),
            ],
            [0.83, 0.62, 0.30],
        ));
        out.push((
            [
                [c, y, 0.29],
                p(i, r, 0.29),
                p(i + 1, r, 0.29),
                p(i + 1, r, 0.29),
            ],
            [0.43, 0.21, 0.095],
        ));
    }
    out
}
pub(super) fn roof(k: Kind, snow: bool) -> Vec<Face> {
    match k {
        Kind::Net => net_roof(snow),
        Kind::Quilt => quilt_roof(snow),
        Kind::Bird => bird_roof(snow),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quilt_two_story_roof_and_true_square_compass_sampler_have_complete_source_area() {
        let clear = roof(Kind::Quilt, false);
        let snow = roof(Kind::Quilt, true);
        assert_eq!(snow.len(), clear.len() * 2);
        assert!((quilt_roof_y(0.09, 4.) - 4.44).abs() < 1e-5);
        assert!((quilt_roof_y(4., 4.) - 5.12).abs() < 1e-5);
        let mut area = 0.;
        for (i, (q, _)) in clear.iter().enumerate() {
            let (a, _) = snow[i * 2];
            let (b, k) = snow[i * 2 + 1];
            assert_eq!(*q, a);
            assert_eq!(k, SNOW);
            let v = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let w = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            area += (v[0] * w[1] - v[1] * w[0]) * 0.5;
            for j in 0..4 {
                assert_eq!(q[j][0], b[j][0]);
                assert_eq!(q[j][2], b[j][2]);
                assert!((b[j][1] - q[j][1] - 0.075).abs() < 1e-5);
            }
        }
        assert!((area - 7.82 * 7.18).abs() < 0.002);
        let sampler = quilt_sampler();
        assert_eq!(sampler.len(), 29);
        let colors = sampler
            .iter()
            .map(|(_, c)| c.map(f32::to_bits))
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(colors.len(), 3);
        assert!(
            sampler
                .iter()
                .flat_map(|(q, _)| q)
                .all(|p| p[0] >= 4.72 - 1e-5
                    && p[0] <= 6.82 + 1e-5
                    && p[1] >= 2.34 - 1e-5
                    && p[1] <= 4.44 + 1e-5)
        );
        let arch = quilt_arch(3.);
        assert_eq!(arch.len(), 40);
        assert!(arch.iter().all(|(q, _)| {
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
            a[0] * b[1] - a[1] * b[0] > 0.
        }));
    }
    #[test]
    fn net_house_source_identity_has_hipped_roof_arched_door_and_full_clipped_net() {
        let clear = roof(Kind::Net, false);
        let snow = roof(Kind::Net, true);
        assert_eq!(snow.len(), 2 * clear.len());
        assert!((net_roof_y(0.09, 4.) - 3.46).abs() < 1e-5);
        assert!((net_roof_y(4., 4.) - 4.50).abs() < 1e-5);
        let mut area = 0.;
        for (i, (q, _)) in clear.iter().enumerate() {
            let (a, _) = snow[i * 2];
            let (b, k) = snow[i * 2 + 1];
            assert_eq!(*q, a);
            assert_eq!(k, SNOW);
            let v = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let w = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            area += (v[0] * w[1] - v[1] * w[0]) * 0.5;
            for j in 0..4 {
                assert_eq!(q[j][0], b[j][0]);
                assert_eq!(q[j][2], b[j][2]);
                assert!((b[j][1] - q[j][1] - 0.075).abs() < 1e-5);
            }
        }
        assert!((area - 7.82 * 7.18).abs() < 0.002);
        let cords = net_lattice();
        assert!(cords.len() >= 24);
        assert!(
            cords
                .iter()
                .flatten()
                .all(|p| p[0] >= 0.78 && p[0] <= 6.45 && p[1] >= 2.70 && p[1] <= 3.25)
        );
        let front = net_arch(3.);
        assert_eq!(front.len(), 32);
        assert!(front.iter().all(|(q, _)| {
            let a = [q[1][0] - q[0][0], q[1][1] - q[0][1]];
            let b = [q[2][0] - q[0][0], q[2][1] - q[0][1]];
            a[0] * b[1] - a[1] * b[0] > 0.
        }));
        let shrubs = net_shrub(false);
        let winter = net_shrub(true);
        assert_eq!(shrubs.len(), 96);
        assert_eq!(winter.len(), 144);
        assert!(winter.iter().flat_map(|(q, _)| q).all(|p| p[0] > 6.
            && p[0] < 8.
            && p[1] > 0.
            && p[2] > 0.
            && p[2] < 1.));
        assert!(winter.iter().filter(|(_, k)| *k == SNOW).all(|(q, _)| {
            let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            a[0] * b[1] - a[1] * b[0] > 0.
        }));
    }
    #[test]
    fn bird_cross_gable_meets_main_ridge_without_detached_dormer_or_snow_hole() {
        let [l, c, r] = BIRD_GABLE;
        assert!((bird_roof_y(c, 0.41) - bird_roof_y(c, 4.)).abs() < 1e-5);
        assert!((bird_roof_y(l, 0.41) - 3.46).abs() < 1e-5);
        assert!((bird_roof_y(r, 0.41) - 3.46).abs() < 1e-5);
        let clear = roof(Kind::Bird, false);
        let snow = roof(Kind::Bird, true);
        assert_eq!(snow.len(), 2 * clear.len());
        let mut area = 0.;
        for (i, (q, _)) in clear.iter().enumerate() {
            let (a, _) = snow[i * 2];
            let (b, k) = snow[i * 2 + 1];
            assert_eq!(*q, a);
            assert_eq!(k, SNOW);
            let v = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
            let w = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
            area += (v[0] * w[1] - v[1] * w[0]) * 0.5;
            for j in 0..4 {
                assert_eq!(q[j][0], b[j][0]);
                assert_eq!(q[j][2], b[j][2]);
                assert!((b[j][1] - q[j][1] - 0.075).abs() < 1e-5);
            }
        }
        assert!((area - 7.82 * 7.18).abs() < 0.002);
    }
    #[test]
    fn exact_recipe_and_distinct_season_roofs() {
        let mut n = 0;
        for y in 0..8 {
            for x in 0..8 {
                if source(x, y).1 != 0 {
                    n += 1;
                }
            }
        }
        assert_eq!(n, 16);
        assert_eq!(source(2, 6), (0x1a, 55));
        assert_eq!(source(3, 7), (0x1a, 58));
        assert!(home([7, 7]).is_none());
        for k in [Kind::Net, Kind::Quilt, Kind::Bird] {
            let a = roof(k, false);
            let b = roof(k, true);
            assert!(a.len() > 190 && b.len() > a.len());
            for (q, _) in a.iter().chain(&b) {
                assert!(q.iter().all(|p| p[0] > 0.
                    && p[0] < 8.
                    && p[1] >= 3.45
                    && p[1] < 5.65
                    && p[2] >= 0.
                    && p[2] <= 8.));
                let a = [q[1][0] - q[0][0], q[1][2] - q[0][2]];
                let b = [q[2][0] - q[0][0], q[2][2] - q[0][2]];
                assert!(a[0] * b[1] - a[1] * b[0] > 0.);
            }
            assert!(!a.iter().any(|(_, c)| *c == SNOW));
            assert!(b.iter().any(|(_, c)| *c == SNOW));
        }
        assert!(
            roof_y(Kind::Bird, 4.) > roof_y(Kind::Net, 4.)
                && roof_y(Kind::Net, 4.) > roof_y(Kind::Quilt, 4.)
        );
    }
}
