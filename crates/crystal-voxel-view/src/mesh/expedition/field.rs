//! Fieldwork equipment, specimen cases and panoramic windows. Each piece is
//! anchored in one blocked square of a survey room's own illustrated sheet.

use std::f32::consts::TAU;

use super::{Model, Paint, Site};

const INK: Paint = [0.022, 0.046, 0.076];
const SLATE: Paint = [0.073, 0.149, 0.201];
const MINT: Paint = [0.33, 0.91, 0.79];
const PAPER: Paint = [0.93, 0.85, 0.62];
const OAK: Paint = [0.54, 0.24, 0.092];
const BARK: Paint = [0.16, 0.058, 0.043];
const BRASS: Paint = [0.91, 0.51, 0.119];
const VERMILION: Paint = [0.88, 0.093, 0.032];
const PORCELAIN: Paint = [0.74, 0.85, 0.81];

#[derive(Clone, Copy)]
enum Station {
    Brainerd,
    Boundary,
    Marais,
    Rochester,
}

impl Station {
    fn colors(self) -> (Paint, Paint, Paint) {
        match self {
            Self::Brainerd => ([0.035, 0.216, 0.14], OAK, BRASS),
            Self::Boundary => ([0.37, 0.106, 0.049], BARK, MINT),
            Self::Marais => ([0.023, 0.188, 0.286], PORCELAIN, VERMILION),
            Self::Rochester => ([0.051, 0.224, 0.238], PAPER, BRASS),
        }
    }
}

pub(super) fn build(m: &mut Model, s: Site) {
    use Station::{Boundary, Brainerd, Marais, Rochester};

    let station = match s.atlas {
        "mn_echo_ranger" => Brainerd,
        "mn_echo_shelter" => Boundary,
        "mn_echo_marais" => Marais,
        "mn_echo_fossil" => Rochester,
        _ => return,
    };
    // The wall graphics are laid out in continuous 32px courses. In the two
    // large rooms several different windows reuse the same metatile.
    if s.q < 2 {
        match (station, s.x) {
            (Rochester, 0 | 1) => {
                case(m, station);
                mounted_fossil(m, 8., 10.5, s.x == 0);
            }
            (Marais, 0) => {
                case(m, station);
                flotation_ring(m);
            }
            (Marais, 1..=3) | (Brainerd | Boundary, 12 | 13) => {
                receiver(m, station, s.x == 1 || s.x == 12);
            }
            (Rochester | Brainerd | Boundary, 2 | 3) => chart(m, station, s.q == 0),
            _ => window(m, station, s.x, s.q == 0),
        }
        return;
    }

    counter(m, station);
    match (station, s.x) {
        (Brainerd | Boundary, 2) | (Rochester, 8) => notebook(m),
        (Brainerd | Boundary, 3) => pencils(m),
        (Brainerd | Boundary, 4) => sounder(m),
        (Brainerd, 5) => lantern(m),
        (Boundary, 5) | (Rochester, 9) => samples(m),
        (Rochester, 6) => mounted_fossil(m, 7.5, 8., false),
        (Rochester, 7) => calipers(m),
        (Marais, 6 | 7) => {
            m.print([1., 1., 15., 14.], [0., 1., 16., 14.], 7.56);
            // Brass chart weights and a compass at the edge of the chart.
            if s.x == 6 {
                m.taper([3., 7.55, 11.], 2.25, 2.25, 0.68, 10, BRASS);
                m.taper([3., 8.23, 11.], 1.81, 1.81, 0.17, 10, PAPER);
                m.rod([2.3, 8.49, 12.3], [3.7, 8.49, 9.7], 0.27, VERMILION);
            } else {
                m.rod([14., 8.34, 1.6], [14., 8.34, 13.4], 0.84, PAPER);
                for z in [2.3, 12.3] {
                    m.rod([14., 8.34, z], [14., 8.34, z + 0.42], 0.95, BRASS);
                }
            }
        }
        (Marais, 8) => cable_drum(m),
        _ => lantern(m),
    }
}

