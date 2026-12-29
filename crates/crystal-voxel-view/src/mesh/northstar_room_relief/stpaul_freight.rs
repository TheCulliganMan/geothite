//! St Paul central freight. The four quarters of the weigh station must agree.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [[usize; 4]; 6] = [
    [2, 2, 2, 2],
    [6, 2, 2, 2],
    [2, 4, 2, 2],
    [2, 6, 2, 2],
    [9, 7, 2, 2],
    [14, 4, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 => 0x1b,
        1 => 0x40,
        2 => 0x43,
        3 => 0x48,
        4 => match (x, z) {
            (9, 7) => 8,
            (10, 7) => 9,
            (9, 8) => 0x0c,
            _ => 0x0d,
        },
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnStPaulFreightOffice"
        && p.bank == "mn_home_players_house_stpaulfreightoffice"
        && (p.width, p.height) == (16, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.68, 0.62, 0.49]);
    true
}

fn fittings(i: usize) -> Vec<Prop> {
    use Suite::{LetterSort, Library, Parcels, Pressroom, Stationery, Weighhouse};

    let mut fixture = vec![Prop::new(Pressroom, "PressTable", [0.; 3])];
    let mut set = |suite, name, x, y: f32, z| {
        fixture.push(Prop::new(suite, name, [x, 10.255 + y, z]));
    };
    match i {
        0 => set(LetterSort, "ByRail", 0., 0., 0.),
        1 => {
            set(Library, "LowBooks", -8., 0., -6.);
            set(Library, "LowMixed", 8., 0., -6.);
            set(Library, "dispatch", -7., 0., 6.);
            set(Library, "paper", 7., 0., 6.);
        }
        2 => {
            set(LetterSort, "ByHand", 0., 0., 0.);
            set(Stationery, "permit", 1., 9.104, 0.);
        }
        3 => {
            set(Library, "letters", -6., 0., 0.);
            set(Stationery, "stamp", 7., 0., 0.);
        }
        4 => set(Weighhouse, "Scale", 0., 0., 0.),
        _ => set(Parcels, "Dispatch", 0., 0., 0.),
    }
    fixture
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        installation::place(mesh, g, plots, b'D', rect, 0.08, &fittings(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_freight_station_and_mail_shelves() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnStPaulFreightOffice")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        for (x, z) in [
            (2, 11),
            (3, 11),
            (4, 2),
            (8, 2),
            (12, 2),
            (4, 5),
            (8, 7),
            (9, 9),
            (10, 9),
            (13, 5),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
