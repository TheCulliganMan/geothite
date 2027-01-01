use super::{GridGeometry, Plan, Plot, TerrainMeshData, printworks, plans, trade_walls};

const RECTS: [([usize; 4], u16); 5] = [
    ([12, 2, 4, 2], 0x0a),
    ([16, 2, 2, 2], 0x0a),
    ([8, 4, 2, 2], 0x0a),
    ([0, 2, 2, 2], 0x1f),
    ([4, 4, 2, 1], 0x2d),
];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisArtsStudio"
        && p.bank == "mn_home_house_minneapolisartsstudio"
        && (p.width, p.height) == (20, 8)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&([a, b, w, h], _)| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &(rect, _)) in RECTS.iter().enumerate() {
        trade_walls::station(mesh, g, plots, b'D', rect, |k| printworks::art_shop(k, i));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn studio_source_art_and_activity_aisles() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisArtsStudio")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            22
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(4, 5), (5, 5), (14, 4), (16, 5), (2, 6), (2, 7), (3, 7)] {
            assert!(!owns(p, x, z));
        }
    }
}
