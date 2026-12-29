//! The back room uses the same presses and printed stationery as the
//! street-side counter. An aisle or part of a cabinet never takes a table.

use bevy::math::{Quat, Vec3};

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, finish, link, plans};
use crate::mesh::housewares::{self, Suite};
const RECTS: [[usize; 4]; 7] = [
    [8, 0, 2, 2],
    [10, 0, 2, 2],
    [12, 0, 2, 2],
    [14, 0, 2, 2],
    [8, 4, 2, 2],
    [10, 4, 2, 2],
    [14, 4, 2, 2],
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisPrintShop"
        && p.bank == "mn_home_house_minneapolisprintshop"
        && (p.width, p.height) == (16, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.71, 0.57, 0.42]);
    true
}
// At the worktop, offsets point across and toward the aisle.
type Item = (Suite, &'static str, f32, f32, f32);

fn worktop(station: usize) -> &'static [Item] {
    use Suite::{Library, Pressroom, Stationery};
    match station {
        1 => &[(Pressroom, "Archives", 0., 0., 1.)],
        2 => &[(Suite::Bindery, "Gilder", 0., 0., 1.)],
        3 => &[(Stationery, "log", 0., 0., 2.037)],
        4 => &[(Library, "paper", -7., -1., 1.212), (Library, "book", 7., 1., 1.073)],
        5 => &[(Library, "ledger", -6., 0., 1.218), (Stationery, "quill", 7.924, -2., 1.21)],
        _ => &[
            (Stationery, "stamp", -7.63, -4., 1.143),
            (Pressroom, "Colour", 5.238, -0.78, 1.148),
            (Stationery, "ticket", -6.682, 6.031, 1.099),
        ],
    }
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    let unit = housewares::unit(g);
    for (i, &rect) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', rect) else {
            continue;
        };
        let k = link::model(mesh, g, &group, finish(&p.style));
        let pivot = Vec3::from_array(k.point([8., 0.08, 8.]));
        let out = &mut k.mesh.solid;
        let start = out.positions.len();
        if i == 0 {
            let offset = Vec3::Z * (8. * unit.z);
            Suite::Pressroom.attach(out, "press", pivot - offset, unit, Quat::IDENTITY);
            Suite::Pressroom.attach(out, "Feed", pivot + offset, unit, Quat::IDENTITY);
        } else if Suite::Pressroom.attach(out, "PressTable", pivot, unit, Quat::IDENTITY) {
            for &(suite, name, x, z, scale) in worktop(i) {
                let at = pivot + unit * Vec3::new(x, 10.255, z);
                suite.attach(out, name, at, unit * scale, Quat::IDENTITY);
            }
        }
        if out.positions.len() > start {
            out.cutaway_ranges.push(start..out.positions.len());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precisely_owned_print_workshop_and_aisles() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisPrintShop")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        assert!(owns(p, 8, 1));
        assert!(!owns(p, 8, 2));
        assert!(!owns(p, 13, 4));
        assert!(!owns(p, 2, 7));
    }
}
