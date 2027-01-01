use std::f32::consts::FRAC_PI_2;

use super::trade_walls::{paint, prop, station, turned};
use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, plans, printworks};
use crate::mesh::housewares::Suite::{self, BenchTools, Brasswork, Cabinetry, Library, QuarryShed};


const RECTS: [[usize; 4]; 11] = [
    [0, 0, 2, 2],
    [8, 0, 2, 2],
    [10, 0, 2, 2],
    [12, 0, 2, 2],
    [10, 2, 2, 1],
    [12, 2, 2, 1],
    [16, 2, 2, 2],
    [18, 2, 2, 2],
    [4, 6, 2, 1],
    [18, 6, 4, 2],
    [11, 9, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 4,
        1 => 0x42,
        2 => 0x43,
        3 => 0x44,
        4 => 0x2d,
        5 => 0x4a,
        6 | 7 | 9 => 0x0a,
        8 => 0x55,
        _ => match (x, z) {
            (11, 9) => 0x14,
            (12, 9) => 0x15,
            (11, 10) => 0x18,
            _ => 0x19,
        },
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulEastWorkshop"
        && p.bank == "mn_home_house_stpauleastworkshop"
        && (p.width, p.height) == (24, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

fn bench(k: &mut Kit<'_>, index: usize) {
    match index {
        0 => {
            prop(k, Suite::Study, "lantern", [8., 0., 10.], 1.);
            prop(k, Cabinetry, "Mariner", [24., 0., 11.], 1.);
        }
        1 => prop(k, QuarryShed, "Lathe", [16., 0., 16.], 1.),
        2 => prop(k, Suite::Hearth, "Chandelier", [16., 0., 9.], 1.),
        3 => {
            for x in [8., 24.] {
                prop(k, BenchTools, "grille", [x, 0., 11.], 1.);
            }
        }
        4 | 5 | 8 => {
            for x in [8., 24.] {
                prop(k, Cabinetry, "walnutDrawers", [x, 0., 8.], 1.);
            }
            let (left, right) = match index {
                4 => ("box", "mallet"),
                5 => ("gear", "spade"),
                _ => ("mallet", "gear"),
            };
            prop(k, BenchTools, left, [8., 10.02, 8.], 1.);
            prop(k, BenchTools, right, [24., 10.02, 8.], 1.);
        }
        6 => {
            prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 1.);
            prop(k, BenchTools, "box", [9., 10.27, 20.], 1.);
            prop(k, Library, "ledger", [23., 10.27, 17.], 1.13);
            prop(k, BenchTools, "mallet", [13., 15., 7.], 1.27);
            paint(k, |k| {
                k.block([1., 31., 10.4, 26., 2., 3.], [0.21, 0.062, 0.032]);
                k.block([0., 32., 25.8, 27., 1., 5.], [0.51, 0.19, 0.047]);
                for x in [9., 16.] {
                    k.block([x, x + 0.45, 20., 26., 5., 5.45], [0.98, 0.66, 0.23]);
                }
            });
        }
        7 => {
            for x in [8., 24.] {
                prop(k, QuarryShed, "Locker", [x, 0., 13.], 1.);
            }
        }
        9 => {
            for (x, node) in [(16., "Drive"), (48., "Winder")] {
                prop(k, Suite::Pressroom, "PressTable", [x, 0., 16.], 1.);
                prop(k, Brasswork, node, [x, 10.26, 16.], 1.);
            }
        }
        _ => prop(k, Suite::Engravers, "Vise", [16., 0., 16.], 1.),
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if !source(p) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        station(mesh, g, plots, b'D', rect, |k| bench(k, i));
    }
    station(mesh, g, plots, b'W', [0, 10, 1, 2], printworks::entry);
    station(mesh, g, plots, b'W', [16, 0, 6, 2], printworks::parts_wall);
    for z in 2..8 {
        station(mesh, g, plots, b'W', [15, z, 1, 1], |k| {
            let name = if z % 2 == 0 { "LowBooks" } else { "LowMixed" };
            turned(k, Library, name, [8., 0., 8.], -FRAC_PI_2, 1.);
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_shared_workshop_footprints() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulEastWorkshop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            42
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [
            (2, 11),
            (3, 11),
            (16, 4),
            (17, 4),
            (15, 2),
            (15, 4),
            (15, 6),
            (10, 3),
            (11, 3),
            (14, 0),
            (15, 0),
            (11, 8),
            (4, 7),
            (5, 7),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
