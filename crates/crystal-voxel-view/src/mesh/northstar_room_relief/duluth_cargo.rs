use super::*;
const OAK: Paint = [0.46, 0.25, 0.15];
const DARK: Paint = [0.14, 0.13, 0.14];
const GOLD: Paint = [0.72, 0.49, 0.25];
const PAPER: Paint = [0.92, 0.86, 0.65];
const TEAL: Paint = [0.27, 0.45, 0.41];
const STEEL: Paint = [0.40, 0.48, 0.43];
const RECTS: [([usize; 4], u16); 7] = [
    ([18, 2, 6, 4], 0),
    ([2, 2, 2, 2], 0x1b),
    ([8, 2, 2, 2], 0x40),
    ([12, 2, 2, 2], 0x42),
    ([12, 6, 2, 2], 0x4b),
    ([14, 6, 2, 2], 0),
    ([18, 8, 4, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthCargoOffice"
        && p.bank == "mn_home_players_house_duluthcargooffice"
        && (p.width, p.height) == (26, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.61, 0.58, 0.47]);
    true
}
fn cabinet(k: &mut Kit<'_>, c: Paint) {
    k.block([0.6, 15.4, 0., 0.7, 0.6, 15.4], DARK);
    k.block([0.85, 15.15, 0.7, 6.0, 0.85, 15.15], c);
    k.block([0.35, 15.65, 6.0, 6.55, 0.35, 15.65], GOLD);
    for x in [1.6, 8.15] {
        k.block([x, x + 6.1, 1.4, 5.3, 15.15, 15.35], DARK);
        k.block([x + 0.3, x + 5.8, 1.7, 5.0, 15.35, 15.55], c);
        k.block([x + 2.15, x + 4., 3.45, 3.8, 15.55, 15.75], GOLD);
    }
}
fn crate_box(k: &mut Kit<'_>, x: f32, z: f32, w: f32, d: f32, y: f32, h: f32) {
    k.block([x, x + w, y, y + h, z, z + d], OAK);
    for a in [0., w - 0.36] {
        k.block([x + a, x + a + 0.36, y, y + h, z + d, z + d + 0.12], GOLD);
    }
    for a in [0., h - 0.36] {
        k.block([x, x + w, y + a, y + a + 0.36, z + d, z + d + 0.14], GOLD);
    }
    for a in [0., w - 0.38] {
        k.block([x + a, x + a + 0.38, y + h, y + h + 0.15, z, z + d], GOLD);
    }
    k.block(
        [
            x + w * 0.28,
            x + w * 0.73,
            y + h,
            y + h + 0.08,
            z + d * 0.29,
            z + d * 0.78,
        ],
        PAPER,
    );
    k.block(
        [
            x + w * 0.3,
            x + w * 0.7,
            y + h * 0.48,
            y + h * 0.73,
            z + d + 0.14,
            z + d + 0.23,
        ],
        PAPER,
    );
}
fn cargo_display(k: &mut Kit<'_>) {
    // Actual wide oak-framed cargo exhibit; three cargo cases and a large
    // ivory dispatch-time clock plus the original ledger rest on its plinth.
    k.block([0.35, 15.65, 0., 1.2, 0.35, 15.65], TEAL);
    k.block([0.55, 15.45, 1.2, 2.1, 0.55, 15.45], OAK);
    for z in [0.8, 14.9] {
        k.block([0.55, 15.45, 2.1, 2.48, z, z + 0.4], GOLD);
    }
    k.block([0.7, 15.3, 2.1, 10.3, 0.65, 1.1], TEAL);
    for x in [0.7, 14.9] {
        k.block([x, x + 0.4, 2.1, 10.3, 1.1, 14.8], OAK);
    }
    k.block([0.5, 15.5, 10.3, 10.65, 0.5, 1.4], GOLD);
    crate_box(k, 1.4, 8.3, 3.5, 5.1, 2.1, 3.15);
    crate_box(k, 1.4, 2.0, 3.5, 5.4, 2.1, 5.95);
    crate_box(k, 5.0, 5.1, 3.1, 6.7, 2.1, 4.15);
    // Raised circular dispatch clock facing forward, dark steel rim,
    // real raised hour ticks and two brass hands.
    let center = [11.5, 7.4];
    let z = 2.2;
    let n = 32;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let pt = |r: f32, t: f32, zz: f32| [center[0] + r * t.cos(), center[1] + r * t.sin(), zz];
        k.face(
            [
                pt(2.65, a, z),
                pt(2.65, b, z),
                pt(2.28, b, z + 0.1),
                pt(2.28, a, z + 0.1),
            ],
            DARK,
        );
        k.face(
            [
                pt(2.28, a, z + 0.1),
                pt(2.28, b, z + 0.1),
                [center[0], center[1], z + 0.11],
                [center[0], center[1], z + 0.11],
            ],
            PAPER,
        );
        if i % 4 == 0 {
            k.face(
                [
                    pt(1.9, a, z + 0.12),
                    pt(2.23, a, z + 0.12),
                    pt(2.23, a + 0.07, z + 0.12),
                    pt(1.9, a + 0.07, z + 0.12),
                ],
                OAK,
            );
        }
    }
    for (a, r) in [(0.7f32, 1.4), (2.1, 1.82)] {
        let e = [center[0] + r * a.cos(), center[1] + r * a.sin(), z + 0.14];
        k.face(
            [
                [center[0] - 0.1, center[1] - 0.1, z + 0.14],
                [e[0] - 0.1, e[1] - 0.1, e[2]],
                [e[0] + 0.1, e[1] + 0.1, e[2]],
                [center[0] + 0.1, center[1] + 0.1, z + 0.14],
            ],
            OAK,
        );
    }
    k.block([9.1, 14.25, 2.1, 2.55, 8.2, 13.3], STEEL);
    k.block([9.55, 13.85, 2.55, 3.45, 8.65, 12.95], PAPER);
    for i in 0..5 {
        let zz = 9.1 + i as f32 * 0.65;
        k.block([10., 13.35, 3.45, 3.5, zz, zz + 0.12], DARK);
    }
}
fn package(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    crate_box(k, 2.9, 2.2, 10.2, 11.2, 6.55, 5.1);
}
fn ledger(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    k.block([2., 14., 6.55, 6.78, 2.6, 12.8], DARK);
    for x in [2.2, 8.15] {
        k.block([x, x + 5.6, 6.78, 7.05, 2.8, 12.55], PAPER);
        for i in 0..6 {
            let z = 3.55 + i as f32 * 1.25;
            k.block([x + 0.5, x + 5.05, 7.05, 7.09, z, z + 0.14], DARK);
        }
    }
    k.block([7.75, 8.15, 6.78, 7.09, 2.8, 12.55], GOLD);
}
fn drawers(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    k.block([1.4, 14.6, 6.55, 11.6, 2.0, 12.9], DARK);
    for x in [1.75, 8.1] {
        k.block([x, x + 6.1, 6.9, 11.2, 12.9, 13.2], OAK);
        k.block([x + 2.1, x + 4., 8.8, 9.1, 13.2, 13.45], GOLD);
    }
}
fn dispatch_files(k: &mut Kit<'_>) {
    cabinet(k, TEAL);
    for (x, c) in [(1.5, TEAL), (8.25, OAK)] {
        k.block([x, x + 6.2, 6.55, 11.75, 2.0, 13.5], c);
        k.block([x + 0.6, x + 5.6, 8.4, 10.4, 13.5, 13.75], PAPER);
        k.block([x + 1.4, x + 4.8, 9.15, 9.5, 13.75, 13.85], DARK);
    }
}
fn lower(k: &mut Kit<'_>) {
    cabinet(k, OAK);
    crate_box(k, 0.9, 2.5, 6.7, 10.4, 6.55, 4.1);
    for (x, c) in [(8.0, TEAL), (11.65, OAK)] {
        k.block([x, x + 3.2, 6.55, 10.8, 2.0, 13.3], c);
        k.block([x + 0.4, x + 2.8, 8.1, 9.5, 13.3, 13.6], PAPER);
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
            0 => cargo_display(&mut k),
            1 | 4 => package(&mut k),
            2 => ledger(&mut k),
            3 => drawers(&mut k),
            5 => dispatch_files(&mut k),
            _ => lower(&mut k),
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
    fn expanded_cargo_office_exact_blocked_furnishings() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthCargoOffice")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            52
        );
        assert!(!owns(p, 16, 4));
        assert!(!owns(p, 5, 5));
        assert!(!owns(p, 8, 11));
    }
}
