use std::f32::consts::FRAC_PI_2;

use super::trade_walls::{prop, station, turned};
use super::{GridGeometry, Kit, Paint, Plan, Plot, TerrainMeshData, finish, link, plans};
use crate::mesh::housewares::Suite::{FieldKit, Granite, Laboratory, Library, Pressroom, Study};

const OAK: Paint = [0.48, 0.28, 0.16];
const DARK: Paint = [0.14, 0.10, 0.09];
const GOLD: Paint = [0.72, 0.48, 0.26];
const PAPER: Paint = [0.91, 0.83, 0.61];
const STONE: Paint = [0.69, 0.57, 0.40];
const RUST: Paint = [0.63, 0.31, 0.18];
const BLUE: Paint = [0.21, 0.47, 0.56];
const GREEN: Paint = [0.32, 0.49, 0.23];

const RECTS: [([usize; 4], u16); 6] = [
    ([4, 6, 2, 2], 0x42),
    ([10, 6, 2, 2], 0x54),
    ([16, 2, 2, 2], 0x0a),
    ([18, 2, 2, 2], 0x0a),
    ([16, 6, 2, 2], 0x0a),
    ([18, 6, 4, 2], 0x0a),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoCampusHall"
        && p.bank == "mn_home_house_duluthquarrypractice"
        && (p.width, p.height) == (24, 12)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

fn case(k: &mut Kit<'_>) {
    k.block([0.55, 15.45, 0., 0.8, 0.6, 15.4], DARK);
    k.block([0.8, 15.2, 0.8, 5.2, 0.9, 15.1], OAK);
    k.block([0.35, 15.65, 5.2, 5.75, 0.45, 15.55], GOLD);
    k.block([1.0, 15., 5.75, 5.92, 1.1, 14.9], DARK);
    for x in [0.95, 14.65] {
        k.block([x, x + 0.4, 5.92, 7.0, 1.1, 14.9], GOLD);
    }
}
fn strata(k: &mut Kit<'_>) {
    case(k);
    // Irregular river-deposited sediment terraces from the actual
    // strata exhibit; each bed is a thick physical sandstone/clay layer.
    let hs = [
        [0.0, 0.24, -0.10, 0.16, -0.06],
        [0.15, -0.12, 0.25, -0.09, 0.11],
        [0.06, 0.16, -0.10, 0.21, -0.04],
        [0.15, -0.05, 0.17, -0.11, 0.12],
        [0.0, 0.15, -0.14, 0.25, 0.05],
    ];
    let xs = [2.1, 4.8, 8.0, 11.2, 13.9];
    let zs = [2.4, 4.5, 6.8, 9.2, 11.6, 13.5];
    for j in 0..5 {
        let y = 5.92 + j as f32 * 0.68;
        let c = [RUST, STONE, DARK, GOLD, STONE][j];
        for i in 0..4 {
            let a = [xs[i], y + hs[j][i], zs[j]];
            let b = [xs[i + 1], y + hs[j][i + 1], zs[j]];
            let c0 = [xs[i + 1], y + 0.61 + hs[j][i + 1], zs[j + 1]];
            let d = [xs[i], y + 0.61 + hs[j][i], zs[j + 1]];
            k.face([a, b, c0, d], c);
            k.face([[a[0], 5.92, a[2]], [b[0], 5.92, b[2]], b, a], c);
        }
    }
    for j in 0..9 {
        let x = 2.6 + (j * 17 % 10) as f32;
        let z = 5.15 + (j % 3) as f32 * 0.65;
        k.ring(
            [x, z],
            &[
                (0.15, 6.65, DARK),
                (0.30, 6.82, STONE),
                (0.20, 7.03, STONE),
                (0., 7.05, PAPER),
            ],
        );
    }
}
fn fossil(k: &mut Kit<'_>) {
    case(k);
    // The native coiled shell fossil lies in a shallow tray beside a
    // separate angular stone, with an original label at the front.
    let mut last = [5.9, 6.0];
    for i in 0..45 {
        let a = i as f32 * std::f32::consts::TAU / 22.;
        let r = 0.30 + 3.5 * i as f32 / 44.;
        let x = 5.9 + r * a.cos();
        let z = 6.4 + r * a.sin();
        let rad = 0.19 + 0.45 * i as f32 / 44.;
        k.ring(
            [x, z],
            &[
                (rad, 5.92, STONE),
                (rad * 1.12, 6.24, GOLD),
                (rad * 0.83, 6.62, STONE),
                (0., 6.75, PAPER),
            ],
        );
        if i > 0 {
            let dx = x - last[0];
            let dz = z - last[1];
            let l = (dx * dx + dz * dz).sqrt();
            let n = [-dz / l * rad * 0.45, dx / l * rad * 0.45];
            k.face(
                [
                    [last[0] - n[0], 6.36, last[1] - n[1]],
                    [last[0] + n[0], 6.36, last[1] + n[1]],
                    [x + n[0], 6.36, z + n[1]],
                    [x - n[0], 6.36, z - n[1]],
                ],
                STONE,
            );
        }
        last = [x, z];
    }
    let ring = [
        [10., 3.7],
        [12.75, 4.2],
        [14.0, 6.1],
        [13.0, 9.3],
        [10.5, 9.8],
        [9.7, 6.5],
    ];
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        k.face(
            [
                [a[0], 5.92, a[1]],
                [b[0], 5.92, b[1]],
                [12.0, 8.25, 6.6],
                [12.0, 8.25, 6.61],
            ],
            if i % 2 == 0 { STONE } else { RUST },
        );
    }
    k.block([3.4, 12.6, 5.92, 6.18, 12.2, 13.8], PAPER);
    for x in [4.2, 6.5, 8.7, 10.9] {
        k.block([x, x + 1.25, 6.18, 6.23, 12.85, 13.1], DARK);
    }
}
fn chart(k: &mut Kit<'_>) {
    case(k);
    // Original cross section of a river valley, recognizable contours and
    // blue channel under the classroom's existing Geology read face.
    k.block([1.6, 14.4, 5.92, 6.06, 1.65, 14.35], PAPER);
    let pts = [
        [2.0, 8.0],
        [4.5, 7.15],
        [6.8, 10.6],
        [9.1, 11.1],
        [11.4, 7.3],
        [14., 6.5],
    ];
    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        k.face(
            [
                [a[0], 6.13, a[1]],
                [a[0], 6.13, 13.8],
                [b[0], 6.13, 13.8],
                [b[0], 6.13, b[1]],
            ],
            STONE,
        );
        k.face(
            [
                [a[0], 6.17, a[1] + 0.35],
                [b[0], 6.17, b[1] + 0.35],
                [b[0], 6.17, b[1] + 0.60],
                [a[0], 6.17, a[1] + 0.60],
            ],
            GREEN,
        );
    }
    k.block([6.15, 10.15, 6.17, 6.25, 10.82, 11.37], BLUE);
    for (x, z) in [(3.5, 7.0), (8.0, 10.4), (12.6, 7.0)] {
        k.block([x - 0.08, x + 0.08, 6.25, 6.75, z - 0.08, z + 0.08], DARK);
        k.block([x - 0.21, x + 0.21, 6.75, 6.92, z - 0.28, z + 0.28], GOLD);
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if !source(p) {
        return;
    }
    // The three relief illustrations are in normalized 16-unit trays.
    // Raise the specimens to a standing reader's height, preserving their
    // original engraved labels and the coiled shell by the geologist.
    for (i, draw) in [strata as fn(&mut Kit<'_>), fossil, chart].into_iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', RECTS[i].0) else { continue };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        k.scale[1] *= 1.55;
        let first = k.mesh.solid.positions.len();
        super::trade_walls::paint(&mut k, draw);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(first..end);
    }
    station(mesh, g, plots, b'D', RECTS[3].0, |k| {
        prop(k, Granite, "Dyad", [16., 0., 15.], 1.);
    });
    station(mesh, g, plots, b'D', RECTS[4].0, |k| {
        prop(k, Pressroom, "PressTable", [16., 0., 16.], 1.);
        prop(k, FieldKit, "rock", [9., 10.25, 13.], 1.18);
        prop(k, FieldKit, "glass", [23., 10.25, 20.], 1.09);
    });
    station(mesh, g, plots, b'D', RECTS[5].0, |k| {
        prop(k, Laboratory, "Research", [32., 0., 16.], 1.);
    });
    station(mesh, g, plots, b'W', [2, 2, 2, 2], |k| {
        prop(k, Study, "chart", [8., 0., 9.], 1.);
        prop(k, Library, "folders", [24., 0., 11.], 1.);
    });
    station(mesh, g, plots, b'W', [6, 2, 4, 2], |k| {
        prop(k, Granite, "Cut", [32., 0., 16.], 1.);
    });
    station(mesh, g, plots, b'W', [13, 2, 1, 2], |k| {
        prop(k, Study, "lantern", [8., 0., 11.], 1.);
    });
    station(mesh, g, plots, b'W', [2, 8, 2, 2], |k| {
        for z in [8., 24.] {
            turned(k, Library, "mixedBooks", [10., 0., z], FRAC_PI_2, 1.);
        }
    });
    station(mesh, g, plots, b'W', [12, 8, 2, 2], |k| {
        for x in [8., 24.] {
            turned(k, Library, "LowBooks", [x, 0., 16.], std::f32::consts::PI, 1.);
        }
        prop(k, FieldKit, "map", [10., 9.63, 16.], 1.12);
        prop(k, Library, "stack", [24., 9.63, 16.], 1.);
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campus_geology_has_exact_source_receipts_and_preserved_note_visitor() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMankatoCampusHall")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 16, 3));
        assert!(!owns(p, 18, 4));
    }
}
