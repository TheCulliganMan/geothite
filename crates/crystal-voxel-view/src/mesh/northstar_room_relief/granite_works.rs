//! Each group follows the wall or display role of the existing footprint.
//! The short sample stand shares its row with a deeper fitting bench.

use super::{GridGeometry, Kit, Plan, Plot, TerrainMeshData, installation, plans};
use crate::mesh::housewares::{Prop, Suite};

const RECTS: [([usize; 4], u8); 5] = [
    ([2, 2, 4, 2], b'M'),
    ([10, 2, 4, 2], b'D'),
    ([2, 6, 1, 2], b'M'),
    ([3, 6, 3, 2], b'D'),
    ([12, 6, 4, 2], b'D'),
];

fn source(p: &Plan) -> bool {
    p.map == "MnStCloudGraniteWorks" && p.bank == "house" && (p.width, p.height) == (18, 12)
        && RECTS.iter().all(|&([x, z, w, h], role)| {
            (z..z + h).all(|j| (x..x + w).all(|k| p.cell(k, j) == Some((0x0a, role))))
        })
}

fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS.iter().any(|&([a, b, w, h], _)| {
            (a..a + w).contains(&x) && (b..b + h).contains(&z)
        })
}

pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.12, 0., 16.], [0.41, 0.43, 0.43]);
    true
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    use Suite::{Engravers, Granite, Sawhouse};

    if plots.first().is_none_or(|p| !source(&plans()[p.plan])) {
        return;
    }
    let displays = [
        vec![Prop::new(Granite, "Cut", [0.; 3])],
        vec![Prop::new(Sawhouse, "BridgeSaw", [0.; 3])],
        vec![Prop::new(Granite, "Dressed", [0.; 3])],
        vec![
            Prop::new(Engravers, "Prep", [0.; 3]),
            Prop::new(Engravers, "Vise", [-7., 11.486, -1.491]),
        ],
        vec![Prop::new(Granite, "Polished", [0.; 3])],
    ];
    for ((rect, role), parts) in RECTS.into_iter().zip(displays) {
        installation::place(mesh, g, plots, role, rect, 0.12, &parts);
    }
}
#[cfg(test)]mod tests {
    use super::*;
    #[test]fn exact_granite_sets_are_not_open_aisle(){
        let p=plans().iter().find(|p|p.map=="MnStCloudGraniteWorks").unwrap();
        assert!(source(p));
        assert_eq!((0..p.height).flat_map(|z|(0..p.width).map(move|x|(x,z))).filter(|&(x,z)|owns(p,x,z)).count(),32);
        assert!(!owns(p,9,4)&&!owns(p,9,8));
    }
}
