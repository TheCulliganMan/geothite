use super::*;
const DARK: Paint = [0.12, 0.13, 0.16];
const OAK: Paint = [0.48, 0.26, 0.14];
const GOLD: Paint = [0.78, 0.50, 0.24];
const PAPER: Paint = [0.94, 0.86, 0.65];
const BLUE: Paint = [0.28, 0.46, 0.68];
const GREEN: Paint = [0.25, 0.46, 0.27];
const ROSE: Paint = [0.65, 0.39, 0.51];
const RECTS: [[usize; 4]; 8] = [
    [0, 1, 2, 1],
    [6, 1, 2, 1],
    [0, 2, 2, 2],
    [7, 2, 1, 2],
    [2, 4, 2, 1],
    [7, 4, 1, 2],
    [0, 6, 1, 2],
    [7, 6, 1, 2],
];
const IDS: [u16; 8] = [4, 0x1a, 0x41, 7, 0x2d, 7, 6, 7];
fn source(p: &Plan) -> bool {
    p.map == "MnRochesterCameraHouse"
        && p.bank == "mn_home_house_minneapolisbookbinder"
        && (p.width, p.height) == (8, 8)
        && RECTS.iter().zip(IDS).all(|(&[x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
fn camera(k: &mut Kit<'_>, x: f32, y: f32, z: f32) {
    let first = k.mesh.solid.positions.len();
    k.block([x - 2.6, x + 2.6, y, y + 2.55, z - 1.55, z + 1.55], DARK);
    k.block(
        [x - 2.45, x + 2.45, y + 1.9, y + 2.8, z - 1.45, z + 1.45],
        GREEN,
    );
    k.block(
        [x - 0.75, x + 0.85, y + 2.8, y + 3.6, z - 0.95, z + 0.6],
        DARK,
    );
    k.block(
        [x - 0.45, x + 0.55, y + 3.0, y + 3.45, z + 0.6, z + 0.73],
        BLUE,
    );
    // Lens barrel extends towards the observer. Circular faceted rims
    // and aperture dark recess, with a visible tinted optical centre.
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 12.;
        let p = |a: f32, r: f32, d: f32| [x + 0.2 + r * a.cos(), y + 1.4 + r * a.sin(), z + d];
        k.face(
            [
                p(a, 1.15, 1.55),
                p(b, 1.15, 1.55),
                p(b, 1.02, 2.7),
                p(a, 1.02, 2.7),
            ],
            GREEN,
        );
        k.face(
            [
                p(a, 1.02, 2.7),
                p(b, 1.02, 2.7),
                p(b, 0.68, 2.72),
                p(a, 0.68, 2.72),
            ],
            DARK,
        );
        k.face(
            [
                p(a, 0.68, 2.72),
                p(b, 0.68, 2.72),
                [x + 0.2, y + 1.4, z + 2.74],
                [x + 0.2, y + 1.4, z + 2.74],
            ],
            BLUE,
        );
    }
    k.block(
        [x - 2.15, x - 1.45, y + 2.3, y + 2.86, z - 0.55, z + 0.4],
        GOLD,
    );
    let pivot = k.point([x,y,z]);
    for vertex in &mut k.mesh.solid.positions[first..] {
        for (coord, center) in vertex.iter_mut().zip(pivot) {
            *coord = center + (*coord - center) * 0.78;
        }
    }
}
fn cabinet(k: &mut Kit<'_>, wall: bool) {
    k.block([0.55, 15.45, 0., 0.65, 0.65, 15.35], DARK);
    k.block([0.75, 15.25, 0.65, 5.8, 0.85, 15.15], OAK);
    k.block([0.4, 15.6, 5.8, 6.3, 0.5, 15.5], GOLD);
    for i in 0..7 {
        let x = 1.2 + i as f32 * 1.05;
        k.block(
            [x, x + 0.88, 1.1, 4.3 + (i % 3) as f32 * 0.32, 15.15, 15.35],
            if i % 2 == 0 { BLUE } else { ROSE },
        );
    }
    k.block([9.1, 14.65, 1.2, 5.2, 15.15, 15.40], PAPER);
    for x in [10., 12.4] {
        k.block([x, x + 0.8, 1.65, 4.8, 15.4, 15.47], OAK);
    }
    if wall {
        k.block([0.7, 15.3, 6.3, 14., 0.85, 1.7], OAK);
        k.block([0.4, 15.6, 14., 14.45, 0.55, 2.0], GOLD);
    }
}
fn photo(k: &mut Kit<'_>, x: f32, y: f32, z: f32) {
    k.block([x - 2.8, x + 2.8, y, y + 5.25, z, z + 0.6], GOLD);
    k.block(
        [x - 2.45, x + 2.45, y + 0.35, y + 4.9, z + 0.6, z + 0.77],
        ROSE,
    );
    k.block(
        [x - 0.8, x + 0.8, y + 2.5, y + 4.5, z + 0.77, z + 0.88],
        PAPER,
    );
    k.face(
        [
            [x - 1.65, y + 0.6, z + 0.88],
            [x + 1.65, y + 0.6, z + 0.88],
            [x + 0.75, y + 2.75, z + 0.88],
            [x - 0.75, y + 2.75, z + 0.88],
        ],
        PAPER,
    );
}
fn rear_camera(k: &mut Kit<'_>) {
    cabinet(k, true);
    photo(k, 4., 7.5, 1.7);
    k.block([8.5, 15.0, 9.0, 9.45, 1.7, 7.2], GOLD);
    camera(k, 11.8, 9.45, 4.5);
}
fn rear_portrait(k: &mut Kit<'_>) {
    cabinet(k, true);
    photo(k, 4.5, 7.5, 1.7);
    // The sitter's red ribbon, pinned to the family portrait.
    for sign in [-1., 1.] {
        let scarlet = [0.84, 0.028, 0.04];
        let x = 5.8 + sign * 0.8;
        k.block([x - 0.6, x + 0.6, 11.8, 13.5, 2.7, 3.4], scarlet);
        let a = 5.8 + sign * 0.45;
        k.block([a - 0.22, a + 0.22, 9.5, 12.4, 2.8, 3.1], scarlet);
    }
    k.block([5.55, 6.05, 12.2, 13., 3.1, 3.65], GOLD);
    k.ring(
        [11.8, 3.4],
        &[
            (1.3, 6.3, DARK),
            (1.65, 6.55, GOLD),
            (0.9, 8.3, PAPER),
            (1.2, 8.6, GOLD),
            (0., 8.6, GOLD),
        ],
    );
}
fn archive(k: &mut Kit<'_>) {
    cabinet(k, true);
    photo(k, 4.0, 7.5, 1.7);
    // Actual miniature house display.
    k.block([8.5, 15.15, 8.2, 8.65, 1.7, 7.8], GOLD);
    k.block([9.0, 14.55, 8.65, 11.2, 2.3, 7.2], PAPER);
    k.face(
        [
            [8.65, 11.2, 2.0],
            [11.8, 13.2, 2.0],
            [11.8, 13.2, 7.5],
            [8.65, 11.2, 7.5],
        ],
        ROSE,
    );
    k.face(
        [
            [11.8, 13.2, 2.0],
            [14.9, 11.2, 2.0],
            [14.9, 11.2, 7.5],
            [11.8, 13.2, 7.5],
        ],
        OAK,
    );
    k.face(
        [
            [8.65, 11.2, 7.5],
            [14.9, 11.2, 7.5],
            [11.8, 13.2, 7.5],
            [11.8, 13.2, 7.5],
        ],
        ROSE,
    );
    k.block([11.2, 12.5, 8.65, 10.25, 7.2, 7.38], DARK);
}
fn berth(k: &mut Kit<'_>) {
    k.block([0.65, 15.35, 0., 0.6, 0.7, 15.3], DARK);
    k.block([0.85, 15.15, 0.6, 3.85, 0.9, 15.1], OAK);
    k.block([0.75, 15.25, 3.85, 5.05, 0.8, 15.2], PAPER);
    k.block([1.6, 14.4, 5.05, 5.85, 1.2, 5.1], PAPER);
    k.block([1.0, 15.0, 5.05, 5.5, 5.4, 14.75], ROSE);
    for x in [4.5, 10.8] {
        for z in [7.4, 11.6] {
            k.block([x - 1.0, x + 1.0, 5.5, 5.6, z - 1.08, z + 1.08], PAPER);
        }
    }
}
fn table(k: &mut Kit<'_>) {
    for x in [1.3, 14.7] {
        for z in [1.3, 14.7] {
            k.block([x - 0.4, x + 0.4, 0., 4.6, z - 0.4, z + 0.4], OAK);
        }
    }
    k.block([0.45, 15.55, 4.6, 5.2, 0.4, 15.6], GOLD);
    k.block([0.8, 15.2, 5.2, 5.48, 0.8, 15.2], PAPER);
    for x in [1.7, 4.4] {
        k.block([x, x + 2.6, 5.48, 5.74, 2.8, 10.4], PAPER);
        for z in [4.0, 5.25, 6.5, 7.75, 9.0] {
            k.block([x + 0.28, x + 2.28, 5.74, 5.78, z, z + 0.24], ROSE);
        }
    }
    k.block([4.28, 4.46, 5.74, 5.98, 2.8, 10.4], OAK);
    camera(k, 11.3, 5.48, 7.6);
}
fn easel(k: &mut Kit<'_>) {
    cabinet(k, false);
    for (x, z) in [(2.7, 3.2), (13.3, 3.2), (8.0, 13.2)] {
        k.block([x - 0.32, x + 0.32, 6.3, 12.6, z - 0.32, z + 0.32], OAK);
    }
    k.face(
        [
            [1.8, 7.8, 10.1],
            [14.2, 7.8, 10.1],
            [14.2, 14.6, 4.1],
            [1.8, 14.6, 4.1],
        ],
        GOLD,
    );
    k.face(
        [
            [2.5, 8.15, 9.9],
            [13.5, 8.15, 9.9],
            [13.5, 14.25, 4.45],
            [2.5, 14.25, 4.45],
        ],
        BLUE,
    );
    k.face(
        [
            [2.7, 8.6, 9.55],
            [13.3, 8.6, 9.55],
            [13.3, 10.45, 7.90],
            [2.7, 10.45, 7.90],
        ],
        GREEN,
    );
    k.face(
        [
            [3.0, 10.45, 7.9],
            [8.0, 10.45, 7.9],
            [5.5, 13.3, 5.38],
            [5.5, 13.3, 5.38],
        ],
        PAPER,
    );
}
fn entry(k: &mut Kit<'_>, lamp: bool) {
    cabinet(k, false);
    if lamp {
        k.ring(
            [8., 5.0],
            &[
                (1.9, 6.3, DARK),
                (1.9, 6.57, GOLD),
                (0.3, 6.7, GOLD),
                (0.3, 10.35, GOLD),
                (2.75, 10.35, GOLD),
                (1.35, 13.0, PAPER),
                (0., 13., PAPER),
            ],
        );
    } else {
        for x in [5.3, 8.5] {
            k.block([x - 1.0, x + 1.0, 6.3, 7.1, 3., 8.7], DARK);
            k.block([x - 1.0, x + 1.0, 7.1, 10.9, 3.1, 6.5], OAK);
            k.block([x - 1.0, x + 1.0, 10.9, 11.2, 3.0, 6.6], GOLD);
        }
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
            0 => rear_camera(&mut k),
            1 => rear_portrait(&mut k),
            2 => archive(&mut k),
            3 => berth(&mut k),
            4 => table(&mut k),
            5 => easel(&mut k),
            6 => entry(&mut k, false),
            _ => entry(&mut k, true),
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
    fn actual_camera_house_workbench_and_gallery_clear() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnRochesterCameraHouse")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            18
        );
        for (x, z) in [
            (4, 4),
            (2, 7),
            (3, 7),
            (2, 5),
            (3, 5),
            (4, 2),
            (5, 2),
            (4, 3),
            (5, 3),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
