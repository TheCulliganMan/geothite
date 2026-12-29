use super::*;
const DARK: Paint = [0.14, 0.19, 0.22];
const WOOD: Paint = [0.48, 0.27, 0.15];
const GOLD: Paint = [0.82, 0.61, 0.31];
const LINEN: Paint = [0.95, 0.91, 0.74];
const BLUE: Paint = [0.28, 0.59, 0.76];
const NAVY: Paint = [0.21, 0.35, 0.48];
const GREEN: Paint = [0.28, 0.46, 0.32];
const RED: Paint = [0.74, 0.32, 0.28];
const PURPLE: Paint = [0.45, 0.33, 0.58];
const ORANGE: Paint = [0.85, 0.5, 0.18];
const RECTS: [[usize; 4]; 13] = [
    [6, 2, 2, 2],
    [10, 2, 2, 1],
    [2, 4, 1, 2],
    [6, 4, 1, 2],
    [12, 4, 1, 2],
    [2, 8, 1, 2],
    [6, 8, 1, 2],
    [12, 8, 1, 2],
    [2, 12, 2, 2],
    [6, 12, 2, 2],
    [10, 12, 2, 2],
    [4, 14, 2, 2],
    [8, 14, 2, 2],
];
const IDS: [u16; 13] = [0x1b, 5, 0x1c, 0x42, 0x45, 0x49, 0x4b, 0x4e, 0, 0, 0, 0, 0];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthHillsideHostel2F"
        && p.bank == "mn_home_players_house_duluthhillsidehostel2f"
        && (p.width, p.height) == (16, 20)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((IDS[n], b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.25]);
    true
}
fn bed(k: &mut Kit<'_>, cloth: Paint, double: bool) {
    // Original six narrow berths and four broad blue beds. Keep
    // posts, stuffed mattress and quilt wholly on blocked bed tiles.
    for x in [1.15, 14.85] {
        for z in [0.9, 15.1] {
            k.block([x - 0.43, x + 0.43, 0., 4.4, z - 0.43, z + 0.43], WOOD);
        }
    }
    k.block([0.85, 15.15, 1.65, 2.8, 0.65, 15.35], WOOD);
    k.block([0.85, 15.15, 2.8, 3.15, 0.75, 15.25], GOLD);
    k.block([1.15, 14.85, 3.15, 4.15, 1.0, 15.0], LINEN);
    k.block([0.75, 15.25, 3.15, 7.8, 0.55, 1.6], NAVY);
    k.block([1.1, 14.9, 7.8, 8.3, 0.55, 1.6], GOLD);
    for (start, end) in if double {
        vec![(1.7, 7.65), (8.35, 14.3)]
    } else {
        vec![(2.05, 13.95)]
    } {
        k.block([start + 0.4, end - 0.4, 4.15, 4.50, 1.9, 5.3], LINEN);
        k.block([start, end, 4.42, 5.02, 2.2, 5.0], LINEN);
        k.block(
            [start + 0.45, end - 0.45, 5.02, 5.19, 2.6, 4.6],
            [1.0, 0.97, 0.87],
        );
    }
    k.block([1.15, 14.85, 4.15, 4.77, 5.7, 14.85], cloth);
    k.block([1.15, 14.85, 4.77, 4.92, 5.75, 6.42], LINEN);
    k.block([1.15, 14.85, 4.77, 4.92, 13.95, 14.65], LINEN);
    for x in [1.35, 14.1] {
        k.block([x, x + 0.55, 4.77, 4.89, 6.5, 13.95], LINEN);
    }
    // Small stitched diamond motifs on the real quilt, not a flat graphic.
    for x in if double {
        vec![3.5, 6.5, 9.5, 12.5]
    } else {
        vec![5.2, 10.8]
    } {
        for z in [8.25, 11.8] {
            k.face(
                [
                    [x - 1.1, 4.80, z],
                    [x, 4.80, z + 1.12],
                    [x + 1.1, 4.80, z],
                    [x, 4.80, z - 1.12],
                ],
                LINEN,
            );
            k.face(
                [
                    [x - 0.48, 4.81, z],
                    [x, 4.81, z + 0.5],
                    [x + 0.48, 4.81, z],
                    [x, 4.81, z - 0.5],
                ],
                cloth,
            );
        }
    }
}
fn locker(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.85, 0.7, 15.2], DARK);
    k.block([0.85, 15.15, 0.85, 13.55, 1.0, 14.8], NAVY);
    for i in 0..5 {
        let x = 1.2 + i as f32 * 2.76;
        for y in [1.2, 7.25] {
            k.block([x, x + 2.45, y, y + 5.65, 14.8, 15.16], [0.36, 0.43, 0.47]);
            k.block([x + 0.22, x + 2.23, y + 0.4, y + 5.25, 15.16, 15.25], NAVY);
            for a in [3.2, 3.62, 4.04] {
                k.block([x + 0.4, x + 1.95, y + a, y + a + 0.14, 15.25, 15.34], DARK);
            }
            k.block([x + 1.82, x + 2.17, y + 1.2, y + 1.85, 15.25, 15.57], GOLD);
        }
    }
    k.block([0.7, 15.3, 13.55, 14.15, 0.7, 15.25], DARK);
}
fn shelf(k: &mut Kit<'_>) {
    k.block([0.8, 15.2, 0., 5.7, 0.8, 15.2], WOOD);
    k.block([0.45, 15.55, 5.7, 6.25, 0.45, 15.55], GOLD);
    for x in [1.25, 8.25] {
        k.block([x, x + 6.5, 0.6, 5.25, 15.2, 15.45], GOLD);
        k.block([x + 2.5, x + 4., 3.2, 3.55, 15.45, 15.7], DARK);
    }
    for z in [2.5, 7.3] {
        for (x, c) in [(2.25, BLUE), (8.6, LINEN)] {
            k.block([x, x + 5.05, 6.25, 7.45, z, z + 3.8], c);
            k.block([x + 0.3, x + 4.75, 7.45, 7.65, z + 0.35, z + 3.45], LINEN);
        }
    }
}
fn rack(k: &mut Kit<'_>) {
    k.block([0.8, 15.2, 0., 6.1, 0.8, 15.2], WOOD);
    k.block([0.45, 15.55, 6.1, 6.65, 0.45, 15.55], GOLD);
    k.block([1.1, 14.9, 6.65, 14.4, 0.85, 1.7], WOOD);
    k.block([1.1, 14.9, 13.4, 14.4, 1.65, 3.35], GOLD);
    for (x, c) in [(4.3, LINEN), (8.15, GREEN), (12.2, RED)] {
        k.block([x - 0.3, x + 0.3, 12.7, 13.4, 2.2, 2.85], GOLD);
        k.block([x - 1.3, x + 1.3, 8.1, 12.7, 1.9, 3.2], c);
    }
    for (x, c) in [(4.85, GREEN), (10.9, RED)] {
        k.ring(
            [x, 9.5],
            &[
                (1.7, 6.65, DARK),
                (2.55, 7.25, c),
                (2.45, 8.55, c),
                (1.9, 8.9, LINEN),
                (0., 8.9, LINEN),
            ],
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
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => shelf(&mut k),
            1 => rack(&mut k),
            2 => bed(&mut k, GREEN, false),
            3 => bed(&mut k, RED, false),
            5 => bed(&mut k, PURPLE, false),
            6 => bed(&mut k, ORANGE, false),
            4 | 7 => bed(&mut k, BLUE, false),
            10 => locker(&mut k),
            _ => bed(&mut k, BLUE, true),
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
    fn actual_rest_wing_bunks_locker_and_read() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthHillsideHostel2F")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            38
        );
        assert!(owns(p, 2, 13));
        for (x, z) in [
            (3, 2),
            (6, 14),
            (4, 2),
            (8, 2),
            (12, 2),
            (7, 5),
            (13, 5),
            (10, 14),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
