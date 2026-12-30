//! Tiered seating over the exact blocked Grandstand seat cells.  Native
//! stage, aisles, actors and exits retain their original standing plane.
use super::{Kit, plans};

fn tier_rise(row: usize) -> Option<f32> {
    match row {
        10 | 11 => Some(0.),
        14 | 15 => Some(4.),
        18 | 19 => Some(8.),
        22 | 23 => Some(12.),
        _ => None,
    }
}

pub(super) fn fixture(k: &mut Kit<'_>, role: u8) -> bool {
    let p = &plans()[k.plot.plan];
    if p.map != "MnFairGrandstand" || role != b'B' || p.role(k.plot.x, k.plot.z) != b'B' {
        return false;
    }
    let Some(rise) = tier_rise(k.plot.z) else {
        return false;
    };
    // A continuous concrete seating terrace, not individual floating stools.
    // Adjacent authenticated B cells meet on their 16px shared boundary;
    // each cell remains entirely within its own claimed source quarter.
    // The larger rear banks have a dark riser and a slim concrete tread.
    k.block([0., 16., 0., rise + 0.85, 0., 16.], k.p.body);
    k.block([0., 16., rise + 0.85, rise + 1.2, 0., 16.], k.p.cap);
    let red = [0.46, 0.085, 0.11];
    let deep = [0.21, 0.032, 0.055];
    for x in [1.0, 13.1] {
        k.block([x, x + 1.9, rise + 1.2, rise + 4.6, 3., 13.7], k.p.dark);
        k.block([x, x + 1.9, rise + 4.6, rise + 6.0, 2., 13.9], k.p.edge);
    }
    k.block([2.1, 13.9, rise + 3.3, rise + 5.2, 2.1, 12.9], red);
    k.block([1.9, 14.1, rise + 4.9, rise + 11.7, 12.4, 14.8], deep);
    k.block([2.8, 13.2, rise + 5.4, rise + 11.1, 11.9, 12.45], red);
    true
}

#[cfg(test)]
mod tests {
    use super::super::{GridGeometry, Plot, TerrainMeshData, finish};
    use super::*;

    #[test]
    fn native_grandstand_blocked_banks_rise_without_claiming_walkable_aisles() {
        let (plan, p) = plans()
            .iter()
            .enumerate()
            .find(|(_, p)| p.map == "MnFairGrandstand")
            .unwrap();
        assert_eq!((p.width, p.height), (36, 28));
        let grid = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut row_counts = std::collections::BTreeMap::new();
        for z in 0..p.height {
            for x in 0..p.width {
                let role = p.role(x, z);
                let plot = Plot {
                    column: 0,
                    row: 0,
                    x,
                    z,
                    role,
                    plan,
                };
                let mut mesh = TerrainMeshData {
                    footing_heights: vec![0.; 4],
                    ..Default::default()
                };
                let mut kit = Kit {
                    mesh: &mut mesh,
                    grid: &grid,
                    plot,
                    p: finish("fairStadium"),
                    origin: [0.; 2],
                    scale: [1.; 3],
                };
                let claimed = fixture(&mut kit, role);
                assert_eq!(claimed, role == b'B', "({x}, {z})");
                if claimed {
                    *row_counts.entry(z).or_insert(0) += 1;
                    let rise = tier_rise(z).unwrap();
                    let verts = &mesh.solid.positions;
                    assert!(
                        verts
                            .iter()
                            .all(|v| v[0] >= 0. && v[0] <= 16. && v[2] >= 0. && v[2] <= 16.)
                    );
                    assert!(verts.iter().any(|v| *v == [0., rise + 1.2, 0.]));
                    assert!(verts.iter().any(|v| *v == [16., rise + 1.2, 16.]));
                    assert_eq!(verts.iter().map(|v| v[1]).fold(0., f32::max), rise + 11.7);
                } else {
                    assert!(mesh.solid.positions.is_empty());
                }
                assert_eq!(mesh.footing_heights, vec![0.; 4]);
            }
        }
        assert_eq!(
            row_counts.into_iter().collect::<Vec<_>>(),
            vec![
                (10, 12),
                (11, 12),
                (14, 12),
                (15, 12),
                (18, 12),
                (19, 12),
                (22, 12),
                (23, 12)
            ]
        );
    }
}
