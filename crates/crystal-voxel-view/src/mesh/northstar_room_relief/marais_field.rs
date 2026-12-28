use super::*;
const FRAME: Paint = [0.12, 0.30, 0.40];
const DARK: Paint = [0.08, 0.14, 0.19];
const BRASS: Paint = [0.72, 0.53, 0.29];
const WHITE: Paint = [0.89, 0.85, 0.66];
const LAKE: Paint = [0.26, 0.57, 0.72];
const MINT: Paint = [0.36, 0.64, 0.53];
const GREEN: Paint = [0.18, 0.35, 0.27];
const OAK: Paint = [0.48, 0.33, 0.19];
const RECTS: [([usize; 4], u16); 5] = [
    ([0, 0, 2, 2], 64),
    ([10, 0, 2, 2], 0),
    ([12, 0, 2, 2], 0),
    ([14, 0, 2, 2], 0),
    ([12, 4, 2, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnGrandMaraisFieldStation"
        && p.bank == "mn_echo_marais"
        && (p.width, p.height) == (18, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.49, 0.28]);
    true
}
fn console(k: &mut Kit<'_>, tall: bool) {
    k.block([0.45, 15.55, 0., 0.7, 0.45, 15.55], DARK);
    k.block([0.7, 15.3, 0.7, 4.8, 0.8, 15.2], FRAME);
    k.block([0.35, 15.65, 4.8, 5.3, 0.35, 15.65], BRASS);
    for x in [1.4, 8.1] {
        k.block([x, x + 6.3, 1.15, 4.2, 15.2, 15.37], DARK);
        k.block([x + 0.2, x + 6.1, 1.4, 3.95, 15.37, 15.55], OAK);
        k.block([x + 2.45, x + 3.85, 2.95, 3.25, 15.55, 15.78], BRASS);
    }
    let y = if tall { 14.8 } else { 12.4 };
    k.block([0.8, 15.2, 5.3, y, 1.0, 2.4], FRAME);
    for x in [0.6, 14.8] {
        k.block([x, x + 0.6, 5.3, y, 2.4, 3.9], FRAME);
    }
    k.block([0.4, 15.6, y, y + 0.55, 0.8, 3.9], BRASS);
}
fn dial(k: &mut Kit<'_>, c: [f32; 2], r: f32, z: f32) {
    let n = 28;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let p = |rad: f32, t: f32, zz: f32| [c[0] + rad * t.cos(), c[1] + rad * t.sin(), zz];
        k.face(
            [
                p(r, a, z),
                p(r, b, z),
                p(r * 0.83, b, z + 0.12),
                p(r * 0.83, a, z + 0.12),
            ],
            BRASS,
        );
        k.face(
            [
                p(r * 0.83, a, z + 0.12),
                p(r * 0.83, b, z + 0.12),
                [c[0], c[1], z + 0.13],
                [c[0], c[1], z + 0.13],
            ],
            WHITE,
        );
        if i % 4 == 0 {
            k.face(
                [
                    p(r * 0.65, a, z + 0.16),
                    p(r * 0.80, a, z + 0.16),
                    p(r * 0.80, a + 0.08, z + 0.16),
                    p(r * 0.65, a + 0.08, z + 0.16),
                ],
                DARK,
            );
        }
    }
    k.face(
        [
            [c[0] - 0.12, c[1] - 0.1, z + 0.17],
            [c[0] + 0.13, c[1] - 0.12, z + 0.17],
            [c[0] + r * 0.65, c[1] + r * 0.41, z + 0.17],
            [c[0] + r * 0.55, c[1] + r * 0.5, z + 0.17],
        ],
        DARK,
    );
}
fn main_radio(k: &mut Kit<'_>) {
    console(k, true);
    k.block([1.25, 14.75, 6.1, 13.9, 2.4, 4.3], DARK);
    k.block([1.8, 9.3, 10.5, 13.25, 4.3, 4.5], WHITE);
    for i in 0..8 {
        let x = 2.1 + i as f32 * 0.88;
        k.block([x, x + 0.19, 11.0, 12.75, 4.5, 4.63], DARK);
    }
    k.block([2.9, 5.9, 11.47, 11.68, 4.63, 4.75], LAKE);
    dial(k, [12.1, 11.55], 2.25, 4.33);
    for i in 0..3 {
        let y = 7. + i as f32 * 0.84;
        k.block([2.0, 9.1, y, y + 0.35, 4.3, 4.48], FRAME);
    }
    k.block([10.1, 13.6, 6.8, 8.95, 4.3, 4.64], FRAME);
    k.block([5.1, 10.9, 5.3, 5.8, 9.2, 14.0], DARK);
    k.block([6.4, 9.6, 5.8, 6.75, 10., 13.2], FRAME);
}
fn coast_chart(k: &mut Kit<'_>, standing: bool) {
    console(k, !standing);
    let y0 = if standing { 6.2 } else { 6.35 };
    let y1 = if standing { 11.85 } else { 13.95 };
    k.block([1.3, 14.7, y0, y1, 2.4, 4.65], DARK);
    k.block([1.95, 14.05, y0 + 0.6, y1 - 0.6, 4.65, 4.82], LAKE);
    // The native display is a pale irregular North Shore silhouette above
    // blue water, not a fake route icon. A stepped coast and actual pins.
    let shore = [
        (2.0, 0.24),
        (3.7, 0.32),
        (5.5, 0.48),
        (7.0, 0.48),
        (9.1, 0.68),
        (10.2, 0.57),
        (11.8, 0.80),
        (14.0, 0.56),
    ];
    let mid = |t: f32| y0 + 0.65 + t * (y1 - y0 - 1.3);
    for pair in shore.windows(2) {
        let (a, b) = pair[0];
        let (c, d) = pair[1];
        k.face(
            [
                [a, mid(b), 4.87],
                [c, mid(d), 4.87],
                [c, y1 - 0.62, 4.87],
                [a, y1 - 0.62, 4.87],
            ],
            WHITE,
        );
    }
    for (x, t) in [(3.5, 0.4), (7.2, 0.53), (10.1, 0.63), (12.7, 0.77)] {
        let y = mid(t);
        k.block([x - 0.16, x + 0.16, y - 0.16, y + 0.16, 4.87, 5.05], DARK);
    }
    for (x, t) in [(4.0, 0.18), (11.2, 0.24)] {
        let y = mid(t);
        k.block([x, x + 1.2, y, y + 0.14, 4.82, 4.95], WHITE);
    }
}
fn weather_radio(k: &mut Kit<'_>) {
    console(k, true);
    k.block([1.25, 14.75, 6.25, 13.9, 2.4, 4.3], DARK);
    dial(k, [4.3, 10.1], 2.75, 4.3);
    k.block([8.15, 13.8, 10.2, 13.05, 4.3, 4.53], LAKE);
    let pts = [
        (8.55, 11.15),
        (9.3, 12.05),
        (10.1, 11.4),
        (11.0, 12.4),
        (11.9, 11.7),
        (13.3, 12.15),
    ];
    for pair in pts.windows(2) {
        let (a, b) = pair[0];
        let (c, d) = pair[1];
        k.face(
            [
                [a, b - 0.12, 4.56],
                [c, d - 0.12, 4.56],
                [c, d + 0.12, 4.56],
                [a, b + 0.12, 4.56],
            ],
            WHITE,
        );
    }
    for x in [8.5, 11.6] {
        k.block([x, x + 1.8, 7.3, 8.5, 4.3, 4.66], FRAME);
    }
    k.block([13.75, 14.05, 13.9, 15.65, 2.4, 2.7], BRASS);
    k.block([13.65, 14.15, 15.65, 15.9, 2.3, 2.8], WHITE);
}
fn field_gear(k: &mut Kit<'_>) {
    console(k, true);
    k.block([1.3, 14.7, 5.7, 14.3, 2.4, 2.65], GREEN);
    // Original square dry bag and hanging field jacket; straps, pouch and
    // folded sleeves rather than another generic tinted display box.
    k.block([1.6, 7.1, 6.05, 11.55, 3.2, 8.6], MINT);
    k.block([1.9, 6.8, 11.55, 12.2, 3.5, 8.3], GREEN);
    k.block([2.45, 6.25, 6.7, 9.7, 8.6, 9.35], GREEN);
    k.block([2.65, 6.05, 7.0, 9.4, 9.35, 9.53], MINT);
    for x in [2.05, 6.25] {
        k.block([x, x + 0.4, 8.9, 12.1, 8.65, 9.02], BRASS);
    }
    k.block([3.2, 5.5, 12.2, 12.65, 5.4, 5.8], DARK);
    k.block([11.45, 11.85, 13.15, 13.65, 2.65, 4.2], BRASS);
    k.face(
        [
            [9.4, 6.0, 4.55],
            [14.15, 6.0, 4.55],
            [13.4, 12.4, 4.55],
            [10.05, 12.4, 4.55],
        ],
        MINT,
    );
    k.face(
        [
            [8.1, 7.1, 4.75],
            [9.8, 6.65, 4.75],
            [10.7, 12., 4.75],
            [9.6, 12.1, 4.75],
        ],
        GREEN,
    );
    k.face(
        [
            [13.7, 6.65, 4.75],
            [15.1, 7.15, 4.75],
            [13.55, 12.1, 4.75],
            [12.75, 12., 4.75],
        ],
        GREEN,
    );
    k.block([11.6, 11.88, 6.2, 12.05, 4.56, 4.76], WHITE);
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
            0 => main_radio(&mut k),
            1 => coast_chart(&mut k, false),
            2 => weather_radio(&mut k),
            3 => field_gear(&mut k),
            _ => coast_chart(&mut k, true),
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
    fn crafted_field_station_objects_stay_in_exact_source() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnGrandMaraisFieldStation")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            20
        );
        assert!(owns(p, 10, 1));
        for (x, z) in [(2, 6), (3, 6), (2, 7), (3, 7), (16, 1), (12, 3), (14, 4)] {
            assert!(!owns(p, x, z));
        }
    }
}
