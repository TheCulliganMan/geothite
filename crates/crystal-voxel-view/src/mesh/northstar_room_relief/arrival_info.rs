use super::*;
const OAK: Paint = [0.45, 0.26, 0.14];
const DARK: Paint = [0.13, 0.12, 0.12];
const GOLD: Paint = [0.74, 0.49, 0.22];
const PAPER: Paint = [0.88, 0.86, 0.61];
const WATER: Paint = [0.35, 0.61, 0.72];
const GREEN: Paint = [0.24, 0.43, 0.30];
const STEEL: Paint = [0.31, 0.39, 0.44];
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
fn desk(k: &mut Kit<'_>) {
    k.block([0.75, 15.25, 0., 0.65, 0.75, 15.25], DARK);
    k.block([1., 15., 0.65, 5.9, 1., 15.], OAK);
    k.block([0.45, 15.55, 5.9, 6.4, 0.45, 15.55], GOLD);
    for x in [1.65, 8.2] {
        k.block([x, x + 6.1, 1.5, 5.1, 15., 15.28], DARK);
        k.block([x + 0.3, x + 5.8, 1.8, 4.8, 15.28, 15.5], OAK);
        k.block([x + 2.05, x + 4.05, 3.45, 3.8, 15.5, 15.72], GOLD);
    }
}
fn sloped_y(z: f32) -> f32 {
    6.6 + (14. - z) * 0.46
}
fn chart(k: &mut Kit<'_>, wall: bool) {
    desk(k);
    let slope = |z: f32| if wall { sloped_y(z) } else { 6.58 };
    k.face(
        [
            [1.2, slope(2.), 2.],
            [1.2, slope(14.), 14.],
            [14.8, slope(14.), 14.],
            [14.8, slope(2.), 2.],
        ],
        PAPER,
    );
    if wall {
        for x in [1.0, 14.6] {
            k.block([x, x + 0.4, 6.4, 12.4, 1.6, 2.4], GOLD);
        }
    }
    for x in [0.9, 14.7] {
        k.face(
            [
                [x, slope(2.) + 0.08, 2.],
                [x, slope(14.) + 0.08, 14.],
                [x + 0.4, slope(14.) + 0.08, 14.],
                [x + 0.4, slope(2.) + 0.08, 2.],
            ],
            GOLD,
        );
    }
    // Authored cartographic blue water outline traced as physical chart
    // inlay, with the desk's separate river map and route markers.
    let pts = if wall {
        [
            (2.3, 11.5),
            (3.8, 10.6),
            (5.3, 8.7),
            (6.8, 9.1),
            (8.3, 7.4),
            (9.8, 5.8),
            (11.3, 6.3),
            (13.2, 4.3),
        ]
    } else {
        [
            (2.3, 3.9),
            (3.7, 5.8),
            (5.4, 7.4),
            (6.8, 7.),
            (8.2, 8.6),
            (9.8, 10.5),
            (11.4, 9.5),
            (13.4, 7.8),
        ]
    };
    for p in pts.windows(2) {
        let (a, b) = p[0];
        let (c, d) = p[1];
        let mut ribbon = [
            [a - 0.3, slope(b) + 0.12, b],
            [a + 0.35, slope(b) + 0.12, b],
            [c + 0.35, slope(d) + 0.12, d],
            [c - 0.3, slope(d) + 0.12, d],
        ];
        if d > b {
            ribbon.reverse();
        }
        k.face(ribbon, WATER);
    }
    for (x, z) in [(3.5, 12.), (7.5, 4.), (10.8, 11.7), (12.8, 5.5)] {
        k.block(
            [
                x - 0.18,
                x + 0.18,
                slope(z) + 0.03,
                slope(z) + 0.29,
                z - 0.18,
                z + 0.18,
            ],
            DARK,
        );
    }
}
fn radio(k: &mut Kit<'_>) {
    desk(k);
    k.block([0.9, 15.1, 6.4, 11.9, 2.2, 13.9], DARK);
    k.block([1.2, 14.8, 6.75, 11.6, 13.9, 14.2], STEEL);
    k.block([2.0, 7.7, 8.8, 10.95, 14.2, 14.45], GOLD);
    k.block([2.35, 7.35, 9.13, 10.62, 14.45, 14.55], PAPER);
    for i in 0..5 {
        let x = 2.6 + i as f32 * 0.97;
        k.block([x, x + 0.13, 9.4, 10.25, 14.55, 14.62], DARK);
    }
    for z in [5.1, 7.9, 10.7] {
        k.block([9., 13.8, 11.9, 12.06, z, z + 0.45], STEEL);
    }
    for i in 0..3 {
        let y = 7.3 + i as f32 * 1.23;
        k.block([9.15, 14., y, y + 0.34, 14.2, 14.37], DARK);
    }
    for x in [3., 6.2] {
        k.block([x, x + 1.45, 7.1, 8.2, 14.2, 14.75], GOLD);
    }
    k.block([14., 14.4, 11.9, 15.8, 3.2, 3.6], DARK);
    k.block([13.8, 14.6, 15.8, 16., 3., 3.8], STEEL);
}
fn gear(k: &mut Kit<'_>) {
    desk(k);
    k.block([1.0, 15., 6.4, 14.2, 1.0, 1.55], OAK);
    k.block([0.5, 15.5, 14.2, 14.7, 0.65, 3.9], GOLD);
    // Source ranger pack with real webbing and pocket.
    k.block([1.7, 7.5, 6.4, 11.7, 3.1, 10.5], GREEN);
    k.block([2.05, 7.15, 11.7, 12.25, 3.45, 9.8], GREEN);
    k.block([2.65, 6.55, 7.1, 10.2, 10.5, 11.5], DARK);
    k.block([2.85, 6.35, 7.3, 9.95, 11.5, 11.75], GREEN);
    for x in [2.5, 6.1] {
        k.block([x, x + 0.55, 8.3, 12.2, 10.5, 10.9], GOLD);
    }
    k.block([3.2, 6., 12.25, 12.65, 5.5, 6.05], DARK);
    // Parka hangs on its source hook. Shoulders and sleeves tapered.
    k.block([11.65, 12.05, 13.1, 13.7, 1.5, 5.0], DARK);
    k.face(
        [
            [9.4, 7.1, 6.1],
            [14.25, 7.1, 6.1],
            [13.55, 12.8, 5.1],
            [10.1, 12.8, 5.1],
        ],
        GREEN,
    );
    k.face(
        [
            [8.6, 7.8, 6.35],
            [10.15, 7.25, 6.35],
            [10.55, 12.3, 5.3],
            [9.7, 12.3, 5.3],
        ],
        GREEN,
    );
    k.face(
        [
            [13.5, 7.25, 6.35],
            [15.1, 7.8, 6.35],
            [13.9, 12.3, 5.3],
            [13.1, 12.3, 5.3],
        ],
        GREEN,
    );
    k.block([11.75, 12., 7.3, 12.5, 6.12, 6.3], GOLD);
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in RECTS.iter().enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'D', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match i {
            0 => chart(&mut k, true),
            1 => radio(&mut k),
            2 => gear(&mut k),
            _ => chart(&mut k, false),
        }
        k.mesh.solid.uvs[start..].fill(crate::scenery_finish::ATLAS_PAINT_UV);
        let end = k.mesh.solid.positions.len();
        k.mesh.solid.cutaway_ranges.push(start..end);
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
