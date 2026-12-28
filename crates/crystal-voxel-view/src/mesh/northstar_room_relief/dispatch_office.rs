use super::*;
const STEEL: Paint = [0.25, 0.35, 0.45];
const DARK: Paint = [0.075, 0.13, 0.20];
const EDGE: Paint = [0.48, 0.57, 0.63];
const BLUE: Paint = [0.055, 0.19, 0.28];
const CYAN: Paint = [0.32, 0.86, 0.92];
const PALE: Paint = [0.69, 0.82, 0.81];
const AMBER: Paint = [0.9, 0.62, 0.26];
const RECTS: [[usize; 4]; 5] = [
    [2, 2, 2, 2],
    [6, 2, 2, 2],
    [2, 8, 2, 2],
    [2, 10, 2, 2],
    [14, 12, 4, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisDispatchOffice"
        && p.bank == "mn_northstar_holding"
        && (p.width, p.height) == (20, 16)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0b, b'M'))))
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
    k.block([0., 16., 0., 0.07, 0., 16.], STEEL);
    true
}
fn rack(k: &mut Kit<'_>) {
    k.block([0.7, 15.3, 0., 0.9, 0.9, 15.1], DARK);
    k.block([1.0, 15.0, 0.9, 12.5, 1.2, 14.7], STEEL);
    k.block([0.7, 15.3, 12.5, 13.1, 0.9, 15.1], EDGE);
    // Actual source three blue lateral drawers with gold index tabs.
    for i in 0..3 {
        let y = 1.55 + i as f32 * 3.53;
        k.block([1.55, 14.45, y, y + 3.05, 14.7, 14.88], DARK);
        k.block([1.83, 14.17, y + 0.22, y + 2.83, 14.88, 15.09], STEEL);
        k.block([2.5, 4.1, y + 1.2, y + 1.9, 15.09, 15.3], AMBER);
        k.block([7.3, 10.4, y + 0.85, y + 1.17, 15.09, 15.32], EDGE);
        k.block([7.55, 10.15, y + 1.17, y + 1.55, 15.09, 15.19], DARK);
    }
    for z in [3.0, 7.6, 12.2] {
        k.block([1.2, 14.8, 13.1, 13.19, z, z + 0.13], DARK);
    }
}
fn console(k: &mut Kit<'_>, wide: bool) {
    k.block([0.55, 15.45, 0., 0.8, 0.65, 15.35], DARK);
    k.block([0.9, 15.1, 0.8, 4.5, 1., 15.], STEEL);
    // Original industrial waveform scope, sloped toward the approaching
    // player. Screen and actual keypad are physically inset, no full tile decal.
    let y = |z: f32| 13.0 - z * 0.53;
    let v = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    k.face(
        [
            v(0.95, 1.05, 0.),
            v(0.95, 14.95, 0.),
            v(15.05, 14.95, 0.),
            v(15.05, 1.05, 0.),
        ],
        EDGE,
    );
    for x in [0.95, 15.05] {
        let mut q = [
            [x, 4.5, 1.05],
            [x, 4.5, 14.95],
            v(x, 14.95, 0.),
            v(x, 1.05, 0.),
        ];
        if x > 8. {
            q.reverse()
        }
        k.face(q, STEEL);
    }
    k.block([0.95, 15.05, 4.5, 12.44, 1.05, 1.25], STEEL);
    k.face(
        [
            v(1.4, 1.7, 0.035),
            v(1.4, 11.0, 0.035),
            v(14.6, 11.0, 0.035),
            v(14.6, 1.7, 0.035),
        ],
        DARK,
    );
    k.face(
        [
            v(1.95, 2.25, 0.07),
            v(1.95, 10.4, 0.07),
            v(14.05, 10.4, 0.07),
            v(14.05, 2.25, 0.07),
        ],
        BLUE,
    );
    for x in [3.2, 5.4, 7.6, 9.8, 12.0] {
        k.face(
            [
                v(x, 2.5, 0.085),
                v(x, 10.1, 0.085),
                v(x + 0.035, 10.1, 0.085),
                v(x + 0.035, 2.5, 0.085),
            ],
            [0.09, 0.30, 0.36],
        );
    }
    for z in [4.1, 6.2, 8.3] {
        k.face(
            [
                v(2.15, z, 0.085),
                v(2.15, z + 0.035, 0.085),
                v(13.85, z + 0.035, 0.085),
                v(13.85, z, 0.085),
            ],
            [0.09, 0.30, 0.36],
        );
    }
    let path: [[f32; 2]; 9] = if wide {
        [
            [2.3, 6.3],
            [5.2, 6.3],
            [5.7, 4.0],
            [6.8, 7.9],
            [7.3, 6.3],
            [9.2, 6.3],
            [10.0, 4.75],
            [11.1, 6.3],
            [13.6, 6.3],
        ]
    } else {
        [
            [2.3, 6.3],
            [4.15, 6.3],
            [4.9, 3.8],
            [5.85, 8.8],
            [6.55, 6.3],
            [8.1, 6.3],
            [9.0, 4.5],
            [10.0, 6.3],
            [13.6, 6.3],
        ]
    };
    for pair in path.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let dx = b[0] - a[0];
        let dz = b[1] - a[1];
        let l = (dx * dx + dz * dz).sqrt();
        let n = [-dz / l * 0.11, dx / l * 0.11];
        k.face(
            [
                v(a[0] - n[0], a[1] - n[1], 0.11),
                v(a[0] + n[0], a[1] + n[1], 0.11),
                v(b[0] + n[0], b[1] + n[1], 0.11),
                v(b[0] - n[0], b[1] - n[1], 0.11),
            ],
            CYAN,
        );
    }
    for i in 0..2 {
        for j in 0..4 {
            let x = 2.4 + j as f32 * 1.14;
            let z = 11.7 + i as f32 * 0.92;
            k.block([x, x + 0.79, y(z) - 0.12, y(z) + 0.29, z, z + 0.6], PALE);
        }
    }
    for i in 0..3 {
        let x = 10.5 + i as f32 * 1.12;
        let z = 12.95;
        k.block(
            [x, x + 0.70, y(z) - 0.2, y(z) + 0.34, z, z + 0.64],
            if i == 0 { CYAN } else { DARK },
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
        let Some(group) = link::group(mesh, g, plots, b'M', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        if i == 2 {
            rack(&mut k)
        } else {
            console(&mut k, i == 4)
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
    fn dispatch_equipment_preserves_actual_switch_evidence_and_ellis_gate() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisDispatchOffice")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        for (x, z) in [(4, 2), (5, 3), (8, 10), (9, 11), (12, 6), (12, 7)] {
            assert!(!owns(p, x, z));
        }
    }
}
