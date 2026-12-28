use super::*;
const OAK: Paint = [0.50, 0.30, 0.18];
const DARK: Paint = [0.15, 0.13, 0.14];
const GOLD: Paint = [0.85, 0.58, 0.24];
const IVORY: Paint = [0.95, 0.87, 0.64];
const BLUE: Paint = [0.32, 0.57, 0.68];
const STEEL: Paint = [0.22, 0.36, 0.44];
const RED: Paint = [0.67, 0.21, 0.16];
const GREEN: Paint = [0.23, 0.46, 0.34];
const RECTS: [([usize; 4], u16); 9] = [
    ([2, 2, 2, 2], 0x0b),
    ([4, 2, 2, 2], 0x0b),
    ([6, 2, 2, 1], 0x52),
    ([8, 2, 4, 1], 0x52),
    ([12, 2, 2, 1], 0x52),
    ([2, 8, 2, 2], 0x0b),
    ([16, 8, 2, 2], 0x0b),
    ([2, 10, 2, 2], 0x0b),
    ([16, 10, 2, 2], 0x0b),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisBattleClub"
        && p.bank == "underground"
        && (p.width, p.height) == (20, 16)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.49, 0.30]);
    true
}
fn locker_row(k: &mut Kit<'_>, x: f32, count: usize) {
    for i in 0..count {
        let a = x + i as f32 * 3.5;
        k.block([a, a + 3.35, 0., 0.7, 1., 14.6], DARK);
        k.block([a + 0.1, a + 3.25, 0.7, 11.8, 1.2, 14.35], STEEL);
        k.block([a + 0.32, a + 3.03, 1.1, 11.45, 14.35, 14.55], BLUE);
        for j in 0..4 {
            let y = 8.55 + j as f32 * 0.56;
            k.block([a + 0.7, a + 2.65, y, y + 0.16, 14.55, 14.67], DARK);
        }
        k.block([a + 2.28, a + 2.72, 4.2, 5.1, 14.55, 14.83], IVORY);
    }
}
fn clock_locker(k: &mut Kit<'_>) {
    locker_row(k, 8.35, 2);
    k.block([0.75, 8.05, 0., 11.8, 1.2, 5.0], OAK);
    let c = [4.4, 7.0];
    let n = 24;
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        let p = |r: f32, t: f32, z: f32| [c[0] + r * t.cos(), c[1] + r * t.sin(), z];
        k.face(
            [
                p(3.25, a, 5.),
                p(3.25, b, 5.),
                p(2.82, b, 5.25),
                p(2.82, a, 5.25),
            ],
            GOLD,
        );
        k.face(
            [
                p(2.82, a, 5.25),
                p(2.82, b, 5.25),
                [c[0], c[1], 5.27],
                [c[0], c[1], 5.27],
            ],
            IVORY,
        );
    }
    k.block([4.28, 4.52, 7.0, 9.12, 5.27, 5.42], DARK);
    k.block([4.4, 6.12, 6.86, 7.1, 5.27, 5.45], DARK);
}
fn rear_window(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 14., 0.3, 5.2], OAK);
    k.block([0.65, 15.35, 7.3, 13.7, 5.2, 5.6], STEEL);
    for x in [1., 8.15] {
        k.block([x, x + 6.7, 7.65, 13.35, 5.6, 5.8], BLUE);
        k.face(
            [
                [x + 0.3, 8., 5.83],
                [x + 5.9, 13.1, 5.83],
                [x + 4.7, 13.1, 5.83],
                [x + 0.3, 9.4, 5.83],
            ],
            IVORY,
        );
    }
    k.block([0.5, 15.5, 13.7, 14.25, 4.9, 5.95], GOLD);
    k.block([0.5, 15.5, 7.0, 7.4, 4.9, 5.95], GOLD);
}
fn sign(k: &mut Kit<'_>) {
    k.block([0., 16., 0., 14.2, 0.3, 4.2], OAK);
    k.block([0.45, 15.55, 7.1, 13.8, 4.2, 4.7], GOLD);
    k.block([0.75, 15.25, 7.48, 13.42, 4.7, 4.95], RED);
    let letters = [
        [0b010, 0b101, 0b111, 0b101, 0b101],
        [0b110, 0b101, 0b110, 0b101, 0b101],
        [0b111, 0b100, 0b110, 0b100, 0b111],
        [0b101, 0b111, 0b111, 0b111, 0b101],
        [0b010, 0b101, 0b111, 0b101, 0b101],
    ];
    for (i, l) in letters.iter().enumerate() {
        for (r, row) in l.iter().enumerate() {
            for j in 0..3 {
                if row & (1 << (2 - j)) != 0 {
                    let x = 2.05 + i as f32 * 2.45 + j as f32 * 0.59;
                    let y = 12.36 - r as f32 * 0.88;
                    k.block([x, x + 0.56, y - 0.82, y, 4.95, 5.08], IVORY);
                }
            }
        }
    }
    for x in [1.3, 14.15] {
        k.block([x, x + 0.25, 8.9, 12.2, 4.95, 5.1], IVORY);
        k.block([x - 0.28, x + 0.53, 10.3, 10.8, 4.95, 5.1], IVORY);
    }
}
fn trophy_case(k: &mut Kit<'_>, medal: bool) {
    k.block([0.75, 15.25, 0., 0.65, 0.65, 15.35], DARK);
    k.block([0.9, 15.1, 0.65, 4.6, 0.85, 15.15], OAK);
    k.block([0.45, 15.55, 4.6, 5.15, 0.45, 15.55], GOLD);
    k.block([1.4, 14.6, 1.3, 3.95, 15.15, 15.35], DARK);
    k.block([1.75, 14.25, 1.6, 3.65, 15.35, 15.55], OAK);
    k.block([6.75, 9.25, 2.55, 2.85, 15.55, 15.8], GOLD);
    for x in [0.85, 14.65] {
        k.block([x, x + 0.5, 5.15, 14.1, 1.2, 14.8], GOLD);
    }
    k.block([1.15, 14.85, 5.15, 14.1, 1.1, 1.65], GREEN);
    k.block([0.6, 15.4, 14.1, 14.6, 0.85, 14.95], GOLD);
    if medal {
        k.block([3.4, 12.6, 5.15, 5.75, 4.0, 11.7], DARK);
        let c = [8., 9.95];
        let z = 4.1;
        for i in 0..24 {
            let a = i as f32 * std::f32::consts::TAU / 24.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 24.;
            let p = |r: f32, t: f32, zz: f32| [c[0] + r * t.cos(), c[1] + r * t.sin(), zz];
            k.face(
                [
                    p(3.3, a, z),
                    p(3.3, b, z),
                    p(2.6, b, z + 0.2),
                    p(2.6, a, z + 0.2),
                ],
                GOLD,
            );
            k.face(
                [
                    p(2.6, a, z + 0.2),
                    p(2.6, b, z + 0.2),
                    [c[0], c[1], z + 0.21],
                    [c[0], c[1], z + 0.21],
                ],
                IVORY,
            );
        }
        k.block([7.65, 8.35, 8.1, 11.8, 4.32, 4.46], GOLD);
        k.block([6.4, 9.6, 9.6, 10.3, 4.32, 4.46], GOLD);
    } else {
        k.ring(
            [8., 8.],
            &[
                (3.15, 5.15, DARK),
                (3.15, 5.65, GOLD),
                (1.9, 5.95, GOLD),
                (0.67, 6.2, GOLD),
                (0.67, 8.4, GOLD),
                (1.05, 8.65, GOLD),
                (2.55, 10.25, GOLD),
                (3.55, 12.45, GOLD),
                (3.55, 12.72, IVORY),
                (2.9, 12.72, GOLD),
                (2.25, 11.0, DARK),
                (0., 11.0, DARK),
            ],
        );
        for side in [-1., 1.] {
            let x = 8. + side * 3.3;
            let x2 = 8. + side * 4.65;
            k.block([x2 - 0.28, x2 + 0.28, 9.6, 12.0, 7.6, 8.4], GOLD);
            k.block([x.min(x2), x.max(x2), 11.7, 12.2, 7.6, 8.4], GOLD);
            k.block([x.min(x2), x.max(x2), 9.6, 10.1, 7.6, 8.4], GOLD);
        }
    }
    // Clear sides are left truly open; no opaque glass slab hides awards.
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
            0 | 7 | 8 => locker_row(&mut k, 1., 4),
            1 => clock_locker(&mut k),
            2 | 4 => rear_window(&mut k),
            3 => sign(&mut k),
            5 => trophy_case(&mut k, false),
            _ => trophy_case(&mut k, true),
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
    fn original_arena_awards_sign_and_clear_court() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisBattleClub")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            32
        );
        for z in 6..13 {
            for x in 6..14 {
                assert!(!owns(p, x, z));
            }
        }
        for (x, z) in [(10, 15), (11, 15), (10, 14), (8, 3), (12, 3)] {
            assert!(!owns(p, x, z));
        }
    }
}
