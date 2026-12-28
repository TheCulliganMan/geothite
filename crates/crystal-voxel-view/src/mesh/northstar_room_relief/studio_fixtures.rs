use super::*;
const OAK: Paint = [0.40, 0.21, 0.13];
const GOLD: Paint = [0.72, 0.39, 0.20];
const DARK: Paint = [0.10, 0.09, 0.13];
const BLUE: Paint = [0.13, 0.24, 0.33];
const STEEL: Paint = [0.40, 0.56, 0.65];
const PALE: Paint = [0.67, 0.81, 0.84];
const CYAN: Paint = [0.24, 0.79, 0.86];
const RECTS: [([usize; 4], u16); 7] = [
    ([2, 2, 2, 2], 0x19),
    ([2, 8, 2, 2], 0x19),
    ([14, 8, 2, 2], 0x19),
    ([6, 8, 2, 2], 0x2b),
    ([8, 8, 2, 2], 0x2c),
    ([12, 8, 2, 2], 0x2e),
    ([8, 10, 2, 2], 0x2f),
];
fn source(p: &Plan) -> bool {
    p.map == "MnIceStudio"
        && p.bank == "mn_ice_studio"
        && (p.width, p.height) == (18, 14)
        && RECTS.iter().all(|&([x, z, w, h], id)| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((id, b'M'))))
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
    k.block([0., 16., 0., 0.07, 0., 16.], [0.48, 0.28, 0.20]);
    true
}
fn speaker(k: &mut Kit<'_>) {
    // Authored two-channel wooden speaker cabinet: twin cones visible
    // toward the actual center aisle rather than printed onto a top tile.
    k.block([0.65, 15.35, 0., 1.2, 0.65, 15.35], DARK);
    k.block([0.9, 15.1, 1.2, 19.3, 1., 14.5], OAK);
    k.block([0.6, 15.4, 19.3, 20., 0.7, 14.9], GOLD);
    k.block([1.5, 14.5, 2., 18.65, 14.5, 14.75], DARK);
    for cx in [4.35, 11.65] {
        let cy = 9.2;
        let point = |r: f32, a: f32, z: f32| [cx + r * a.cos(), cy + r * a.sin(), z];
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 32.;
            for q in [
                (3.2, 14.78, 2.9, 15.0, GOLD),
                (2.9, 15.0, 2.65, 14.85, OAK),
                (2.65, 14.85, 0.75, 14.97, DARK),
                (0.75, 14.97, 0.0, 15.13, BLUE),
            ] {
                k.face(
                    [
                        point(q.0, a, q.1),
                        point(q.0, b, q.1),
                        point(q.2, b, q.3),
                        point(q.2, a, q.3),
                    ],
                    q.4,
                );
            }
        }
        k.block([cx - 1.8, cx + 1.8, 3.25, 4.05, 14.78, 15.0], GOLD);
    }
    for x in [2.0, 13.8] {
        for y in [2.6, 18.1] {
            k.block([x - 0.1, x + 0.1, y, y + 0.3, 14.75, 15.0], PALE);
        }
    }
}
fn base(k: &mut Kit<'_>) {
    k.block([0.35, 15.65, 0., 0.85, 0.9, 15.1], DARK);
    k.block([0.4, 15.6, 0.85, 6.4, 1.0, 14.8], OAK);
    k.block([0.15, 15.85, 6.4, 6.9, 0.4, 15.6], GOLD);
    k.block([0.45, 15.55, 1.3, 5.9, 14.8, 15.05], DARK);
    k.block([0.9, 15.1, 1.75, 5.45, 15.05, 15.22], BLUE);
}
fn mixer(k: &mut Kit<'_>) {
    base(k);
    let z0 = 2.1;
    let z1 = 13.7;
    k.block([0.9, 15.1, 6.9, 7.4, z0, z1], DARK);
    // Physical console slopes and separate track channels follow the
    // real source banks either side of microphone/diagnostic headset.
    let y = |z: f32| 9.8 - z * 0.13;
    let v = |x: f32, z: f32, h: f32| [x, y(z) + h, z];
    k.face(
        [
            v(1.1, z0, 0.),
            v(1.1, z1, 0.),
            v(14.9, z1, 0.),
            v(14.9, z0, 0.),
        ],
        BLUE,
    );
    for x in [1.1, 14.9] {
        let mut q = [[x, 7.4, z0], [x, 7.4, z1], v(x, z1, 0.), v(x, z0, 0.)];
        if x > 8. {
            q.reverse();
        }
        k.face(q, DARK);
    }
    for i in 0..7 {
        let x = 1.9 + i as f32 * 1.91;
        k.face(
            [
                v(x - 0.11, 5.25, 0.07),
                v(x - 0.11, 12.15, 0.07),
                v(x + 0.11, 12.15, 0.07),
                v(x + 0.11, 5.25, 0.07),
            ],
            DARK,
        );
        let z = 6.0 + ((i * 13) % 5) as f32 * 0.95;
        k.block(
            [x - 0.39, x + 0.39, y(z) - 0.02, y(z) + 0.29, z, z + 0.65],
            STEEL,
        );
        k.ring(
            [x, 3.1],
            &[
                (0.42, y(3.1), DARK),
                (0.42, y(3.1) + 0.45, STEEL),
                (0., y(3.1) + 0.45, PALE),
            ],
        );
        k.block(
            [x - 0.21, x + 0.21, y(4.35), y(4.35) + 0.22, 4.15, 4.55],
            if i % 3 == 0 { GOLD } else { CYAN },
        );
    }
}
fn microphone(k: &mut Kit<'_>) {
    base(k);
    k.ring(
        [8., 8.],
        &[
            (2.55, 6.9, DARK),
            (2.55, 7.15, BLUE),
            (1.6, 7.72, STEEL),
            (0.55, 7.95, STEEL),
            (0.36, 12.65, STEEL),
            (0.8, 13.3, DARK),
            (0., 13.3, DARK),
        ],
    );
    // Overslung capsule shock mount with actual silver horizontal grill.
    k.ring(
        [8., 8.],
        &[
            (0.85, 13.0, BLUE),
            (1.45, 14.1, STEEL),
            (1.67, 15.1, PALE),
            (1.67, 18.0, PALE),
            (1.38, 18.85, STEEL),
            (0.0, 19.05, PALE),
        ],
    );
    for y in [15.3, 15.95, 16.6, 17.25, 17.9] {
        k.ring([8., 8.], &[(1.675, y, DARK), (1.675, y + 0.11, DARK)]);
    }
    for x in [6.1, 9.45] {
        k.block([x, x + 0.45, 12.6, 15.2, 7.65, 8.35], DARK);
    }
}
fn chair(k: &mut Kit<'_>) {
    for x in [3.1, 11.7] {
        for z in [3.8, 11.6] {
            k.block([x, x + 1.0, 0., 6.2, z, z + 1.0], OAK);
        }
    }
    k.block([2.6, 13.4, 6.2, 7.2, 3.1, 13.1], GOLD);
    k.block([2.9, 13.1, 7.2, 7.6, 3.4, 12.8], OAK);
    for x in [2.9, 12.25] {
        k.block([x, x + 0.85, 7.5, 15.6, 11.7, 12.7], OAK);
    }
    k.block([2.6, 13.4, 14.9, 15.7, 11.35, 13.05], GOLD);
    k.block([3.55, 12.45, 8.65, 14.9, 11.9, 12.5], DARK);
    for x in [4.2, 6.4, 8.6, 10.8] {
        k.block([x, x + 0.7, 8.65, 14.9, 12.5, 12.75], GOLD);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for &(r, id) in &RECTS {
        let Some(group) = link::group(mesh, g, plots, b'M', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        match id {
            0x19 => speaker(&mut k),
            0x2b | 0x2e => mixer(&mut k),
            0x2c => microphone(&mut k),
            _ => chair(&mut k),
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
    fn studio_stage_authentic_nontrigger_fixtures_keep_deck_sequence_and_headset() {
        let p = plans().iter().find(|p| p.map == "MnIceStudio").unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            28
        );
        for (x, z) in [(4, 4), (8, 4), (12, 4), (8, 2), (14, 2), (10, 8), (11, 8)] {
            assert!(!owns(p, x, z));
        }
    }
}
