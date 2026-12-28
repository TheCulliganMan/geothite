use super::*;
const OAK: Paint = [0.54, 0.30, 0.18];
const DARK: Paint = [0.15, 0.10, 0.14];
const GOLD: Paint = [0.75, 0.48, 0.25];
const PAPER: Paint = [0.91, 0.84, 0.64];
const PINK: Paint = [0.76, 0.51, 0.47];
const PURPLE: Paint = [0.38, 0.27, 0.40];
const COPPER: Paint = [0.65, 0.36, 0.24];
const BLUE: Paint = [0.26, 0.44, 0.59];
const RECTS: [([usize; 4], u16); 5] = [
    ([12, 2, 4, 2], 0x0a),
    ([16, 2, 2, 2], 0x0a),
    ([8, 4, 2, 2], 0x0a),
    ([0, 2, 2, 2], 0x1f),
    ([4, 4, 2, 1], 0x2d),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisArtsStudio"
        && p.bank == "mn_home_house_minneapolisartsstudio"
        && (p.width, p.height) == (20, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.46, 0.29]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.7, 0.7, 15.3], DARK);
    k.block([0.9, 15.1, 0.7, 5.7, 0.9, 15.1], OAK);
    k.block([0.5, 15.5, 5.7, 6.2, 0.5, 15.5], GOLD);
    for x in [1.5, 8.1] {
        k.block([x, x + 6.2, 1.4, 4.9, 15.1, 15.35], DARK);
        k.block([x + 0.28, x + 5.92, 1.7, 4.6, 15.35, 15.55], OAK);
        k.block([x + 2.1, x + 4.1, 3.35, 3.65, 15.55, 15.78], GOLD);
    }
}
fn gallery(k: &mut Kit<'_>) {
    // Actual four portraits in a continuous rosewood-framed display on
    // the native studio's rear worktop. Individual raised canvas planes.
    k.block([0.65, 15.35, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.8, 15.2, 0.65, 4.9, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 4.9, 5.45, 0.5, 15.5], GOLD);
    k.block([0.6, 15.4, 5.45, 14.1, 1.2, 2.55], PINK);
    k.block([0.35, 15.65, 13.9, 14.4, 0.9, 3.1], GOLD);
    for i in 0..4 {
        let x = 0.85 + i as f32 * 3.67;
        k.block([x, x + 3.36, 6.2, 13.3, 2.55, 3.25], DARK);
        k.block([x + 0.15, x + 3.21, 6.55, 12.95, 3.25, 3.5], OAK);
        k.block([x + 0.35, x + 3.01, 6.95, 12.55, 3.5, 3.68], PINK);
        let heights = [8.3, 9.0, 10.45, 8.85, 9.5];
        for j in 0..5 {
            let a = x + 0.45 + j as f32 * 0.49;
            let y = heights[(j + i) % 5];
            k.block([a, a + 0.49, 7.05, y, 3.68, 3.78], PURPLE);
        }
        k.block([x + 0.72, x + 1.02, 11.8, 12.15, 3.68, 3.76], PAPER);
    }
}
fn textiles(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.95, 15.05, 6.2, 13.95, 1.15, 1.65], DARK);
    for x in [0.85, 7.7, 14.7] {
        k.block([x, x + 0.5, 6.2, 13.95, 1.65, 14.8], OAK);
    }
    k.block([0.45, 15.55, 13.95, 14.55, 0.65, 15.1], GOLD);
    for (i, x) in [1.55, 8.35].iter().enumerate() {
        for j in 0..3 {
            let y = 6.45 + j as f32 * 2.12;
            let c = if i == 0 { BLUE } else { PURPLE };
            k.block([*x, *x + 5.8, y, y + 1.42, 2.3, 13.9], c);
            k.block(
                [*x + 0.35, *x + 5.45, y + 1.42, y + 1.67, 2.55, 13.65],
                PINK,
            );
            k.block([*x + 0.25, *x + 5.55, y + 0.5, y + 0.65, 13.9, 14.06], GOLD);
        }
    }
}
fn landscape(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    // The deep blue source landscape and its easel leg are physically small.
    k.block([x, x + 5.6, y, y + 0.45, z, z + 5.1], DARK);
    k.block(
        [x + 0.3, x + 5.3, y + 0.45, y + 0.62, z + 0.3, z + 4.8],
        BLUE,
    );
    let pts = [
        (x + 0.5, z + 3.8),
        (x + 1.5, z + 2.7),
        (x + 2.5, z + 3.1),
        (x + 3.5, z + 1.85),
        (x + 4.95, z + 2.2),
    ];
    for v in pts.windows(2) {
        let (a, b) = v[0];
        let (c, d) = v[1];
        let mut f = [
            [a, y + 0.66, b],
            [c, y + 0.66, d],
            [c, y + 0.66, z + 4.65],
            [a, y + 0.66, z + 4.65],
        ];
        f.reverse();
        k.face(f, PAPER);
    }
}
fn art_desk(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1., 7.2, 6.2, 6.45, 2.6, 12.6], DARK);
    // Small tilted canvas on two easel legs: actual painting, not a poster
    // choice that would reveal or change the optional activity's answer.
    for x in [1.4, 6.7] {
        k.block([x, x + 0.32, 6.45, 10.2, 3.0, 3.75], OAK);
    }
    k.face(
        [
            [1.1, 6.55, 11.1],
            [7.0, 6.55, 11.1],
            [7.0, 10.05, 3.45],
            [1.1, 10.05, 3.45],
        ],
        GOLD,
    );
    k.face(
        [
            [1.45, 6.87, 10.4],
            [6.65, 6.87, 10.4],
            [6.65, 9.72, 4.1],
            [1.45, 9.72, 4.1],
        ],
        BLUE,
    );
    let pts = [
        (1.65, 7.1, 9.8),
        (3.0, 7.9, 8.1),
        (4.2, 7.55, 8.9),
        (6.45, 8.85, 6.0),
    ];
    for v in pts.windows(2) {
        let (a, b, c) = v[0];
        let (d, e, f) = v[1];
        k.face(
            [
                [a, b + 0.07, c],
                [d, e + 0.07, f],
                [d, 6.87, 10.4],
                [a, 6.87, 10.4],
            ],
            PAPER,
        );
    }
    k.ring(
        [11.9, 8.0],
        &[
            (2.0, 6.2, DARK),
            (2.0, 6.55, COPPER),
            (1.7, 9.25, COPPER),
            (1.9, 9.45, GOLD),
            (1.48, 9.45, DARK),
            (0., 9.45, DARK),
        ],
    );
    // Three actual paintbrushes with different wood/bristle colors.
    for (x, z, h) in [(10.55, 7.5, 12.8), (11.95, 8.6, 13.6), (13.15, 7.6, 12.65)] {
        k.block([x - 0.13, x + 0.13, 9.45, h, z - 0.13, z + 0.13], OAK);
        k.block([x - 0.23, x + 0.23, h, h + 0.34, z - 0.23, z + 0.23], GOLD);
        k.block(
            [x - 0.24, x + 0.24, h + 0.34, h + 0.85, z - 0.24, z + 0.24],
            DARK,
        );
    }
}
fn jar(k: &mut Kit<'_>, x: f32, z: f32, y: f32) {
    k.ring(
        [x, z],
        &[
            (1.7, y, DARK),
            (2.0, y + 0.4, BLUE),
            (1.9, y + 2.7, BLUE),
            (1.12, y + 3.25, BLUE),
            (1.12, y + 3.6, PAPER),
            (0., y + 3.6, PAPER),
        ],
    );
}
fn left_display(k: &mut Kit<'_>) {
    cabinet(k);
    landscape(k, 1.4, 3.0, 6.2);
    jar(k, 11.5, 8.0, 6.2);
}
fn sample(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.7, 1.2, 14.8], DARK);
    k.block([0.9, 15.1, 0.7, 4.85, 1.4, 14.6], OAK);
    k.block([0.5, 15.5, 4.85, 5.35, 1.0, 15.0], GOLD);
    landscape(k, 1.35, 3.8, 5.35);
    jar(k, 11.7, 8., 5.35);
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
            0 => gallery(&mut k),
            1 => textiles(&mut k),
            2 => art_desk(&mut k),
            3 => left_display(&mut k),
            _ => sample(&mut k),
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
    fn studio_source_art_and_activity_aisles() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisArtsStudio")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            22
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(4, 5), (5, 5), (14, 4), (16, 5), (2, 6), (2, 7), (3, 7)] {
            assert!(!owns(p, x, z));
        }
    }
}