fn window(m: &mut Model, station: Station, x: i32, west: bool) {
    let (body, edge, accent) = station.colors();
    m.block([8., 11.7, 2.5], [16., 23.4, 5.], body);
    m.block([8., 1.3, 3.], [16., 2.6, 6.], INK);
    for (y, h, depth, paint) in [
        (5.3, 1.3, 7.8, edge),
        (6.07, 0.24, 7.3, accent),
        (22.4, 1.3, 6.8, edge),
        (23.6, 1.1, 7.7, body),
    ] {
        m.block([8., y, depth / 2.], [16., h, depth], paint);
    }
    let (left, right, jamb) = if west {
        (0.8, 16., 0.4)
    } else {
        (0., 15.2, 15.6)
    };
    m.panel(
        [0., 0., 16., 16.],
        [
            [left, 21.9, 5.1],
            [left, 6.1, 5.1],
            [right, 6.1, 5.1],
            [right, 21.9, 5.1],
        ],
    );
    m.block([jamb, 14., 5.68], [0.8, 16., 1.5], edge);
    m.block([jamb, 14., 6.46], [0.28, 16., 0.12], accent);
    // Stagger sill pots so that the painted lake stays visible behind them.
    if x == 4 || x == 11 {
        let cx = if west { 4. } else { 12. };
        m.block([cx, 5.28, 8.4], [7.4, 1.36, 6.4], edge);
        m.taper([cx, 5.96, 8.6], 1.83, 2.49, 3.02, 8, VERMILION);
        m.taper([cx, 8.98, 8.6], 2.7, 2.7, 0.65, 8, PAPER);
        m.taper([cx, 9.63, 8.6], 2.34, 2.34, 0.1, 8, BARK);
        for (dx, height, dz, color) in [
            (-2.7, 13.8, 0.4, [0.083, 0.329, 0.071]),
            (0.7, 15.6, -1., [0.15, 0.466, 0.12]),
            (2.75, 12.9, 0.5, [0.338, 0.60, 0.11]),
            (0., 12.2, 2.5, [0.04, 0.31, 0.16]),
        ] {
            m.rod([cx, 9.65, 8.6], [cx + dx, height, 8.6 + dz], 0.69, color);
        }
    }
}

fn case(m: &mut Model, station: Station) {
    let (body, edge, accent) = station.colors();
    m.block([8., 11.8, 2.3], [16., 23.6, 4.6], body);
    m.block([8., 3.6, 6.9], [15.87, 7.2, 13.6], body);
    m.block([8., 7.6, 7.2], [16., 0.8, 14.4], edge);
    m.block([8., 15.6, 4.8], [15.2, 15.3, 0.53], INK);
    m.block([8., 23.7, 4.8], [16., 1.34, 9.6], edge);
    m.block([8., 22.79, 7.8], [13.7, 0.52, 1.4], PAPER);
    for x in [0.58, 15.42] {
        m.block([x, 15.55, 6.], [1.16, 15.1, 3.], body);
        m.block([x, 15.55, 7.58], [0.3, 14., 0.23], accent);
    }
    m.block([8., 3.6, 13.86], [11.4, 5.15, 0.45], accent);
    // Keep a print of the original specimen on the cabinet label.
    m.panel(
        [0., 0., 16., 16.],
        [
            [4., 5.96, 14.14],
            [4., 1.24, 14.14],
            [12., 1.24, 14.14],
            [12., 5.96, 14.14],
        ],
    );
}

fn chart(m: &mut Model, station: Station, west: bool) {
    let (body, edge, _) = station.colors();
    m.block([8., 11.9, 2.3], [16., 23.8, 4.6], body);
    m.block([8., 1.1, 2.9], [16., 2.2, 5.8], edge);
    m.block([8., 23.7, 4.], [16., 1.24, 8.], edge);
    m.panel(
        [0., 0., 16., 16.],
        [
            [0., 21.7, 5.4],
            [0., 5.7, 5.4],
            [16., 5.7, 5.4],
            [16., 21.7, 5.4],
        ],
    );
    for y in [5.7, 21.7] {
        m.rod([0., y, 5.38], [16., y, 5.38], 0.81, OAK);
        let x = if west { 0.45 } else { 14.78 };
        m.rod([x, y, 5.38], [x + 0.77, y, 5.38], 1.01, BRASS);
    }
    let pins = if west {
        [(4., 16.), (10., 11.)]
    } else {
        [(3., 13.), (9., 18.)]
    };
    for (x, y) in pins {
        m.rod([x, y, 5.4], [x, y, 6.2], 0.68, VERMILION);
    }
}

