//! Incoming parcels, letter boxes, a collection slot and the outgoing sorting desk.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [[usize; 4]; 4] = [[12, 0, 2, 2], [14, 0, 2, 2], [16, 0, 2, 2], [14, 4, 2, 2]];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisCouriersDesk"
        && p.bank == "mn_home_house_minneapoliscouriersdesk"
        && (p.width, p.height) == (20, 8)
        && RECTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x0a, b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.73, 0.48, 0.31]);
    true
}

fn counter(i: usize) -> Vec<Prop> {
    use Suite::{LetterSort, Parcels, Pressroom, Stationery};

    let (suite, name) = match i {
        0 => (Parcels, "Cubbies"),
        1 => (Parcels, "FileBoxes"),
        2 => (LetterSort, "Collection"),
        _ => (LetterSort, "Sorting"),
    };
    let mut objects = vec![
        Prop::new(Pressroom, "PressTable", [0.; 3]),
        Prop::new(suite, name, [0., 10.255, 0.]),
    ];
    if i == 3 {
        objects.push(Prop::new(Stationery, "stamp", [-10.713, 10.255, -10.879]).turned(-0.19, 0.69));
    }
    objects
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        installation::place(mesh, g, plots, b'D', rect, 0.08, &counter(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn courier_parcels_sorting_and_service_faces_exact() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisCouriersDesk")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            16
        );
        assert!(owns(p, 12, 1));
        assert!(!owns(p, 12, 2));
        assert!(!owns(p, 18, 1));
        assert!(!owns(p, 14, 6));
        assert!(!owns(p, 2, 7));
    }
}
