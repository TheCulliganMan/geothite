use super::*;
const DARK: Paint = [0.055, 0.12, 0.20];
const STEEL: Paint = [0.23, 0.36, 0.47];
const CAP: Paint = [0.43, 0.60, 0.68];
const PALE: Paint = [0.67, 0.80, 0.80];
const BLUE: Paint = [0.10, 0.39, 0.56];
const CYAN: Paint = [0.21, 0.76, 0.9];
const CREAM: Paint = [0.97, 0.84, 0.42];
const GOLD: Paint = [0.79, 0.45, 0.16];
const AMPS: [[usize; 4]; 2] = [[2, 8, 6, 2], [10, 8, 6, 2]];
const DUCTS: [[usize; 4]; 2] = [[4, 10, 2, 2], [12, 10, 2, 2]];
fn source(p: &Plan) -> bool {
    p.map == "MnIceTransmitter"
        && p.bank == "mn_ice_transmitter"
        && (p.width, p.height) == (18, 16)
        && AMPS.iter().enumerate().all(|(n, &[x, z, w, h])| {
            (z..z + h).all(|j| {
                (x..x + w).all(|i| {
                    p.cell(i, j)
                        == Some((
                            if i < x + 2 {
                                0x10
                            } else if i >= x + 4 {
                                0x11
                            } else {
                                0x1c + n as u16
                            },
                            b'M',
                        ))
                })
            })
        })
        && DUCTS.iter().all(|&[x, z, w, h]| {
            (z..z + h).all(|j| (x..x + w).all(|i| p.cell(i, j) == Some((0x15, b'M'))))
        })
}
fn owns(p: &Plan, x: usize, z: usize) -> bool {
    source(p)
        && AMPS
            .iter()
            .chain(DUCTS.iter())
            .any(|&[a, b, w, h]| (a..a + w).contains(&x) && (b..b + h).contains(&z))
}
pub(super) fn fixture(k: &mut Kit<'_>, p: &Plan) -> bool {
    if !owns(p, k.plot.x, k.plot.z) {
        return false;
    }
    k.block([0., 16., 0., 0.08, 0., 16.], STEEL);
    true
}
fn amp(k: &mut Kit<'_>, analog: bool) {
    k.block([0.8, 15.2, 0., 0.75, 1.25, 14.75], DARK);
    for x in [1.55, 12.7] {
        k.block([x, x + 1.75, 0.75, 2.7, 2.4, 13.6], STEEL);
    }
    // Two authentic low cylindrical amplifier housings. Radiused shoulder
    // ends, dark steel sides, bright metal cap ribs from the native art.
    let pt = |x: f32, i: usize, r: f32| {
        let a = i as f32 * std::f32::consts::TAU / 40.;
        [x, 7.25 + 5.15 * r * a.cos(), 8. + 6.65 * r * a.sin()]
    };
    for (a, b, r, s, c) in [
        (0.55, 1.6, 0.62, 1., STEEL),
        (1.6, 14.4, 1., 1., STEEL),
        (14.4, 15.45, 1., 0.62, STEEL),
        (0.55, 0.55, 0.62, 0., DARK),
        (15.45, 15.45, 0.62, 0., DARK),
    ] {
        for i in 0..40 {
            let mut q = [pt(a, i, r), pt(b, i, s), pt(b, i + 1, s), pt(a, i + 1, r)];
            if s == 0. {
                q.rotate_right(1);
            }
            k.face(q, if i < 7 || i > 33 { CAP } else { c });
        }
    }
    for x in [1.75, 3.0, 12.78, 14.0] {
        for i in 0..40 {
            let q = [
                pt(x, i, 1.015),
                pt(x + 0.22, i, 1.015),
                pt(x + 0.22, i + 1, 1.015),
                pt(x, i + 1, 1.015),
            ];
            k.face(q, if i < 7 || i > 33 { PALE } else { CAP });
        }
    }
    for x in [2.15, 13.1] {
        for j in 0..3 {
            let z = 5.2 + j as f32 * 1.7;
            let y = 7.25 + 5.15 * (1. - ((z - 8.) / 6.65).powi(2)).sqrt();
            k.block([x, x + 0.16, y - 0.04, y + 0.045, z, z + 0.6], DARK);
        }
    }
    // The front-facing inclined center gauge reproduces the actual yellow
    // needle meter on the left and cyan triple signal bars on the right.
    let y = |z: f32| 12.95 - (z - 8.) * 0.31;
    let v = |x: f32, z: f32, d: f32| [x, y(z) + d, z];
    // Raised front bezel sits above the curved steel cylinder, not
    // clipped through hidden body geometry.
    for x in [3.2, 12.8] {
        let mut q = [
            [x, 10.0, 8.5],
            [x, 9.4, 13.4],
            v(x, 13.4, 0.13),
            v(x, 8.5, 0.13),
        ];
        if x > 8. {
            q.reverse();
        }
        k.face(q, STEEL);
    }
    k.face(
        [
            [3.2, 9.4, 13.4],
            [12.8, 9.4, 13.4],
            v(12.8, 13.4, 0.13),
            v(3.2, 13.4, 0.13),
        ],
        CAP,
    );
    k.face(
        [
            v(3.2, 8.5, 0.13),
            v(3.2, 13.4, 0.13),
            v(12.8, 13.4, 0.13),
            v(12.8, 8.5, 0.13),
        ],
        DARK,
    );
    k.face(
        [
            v(3.46, 8.8, 0.16),
            v(3.46, 13.1, 0.16),
            v(12.54, 13.1, 0.16),
            v(12.54, 8.8, 0.16),
        ],
        if analog { GOLD } else { BLUE },
    );
    if analog {
        k.face(
            [
                v(3.73, 9.05, 0.19),
                v(3.73, 12.78, 0.19),
                v(12.27, 12.78, 0.19),
                v(12.27, 9.05, 0.19),
            ],
            CREAM,
        );
        for i in 0..7 {
            let x = 4.1 + i as f32 * 1.3;
            let z = 9.25 + (i as f32 - 3.).abs() * 0.08;
            k.face(
                [
                    v(x, z, 0.22),
                    v(x, z + 0.65, 0.22),
                    v(x + 0.08, z + 0.65, 0.22),
                    v(x + 0.08, z, 0.22),
                ],
                DARK,
            );
        }
        k.face(
            [
                v(7.8, 12.56, 0.24),
                v(8.12, 12.56, 0.24),
                v(10.7, 9.43, 0.24),
                v(10.44, 9.51, 0.24),
            ],
            DARK,
        );
    } else {
        for (z, end) in [(9.34, 9.4), (10.45, 10.8), (11.56, 12.15)] {
            k.face(
                [
                    v(4.05, z, 0.22),
                    v(4.05, z + 0.48, 0.22),
                    v(end, z + 0.48, 0.22),
                    v(end, z, 0.22),
                ],
                CYAN,
            );
            k.face(
                [
                    v(end - 0.45, z, 0.25),
                    v(end - 0.45, z + 0.48, 0.25),
                    v(end, z + 0.48, 0.25),
                    v(end, z, 0.25),
                ],
                PALE,
            );
        }
    }
}
fn duct(k: &mut Kit<'_>) {
    // Source two vertical cooling duct legs, projecting south from each
    // amplifier. Inset four steel louvers and no raised false floor.
    k.block([1.1, 14.9, 0., 0.7, 0.5, 15.5], DARK);
    k.block([1.5, 14.5, 0.7, 2.4, 0.75, 15.25], STEEL);
    k.block([0.9, 15.1, 2.4, 3.1, 0.45, 15.55], CAP);
    k.block([1.6, 14.4, 3.1, 3.25, 1.15, 14.85], DARK);
    for i in 0..4 {
        let x = 2.0 + i as f32 * 3.1;
        k.block([x, x + 1.18, 3.25, 4.6, 1.55, 14.45], STEEL);
        k.block([x + 0.15, x + 0.42, 4.6, 4.7, 1.55, 14.45], PALE);
    }
    for z in [1.05, 14.3] {
        k.block([1.2, 14.8, 3.25, 4.6, z, z + 0.6], CAP);
    }
}
pub(super) fn append(mesh: &mut TerrainMeshData, g: &GridGeometry, plots: &[Plot]) {
    let Some(p) = plots.first().map(|p| &plans()[p.plan]) else {
        return;
    };
    if !source(p) {
        return;
    }
    for (i, &r) in AMPS.iter().chain(DUCTS.iter()).enumerate() {
        let Some(group) = link::group(mesh, g, plots, b'M', r) else {
            continue;
        };
        let mut k = link::model(mesh, g, &group, finish(&p.style));
        let start = k.mesh.solid.positions.len();
        if i < 2 {
            amp(&mut k, i == 0)
        } else {
            duct(&mut k)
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
    fn actual_transmitter_amplifiers_do_not_replace_bells_mic_or_live_status() {
        let p = plans()
            .iter()
            .find(|p| p.map == "MnIceTransmitter")
            .unwrap();
        assert!(source(p));
        assert_eq!(
            (0..p.height)
                .flat_map(|z| (0..p.width).map(move |x| (x, z)))
                .filter(|&(x, z)| owns(p, x, z))
                .count(),
            32
        );
        for (x, z) in [
            (9, 5),
            (8, 2),
            (8, 4),
            (9, 7),
            (9, 12),
            (9, 13),
            (2, 4),
            (14, 4),
        ] {
            assert!(!owns(p, x, z));
        }
    }
}
