//! Duluth receiving. The dispatch clock and all three cases occupy one blocked platform.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [([usize; 4], u16); 7] = [
    ([18, 2, 6, 4], 0),
    ([2, 2, 2, 2], 0x1b),
    ([8, 2, 2, 2], 0x40),
    ([12, 2, 2, 2], 0x42),
    ([12, 6, 2, 2], 0x4b),
    ([14, 6, 2, 2], 0),
    ([18, 8, 4, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnDuluthCargoOffice"
        && p.bank == "mn_home_players_house_duluthcargooffice"
        && (p.width, p.height) == (26, 12)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], [0.61, 0.58, 0.47]);
    true
}

fn furniture(i: usize) -> Vec<Prop> {
    use Suite::{Library, Manifest, Parcels, Pressroom, Stationery, Weighhouse};

    let table = Prop::new(Pressroom, "PressTable", [0.; 3]);
    let clock = [21.491, 22.169, -17.647];
    match i {
        0 => vec![
            Prop::new(Manifest, "Platform", [0.; 3]),
            Prop::new(Manifest, "Shipping", [-32.82, 5.431, -13.057]),
            Prop::new(Manifest, "Receiving", [-32.63, 5.431, 9.817]),
            Prop::new(Manifest, "Transfer", [-10.492, 5.431, -2.551]).turned(-0.033, 1.),
            Prop::new(Manifest, "DispatchClock", clock),
            Prop::new(Manifest, "PortDial", clock),
            Prop::new(Stationery, "log", [21.812, 5.431, 11.528]).turned(-0.055, 2.249),
        ],
        1 => vec![table, Prop::new(Manifest, "Receiving", [0., 10.255, 0.])],
        2 => vec![
            table,
            Prop::new(Stationery, "log", [0., 10.255, 0.]).turned(-0.11, 1.88),
        ],
        3 => vec![
            table,
            Prop::new(Library, "cardFile", [-8., 10.255, -4.]),
            Prop::new(Library, "folders", [8., 10.255, -4.]),
            Prop::new(Stationery, "stamp", [-6.47, 10.255, 6.38]),
            Prop::new(Stationery, "permit", [6.77, 10.255, 6.67]),
        ],
        4 => vec![table, Prop::new(Parcels, "Parcel", [0., 10.255, 0.]).turned(-0.09, 1.)],
        5 => vec![table, Prop::new(Parcels, "Dispatch", [0., 10.255, 0.])],
        _ => vec![
            Prop::new(Weighhouse, "Truck", [-16., 0., 1.27]),
            Prop::new(Parcels, "Sacks", [15.57, 0., 0.]),
        ],
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    for (i, &(rect, _)) in RECTS.iter().enumerate() {
        installation::place(mesh, g, plots, b'D', rect, 0.08, &furniture(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expanded_cargo_office_exact_blocked_furnishings() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnDuluthCargoOffice")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            52
        );
        assert!(!owns(p, 16, 4));
        assert!(!owns(p, 5, 5));
        assert!(!owns(p, 8, 11));
    }
}