fn receiver(m: &mut Model, station: Station, antenna: bool) {
    let (body, edge, accent) = station.colors();
    m.block([8., 11.8, 3.], [16., 23.6, 6.], body);
    m.block([8., 23.8, 4.], [16., 1.2, 8.], edge);
    m.block([8., 4.3, 6.1], [15.91, 8.6, 12.2], body);
    m.block([8., 8.67, 6.86], [16., 0.74, 13.72], edge);
    m.block([8., 15., 8.4], [14., 12., 5.5], SLATE);
    m.block([8., 16., 11.2], [12.5, 8.9, 0.6], INK);
    m.panel(
        [2., 2., 14., 11.],
        [
            [2.3, 19.96, 11.6],
            [2.3, 12.02, 11.6],
            [13.7, 12.02, 11.6],
            [13.7, 19.96, 11.6],
        ],
    );
    for (x, color) in [(3., accent), (6., MINT)] {
        m.rod([x, 10.41, 11.1], [x, 10.41, 12.24], 0.75, color);
    }
    for x in [9., 10., 11., 12., 13.] {
        m.block([x, 10.4, 11.18], [0.42, 1.25, 0.15], INK);
    }
    for y in [2.1, 3.3, 4.5, 5.7] {
        m.block([8., y, 12.24], [10., 0.49, 0.22], INK);
    }
    if antenna {
        m.rod([3., 21., 8.2], [3., 22., 8.2], 1.07, INK);
        m.rod([3., 21.75, 8.2], [5.45, 27., 9.1], 0.27, PORCELAIN);
        m.rod([5.45, 27., 9.1], [5.55, 27.3, 9.12], 0.52, VERMILION);
    }
}

fn counter(m: &mut Model, station: Station) {
    let (body, edge, accent) = station.colors();
    m.block([8., 0.6, 8.], [15.2, 1.2, 13.3], INK);
    m.block([8., 3.9, 8.], [15.9, 5.5, 14.6], body);
    m.block([8., 4., 15.35], [14.2, 4.41, 0.22], INK);
    for y in [2.93, 5.08] {
        m.block([8., y, 15.47], [13.7, 1.94, 0.22], body);
        m.block([8., y, 15.71], [4.5, 0.51, 0.4], accent);
    }
    m.block([8., 7., 7.94], [16., 1., 15.82], edge);
}

// A ribbed shell growing out from the central whorl. The brass stand is
// independent of its case so the same specimen can sit on the workbench.
fn mounted_fossil(m: &mut Model, base: f32, z: f32, lens: bool) {
    m.block([8., base + 0.48, z], [10., 0.96, 5.2], INK);
    for x in [5., 11.] {
        m.rod([x, base + 0.96, z], [x, base + 5., z], 0.51, BRASS);
    }
    let clay = [0.69, 0.35, 0.117];
    if lens {
        m.taper([8., base + 3.85, z], 4.69, 5.12, 2.91, 10, INK);
        for j in [-1., 0., 1.] {
            let x = 8. + j * 3.47;
            let y = base + 9.87 - j * j * 1.15;
            m.rod([x, base + 6.6, z + 3.23], [x + 0.56, y, z], 1.65, clay);
            m.rod([x + 0.56, y, z], [x, base + 6.3, z - 3.], 1.59, BRASS);
        }
        for x in [5.55, 10.45] {
            m.rod([x, base + 5.22, z + 3.83], [x, base + 5.22, z + 4.61], 0.84, MINT);
        }
    } else {
        m.taper([8., base + 3.21, z], 3.14, 2.51, 3.36, 9, SLATE);
        m.taper([8., base + 6.13, z], 4.12, 2.57, 3.64, 10, clay);
        m.taper([8.43, base + 9.78, z], 2.07, 1.27, 2.84, 9, BRASS);
        m.taper([8., base + 6.09, z], 4.16, 4.05, 0.47, 10, PAPER);
        for sign in [-1., 1.] {
            let x = 8. + sign * 2.58;
            m.rod([x, base + 4.5, z], [x + sign * 1.75, base + 2.23, z + 1.59], 1.13, clay);
            m.rod([8. + sign, base + 5., z + 2.37], [8. + sign, base + 5., z + 2.89], 0.52, PAPER);
        }
    }
}

fn flotation_ring(m: &mut Model) {
    let point = |i: usize| {
        let theta = TAU * i as f32 / 20.;
        [8. + theta.cos() * 4.92, 15.4 + theta.sin() * 4.92, 9.6]
    };
    m.rod([8., 21., 5.], [8., 21., 10.4], 0.45, BRASS);
    for i in 0..20 {
        let stripe = matches!(i % 5, 0 | 4);
        m.rod(
            point(i),
            point(i + 1),
            1.7,
            if stripe { PORCELAIN } else { VERMILION },
        );
    }
}

fn notebook(m: &mut Model) {
    m.block([8., 7.78, 8.], [14., 0.56, 10.9], BARK);
    for x in [4.8, 11.2] {
        m.block([x, 8.29, 8.], [6.25, 0.51, 10.2], PAPER);
    }
    m.print([4., 3., 12., 10.], [2.4, 3.76, 13.6, 11.98], 8.61);
    m.block([8.1, 8.69, 10.], [0.5, 0.15, 9.3], VERMILION);
}

