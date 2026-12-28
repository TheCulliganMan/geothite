use super::*;
const OAK: Paint = [0.51, 0.29, 0.17];
const DARK: Paint = [0.16, 0.11, 0.11];
const BRASS: Paint = [0.74, 0.49, 0.25];
const PAPER: Paint = [0.91, 0.83, 0.61];
const INK: Paint = [0.16, 0.24, 0.36];
const IRON: Paint = [0.33, 0.35, 0.36];
const RECTS: [[usize; 4]; 7] = [
    [8, 0, 2, 2],
    [10, 0, 2, 2],
    [12, 0, 2, 2],
    [14, 0, 2, 2],
    [8, 4, 2, 2],
    [10, 4, 2, 2],
    [14, 4, 2, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisPrintShop"
        && p.bank == "mn_home_house_minneapolisprintshop"
        && (p.width, p.height) == (16, 8)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0a, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.71, 0.57, 0.42]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.8, 15.2, 0., 0.6, 0.8, 15.2], DARK);
    k.block([0.9, 15.1, 0.6, 5.6, 0.9, 15.1], OAK);
    k.block([0.45, 15.55, 5.6, 6.1, 0.45, 15.55], BRASS);
    for x in [1.6, 8.15] {
        k.block([x, x + 6.1, 1.3, 4.8, 15.1, 15.35], DARK);
        k.block([x + 0.25, x + 5.85, 1.6, 4.5, 15.35, 15.55], OAK);
        k.block([x + 2.1, x + 4.0, 3.1, 3.4, 15.55, 15.77], BRASS);
    }
}
fn press(k: &mut Kit<'_>) {
    // The source depicts two joined upright platen mechanisms; screw,
    // cross-head, open throat, paper beds and heavy feet all remain visible.
    for x in [0.7, 8.15] {
        k.block([x, x + 7.15, 0., 0.75, 1.3, 14.7], DARK);
        for a in [0.45, 5.95] {
            k.block([x + a, x + a + 0.8, 0.75, 11.9, 2.0, 13.65], IRON);
            k.block([x + a - 0.1, x + a + 0.9, 10.95, 12.05, 1.6, 14.0], BRASS);
        }
        k.block([x + 0.1, x + 7.05, 9.9, 11.1, 2.0, 13.65], IRON);
        k.block([x + 1.0, x + 6.2, 2.6, 3.25, 2.6, 13.0], BRASS);
        k.block([x + 1.25, x + 5.9, 3.25, 3.42, 3.0, 12.7], PAPER);
        k.block([x + 0.9, x + 6.25, 6.9, 7.55, 2.8, 13.2], DARK);
        k.block([x + 3.1, x + 4.05, 7.55, 13.65, 7.1, 8.9], IRON);
        for i in 0..6 {
            let y = 8. + i as f32 * 0.88;
            k.block([x + 2.95, x + 4.2, y, y + 0.18, 6.95, 9.05], BRASS);
        }
        k.block([x + 0.8, x + 6.4, 13.25, 13.72, 7.55, 8.45], DARK);
        for a in [0.55, 6.4] {
            k.ring(
                [x + a, 8.],
                &[
                    (0.35, 13.2, BRASS),
                    (0.43, 13.48, BRASS),
                    (0.34, 13.84, DARK),
                    (0., 13.84, DARK),
                ],
            );
        }
    }
}
fn sheets(k: &mut Kit<'_>, x: f32, z: f32) {
    for i in 0..5 {
        let n = i as f32 * 0.07;
        k.block(
            [x + n, x + 5.8 - n, 6.1 + n, 6.17 + n, z + n, z + 7.2 - n],
            if i % 2 == 0 {
                PAPER
            } else {
                [0.78, 0.70, 0.53]
            },
        );
    }
    for i in 0..4 {
        let zz = z + 1.2 + i as f32 * 1.2;
        k.block([x + 0.8, x + 4.7, 6.51, 6.55, zz, zz + 0.12], INK);
    }
}
fn folio(k: &mut Kit<'_>, x: f32, z: f32) {
    k.block([x, x + 7.0, 6.1, 6.25, z, z + 7.1], DARK);
    for s in [0., 3.55] {
        k.block(
            [x + s + 0.16, x + s + 3.35, 6.25, 6.48, z + 0.2, z + 6.9],
            PAPER,
        );
        for i in 0..5 {
            let zz = z + 1. + i as f32 * 1.04;
            k.block([x + s + 0.55, x + s + 2.9, 6.48, 6.52, zz, zz + 0.12], INK);
        }
    }
    k.block([x + 3.35, x + 3.55, 6.25, 6.52, z + 0.15, z + 6.95], BRASS);
}
fn archives(k: &mut Kit<'_>) {
    cabinet(k);
    for x in [1.4, 8.3] {
        k.block([x, x + 6.2, 6.1, 11.6, 2.0, 13.5], DARK);
        k.block([x + 0.35, x + 5.85, 6.4, 11.25, 13.5, 13.95], OAK);
        k.block([x + 1.25, x + 4.95, 8.15, 9.8, 13.95, 14.15], PAPER);
        k.block([x + 1.65, x + 4.55, 8.6, 9.35, 14.15, 14.25], INK);
    }
}
fn tools(k: &mut Kit<'_>) {
    cabinet(k);
    k.ring(
        [4., 6.8],
        &[
            (1.8, 6.1, INK),
            (2., 6.4, INK),
            (1.9, 8.2, INK),
            (1.15, 8.55, IRON),
            (1.15, 9.15, DARK),
            (0., 9.15, DARK),
        ],
    );
    k.block([8.0, 14.3, 6.1, 6.45, 3.2, 12.7], PAPER);
    for (x, z, c) in [
        (9.05, 5., INK),
        (12., 5.7, BRASS),
        (10.5, 9.2, [0.52, 0.27, 0.22]),
    ] {
        k.ring(
            [x, z],
            &[
                (0.65, 6.45, DARK),
                (0.72, 6.56, c),
                (0.48, 6.65, c),
                (0., 6.65, c),
            ],
        );
    }
}
fn copy(k: &mut Kit<'_>) {
    cabinet(k);
    sheets(k, 1.6, 3.);
    folio(k, 7.3, 5.);
}
fn bound(k: &mut Kit<'_>) {
    cabinet(k);
    folio(k, 1.3, 3.);
    k.ring(
        [12., 11.9],
        &[
            (0.85, 6.1, DARK),
            (0.9, 6.25, INK),
            (0.65, 7.45, INK),
            (0., 7.45, DARK),
        ],
    );
    k.face(
        [
            [11.9, 7.35, 11.9],
            [12.25, 7.35, 12.05],
            [14.1, 10.0, 4.3],
            [13.7, 10.0, 4.15],
        ],
        PAPER,
    );
    k.face(
        [
            [13.7, 10.0, 4.15],
            [14.1, 10.0, 4.3],
            [12.5, 10.4, 2.2],
            [12.05, 10.4, 2.15],
        ],
        PAPER,
    );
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
            0 => press(&mut k),
            1 => archives(&mut k),
            2 => {
                cabinet(&mut k);
                sheets(&mut k, 1.4, 3.);
                sheets(&mut k, 8.0, 4.);
            }
            3 => {
                cabinet(&mut k);
                folio(&mut k, 4., 4.);
            }
            4 => copy(&mut k),
            5 => bound(&mut k),
            _ => tools(&mut k),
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
    fn precisely_owned_print_workshop_and_aisles() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisPrintShop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 8, 1));
        assert!(!owns(p, 8, 2));
        assert!(!owns(p, 13, 4));
        assert!(!owns(p, 2, 7));
    }
}
