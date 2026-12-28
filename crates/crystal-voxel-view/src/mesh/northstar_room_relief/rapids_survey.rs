use super::*;
const OAK: Paint = [0.52, 0.32, 0.18];
const DARK: Paint = [0.14, 0.12, 0.12];
const GOLD: Paint = [0.75, 0.48, 0.25];
const PAPER: Paint = [0.91, 0.84, 0.61];
const BLUE: Paint = [0.25, 0.43, 0.55];
const TEAL: Paint = [0.24, 0.46, 0.41];
const LAKE: Paint = [0.36, 0.64, 0.74];
const RED: Paint = [0.59, 0.31, 0.23];
const RECTS: [([usize; 4], u16); 10] = [
    ([6, 2, 2, 2], 4),
    ([16, 2, 2, 2], 4),
    ([6, 4, 2, 2], 0x45),
    ([16, 4, 2, 2], 0x14),
    ([16, 6, 2, 2], 0x46),
    ([18, 6, 2, 1], 0x53),
    ([6, 8, 2, 2], 4),
    ([16, 8, 2, 2], 4),
    ([6, 12, 2, 2], 4),
    ([16, 12, 2, 2], 4),
];
fn source(p: &Plan) -> bool {
    p.map == "MnGrandRapidsSurveyDepot"
        && p.bank == "mn_echo_depot"
        && (p.width, p.height) == (24, 20)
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
fn drawers(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.7, 0.7, 15.3], DARK);
    k.block([0.9, 15.1, 0.7, 5.6, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 5.6, 6.1, 0.45, 15.55], GOLD);
    for x in [1.55, 8.1] {
        k.block([x, x + 6.3, 1.35, 4.95, 15.1, 15.34], DARK);
        k.block([x + 0.3, x + 6., 1.65, 4.65, 15.34, 15.54], OAK);
        k.block([x + 2.05, x + 4.25, 3.35, 3.65, 15.54, 15.76], GOLD);
    }
}
fn books(k: &mut Kit<'_>, variant: usize) {
    drawers(k);
    k.block([0.9, 15.1, 6.1, 12.4, 1.25, 2.05], DARK);
    for x in [0.8, 14.8] {
        k.block([x, x + 0.4, 6.1, 12.4, 2.05, 14.8], OAK);
    }
    k.block([0.5, 15.5, 12.4, 12.95, 0.75, 15.0], GOLD);
    for i in 0..9 {
        let x = 1.35 + i as f32 * 1.48;
        let h = 3.8 + ((i + variant * 2) % 3) as f32 * 0.65;
        let c = if (i + variant) % 4 == 2 { TEAL } else { BLUE };
        k.block([x, x + 1.3, 6.1, 6.1 + h, 5.0, 14.4], c);
        k.block([x + 0.12, x + 1.18, 6.3, 6.52, 14.4, 14.52], GOLD);
        k.block([x + 0.12, x + 1.18, 5.6 + h, 5.82 + h, 14.4, 14.52], PAPER);
    }
}
fn ledgers(k: &mut Kit<'_>, note: bool) {
    drawers(k);
    k.block([0.9, 15.1, 6.1, 11.95, 1.2, 2.0], DARK);
    for x in [0.8, 14.8] {
        k.block([x, x + 0.4, 6.1, 11.95, 2.0, 14.8], OAK);
    }
    k.block([0.5, 15.5, 11.95, 12.5, 0.6, 15.0], GOLD);
    for (i, x) in [1.55, 8.15].iter().enumerate() {
        for j in 0..3 {
            let y = 6.1 + j as f32 * 1.45;
            k.block([*x, *x + 6.1, y, y + 0.23, 2.3, 14.2], BLUE);
            k.block(
                [*x + 0.25, *x + 5.85, y + 0.23, y + 0.99, 2.55, 13.95],
                PAPER,
            );
            k.block(
                [*x, *x + 6.1, y + 0.99, y + 1.2, 2.3, 14.2],
                if i % 2 == 0 { TEAL } else { OAK },
            );
            k.block(
                [*x + 0.6, *x + 2.45, y + 0.34, y + 0.88, 13.95, 14.33],
                GOLD,
            );
        }
    }
    if note {
        // The habitat archive interaction stays exactly on the original
        // readable stacked folios; a thin physical handwritten page marks it.
        k.block([8.6, 13.85, 10.2, 10.36, 3.6, 10.8], PAPER);
        for i in 0..4 {
            let z = 4.25 + i as f32 * 1.25;
            k.block([9., 13.35, 10.36, 10.40, z, z + 0.12], DARK);
        }
    }
}
fn receiver(k: &mut Kit<'_>) {
    drawers(k);
    k.block([0.95, 15.05, 6.1, 12.95, 1.9, 13.25], DARK);
    k.block([1.3, 14.7, 6.45, 12.6, 13.25, 13.55], BLUE);
    k.block([2.0, 7.6, 9.7, 11.9, 13.55, 13.72], GOLD);
    k.block([2.35, 7.25, 10.02, 11.6, 13.72, 13.84], PAPER);
    for i in 0..5 {
        let x = 2.7 + i as f32 * 0.9;
        k.block([x, x + 0.18, 10.35, 11.28, 13.84, 13.93], DARK);
    }
    for x in [2.2, 5.35] {
        k.block([x, x + 1.45, 7.2, 8.6, 13.55, 14.02], GOLD);
    }
    for i in 0..3 {
        let y = 7.4 + i as f32 * 1.25;
        k.block([8.6, 14.0, y, y + 0.35, 13.55, 13.85], DARK);
    }
    k.block([12.6, 12.96, 12.95, 15.6, 2.4, 2.9], DARK);
    k.block([12.45, 13.1, 15.6, 15.9, 2.2, 3.1], GOLD);
}
fn lake_map(k: &mut Kit<'_>) {
    k.block([0.5, 15.5, 0., 14.0, 1.0, 2.5], DARK);
    k.block([0.65, 15.35, 5.3, 13.7, 2.5, 2.95], GOLD);
    k.block([1.1, 14.9, 5.75, 13.25, 2.95, 3.2], LAKE);
    let shore = [
        (1.2, 8.),
        (3.1, 8.8),
        (5.0, 9.1),
        (6.6, 10.5),
        (8.4, 10.0),
        (10.25, 11.3),
        (12.0, 11.0),
        (14.8, 12.2),
    ];
    for p in shore.windows(2) {
        let (a, b) = p[0];
        let (c, d) = p[1];
        k.face(
            [
                [a, b, 3.24],
                [c, d, 3.24],
                [c, 13.22, 3.24],
                [a, 13.22, 3.24],
            ],
            PAPER,
        );
    }
    for (x, y) in [(3.1, 9.3), (6.8, 11.1), (10.5, 11.85), (13.8, 12.45)] {
        k.block([x - 0.15, x + 0.15, y - 0.15, y + 0.15, 3.24, 3.42], DARK);
    }
}
fn bulletin(k: &mut Kit<'_>) {
    // Actual mid-room timber notice stand: three paper sheets pinned to
    // the face and a sturdy feet/edge, not a false walkable sign location.
    k.block([0.65, 15.35, 0., 0.65, 1.0, 14.9], DARK);
    k.block([1.4, 2.2, 0.65, 11.2, 4.75, 10.8], OAK);
    k.block([13.8, 14.6, 0.65, 11.2, 4.75, 10.8], OAK);
    k.block([0.65, 15.35, 2.0, 13.2, 3.0, 4.9], OAK);
    k.block([1.15, 14.85, 2.55, 12.65, 4.9, 5.2], DARK);
    for (x, y, w, h) in [
        (2., 7.2, 5.1, 4.8),
        (8.15, 8.8, 5.25, 3.0),
        (5.8, 3.6, 5.1, 4.2),
    ] {
        k.block([x, x + w, y, y + h, 5.2, 5.37], PAPER);
        k.block(
            [
                x + w * 0.48,
                x + w * 0.55,
                y + h - 0.27,
                y + h - 0.05,
                5.37,
                5.52,
            ],
            GOLD,
        );
        for i in 0..3 {
            let yy = y + 0.6 + i as f32 * (h - 1.25) / 3.;
            k.block([x + 0.38, x + w - 0.42, yy, yy + 0.12, 5.37, 5.45], RED);
        }
    }
    k.block([0.45, 15.55, 13.2, 13.65, 2.75, 5.45], GOLD);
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
            0 | 1 | 7 | 8 | 9 => books(&mut k, i),
            2 => ledgers(&mut k, true),
            3 => ledgers(&mut k, false),
            4 => receiver(&mut k),
            5 => lake_map(&mut k),
            _ => bulletin(&mut k),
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
    fn exact_survey_archive_read_and_entrance_unobstructed() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnGrandRapidsSurveyDepot")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            38
        );
        assert!(owns(p, 7, 5));
        for (x, z) in [(12, 17), (12, 19), (13, 19), (18, 7), (7, 6), (8, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