fn pencils(m: &mut Model) {
    m.taper([5., 7.5, 5.], 2.4, 2.66, 4.24, 8, SLATE);
    m.taper([5., 11.74, 5.], 2.88, 2.88, 0.49, 8, BRASS);
    m.taper([5., 12.23, 5.], 2.34, 2.34, 0.1, 8, INK);
    for (x, z, h, color) in [
        (2., 4., 16.8, VERMILION),
        (5., 3.4, 17.7, PAPER),
        (7.9, 6., 16.7, BRASS),
        (4., 7.1, 15.4, MINT),
    ] {
        m.rod([5., 9., 5.], [x, h, z], 0.44, color);
        m.taper([x, h, z], 0.42, 0.06, 0.9, 6, OAK);
    }
    m.rod([2., 7.93, 13.], [13., 7.93, 9.], 0.44, BRASS);
}

fn sounder(m: &mut Model) {
    m.block([8., 8., 7.], [13., 1., 9.], INK);
    m.block([8., 11.99, 5.], [12.2, 7.1, 5.75], SLATE);
    m.panel(
        [2., 2., 14., 10.],
        [
            [2.6, 15., 8.],
            [2.6, 9.2, 8.],
            [13.4, 9.2, 8.],
            [13.4, 15., 8.],
        ],
    );
    for (x, color) in [(4., VERMILION), (7., BRASS), (10., MINT)] {
        m.taper([x, 8.5, 9.7], 0.82, 0.82, 0.64, 8, color);
    }
    m.block([8., 7.82, 13.], [10., 0.64, 2.2], PAPER);
    for x in [4., 5.5, 7., 8.5, 10., 11.5] {
        m.block([x, 8.21, 13.], [1., 0.23, 1.2], INK);
    }
}

fn lantern(m: &mut Model) {
    m.taper([8., 7.5, 8.], 3.85, 3.21, 1.67, 8, SLATE);
    m.taper([8., 9.17, 8.], 2.82, 2.38, 5.47, 8, [1., 0.73, 0.22]);
    m.taper([8., 14.64, 8.], 3.78, 1.96, 2., 8, VERMILION);
    m.taper([8., 16.64, 8.], 1.91, 1.91, 0.65, 8, INK);
    for x in [4.9, 11.1] {
        m.rod([x, 8.7, 8.], [x, 15., 8.], 0.42, INK);
        m.rod([x, 15., 8.], [8., 19.21, 8.], 0.29, BRASS);
    }
}

fn samples(m: &mut Model) {
    m.block([8., 7.96, 8.], [14., 0.92, 5.5], INK);
    for (x, liquid) in [(3.8, MINT), (8., BRASS), (12.2, VERMILION)] {
        m.taper([x, 8.42, 8.], 1.58, 1.58, 4.85, 8, liquid);
        m.taper([x, 13.27, 8.], 1.58, 0.88, 0.8, 8, PORCELAIN);
        m.taper([x, 14.07, 8.], 1., 1., 0.93, 8, OAK);
        m.block([x, 11., 9.58], [1.9, 1.6, 0.13], PAPER);
    }
    for x in [1.4, 14.6] {
        m.block([x, 9.81, 8.], [0.64, 3.1, 5.4], SLATE);
    }
    m.block([8., 9.34, 10.47], [13.7, 0.65, 0.41], BRASS);
}

fn calipers(m: &mut Model) {
    m.block([8., 7.8, 8.], [14.35, 0.6, 12.4], INK);
    m.block([8., 8.31, 7.], [13., 0.47, 1.44], PORCELAIN);
    for x in [2., 9.] {
        m.block([x, 8.31, 8.05], [1.15, 0.47, 8.7], PORCELAIN);
        m.block([x + 0.58, 8.41, 7.], [1.8, 0.68, 2.4], SLATE);
        m.taper([x + 0.58, 8.75, 7.], 0.68, 0.68, 0.82, 8, BRASS);
    }
    for x in [4., 5., 6., 7., 8., 11., 12., 13.] {
        m.block([x, 8.56, 6.7], [0.26, 0.08, 0.62], SLATE);
    }
}

fn cable_drum(m: &mut Model) {
    for y in [7.5, 12.64] {
        m.taper([8., y, 7.], 4.65, 4.65, 0.81, 12, OAK);
    }
    for i in 0..5 {
        m.taper([8., 8.31 + i as f32 * 0.87, 7.], 3.9, 3.54, 0.87, 12, INK);
    }
    m.taper([8., 13.45, 7.], 1.9, 1.9, 0.44, 8, BRASS);
    m.taper([8., 13.89, 7.], 1.14, 1.14, 0.11, 8, INK);
    m.rod([11.4, 8.9, 7.], [13.8, 7.96, 13.5], 0.46, INK);
    m.rod([13.8, 7.96, 13.5], [7., 7.96, 13.5], 0.46, INK);
    m.rod([7., 8.1, 13.5], [4., 8.1, 13.5], 0.69, VERMILION);
}
