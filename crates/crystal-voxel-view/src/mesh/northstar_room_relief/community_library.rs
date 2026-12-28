use super::*;
const OAK: Paint = [0.48, 0.27, 0.12];
const DARK: Paint = [0.14, 0.08, 0.06];
const GOLD: Paint = [0.78, 0.52, 0.26];
const PAPER: Paint = [0.91, 0.82, 0.58];
const BLUE: Paint = [0.16, 0.40, 0.57];
const GREEN: Paint = [0.26, 0.55, 0.30];
const BOOKS: [Paint; 6] = [
    [0.64, 0.24, 0.17],
    [0.21, 0.50, 0.65],
    [0.38, 0.58, 0.24],
    [0.80, 0.57, 0.22],
    [0.56, 0.26, 0.16],
    [0.18, 0.34, 0.47],
];
const RECTS: [[usize; 4]; 7] = [
    [14, 4, 4, 2],
    [14, 8, 4, 2],
    [4, 22, 4, 2],
    [26, 22, 4, 2],
    [4, 12, 4, 2],
    [16, 12, 4, 2],
    [14, 20, 6, 4],
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisCommunityLibrary"
        && p.bank == "mn_home_traditional_house_minneapoliscommunitylibrary"
        && (p.width, p.height) == (36, 26)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x09, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.07, 0., 16.], OAK);
    true
}
pub(super) fn wall(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !source(p) || p.cell(k.plot.x, k.plot.z) != Some((0x09, b'W')) {
        return false;
    }
    let x = k.plot.x;
    let z = k.plot.z;
    if z >= 2 {
        let h = if z >= 24 { 2.5 } else { 6.4 };
        k.block([0., 16., 0., h - 0.62, 0., 16.], OAK);
        k.block([0., 16., h - 0.62, h, 0., 16.], GOLD);
        return true;
    }
    // Native civic library's three tall arched blue glazing bays plus
    // reading map. Model upper rear wall only in its original blocked
    // expansion, keeping the older source reading room untouched.
    let h = if z == 0 { 31.7 } else { 24.5 };
    k.block([0., 16., 0., h, 0., 15.2], OAK);
    k.block([0., 16., h - 1.0, h, 0., 16.], GOLD);
    if z == 1 {
        if (12..16).contains(&x) || (18..22).contains(&x) || (30..34).contains(&x) {
            k.block([1.3, 14.7, 4., 22.4, 15.2, 15.45], DARK);
            let pts = [
                [2.6, 5.],
                [2.6, 18.6],
                [5.3, 21.2],
                [10.7, 21.2],
                [13.4, 18.6],
                [13.4, 5.],
            ];
            for w in pts.windows(2) {
                k.face(
                    [
                        [8., 11., 15.55],
                        [w[1][0], w[1][1], 15.55],
                        [w[0][0], w[0][1], 15.55],
                        [8., 11.01, 15.55],
                    ],
                    BLUE,
                );
            }
            k.face(
                [
                    [8., 11., 15.55],
                    [2.6, 5., 15.55],
                    [13.4, 5., 15.55],
                    [8., 11.01, 15.55],
                ],
                BLUE,
            );
            k.block([7.75, 8.25, 5., 21.1, 15.55, 15.7], DARK);
            k.block([2.65, 13.35, 12.8, 13.22, 15.55, 15.7], DARK);
            k.block([1.0, 15.0, 3.8, 4.5, 15.2, 15.96], GOLD);
        } else if (26..30).contains(&x) {
            // Keep the authentic detailed atlas drawing as the surface of
            // a physical framed cartographic panel, no invented labels.
            k.block([0.35, 15.65, 4.25, 21.7, 15.2, 15.75], DARK);
            k.block([0.6, 15.4, 4.5, 21.45, 15.75, 15.90], GOLD);
            k.front([1.0, 15.0, 5.0, 20.95, 15.91]);
        } else {
            k.block([0.65, 15.35, 4., 21.8, 15.2, 15.5], DARK);
            k.block([0.95, 15.05, 4.3, 21.5, 15.5, 15.72], OAK);
        }
    }
    true
}
fn shelf(k: &mut Kit<'_>) {
    k.block([0.45, 15.55, 0., 0.85, 0.55, 15.45], DARK);
    k.block([0.75, 15.25, 0.85, 18.4, 1., 14.7], OAK);
    k.block([0.4, 15.6, 18.4, 19.2, 0.5, 15.45], GOLD);
    for (a, b) in [(0.95, 7.7), (8.3, 15.05)] {
        for y in [1.45, 9.95] {
            k.block([a, b, y, y + 7.7, 14.7, 14.96], DARK);
            k.block([a - 0.18, b + 0.18, y, y + 0.52, 14.7, 15.35], GOLD);
            k.block([a - 0.18, b + 0.18, y + 7.1, y + 7.7, 14.7, 15.35], GOLD);
            for i in 0..6 {
                let x = a + 0.22 + i as f32 * 1.03;
                let h = 5.10 + ((i + 2) % 4) as f32 * 0.35;
                k.block(
                    [x, x + 0.88, y + 0.52, y + 0.52 + h, 14.96, 15.29],
                    BOOKS[i],
                );
                k.block([x + 0.08, x + 0.8, y + 0.77, y + 1.02, 15.29, 15.39], PAPER);
            }
        }
    }
    for x in [0.75, 7.69, 14.82] {
        k.block([x, x + 0.43, 1.3, 18.25, 14.75, 15.5], GOLD);
    }
}
fn table(k: &mut Kit<'_>, h: f32) {
    for x in [0.9, 13.8] {
        for z in [1.3, 13.] {
            k.block([x, x + 1.2, 0., h - 0.85, z, z + 1.05], OAK);
        }
    }
    k.block([0.55, 15.45, h - 0.85, h - 0.3, 0.8, 15.2], OAK);
    k.block([0.3, 15.7, h - 0.3, h, 0.6, 15.4], GOLD);
}
fn book(k: &mut Kit<'_>, x: f32, z: f32, h: f32, scale: f32) {
    k.block(
        [
            x - 2.4 * scale,
            x + 2.4 * scale,
            h,
            h + 0.26,
            z - 2.5 * scale,
            z + 2.5 * scale,
        ],
        DARK,
    );
    for sign in [-1., 1.] {
        let p = |a: f32, b: f32, d: f32| {
            [
                x + sign * a * scale,
                h + 0.26 + d + (a * 0.18) * scale,
                z + b * scale,
            ]
        };
        let mut q = [
            p(0.08, -2.3, 0.),
            p(0.08, 2.3, 0.),
            p(2.25, 2.3, 0.),
            p(2.25, -2.3, 0.),
        ];
        if sign < 0. {
            q.reverse();
        }
        k.face(q, PAPER);
        for i in 0..5 {
            let z = -1.65 + i as f32 * 0.66;
            let mut q = [
                p(0.42, z, 0.045),
                p(0.42, z + 0.12, 0.045),
                p(2., z + 0.12, 0.045),
                p(2., z, 0.045),
            ];
            if sign < 0. {
                q.reverse();
            }
            k.face(q, OAK);
        }
    }
}
fn readers(k: &mut Kit<'_>) {
    table(k, 6.2);
    for x in [4.1, 11.9] {
        book(k, x, 10., 6.2, 1.0);
        k.ring(
            [x, 3.1],
            &[
                (0.78, 6.2, DARK),
                (0.78, 6.65, GOLD),
                (0.26, 6.95, GOLD),
                (0.22, 9.5, GOLD),
                (1.05, 9.7, PAPER),
                (1.35, 10.6, GOLD),
                (0., 10.6, PAPER),
            ],
        );
    }
}
fn atlas(k: &mut Kit<'_>) {
    table(k, 8.1);
    k.block([0.9, 15.1, 1.1, 6.8, 14.0, 14.82], DARK);
    k.block([1.3, 14.7, 1.5, 6.4, 14.82, 15.15], OAK);
    // Large source STATE ATLAS desk, original map/ledger and small green globe.
    k.block([0.85, 15.15, 8.1, 8.45, 0.9, 14.9], DARK);
    k.block([1.2, 14.8, 8.45, 8.58, 1.3, 14.4], PAPER);
    book(k, 7.2, 7.75, 8.58, 1.6);
    k.block([1.9, 4.1, 8.58, 8.77, 3.2, 5.85], BLUE);
    k.block([1.9, 4.1, 8.58, 8.64, 10.3, 11.25], DARK);
    k.ring(
        [12.8, 4.0],
        &[
            (0.7, 8.58, DARK),
            (0.7, 8.92, GOLD),
            (0.2, 9.15, GOLD),
            (0.2, 10.1, GOLD),
            (1.35, 10.45, GREEN),
            (1.65, 11.5, GREEN),
            (1.25, 12.6, GREEN),
            (0., 13.0, GREEN),
        ],
    );
    for a in 0..20 {
        let p = |i: usize| {
            let t = i as f32 * std::f32::consts::TAU / 20.;
            [12.8 + 1.66 * t.cos(), 11.51, 4. + 1.66 * t.sin()]
        };
        let q = |i: usize| {
            let t = i as f32 * std::f32::consts::TAU / 20.;
            [12.8 + 1.66 * t.cos(), 11.6, 4. + 1.66 * t.sin()]
        };
        k.face([p(a), p(a + 1), q(a + 1), q(a)], PAPER);
    }
    // Original sign band is drawn natively in its exact front face.
    k.block([1.1, 14.9, 2.05, 5.9, 15.15, 15.42], DARK);
    k.block([1.4, 14.6, 2.35, 5.6, 15.42, 15.55], GOLD);
    k.block([1.75, 14.25, 2.65, 5.3, 15.55, 15.62], DARK);
    // Exact original STATE ATLAS lettering on this physical reading table.
    for (i, c) in "STATE ATLAS".chars().enumerate() {
        let rows = match c {
            'S' => [7, 4, 7, 1, 7],
            'T' => [7, 2, 2, 2, 2],
            'A' => [2, 5, 7, 5, 5],
            'E' => [7, 4, 6, 4, 7],
            'L' => [4, 4, 4, 4, 7],
            _ => [0; 5],
        };
        for (r, mask) in rows.into_iter().enumerate() {
            for j in 0..3 {
                if mask & (1 << (2 - j)) != 0 {
                    let x = 2.2 + i as f32 * 1.01 + j as f32 * 0.27;
                    let y = 4.93 - r as f32 * 0.41;
                    k.block([x, x + 0.225, y - 0.34, y, 15.62, 15.73], PAPER);
                }
            }
        }
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        if i < 4 {
            shelf(&mut k)
        } else if i < 6 {
            readers(&mut k)
        } else {
            atlas(&mut k)
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn community_library_preserves_original_expanded_shelf_cases_atlas_and_visitors() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisCommunityLibrary")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            72
        );
        for (x, z) in [
            (15, 7),
            (20, 12),
            (28, 5),
            (18, 19),
            (26, 12),
            (25, 22),
            (5, 9),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
