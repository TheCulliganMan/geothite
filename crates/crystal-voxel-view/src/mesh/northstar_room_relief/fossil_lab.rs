//! Actual Rochester fossil-revival lab equipment. Each instrument is one
//! physical assembly inside the exact painted, blocked 2x2 movement cells;
//! native actors and their walking corridor remain at original support height.
use super::*;

const DARK: Paint = [0.075, 0.12, 0.15];
const STEEL: Paint = [0.34, 0.49, 0.51];
const PALE: Paint = [0.68, 0.79, 0.75];
const TEAL: Paint = [0.16, 0.40, 0.43];
const GLASS: Paint = [0.31, 0.63, 0.62];
const SCREEN: Paint = [0.065, 0.20, 0.27];
const LIME: Paint = [0.68, 0.95, 0.75];
const OAK: Paint = [0.46, 0.30, 0.15];
const SAND: Paint = [0.76, 0.63, 0.41];
const AMBER: Paint = [0.72, 0.49, 0.24];
const PAPER: Paint = [0.92, 0.85, 0.64];
const WALK: Paint = [0.59, 0.65, 0.59];
const INLAY: Paint = [0.32, 0.47, 0.43];

const GROUPS: [(&str, [usize; 4]); 6] = [
    ("ammonite", [0, 6, 2, 2]),
    ("strata", [8, 6, 2, 2]),
    ("microscope", [10, 2, 2, 2]),
    ("spectrometer", [12, 2, 2, 2]),
    ("revival", [14, 2, 2, 2]),
    ("chart", [14, 6, 2, 2]),
];

fn mine(p: &Plan) -> bool {
    p.map == "MnRochesterFossilLab"
}
fn paint(k: &mut Kit<'_>, start: usize) {
    k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
}

pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !mine(p) {
        return false;
    }
    let start = k.mesh.solid.positions.len();
    match k.plot.role {
        b'q' => {
            // Flush terrazzo inlay and continuous outside seams: never raise
            // player support or introduce a physical gate.
            k.block([0., 16., -0.01, 0.018, 0., 16.], WALK);
            let (x, z) = (k.plot.x, k.plot.z);
            if x == 4 {
                k.block([0., 0.34, 0.018, 0.028, 0., 16.], INLAY);
            }
            if x == 5 && z > 5 {
                k.block([15.66, 16., 0.018, 0.028, 0., 16.], INLAY);
            }
            if z == 4 {
                k.block([0., 16., 0.018, 0.028, 0., 0.34], INLAY);
            }
            if z == 5 && x >= 6 {
                k.block([0., 16., 0.018, 0.028, 15.66, 16.], INLAY);
            }
            if x == 13 && z <= 5 {
                k.block([15.66, 16., 0.018, 0.028, 0., 16.], INLAY);
            }
        }
        b'D' => {
            // Local support always survives a crop. Complete devices below
            // replace the old partly-rendered expedition props.
            let old_cabinet = k.plot.z >= 6;
            let h = if old_cabinet { 4.6 } else { 5.25 };
            let body = if old_cabinet { OAK } else { TEAL };
            let top = if old_cabinet { SAND } else { PALE };
            k.block([0.25, 15.75, 0., 0.62, 0.35, 15.65], DARK);
            k.block([0.36, 15.64, 0.62, h - 0.34, 0.45, 15.55], body);
            k.block([0., 16., h - 0.34, h, 0., 16.], top);
            if k.plot.z % 2 == 1 {
                for j in 0..2 {
                    let x = 0.75 + 7.65 * j as f32;
                    k.block([x, x + 6.9, 1.12, h - 0.64, 15.55, 15.7], body);
                    k.block(
                        [x + 1.8, x + 5.1, h - 1.65, h - 1.35, 15.71, 15.96],
                        if old_cabinet { AMBER } else { PALE },
                    );
                }
            }
            k.mesh
                .solid
                .cutaway_ranges
                .push(start..k.mesh.solid.positions.len());
        }
        _ => return false,
    }
    paint(k, start);
    true
}

// A real curved section drawn as a succession of connected solid ribbon
// quads; used for the fossil spiral (not a billboard icon).
fn coil(k: &mut Kit<'_>, center: [f32; 3], radius: f32) {
    let [cx, cy, cz] = center;
    let n = 32;
    let v = |i: usize, side: f32, h: f32| {
        let a = i as f32 / n as f32 * std::f32::consts::TAU * 1.7;
        let r = radius * (1. - i as f32 / (n + 7) as f32) + side;
        [cx + r * a.cos(), cy + h, cz + r * a.sin()]
    };
    for i in 0..n {
        k.face(
            [
                v(i, -0.28, 0.4),
                v(i, 0.28, 0.4),
                v(i + 1, 0.28, 0.4),
                v(i + 1, -0.28, 0.4),
            ],
            PAPER,
        );
        k.face(
            [
                v(i, 0.28, 0.),
                v(i + 1, 0.28, 0.),
                v(i + 1, 0.28, 0.4),
                v(i, 0.28, 0.4),
            ],
            AMBER,
        );
    }
}

