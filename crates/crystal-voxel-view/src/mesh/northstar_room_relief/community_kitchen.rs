use super::{GridGeometry, Plan, Plot, TerrainMeshData, bakehouse, plans, trade_walls};

const RECTS: [([usize; 4], u16); 3] =
    [([2, 2, 2, 2], 0x15), ([12, 2, 4, 2], 0), ([16, 2, 2, 2], 0)];
fn source(p: &Plan) -> bool {
    p.map == "MnMinneapolisCommunityKitchen"
        && p.bank == "mn_home_game_corner_minneapoliscommunitykitchen"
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
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else { return };
    if !source(p) {
        return;
    }
    for (index, &(rect, _)) in RECTS.iter().enumerate() {
        trade_walls::station(mesh, g, plots, b'D', rect, |k| bakehouse::supper(k, index));
    }
    trade_walls::station(mesh, g, plots, b'W', [6, 1, 1, 4], bakehouse::pass);
    trade_walls::station(mesh, g, plots, b'W', [6, 5, 2, 1], bakehouse::receipt);
    trade_walls::station(mesh, g, plots, b'W', [9, 2, 1, 2], bakehouse::bowls);
    trade_walls::station(mesh, g, plots, b'W', [0, 2, 1, 2], bakehouse::bowls);
    trade_walls::station(mesh, g, plots, b'W', [0, 6, 1, 2], bakehouse::flour);
    trade_walls::station(mesh, g, plots, b'W', [8, 1, 4, 1], bakehouse::shelf);
    trade_walls::station(mesh, g, plots, b'W', [12, 0, 6, 2], bakehouse::tile_wall);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kitchen_original_fixture_station_and_exit_safe() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnMinneapolisCommunityKitchen")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            16
        );
        assert!(owns(p, 12, 3));
        for (x, z) in [(2, 7), (3, 7), (2, 6), (12, 4), (14, 4), (15, 4), (16, 4)] {
            assert!(!owns(p, x, z));
        }
    }
}
