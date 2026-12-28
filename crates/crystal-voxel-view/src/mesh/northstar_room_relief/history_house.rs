use super::*;
const DARK: Paint = [0.14, 0.13, 0.12];
const OAK: Paint = [0.51, 0.31, 0.18];
const GOLD: Paint = [0.76, 0.49, 0.24];
const PAPER: Paint = [0.91, 0.86, 0.64];
const HULL: Paint = [0.48, 0.62, 0.62];
const BLUE: Paint = [0.30, 0.44, 0.56];
const LAKE: Paint = [0.30, 0.61, 0.69];
const GREEN: Paint = [0.31, 0.48, 0.31];
const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 4, 2], 0x0a),
    ([16, 2, 2, 2], 0x0a),
    ([8, 4, 2, 2], 0x1f),
    ([2, 2, 2, 2], 4),
    ([6, 2, 2, 2], 0x1a),
    ([8, 2, 2, 2], 0x41),
];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthHistoryHouse"
        && p.bank == "mn_home_house_duluthhistoryhouse"
        && (p.width, p.height) == (20, 10)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.48, 0.29]);
    true
}
fn plinth(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.8, 15.2, 0.65, 4.8, 0.9, 15.1], OAK);
    k.block([0.35, 15.65, 4.8, 5.35, 0.55, 15.45], GOLD);
    k.block([0.8, 15.2, 5.35, 13.7, 1.1, 1.65], HULL);
    k.block([0.5, 15.5, 13.7, 14.2, 0.8, 2.0], PAPER);
}
fn vessel(k: &mut Kit<'_>, large: bool) {
    // Native long lake ship and smaller model side by side, both placed
    // inside the existing pale blue exhibit frames, never floating.
    plinth(k);
    let xs = if large {
        [1.0, 2.35, 4.4, 8.0, 11.6, 13.65, 15.0]
    } else {
        [1.5, 3.1, 5.0, 8., 11.0, 12.9, 14.5]
    };
    let ww = if large {
        [0.10, 2.2, 3.15, 3.35, 3.15, 2.2, 0.1]
    } else {
        [0.10, 1.7, 2.7, 3.1, 2.7, 1.7, 0.1]
    };
    let rim = if large {
        [9.4, 8.85, 8.5, 8.45, 8.5, 8.8, 9.4]
    } else {
        [9.65, 8.9, 8.45, 8.35, 8.45, 8.9, 9.65]
    };
    let keel = if large {
        [9.2, 7.3, 6.6, 6.6, 6.6, 7.3, 9.2]
    } else {
        [9.45, 7.65, 6.8, 6.7, 6.8, 7.65, 9.45]
    };
    let arc = [(-1., 1.), (-0.82, 0.42), (0., 0.), (0.82, 0.42), (1., 1.)];
    let pt = |i: usize, j: usize| {
        let (a, b) = arc[j];
        [xs[i], keel[i] + (rim[i] - keel[i]) * b, 8. + a * ww[i]]
    };
    for i in 0..xs.len() - 1 {
        for j in 0..arc.len() - 1 {
            k.face(
                [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)],
                if j == 1 || j == 2 { BLUE } else { HULL },
            );
        }
        k.face([pt(i, 0), pt(i, 4), pt(i + 1, 4), pt(i + 1, 0)], PAPER);
        let a = pt(i, 0);
        let b = pt(i + 1, 0);
        let c = pt(i + 1, 4);
        let d = pt(i, 4);
        k.face(
            [
                [a[0], a[1] + 0.03, a[2]],
                [b[0], b[1] + 0.03, b[2]],
                [b[0], b[1] + 0.2, b[2]],
                [a[0], a[1] + 0.2, a[2]],
            ],
            DARK,
        );
        k.face(
            [
                [c[0], c[1] + 0.03, c[2]],
                [d[0], d[1] + 0.03, d[2]],
                [d[0], d[1] + 0.2, d[2]],
                [c[0], c[1] + 0.2, c[2]],
            ],
            DARK,
        );
    }
    let (a, b) = if large { (2.8, 5.0) } else { (5.0, 9.4) };
    k.block([a, b, 8.55, 10.7, 6.25, 9.75], PAPER);
    k.block([a - 0.2, b + 0.2, 10.7, 10.99, 6.05, 9.95], BLUE);
    for i in 0..4 {
        let x = a + 0.22 + i as f32 * (b - a - 0.45) / 4.;
        k.block([x, x + 0.22, 9.55, 10.25, 9.75, 9.95], LAKE);
    }
    let mast = if large { 10.4 } else { 10.55 };
    k.block([mast - 0.10, mast + 0.10, 8.55, 12.75, 7.9, 8.10], DARK);
    k.block([mast - 0.83, mast + 0.83, 11.0, 11.17, 7.9, 8.1], DARK);
    if large {
        for x in [6.25, 8.3, 10.75] {
            k.block([x, x + 1.15, 8.55, 8.82, 6.4, 9.6], HULL);
        }
    } else {
        k.block([8.2, 8.65, 10.9, 12.0, 7.6, 8.4], BLUE);
    }
    for x in [4.2, 11.45] {
        k.block([x - 0.2, x + 0.2, 5.35, 6.8, 5.8, 10.2], OAK);
    }
}
fn ore(k: &mut Kit<'_>) {
    // Exact taconite read exhibit: lump of rock on a shelf with two
    // stout braces, as the original read text describes. Keep the ore
    // interaction and its west approach intact; no hidden clue added.
    k.block([0.7, 15.3, 0., 0.65, 0.75, 15.25], DARK);
    k.block([0.85, 15.15, 0.65, 5.65, 0.95, 15.05], GREEN);
    k.block([0.45, 15.55, 5.65, 6.15, 0.55, 15.45], GREEN);
    for x in [1.6, 7.1] {
        k.block([x, x + 0.85, 3.5, 6.15, 14.5, 15.35], DARK);
    }
    k.ring(
        [4.65, 8.2],
        &[
            (2.2, 6.15, DARK),
            (2.65, 6.45, GREEN),
            (2.45, 7.35, [0.38, 0.48, 0.34]),
            (1.6, 8.55, GREEN),
            (0.75, 9.15, [0.42, 0.54, 0.37]),
            (0., 9.3, GREEN),
        ],
    );
    k.block([4.2, 4.6, 7.9, 8.25, 10.2, 10.47], [0.44, 0.53, 0.40]);
    // Native blue-and-white sample jar beside ore.
    k.ring(
        [12.0, 8.7],
        &[
            (1.7, 6.15, DARK),
            (2.1, 6.6, PAPER),
            (2.05, 8.7, PAPER),
            (1.3, 9.16, LAKE),
            (1.3, 9.65, BLUE),
            (0., 9.65, BLUE),
        ],
    );
}
fn histories(k: &mut Kit<'_>, i: usize) {
    k.block([0.65, 15.35, 0., 0.7, 0.65, 15.35], DARK);
    k.block([0.9, 15.1, 0.7, 5.7, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 5.7, 6.2, 0.45, 15.55], GOLD);
    k.block([0.9, 15.1, 6.2, 12.8, 1.1, 1.65], DARK);
    for x in [0.85, 7.65, 14.75] {
        k.block([x, x + 0.5, 6.2, 12.8, 1.65, 14.8], OAK);
    }
    k.block([0.45, 15.55, 12.8, 13.3, 0.65, 15.1], GOLD);
    for n in 0..8 {
        let x = 1.35 + n as f32 * 1.67;
        let h = 3.7 + ((n + i) % 3) as f32 * 0.6;
        let c = if (n + i) % 2 == 0 { BLUE } else { GREEN };
        k.block([x, x + 1.43, 6.2, 6.2 + h, 5.0, 14.5], c);
        k.block([x + 0.16, x + 1.27, 5.7 + h, 5.95 + h, 14.5, 14.65], PAPER);
    }
    for j in 0..3 {
        let y = 1.15 + j as f32 * 1.3;
        let c = if j % 2 == 0 { BLUE } else { OAK };
        k.block([1.45, 7.1, y, y + 0.2, 2.1, 15.2], c);
        k.block([1.72, 6.82, y + 0.2, y + 0.98, 2.35, 15.31], PAPER);
        k.block([1.45, 7.1, y + 0.98, y + 1.18, 2.1, 15.4], c);
    }
    for x in [8.5, 11.65] {
        k.block([x, x + 2.65, 1.2, 5.0, 2.2, 15.3], BLUE);
        k.block([x + 0.35, x + 2.3, 3.75, 4.45, 15.3, 15.5], PAPER);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(r, _)) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => vessel(&mut k, true),
            1 => vessel(&mut k, false),
            2 => ore(&mut k),
            _ => histories(&mut k, i),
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
    fn museum_original_ore_read_and_door_clear() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthHistoryHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 8, 4));
        assert!(owns(p, 12, 3));
        for (x, z) in [(7, 4), (4, 8), (4, 9), (5, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