fn specimen(k: &mut Kit<'_>, spiral: bool) {
    // Drawers beneath a glass-fronted framed cabinet. The pale inset is a
    // specimen bed, and the three clear edge courses read as enclosure.
    k.block([0.65, 15.35, 4.6, 4.92, 0.9, 14.9], AMBER);
    k.block([1.2, 14.8, 4.92, 5.18, 1.5, 14.3], SAND);
    for x in [0.8, 14.65] {
        k.block([x, x + 0.55, 5.18, 9.8, 1.2, 14.4], OAK);
    }
    k.block([1.35, 14.65, 9.55, 9.95, 1.2, 2.1], AMBER);
    k.block([1.35, 14.65, 9.55, 9.95, 13.55, 14.4], AMBER);
    k.block([1.4, 14.6, 5.18, 9.45, 1.3, 1.55], GLASS);
    if spiral {
        k.ring(
            [8., 8.],
            &[
                (3.15, 5.18, OAK),
                (3.4, 5.54, SAND),
                (2.8, 6.0, AMBER),
                (0., 6.12, SAND),
            ],
        );
        coil(k, [8., 6.17, 8.], 2.7);
    } else {
        for (i, x) in [3.2, 6.5, 10.0, 12.4].into_iter().enumerate() {
            let w = 1.2 + 0.17 * i as f32;
            let z = 5.2 + ((i * 3) % 5) as f32;
            let h = 0.4 + (i % 3) as f32 * 0.3;
            k.ring(
                [x, z],
                &[
                    (w, 5.18, OAK),
                    (w, 5.45 + h, SAND),
                    (w * 0.7, 5.8 + h, AMBER),
                    (0., 6.1 + h, PAPER),
                ],
            );
        }
    }
    k.block([6., 10., 5.2, 5.45, 12.1, 13.2], PAPER);
}
fn microscope(k: &mut Kit<'_>) {
    // Bent optical arm, separate stage and two lens barrels in depth.
    k.block([2.3, 12.8, 5.25, 6.0, 3., 12.7], DARK);
    k.block([3.1, 8.2, 6., 6.65, 4.1, 11.1], STEEL);
    k.block([8.25, 10.0, 6.05, 12.6, 5.0, 8.8], PALE);
    k.block([4.8, 9.5, 11.9, 13.0, 5.0, 8.8], PALE);
    k.ring(
        [5.4, 6.9],
        &[
            (0.86, 9.7, DARK),
            (1.0, 10.1, STEEL),
            (0.85, 12.4, TEAL),
            (0.85, 13.6, DARK),
            (0., 13.8, SCREEN),
        ],
    );
    k.ring([5.4, 6.9], &[(0.55, 8.5, DARK), (0.66, 9.65, STEEL)]);
    k.block([3.8, 7.1, 7.25, 7.75, 5.4, 8.8], DARK);
    k.block([5., 6.1, 7.77, 7.93, 6.2, 7.7], GLASS);
    k.block([11.1, 13.6, 5.3, 6.1, 4.1, 8.8], PALE);
    k.block([11.35, 12.0, 6.1, 6.65, 5., 6.2], AMBER);
    k.block([12.5, 13.15, 6.1, 6.65, 7., 8.2], AMBER);
}
fn spectrometer(k: &mut Kit<'_>) {
    k.block([1.4, 14.6, 5.25, 9.3, 2.2, 10.1], STEEL);
    k.block([2.1, 13.9, 9.3, 13.4, 2.6, 5.6], DARK);
    k.block([2.7, 13.3, 10., 12.95, 5.6, 5.78], SCREEN);
    let seq = [11.05, 11.05, 12.30, 10.55, 11.87, 11.02, 11.02, 11.55];
    for i in 0..seq.len() - 1 {
        let x = 3.2 + i as f32 * 1.3;
        k.face(
            [
                [x, seq[i], 5.82],
                [x + 1.3, seq[i + 1], 5.82],
                [x + 1.3, seq[i + 1] + 0.14, 5.82],
                [x, seq[i] + 0.14, 5.82],
            ],
            LIME,
        );
    }
    k.block([2.0, 11.5, 9.35, 9.57, 6.2, 9.0], PALE);
    for z in [6.5, 7.45, 8.4] {
        for x in [2.5, 3.8, 5.1, 6.4, 7.7, 9.0] {
            k.block([x, x + 0.8, 9.57, 9.72, z, z + 0.58], DARK);
        }
    }
    k.ring(
        [12.6, 7.7],
        &[
            (0.8, 9.3, TEAL),
            (0.9, 9.5, PALE),
            (0.74, 10.0, STEEL),
            (0., 10.1, PALE),
        ],
    );
}
fn revival(k: &mut Kit<'_>) {
    for x in [4.15, 11.85] {
        // Twin visibly separate cylindrical chamber bodies, front lens/fossil
        // and rear feed columns, rather than two printed clock faces.
        k.ring(
            [x, 7.7],
            &[
                (2.7, 5.25, DARK),
                (2.8, 5.85, STEEL),
                (2.5, 6.3, PALE),
                (2.5, 9.75, TEAL),
                (2.2, 10.7, GLASS),
                (1.8, 11.35, PALE),
                (0., 11.55, STEEL),
            ],
        );
        k.block([x - 1.55, x + 1.55, 6.8, 9.45, 10.15, 10.35], GLASS);
        k.ring(
            [x, 10.26],
            &[
                (0.75, 7.5, AMBER),
                (0.95, 7.9, PAPER),
                (0.65, 8.7, AMBER),
                (0., 8.95, PAPER),
            ],
        );
        k.block([x - 1.05, x + 1.05, 5.5, 6.55, 10.2, 11.8], DARK);
        k.block([x - 0.58, x + 0.58, 5.82, 6.22, 11.81, 11.94], LIME);
        k.block([x - 0.22, x + 0.22, 11.35, 12.7, 7.52, 7.88], PALE);
    }
}
fn chart(k: &mut Kit<'_>) {
    k.block([1.0, 15., 4.6, 13.3, 2.0, 3.25], OAK);
    k.block([1.6, 14.4, 5.1, 12.7, 3.25, 3.45], PAPER);
    for (i, y) in [6.0, 8.3, 10.5].into_iter().enumerate() {
        let dy = [0.1, 0.45, -0.25, 0.35];
        for j in 0..3 {
            let x = 2.1 + j as f32 * 3.6;
            k.face(
                [
                    [x, y + dy[j], 3.47],
                    [x + 3.6, y + dy[j + 1], 3.47],
                    [x + 3.6, y + dy[j + 1] + 0.54, 3.47],
                    [x, y + dy[j] + 0.54, 3.47],
                ],
                if i == 1 { AMBER } else { SAND },
            );
        }
    }
    for x in [1.5, 14.0] {
        k.block([x, x + 0.5, 4.95, 13., 3.44, 3.6], AMBER);
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !mine(p) {
        return;
    }
    for (kind, rect) in GROUPS {
        let Some(pp) = link::group(mesh, g, plots, b'D', rect) else {
            continue;
        };
        let s = mesh.solid.positions.len();
        let mut k = link::model(mesh, g, &pp, finish(&p.style));
        match kind {
            "ammonite" => specimen(&mut k, true),
            "strata" => specimen(&mut k, false),
            "microscope" => microscope(&mut k),
            "spectrometer" => spectrometer(&mut k),
            "revival" => revival(&mut k),
            _ => chart(&mut k),
        }
        paint(&mut k, s);
        k.mesh
            .solid
            .cutaway_ranges
            .push(s..k.mesh.solid.positions.len());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_fossil_lab_native_source_and_role_counts() {
        let p = plans().iter().find(|p| mine(p)).unwrap();
        assert_eq!(
            (p.width, p.height, p.bank.as_str()),
            (18, 10, "mn_echo_fossil")
        );
        let mut count = 0;
        for (_, [x, z, w, h]) in GROUPS {
            for y in z..z + h {
                for xx in x..x + w {
                    assert_eq!(p.role(xx, y), b'D');
                    count += 1;
                }
            }
        }
        assert_eq!(count, 24);
        assert_eq!(
            (0..p.height)
                .flat_map(|y| (0..p.width).map(move |x| (x, y)))
                .filter(|&(x, y)| p.role(x, y) == b'q')
                .count(),
            26
        );
        for xy in [(3, 4), (7, 6), (4, 9), (5, 9)] {
            assert_eq!(p.role(xy.0, xy.1), b'.');
        }
        assert_eq!(p.cell(10, 2), Some((0, b'D')));
    }
}
