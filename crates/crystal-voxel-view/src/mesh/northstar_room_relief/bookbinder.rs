//! Mill City bindery. A half-depth clamp keeps the reading aisle open.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [[usize; 4]; 10] = [
    [0, 0, 2, 2],
    [6, 0, 2, 2],
    [8, 0, 4, 2],
    [12, 0, 4, 2],
    [0, 2, 2, 2],
    [4, 2, 2, 1],
    [6, 2, 2, 2],
    [6, 4, 2, 2],
    [8, 4, 4, 2],
    [14, 4, 2, 2],
];
const IDS: [u16; 10] = [4, 0x1a, 0x0a, 0x0a, 0x41, 0x2d, 0x42, 0x46, 0x0a, 0x0a];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisBookbinder"
        && p.bank == "mn_home_house_minneapolisbookbinder"
        && (p.width, p.height) == (16, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.70, 0.43, 0.26]);
    true
}

fn furniture(plot: usize) -> Vec<Prop> {
    use Suite::{Bindery, Cabinetry, Library, Pressroom, RareBooks, Sewing, Stationery};

    let table = Prop::new(Pressroom, "PressTable", [0.; 3]);
    let on_table = |suite, name, x, z| Prop::new(suite, name, [x, 10.255, z]);
    match plot {
        0 => vec![
            Prop::new(Library, "books", [-8., 0., -6.]),
            Prop::new(Cabinetry, "Hutch", [8., 0., -6.]),
            Prop::new(Cabinetry, "walnutDrawers", [-8., 0., 7.]),
            Prop::new(Cabinetry, "sideboard", [8., 0., 7.]),
            Prop::new(Library, "stack", [-8., 10.024, 7.]),
            Prop::new(Stationery, "lanternShelf", [8., 10.024, 7.]),
        ],
        1 => vec![
            Prop::new(Library, "mixedBooks", [-8., 0., -5.]),
            Prop::new(Library, "books", [8., 0., -5.]),
            Prop::new(Library, "LowBooks", [-8., 0., 8.]),
            Prop::new(Library, "LowMixed", [8., 0., 8.]),
        ],
        2 => vec![
            Prop::new(Pressroom, "PressTable", [-16., 0., 0.]),
            Prop::new(Pressroom, "PressTable", [16., 0., 0.]),
            on_table(Pressroom, "Archives", -16., -0.8),
            on_table(Library, "folders", 8., -5.),
            on_table(Library, "cardFile", 24., -5.),
            on_table(Library, "paper", 9., 6.3),
            on_table(Library, "stack", 24., 6.27),
        ],
        3 => vec![
            Prop::new(RareBooks, "PastePaper", [-16., 0., -1.]),
            Prop::new(RareBooks, "Atlas", [16., 0., -1.]),
        ],
        4 => vec![table, on_table(Bindery, "Gilder", 0., 0.)],
        5 => vec![
            Prop::new(Cabinetry, "walnutDrawers", [-8., 0., 0.]),
            Prop::new(Cabinetry, "walnutDrawers", [8., 0., 0.]),
            Prop::new(Bindery, "Reback", [0., 10.024, 0.]),
        ],
        6 => vec![
            table,
            on_table(Library, "book", 4.8, 3.44).turned(-0.17, 1.41),
            on_table(Stationery, "quill", -9.16, -4.7),
            on_table(Library, "paper", 4.51, -8.12).turned(0.12, 0.81),
        ],
        7 => vec![
            table,
            on_table(Stationery, "log", -3.17, 0.92).turned(-0.09, 1.48),
            on_table(Sewing, "thread", 10.51, -5.16),
        ],
        8 => vec![
            Prop::new(Pressroom, "PressTable", [-16., 0., 0.]),
            Prop::new(Pressroom, "PressTable", [16., 0., 0.]),
            on_table(Library, "ledger", -20.19, 2.31).turned(-0.09, 1.41),
            on_table(Stationery, "quill", -6.06, -5.4),
            on_table(Bindery, "Gatherings", 16., 0.),
        ],
        _ => vec![
            table,
            on_table(Sewing, "spools", -8.28, -2.77),
            on_table(Library, "book", 6.67, 2.01).turned(0.11, 1.29),
        ],
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        installation::place(mesh, g, plots, b'D', rect, 0.08, &furniture(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bookbinder_real_binding_tools_and_read() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisBookbinder")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            50
        );
        assert!(owns(p, 8, 1));
        for (x, z) in [
            (2, 7),
            (3, 7),
            (2, 1),
            (3, 0),
            (5, 0),
            (4, 3),
            (5, 3),
            (8, 2),
            (8, 3),
            (12, 4),
            (13, 4),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
