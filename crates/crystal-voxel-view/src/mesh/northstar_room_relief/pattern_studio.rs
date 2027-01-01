use super::trade_walls::{paint, prop, station};
use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, plans};
use crate::mesh::housewares::Suite;

const RECTS: [[usize; 4]; 5] = [
    [6, 0, 6, 2],
    [3, 3, 2, 1],
    [9, 4, 1, 2],
    [12, 2, 4, 2],
    [16, 2, 2, 2],
];
fn expected(n: usize, x: usize) -> u16 {
    match n {
        0 => {
            if x < 8 {
                0x29
            } else {
                9
            }
        }
        1 => {
            if x == 3 {
                0x1b
            } else {
                0x1c
            }
        }
        2 => 0x0a,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisPatternStudio"
        && p.bank == "mn_home_traditional_house_minneapolispatternstudio"
        && (p.width, p.height) == (20, 8)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i), b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

// The same indigo thread runs from the hanging sample to the working loom.
fn sample(k: &mut Kit<'_>) {
    paint(k, |k| {
        let pine = [0.20, 0.052, 0.018];
        let gold = [0.87, 0.39, 0.055];
        let snow = [1., 0.89, 0.71];
        let lake = [0.034, 0.15, 0.46];
        k.block([1., 31., 29., 30., 4., 5.], pine);
        for x in [1., 30.] {
            k.block([x - 0.6, x + 1.1, 28.7, 30.3, 3.6, 5.4], gold);
        }
        k.block([3., 29., 5., 29.6, 5., 5.4], lake);
        for y in [6., 27.] {
            k.block([3., 29., y, y + 0.9, 5.4, 5.6], gold);
        }
        for i in 0_i32..13 {
            let x = 3. + 2. * i as f32;
            let drop = (6 - i).abs() as f32;
            k.block([x, x + 2., 10.5 + drop, 23.5 - drop, 5.4, 5.62], snow);
            k.block([x, x + 0.8, 3.5, 5., 5., 5.4], snow);
            if drop < 3. {
                k.block([x, x + 2., 14. + drop, 20. - drop, 5.62, 5.87], lake);
            }
        }
    });
}

fn furnish(k: &mut Kit<'_>, i: usize) {
    match i {
        0 => {
            sample(k);
            for (x, node) in [(40., "folders"), (56., "cardFile"), (72., "mixedBooks"), (88., "books")] {
                prop(k, Suite::Library, node, [x, 0., 11.], 1.);
            }
        }
        1 => {
            for (x, node) in [(8., "mitten"), (24., "cloth")] {
                prop(k, Suite::Cabinetry, "walnutDrawers", [x, 0., 8.], 1.);
                prop(k, Suite::Sewing, node, [x, 10.08, 8.], 1.);
            }
        }
        2 => {
            prop(k, Suite::Heirlooms, "Dower", [8., 0., 22.], 1.);
            prop(k, Suite::Sewing, "canvas", [8., 8.66, 22.], 1.);
            prop(k, Suite::Sewing, "thread", [8., 0., 7.], 1.34);
        }
        3 => {
            prop(k, Suite::Sewing, "FloorLoom", [21., 0., 16.], 1.94);
            prop(k, Suite::Sewing, "thread", [53., 0., 9.], 1.72);
            prop(k, Suite::Heirlooms, "Dower", [53., 0., 23.], 1.);
            prop(k, Suite::Sewing, "spools", [53., 8.66, 23.], 1.1);
        }
        _ => {
            prop(k, Suite::Pressroom, "PressTable", [16., 0., 16.], 1.);
            prop(k, Suite::Sewing, "loom", [10., 10.26, 16.], 1.22);
            prop(k, Suite::Sewing, "cloth", [24., 10.26, 19.], 1.);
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
    station(mesh, g, plots, b'W', [0, 1, 3, 1], |k| {
        for (x, node) in [(8., "cloth"), (24., "canvas"), (40., "spools")] {
            prop(k, Suite::Cabinetry, "sideboard", [x, 0., 8.], 1.);
            prop(k, Suite::Sewing, node, [x, 10.08, 8.], 1.);
        }
    });
    station(mesh, g, plots, b'W', [16, 0, 2, 2], sample);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_pattern_library_and_loom_paths() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisPatternStudio")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [
            (12, 4),
            (13, 4),
            (3, 7),
            (4, 7),
            (11, 3),
            (16, 4),
            (0, 1),
            (2, 1),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
