use super::*;
const DARK: Paint = [0.14, 0.12, 0.11];
const OAK: Paint = [0.52, 0.31, 0.17];
const GOLD: Paint = [0.76, 0.53, 0.26];
const RED: Paint = [0.66, 0.26, 0.16];
const CREAM: Paint = [0.91, 0.85, 0.63];
const BLUE: Paint = [0.35, 0.47, 0.49];
const GREEN: Paint = [0.24, 0.45, 0.29];
const RECTS: [[usize; 4]; 3] = [[0, 0, 2, 2], [12, 0, 2, 2], [9, 3, 2, 2]];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    if n != 2 {
        4
    } else {
        match (x, z) {
            (9, 3) => 1,
            (10, 3) => 2,
            (9, 4) => 0x0c,
            _ => 0x0d,
        }
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulBoatCoop"
        && p.bank == "mn_home_house_stpaulboatcoop"
        && (p.width, p.height) == (14, 8)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.73, 0.49, 0.29]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.65, 5.7, 0.95, 15.05], OAK);
    k.block([0.45, 15.55, 5.7, 6.2, 0.55, 15.45], GOLD);
    for x in [1.5, 8.1] {
        k.block([x, x + 6.2, 1.4, 4.9, 15.05, 15.35], DARK);
        k.block([x + 0.28, x + 5.92, 1.7, 4.6, 15.35, 15.55], OAK);
        k.block([x + 2.1, x + 4.1, 3.35, 3.65, 15.55, 15.78], GOLD);
    }
}
fn paddle_rack(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.2, 14.35, 1.1, 1.8], OAK);
    k.block([0.45, 15.55, 14.35, 14.9, 0.85, 2.3], GOLD);
    // Original diagonal paddle mounted above the green/brown supplies.
    let a = [2.1, 7.4, 2.4];
    let b = [6.8, 13.1, 2.4];
    k.face(
        [
            [a[0] - 0.12, a[1], a[2]],
            [a[0] + 0.13, a[1] - 0.12, a[2]],
            [b[0] + 0.13, b[1] - 0.12, b[2]],
            [b[0] - 0.12, b[1], b[2]],
        ],
        GOLD,
    );
    k.face(
        [
            [1.35, 7.05, 2.5],
            [2.6, 6.7, 2.5],
            [3.65, 8.8, 2.5],
            [2.65, 9.55, 2.5],
        ],
        OAK,
    );
    for (x, c) in [(7.1, GREEN), (11.2, OAK)] {
        k.block([x, x + 3.6, 6.2, 10.5, 2.15, 12.4], c);
        k.block([x - 0.15, x + 3.75, 10.5, 10.95, 2., 12.55], GOLD);
        k.block([x + 0.65, x + 2.95, 8.15, 9.45, 12.4, 12.58], CREAM);
    }
}
fn canoe_display(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.9, 15.1, 6.2, 14.4, 1.2, 1.95], DARK);
    k.block([0.55, 15.45, 14.4, 14.85, 0.8, 2.5], GOLD);
    // Small red vessel in the actual rear canoe plaque; it's an exhibit
    // model, never an explorable boat or a new path.
    let xs = [1.2, 2.65, 4.7, 8., 11.3, 13.35, 14.8];
    let w = [0.10, 1.4, 2.05, 2.25, 2.05, 1.4, 0.1];
    let rim = [11.65, 10.65, 10.05, 9.9, 10.05, 10.65, 11.65];
    let bottom = [11.45, 9.2, 8.45, 8.25, 8.45, 9.2, 11.45];
    let arc = [(-1., 1.), (-0.70, 0.32), (0., 0.), (0.70, 0.32), (1., 1.)];
    let pt = |i: usize, j: usize, inner: bool| {
        let (a, b) = arc[j];
        [
            xs[i],
            bottom[i] + (rim[i] - bottom[i]) * b + if inner { 0.12 } else { 0. },
            7. + a * w[i] * if inner { 0.9 } else { 1. },
        ]
    };
    for i in 0..xs.len() - 1 {
        for j in 0..arc.len() - 1 {
            k.face(
                [
                    pt(i, j, false),
                    pt(i + 1, j, false),
                    pt(i + 1, j + 1, false),
                    pt(i, j + 1, false),
                ],
                RED,
            );
            k.face(
                [
                    pt(i, j, true),
                    pt(i, j + 1, true),
                    pt(i + 1, j + 1, true),
                    pt(i + 1, j, true),
                ],
                GOLD,
            );
        }
        for j in [0, 4] {
            let mut f = [
                pt(i, j, false),
                pt(i + 1, j, false),
                pt(i + 1, j, true),
                pt(i, j, true),
            ];
            if j == 0 {
                f.reverse();
            }
            k.face(f, CREAM);
        }
    }
    for i in [2, 3, 4] {
        let x = xs[i];
        let ww = w[i] * 0.88;
        let y = rim[i] - 0.28;
        k.block([x - 0.13, x + 0.13, y, y + 0.20, 7. - ww, 7. + ww], OAK);
    }
    for x in [4.7, 11.3] {
        k.block([x - 0.25, x + 0.25, 6.2, 8.7, 5.3, 8.7], OAK);
    }
}
fn axe(k: &mut Kit<'_>) {
    // Actually two named tools in the source exhibit. No new textual name
    // is displayed here, so the later mnemonic activity isn't spoiled.
    cabinet(k);
    k.block([0.9, 15.1, 6.2, 13.8, 1.2, 2.3], GOLD);
    k.block([1.3, 14.7, 6.65, 13.35, 2.3, 2.55], CREAM);
    for x in [4.65, 11.0] {
        k.block([x - 0.21, x + 0.21, 7.6, 12.2, 2.55, 2.95], OAK);
    }
    // Left mallet has flared flat head; right adze/hammer has a longer
    // squared blade, both physically held against the original display.
    k.block([2.4, 6.6, 11.5, 12.75, 2.55, 3.25], BLUE);
    k.block([2.25, 2.65, 11.35, 12.9, 2.55, 3.42], DARK);
    k.block([6.4, 6.8, 11.35, 12.9, 2.55, 3.42], DARK);
    k.block([8.75, 13.25, 11.5, 12.55, 2.55, 3.3], OAK);
    k.block([8.55, 9.45, 11.05, 12.8, 2.55, 3.48], DARK);
    k.face(
        [
            [12.55, 11.5, 3.31],
            [13.5, 11.15, 3.31],
            [13.5, 12.2, 3.31],
            [12.55, 12.55, 3.31],
        ],
        BLUE,
    );
    for x in [4.65, 11.0] {
        k.block([x - 0.35, x + 0.35, 8.0, 8.3, 2.95, 3.12], GOLD);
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
        match i {
            0 => paddle_rack(&mut k),
            1 => canoe_display(&mut k),
            _ => axe(&mut k),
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
    fn boat_coop_original_display_and_read_face() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulBoatCoop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            12
        );
        assert!(owns(p, 9, 4));
        for (x, z) in [(8, 4), (11, 4), (9, 5), (10, 5), (2, 7), (3, 7), (3, 6)] {
            assert!(!owns(p, x, z));
        }
    }
}
