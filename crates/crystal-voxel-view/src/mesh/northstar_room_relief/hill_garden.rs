use super::*;
const DARK: Paint = [0.17, 0.18, 0.15];
const WOOD: Paint = [0.50, 0.31, 0.17];
const GOLD: Paint = [0.84, 0.59, 0.29];
const SOIL: Paint = [0.27, 0.18, 0.13];
const CLAY: Paint = [0.68, 0.35, 0.22];
const LEAF: Paint = [0.29, 0.54, 0.25];
const GREEN: Paint = [0.46, 0.65, 0.25];
const LIGHT: Paint = [0.74, 0.84, 0.37];
const PINK: Paint = [0.85, 0.49, 0.66];
const RED: Paint = [0.74, 0.24, 0.19];
const CREAM: Paint = [0.93, 0.83, 0.55];
const STEEL: Paint = [0.62, 0.72, 0.61];
const RECTS: [[usize; 4]; 15] = [
    [2, 2, 2, 2],
    [6, 2, 2, 2],
    [10, 2, 1, 2],
    [11, 2, 1, 2],
    [12, 2, 1, 2],
    [13, 2, 1, 2],
    [16, 2, 1, 2],
    [2, 6, 1, 2],
    [2, 8, 1, 2],
    [9, 6, 1, 2],
    [9, 8, 1, 2],
    [12, 6, 1, 2],
    [13, 6, 1, 2],
    [14, 8, 1, 2],
    [15, 8, 1, 2],
];
const IDS: [u16; 15] = [
    4, 0x41, 0x0a, 0x0a, 0x0a, 0x0a, 0x0a, 0x2c, 0x30, 0x2f, 0x31, 0x0a, 0x0a, 0x0a, 0x0a,
];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthHillGardenHouse"
        && p.bank == "mn_home_house_duluthhillgardenhouse"
        && (p.width, p.height) == (18, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.45, 0.25]);
    true
}
fn cabinet(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 5.8, 0.95, 15.05], WOOD);
    k.block([0.45, 15.55, 5.8, 6.3, 0.55, 15.45], GOLD);
    for y in [1.0, 3.45] {
        k.block([1.2, 14.8, y, y + 2.08, 15.05, 15.45], GOLD);
        k.block([1.6, 14.4, y + 0.3, y + 1.78, 15.45, 15.53], WOOD);
        k.block([6.4, 9.6, y + 0.95, y + 1.28, 15.53, 15.7], DARK);
    }
}
fn planter(k: &mut Kit<'_>, x: f32, z: f32, y: f32, r: f32) {
    k.ring(
        [x, z],
        &[
            (r * 0.7, y, CLAY),
            (r * 0.75, y + 0.3, CLAY),
            (r, y + 2.05, CLAY),
            (r * 1.08, y + 2.14, GOLD),
            (r * 1.08, y + 2.5, CLAY),
            (r * 0.86, y + 2.5, SOIL),
            (r * 0.83, y + 2.31, SOIL),
            (0., y + 2.31, SOIL),
        ],
    );
}
fn foliage(k: &mut Kit<'_>, x: f32, z: f32, y: f32, scale: f32, flower: Option<Paint>) {
    for i in 0..6 {
        let a = std::f32::consts::TAU * i as f32 / 6.0 + 0.28;
        let r = (1.7 + (i % 2) as f32 * 0.65) * scale;
        let v = [a.cos(), a.sin()];
        let cross = [-v[1], v[0]];
        let root = [x, y, z];
        let tip = [
            x + v[0] * r,
            y + (1.5 + (i % 3) as f32 * 0.55) * scale,
            z + v[1] * r,
        ];
        let mid = [x + v[0] * r * 0.6, y + 2.1 * scale, z + v[1] * r * 0.6];
        let s = 0.56 * scale;
        let l = [
            mid[0] + cross[0] * s,
            mid[1] - 0.35 * scale,
            mid[2] + cross[1] * s,
        ];
        let h = [
            mid[0] - cross[0] * s,
            mid[1] - 0.35 * scale,
            mid[2] - cross[1] * s,
        ];
        k.face([root, l, mid, mid], LEAF);
        k.face([l, tip, mid, mid], GREEN);
        k.face([root, mid, h, h], GREEN);
        k.face([mid, tip, h, h], LIGHT);
    }
    if let Some(c) = flower {
        for (i, d) in [-0.9, 0.15, 0.92].into_iter().enumerate() {
            let a = x + d * scale;
            let b = z + (i % 2) as f32 * 0.55;
            let top = y + (2.7 + (i % 2) as f32 * 0.5) * scale;
            k.block([a - 0.1, a + 0.1, y, top, b - 0.1, b + 0.1], LEAF);
            for j in 0..5 {
                let a2 = std::f32::consts::TAU * j as f32 / 5.;
                let p = |r: f32, dy: f32, ang: f32| {
                    [
                        a + ang.cos() * r * scale,
                        top + dy * scale,
                        b + ang.sin() * r * scale,
                    ]
                };
                let t = p(0.75, 0.32, a2);
                k.face(
                    [
                        p(0.1, 0., a2),
                        p(0.58, 0.16, a2 + 0.35),
                        t,
                        p(0.58, 0.16, a2 - 0.35),
                    ],
                    c,
                );
            }
            k.block(
                [
                    a - 0.18 * scale,
                    a + 0.18 * scale,
                    top,
                    top + 0.23 * scale,
                    b - 0.18 * scale,
                    b + 0.18 * scale,
                ],
                CREAM,
            );
        }
    }
}
fn specimen(k: &mut Kit<'_>, flower: Option<Paint>) {
    cabinet(k);
    planter(k, 8., 7.6, 6.3, 4.2);
    foliage(k, 8., 7.6, 8.6, 1.45, flower);
}
fn trough(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([0.8, 15.2, 6.3, 6.85, 1.3, 12.8], CLAY);
    k.block([1.0, 1.5, 6.85, 9.0, 1.3, 12.8], CLAY);
    k.block([14.5, 15.0, 6.85, 9., 1.3, 12.8], CLAY);
    for z in [1.3, 12.3] {
        k.block([1.5, 14.5, 6.85, 9., z, z + 0.5], CLAY);
    }
    k.block([1.5, 14.5, 6.85, 8.3, 1.8, 12.3], SOIL);
    for (x, c) in [(3.5, RED), (8., PINK), (12.4, CREAM)] {
        foliage(k, x, 7.0, 8.3, 0.95, Some(c));
    }
}
fn small_shelf(k: &mut Kit<'_>) {
    cabinet(k);
    planter(k, 4.3, 7.4, 6.3, 2.4);
    foliage(k, 4.3, 7.4, 8.6, 0.9, Some(PINK));
    planter(k, 11.3, 7.4, 6.3, 2.4);
    foliage(k, 11.3, 7.4, 8.6, 0.95, None);
}
fn tool(k: &mut Kit<'_>) {
    cabinet(k);
    k.block([1.05, 14.95, 6.3, 6.65, 1.05, 14.95], GREEN);
    let p = |x: f32, z: f32, y: f32| [x, 6.65 + y, z];
    k.face(
        [
            p(5.0, 11.7, 0.13),
            p(5.65, 12.1, 0.13),
            p(10.8, 4.3, 0.13),
            p(10.15, 3.9, 0.13),
        ],
        WOOD,
    );
    k.face(
        [
            p(3.3, 13.6, 0.22),
            p(5.5, 14.2, 0.22),
            p(7.2, 11.15, 0.35),
            p(4.8, 10.1, 0.35),
        ],
        STEEL,
    );
    k.face(
        [
            p(3.3, 13.6, 0.22),
            p(2.85, 12.2, 0.16),
            p(4.8, 10.1, 0.35),
            p(4.8, 10.1, 0.35),
        ],
        STEEL,
    );
    k.block([9.65, 11.7, 6.68, 7.13, 3.7, 4.95], GOLD);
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
            0 => trough(&mut k),
            1 => small_shelf(&mut k),
            2 | 5 | 11 | 13 => specimen(&mut k, None),
            3 | 6 | 7 => specimen(&mut k, Some(PINK)),
            4 | 9 | 14 => specimen(&mut k, Some(RED)),
            _ => tool(&mut k),
        };
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hill_garden_exact_fixtures_keep_aisles() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthHillGardenHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            34
        );
        for (x, z) in [
            (6, 11),
            (7, 11),
            (5, 2),
            (9, 2),
            (8, 7),
            (8, 8),
            (3, 8),
            (14, 3),
            (15, 3),
            (16, 4),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
