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
pub(super) fn roof(k: Kind, snow: bool) -> Vec<Face> {
    if k == Kind::Bird {
        return bird_roof(snow);
    }
    let mut out = Vec::new();
    let col = colour(k);
    for edge in [0.41, 7.59] {
        let f = |l: f32, r: f32, a: f32, b: f32, lift: f32, col: [f32; 3]| {
            let mut q = [
                [l, roof_y(k, a) + lift, a],
                [r, roof_y(k, a) + lift, a],
                [r, roof_y(k, b) + lift, b],
                [l, roof_y(k, b) + lift, b],
            ];
            if edge > 4. {
                q.reverse();
            }
            (q, col)
        };
        out.push(f(0.09, 7.91, edge, 4., 0., [0.05, 0.067, 0.07]));
        for j in 0..8 {
            let a = edge + (4. - edge) * j as f32 / 8.;
            let b = edge + (4. - edge) * (j + 1) as f32 / 8.;
            for i in -1i32..13 {
                let l = (0.12 + i as f32 * 0.63 + (j % 2) as f32 * 0.315).max(0.12);
                let r = (l + 0.60).min(7.88);
                if l >= r {
                    continue;
                }
                out.push(f(
                    l,
                    r,
                    a,
                    b,
                    0.028,
                    col.map(|v| v * (0.87 + 0.035 * ((i.rem_euclid(7) + j) % 7) as f32)),
                ));
            }
            if snow && j > 0 {
                out.push(f(0.20, 7.80, a, b, 0.074, SNOW));
            }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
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
