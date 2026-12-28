use super::*;
const DARK: Paint = [0.14, 0.12, 0.15];
const OAK: Paint = [0.50, 0.30, 0.17];
const GOLD: Paint = [0.76, 0.49, 0.25];
const WHITE: Paint = [0.94, 0.90, 0.76];
const PAPER: Paint = [0.88, 0.80, 0.61];
const PURPLE: Paint = [0.52, 0.36, 0.52];
const RED: Paint = [0.64, 0.28, 0.20];
const BLUE: Paint = [0.24, 0.42, 0.52];
const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 4, 2], 0),
    ([2, 4, 8, 1], 0x30),
    ([14, 6, 2, 2], 0),
    ([16, 6, 2, 2], 0),
    ([12, 10, 4, 2], 0),
    ([16, 10, 2, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisMusicRoom"
        && p.bank == "mn_home_traditional_house_minneapolismusicroom"
        && (p.width, p.height) == (20, 14)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.47, 0.28]);
    true
}
fn keys(k: &mut Kit<'_>, x0: f32, x1: f32, z0: f32, z1: f32, y: f32, n: usize) {
    let step = (x1 - x0) / n as f32;
    for i in 0..n {
        let x = x0 + i as f32 * step;
        k.block([x, x + step * 0.9, y, y + 0.20, z0, z1], WHITE);
        if i % 7 != 2 && i % 7 != 6 && i + 1 < n {
            let xx = x + step * 0.76;
            k.block(
                [
                    xx,
                    xx + step * 0.48,
                    y + 0.2,
                    y + 0.48,
                    z0,
                    z0 + (z1 - z0) * 0.60,
                ],
                DARK,
            );
        }
    }
}
fn upright(k: &mut Kit<'_>) {
    // Original large keyboard cabinet, physically modeled upright piano;
    // no sound, performance or optional quest timing is generated here.
    for x in [0.95, 14.4] {
        k.block([x, x + 0.6, 0., 5.5, 2.0, 13.9], OAK);
    }
    k.block([0.7, 15.3, 0.65, 4.8, 2.1, 9.9], DARK);
    k.block([0.65, 15.35, 4.8, 5.45, 1.0, 14.8], OAK);
    k.block([0.8, 15.2, 5.45, 12.9, 1.3, 5.9], PURPLE);
    k.block([1.25, 14.75, 6.0, 12.4, 5.9, 6.15], DARK);
    k.block([1.7, 14.3, 6.4, 12.0, 6.15, 6.35], PURPLE);
    k.block([0.55, 15.45, 12.9, 13.5, 0.9, 6.4], OAK);
    k.block([0.8, 15.2, 5.45, 7.55, 6.25, 11.6], DARK);
    keys(k, 1.1, 14.9, 7.6, 13.9, 7.55, 26);
    k.block([0.8, 15.2, 7.3, 7.55, 13.95, 14.8], OAK);
    k.block([0.9, 15.1, 8.12, 8.32, 7.05, 7.5], GOLD);
    // Open leg space and small brass pedals.
    for x in [6.95, 8.05, 9.15] {
        k.block([x - 0.17, x + 0.17, 0.65, 0.9, 10.8, 13.2], GOLD);
    }
}
fn speaker(k: &mut Kit<'_>, x: f32) {
    k.block([x, x + 2.7, 0., 5.5, 1.5, 14.5], DARK);
    k.block([x + 0.12, x + 2.58, 0.3, 5.2, 14.5, 14.75], RED);
    let c = [x + 1.35, 2.85];
    let z = 14.75;
    for i in 0..20 {
        let a = i as f32 * std::f32::consts::TAU / 20.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 20.;
        let p = |r: f32, t: f32, zz: f32| [c[0] + r * t.cos(), c[1] + r * t.sin(), zz];
        k.face(
            [
                p(1.0, a, z),
                p(1.0, b, z),
                p(0.78, b, z + 0.15),
                p(0.78, a, z + 0.15),
            ],
            GOLD,
        );
        k.face(
            [
                p(0.78, a, z + 0.15),
                p(0.78, b, z + 0.15),
                [c[0], c[1], z + 0.03],
                [c[0], c[1], z + 0.03],
            ],
            DARK,
        );
    }
}
fn stage_keyboard(k: &mut Kit<'_>) {
    // Actual left stage keyboard plus both original warm speaker units on
    // the single blocked front row. The stage/floor behind stays untouched.
    speaker(k, 0.55);
    speaker(k, 12.75);
    for x in [4.0, 11.6] {
        k.block([x, x + 0.22, 0., 3.4, 2.1, 12.7], OAK);
    }
    k.block([3.65, 12.0, 3.4, 4.4, 1.3, 12.8], OAK);
    k.block([3.83, 11.82, 4.4, 5.0, 1.1, 11.9], DARK);
    keys(k, 4.05, 11.55, 5.0, 13.6, 5.0, 24);
    k.block([3.7, 11.95, 4.72, 5.0, 13.6, 14.2], OAK);
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.6, 15.4, 0., 0.65, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.65, 5.9, 0.9, 15.1], OAK);
    k.block([0.4, 15.6, 5.9, 6.4, 0.55, 15.45], GOLD);
    k.block([0.85, 15.15, 6.4, 13.6, 1.25, 1.8], DARK);
    for x in [0.85, 7.8, 14.75] {
        k.block([x, x + 0.4, 6.4, 13.6, 1.8, 14.8], OAK);
    }
    k.block([0.4, 15.6, 13.6, 14.1, 0.65, 15.1], GOLD);
}
fn manuscript(k: &mut Kit<'_>) {
    cabinet(k);
    for (x, c) in [(1.5, OAK), (8.45, BLUE)] {
        k.block([x, x + 5.9, 6.4, 10.8, 2.1, 13.5], c);
        k.block([x + 0.5, x + 5.4, 8.35, 9.65, 13.5, 13.75], PAPER);
        k.block([x + 1.25, x + 4.65, 8.8, 9.13, 13.75, 13.85], DARK);
    }
    for j in 0..4 {
        let y = 1.1 + j as f32 * 0.8;
        k.block([1.45, 7.2, y, y + 0.18, 2.0, 15.2], DARK);
        k.block([1.7, 6.95, y + 0.18, y + 0.66, 2.2, 15.3], WHITE);
    }
    for x in [8.25, 11.4] {
        k.block([x, x + 2.6, 1.25, 4.9, 2.0, 15.3], BLUE);
        k.block([x + 0.45, x + 2.15, 3.25, 4.35, 15.3, 15.5], PAPER);
    }
}
fn titles(k: &mut Kit<'_>) {
    cabinet(k);
    for i in 0..7 {
        let x = 1.55 + i as f32 * 1.88;
        let h = 3.4 + (i % 3) as f32 * 0.65;
        let c = if i % 2 == 0 { BLUE } else { PURPLE };
        k.block([x, x + 1.62, 6.4, 6.4 + h, 3.0, 14.4], c);
        k.block([x + 0.14, x + 1.48, 6.7, 6.95, 14.4, 14.58], PAPER);
    }
    for x in [1.45, 4.55, 7.65] {
        k.block([x, x + 2.75, 1.1, 5.1, 2.0, 15.25], BLUE);
        k.block([x + 0.4, x + 2.35, 3.8, 4.55, 15.25, 15.45], PAPER);
    }
    k.block([10.8, 14.7, 1.2, 5.0, 2.0, 15.35], DARK);
    k.block([11.05, 14.45, 1.45, 4.75, 15.35, 15.55], OAK);
    k.block([12.1, 13.4, 3.4, 3.7, 15.55, 15.75], GOLD);
}
fn seats(k: &mut Kit<'_>, n: usize) {
    // Existing violet bench/couch row, lower seat height and preserved
    // cutaway. Individual upholstery seams rather than a flat carpet.
    k.block([0.55, 15.45, 0., 0.65, 0.7, 15.3], DARK);
    for x in [0.85, 14.55] {
        k.block([x, x + 0.6, 0.65, 3.3, 1.55, 14.45], OAK);
    }
    k.block([0.5, 15.5, 3.3, 4.1, 0.8, 15.2], OAK);
    k.block([0.65, 15.35, 4.1, 10.4, 1.0, 3.7], OAK);
    k.block([0.5, 15.5, 10.4, 10.9, 0.75, 4.05], GOLD);
    let w = 14.3 / n as f32;
    for i in 0..n {
        let x = 0.85 + i as f32 * w;
        k.block([x, x + w - 0.13, 4.1, 5.15, 3.75, 14.65], PURPLE);
        k.block(
            [x + 0.08, x + w - 0.21, 5.15, 5.34, 4.2, 14.25],
            [0.65, 0.48, 0.63],
        );
        k.block([x, x + w - 0.13, 5.6, 10.15, 3.7, 4.8], PURPLE);
        k.block(
            [x + 0.08, x + w - 0.21, 6.0, 9.8, 4.8, 5.02],
            [0.61, 0.44, 0.59],
        );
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
            0 => upright(&mut k),
            1 => stage_keyboard(&mut k),
            2 => manuscript(&mut k),
            3 => titles(&mut k),
            4 => seats(&mut k, 4),
            _ => seats(&mut k, 2),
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
    fn music_room_exact_stage_furniture_and_encore_passages() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisMusicRoom")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(4, 3), (4, 5), (12, 8), (13, 9), (5, 12), (5, 13), (6, 13)] {
            assert!(!owns(p, x, z));
        }
    }
}
