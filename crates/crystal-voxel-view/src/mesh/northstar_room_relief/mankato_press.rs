use super::{GridGeometry, Plan, Plot, TerrainMeshData, printworks, plans, trade_walls};

const RECTS: [[usize; 4]; 7] = [
    [0, 0, 4, 2],
    [8, 0, 6, 2],
    [7, 3, 2, 2],
    [3, 4, 2, 1],
    [0, 6, 1, 2],
    [14, 2, 4, 2],
    [18, 2, 2, 2],
];
fn expected(n: usize, x: usize, z: usize) -> u16 {
    match n {
        0 | 1 => 4,
        2 => match (x, z) {
            (7, 3) => 1,
            (8, 3) => 2,
            (7, 4) => 0x0c,
            _ => 0x0d,
        },
        3 => {
            if x == 3 {
                0x0c
            } else {
                0x0d
            }
        }
        4 => 6,
        _ => 0x0a,
    }
}
fn source(p: &Plan) -> bool {
    p.map == "MnMankatoPress"
        && p.bank == "mn_home_house_stpaulsummitpresshouse"
        && (p.width, p.height) == (22, 8)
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
        trade_walls::station(mesh, g, plots, b'D', rect, |k| printworks::newspaper(k, i));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_mankato_press_proofs_and_walkable_read_access() {
        let p = plans().iter().find(|p| p.map == "MnMankatoPress").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            40
        );
        assert!(owns(p, 14, 3));
        for (x, z) in [(14, 4), (15, 4), (2, 7), (3, 7), (7, 1), (3, 5), (7, 5)] {
            assert!(!owns(p, x, z));
        }
    }
}
