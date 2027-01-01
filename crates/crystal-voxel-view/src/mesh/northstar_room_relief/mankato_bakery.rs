use super::{GridGeometry, Plan, Plot, TerrainMeshData, bakehouse, plans, trade_walls};

const RECTS: [[usize; 4]; 9] = [
    [2, 2, 2, 2],
    [4, 2, 2, 2],
    [8, 2, 2, 2],
    [2, 6, 4, 2],
    [9, 7, 2, 2],
    [12, 6, 2, 2],
    [16, 2, 4, 2],
    [18, 6, 2, 2],
    [20, 6, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 3 => 7,
        1 => 0x0f,
        2 => 0x1b,
        4 => match (x, z) {
            (9, 7) => 8,
            (10, 7) => 9,
            (9, 8) => 0x0c,
            _ => 0x0d,
        },
        5 => 0x49,
        _ => 0,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoBakery"
        && p.bank == "mn_home_players_house_duluthcommunitykitchen"
        && (p.width, p.height) == (24, 12)
        && RECTS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((expected(n, i, j), b'D'))))
        })
}
#[cfg(test)]
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && RECTS
            .iter()
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}

pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|plot| &plans()[plot.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &rect) in RECTS.iter().enumerate() {
        trade_walls::station(mesh, g, plots, b'D', rect, |k| bakehouse::bakery(k, i));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bread_station_and_bakery_access() {
        let p = plans().iter().find(|p| p.map == "MnMankatoBakery").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            44
        );
        assert!(owns(p, 16, 3));
        for (x, z) in [(16, 4), (17, 4), (8, 11), (9, 11), (18, 8), (20, 8), (9, 9)] {
            assert!(!owns(p, x, z));
        }
    }
}
