use std::f32::consts::FRAC_PI_2;

use super::trade_walls::{paint, prop, station, turned};
use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, plans};
use crate::mesh::housewares::Suite;

const RECTS: [[usize; 4]; 7] = [
    [0, 0, 2, 2],
    [10, 0, 2, 2],
    [10, 2, 2, 2],
    [1, 3, 2, 2],
    [12, 2, 4, 2],
    [16, 2, 2, 2],
    [14, 6, 4, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 2,
        1 => 0x1a,
        2 => 0x42,
        3 => match (x, z) {
            (1, 3) => 0x1b,
            (2, 3) => 0x1c,
            (1, 4) => 0x18,
            _ => 0x19,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisFieldClub"
        && p.bank == "mn_home_traditional_house_minneapolisfieldclub"
        && (p.width, p.height) == (20, 10)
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

fn flyway(k: &mut Kit<'_>) {
    for x in [16., 48.] {
        prop(k, Suite::Pressroom, "PressTable", [x, 0., 16.], 1.);
    }
    paint(k, |k| {
        let walnut = [0.12, 0.03, 0.012];
        let lake = [0.024, 0.22, 0.34];
        let reeds = [0.31, 0.51, 0.18];
        let brass = [0.96, 0.49, 0.07];
        let paper = [0.89, 0.77, 0.49];
        // The long chart sits on the two trestles. Both banks are cut
        // from one profile so the red route stays in the water channel.
        k.block([1., 63., 10.36, 10.88, 4., 28.], walnut);
        k.block([2., 62., 10.88, 11.1, 5., 27.], paper);
        k.block([3., 61., 11.1, 11.28, 6., 26.], lake);
        for (i, center) in [12., 13., 14., 17., 18., 19., 17., 16., 14., 14., 13., 14., 16., 18.].into_iter().enumerate() {
            let x = 4. + i as f32 * 4.;
            k.block([x, x + 4., 11.28, 11.55, 6., center - 4.], reeds);
            k.block([x, x + 4., 11.28, 11.55, center + 4., 26.], reeds);
            k.block([x, x + 3., 11.28, 11.51, center - 0.75, center + 0.75], [0.89, 0.021, 0.011]);
            if matches!(i, 0 | 5 | 10 | 13) {
                k.ring([x + 1.5, center], &[(0.38, 11.4, walnut), (0.38, 13., walnut),
                    (1.15, 13.3, brass), (0.72, 14.4, brass), (0., 14.6, paper)]);
            }
        }
    });
}

fn furnish(k: &mut Kit<'_>, i: usize) {
    match i {
        0 => {
            prop(k, Suite::Study, "lantern", [8., 0., 10.], 1.);
            prop(k, Suite::Library, "cardFile", [24., 0., 11.], 1.);
        }
        1 => {
            for (z, node) in [(8., "books"), (24., "folders")] {
                turned(k, Suite::Library, node, [11., 0., z], -FRAC_PI_2, 1.);
            }
        }
        2 => {
            prop(k, Suite::FieldKit, "tent", [16., 0., 16.], 2.54);
        }
        3 => {
            prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 1.);
            prop(k, Suite::FieldKit, "glass", [13., 10.26, 17.], 1.73);
            prop(k, Suite::Study, "lamp", [26., 10.26, 9.], 0.89);
        }
        4 => flyway(k),
        5 => prop(k, Suite::GearLockers, "Coat", [16., 0., 16.], 1.),
        _ => {
            for (x, node) in [(16., "map"), (48., "camera")] {
                prop(k, Suite::Pressroom, "PressTable", [x, 0., 16.], 1.);
                prop(k, Suite::FieldKit, node, [x, 10.26, 16.], 1.65);
            }
        }
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if !source(p) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        station(mesh, g, plots, b'D', rect, |k| furnish(k, i));
    }
    station(mesh, g, plots, b'W', [12, 0, 4, 2], |k| {
        for (x, node) in [(8., "sun"), (24., "wind"), (40., "snow"), (56., "house")] {
            prop(k, Suite::Cabinetry, "walnutDrawers", [x, 0., 12.], 1.);
            prop(k, Suite::FieldKit, node, [x, 10.08, 12.], 1.13);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_field_school_chart_and_routes() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisFieldClub")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            36
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(12, 4), (16, 4), (5, 9), (6, 9), (13, 4), (14, 8), (1, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
