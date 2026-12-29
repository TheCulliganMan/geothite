//! Brainerd field log, equipment, survey maps, outerwear and river rescue rack.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [([usize; 4], u16); 6] = [
    ([12, 2, 2, 2], 8),
    ([14, 2, 2, 2], 0x4a),
    ([2, 4, 2, 2], 0x14),
    ([14, 4, 2, 2], 0x50),
    ([0, 6, 2, 2], 0x50),
    ([12, 8, 2, 2], 0x14),
];
fn source(p: &Plan) -> bool {
    p.map == "MnBrainerdRangerStation"
        && p.bank == "mn_echo_ranger"
        && (p.width, p.height) == (16, 12)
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.67, 0.54, 0.38]);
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
            0 => &[Prop::new(Suite::ResponseKit, "Logbook", [0.; 3])],
            1 => &[Prop::new(Suite::ResponseKit, "Dispatch", [0.; 3])],
            2 => &[
                Prop::new(Suite::Annex, "WallChart", [0.; 3]),
                Prop::new(Suite::Watersheds, "Headwaters", [0.; 3]),
            ],
            3 => &[
                Prop::new(Suite::Annex, "Drafting", [0.; 3]),
                Prop::new(Suite::Watersheds, "HeadwaterRoute", [0.; 3]),
            ],
            4 => &[Prop::new(Suite::GearLockers, "Coat", [0.; 3])],
            _ => &[Prop::new(Suite::ResponseKit, "Rescue", [0.; 3])],
        };
        installation::place(mesh, g, plots, b'D', rect, 0.08, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranger_exact_habitat_log_and_life_safety_items() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnBrainerdRangerStation")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            24
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(8, 11), (9, 11), (8, 9), (12, 4), (13, 7), (3, 6)] {
            assert!(!owns(p, x, z));
        }
    }
}
