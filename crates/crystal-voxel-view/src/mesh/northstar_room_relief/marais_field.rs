//! Lake Superior weather desk and the two chart positions in the eastern wing.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [([usize; 4], u16); 5] = [
    ([0, 0, 2, 2], 64),
    ([10, 0, 2, 2], 0),
    ([12, 0, 2, 2], 0),
    ([14, 0, 2, 2], 0),
    ([12, 4, 2, 2], 0),
];
fn source(p: &Plan) -> bool {
    p.map == "MnGrandMaraisFieldStation"
        && p.bank == "mn_echo_marais"
        && (p.width, p.height) == (18, 8)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.72, 0.49, 0.28]);
    true
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(plan) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if !source(plan) {
        return;
    }
    for (i, &(rect, _)) in RECTS.iter().enumerate() {
        let parts: &[Prop] = match i {
            0 => &[Prop::new(Suite::Barometer, "Outlook", [0.; 3])],
            1 => &[
                Prop::new(Suite::Annex, "WallChart", [0.; 3]),
                Prop::new(Suite::Watersheds, "Superior", [0.; 3]),
            ],
            2 => &[Prop::new(Suite::Annex, "Wireless", [0.; 3])],
            3 => &[Prop::new(Suite::GearLockers, "Reserves", [0.; 3])],
            _ => &[
                Prop::new(Suite::Annex, "Drafting", [0.; 3]),
                Prop::new(Suite::Watersheds, "LakePassage", [0.; 3]),
            ],
        };
        installation::place(mesh, g, plots, b'D', rect, 0.08, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crafted_field_station_objects_stay_in_exact_source() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnGrandMaraisFieldStation")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            20
        );
        assert!(owns(p, 10, 1));
        for (x, z) in [(2, 6), (3, 6), (2, 7), (3, 7), (16, 1), (12, 3), (14, 4)] {
            assert!(!owns(p, x, z));
        }
    }
}
