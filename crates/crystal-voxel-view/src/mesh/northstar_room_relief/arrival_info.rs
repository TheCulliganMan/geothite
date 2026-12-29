//! Twin Cities river survey and visitor equipment in the eastern arrival hall.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [[usize; 4]; 4] = [[12, 0, 2, 2], [14, 0, 2, 2], [16, 0, 2, 2], [14, 4, 2, 2]];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisArrivalInfo"
        && p.bank == "mn_home_house_minneapolisarrivalinfo"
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
    k.block([0., 16., 0., 0.08, 0., 16.], [0.65, 0.41, 0.26]);
    true
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(plan) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if !source(plan) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        let parts: &[Prop] = match i {
            0 => &[
                Prop::new(Suite::Annex, "WallChart", [0.; 3]),
                Prop::new(Suite::Watersheds, "CityGuide", [0.; 3]),
            ],
            1 => &[Prop::new(Suite::Annex, "Wireless", [0.; 3])],
            2 => &[Prop::new(Suite::GearLockers, "Coat", [0.; 3])],
            _ => &[
                Prop::new(Suite::Annex, "Drafting", [0.; 3]),
                Prop::new(Suite::Watersheds, "RiverCrossing", [0.; 3]),
            ],
        };
        installation::place(mesh, g, plots, b'D', rect, 0.08, parts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrival_original_four_field_stations_only() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisArrivalInfo")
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
