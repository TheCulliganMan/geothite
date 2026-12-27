//! A raised enamel heart on Winona's south roof and a matching street plaque.

use super::{Clinic, Elevation, Facade, GOLD, IRON, Paint, STONE, Structure, TIMBER};

pub(super) fn applies(town: &str, site: Facade) -> bool {
    town == "MnWinona" && site.style == Clinic
}

pub(super) fn roof(house: &mut Structure<'_>, eave: f32, run: f32, rise: f32) {
    let length = run.hypot(rise);
    let (sin, cos) = (rise / length, run / length);
    // The edge of the brass setting follows the pitch of the roof. Lift
    // each succeeding layer along its normal, away from the sheet metal.
    heart(house, |x, y, lift| {
        let along = length * 0.46 + y;
        [
            3. + x,
            eave + along * sin + lift * cos,
            along * cos - lift * sin,
        ]
    });
}

/// Hand-seamed metal roofing follows the actual hip's slanted surface.
/// The center of the south slope stays free for the historic raised heart.
#[allow(clippy::too_many_arguments)]
pub(super) fn standing_seams(
    house: &mut Structure<'_>,
    w: f32,
    d: f32,
    eave: f32,
    rise: f32,
    inset: f32,
    run: f32,
    snowy: bool,
) {
    let shade = if snowy {
        [0.60, 0.70, 0.79]
    } else {
        [0.31, 0.12, 0.07]
    };
    let edge = if snowy {
        [0.86, 0.94, 0.97]
    } else {
        [0.74, 0.30, 0.16]
    };
    for rear in [false, true] {
        for i in 0..8 {
            let u = (i as f32 + 0.65) / 8.;
            if !rear && (0.20..=0.57).contains(&u) {
                continue;
            }
            let pos = |t: f32, dx: f32, lift: f32| {
                let x = inset * t + (w - 2. * inset * t) * u + dx;
                [
                    x,
                    eave + rise * t + lift,
                    if rear { d - run * t } else { run * t },
                ]
            };
            for (lo, hi, ink, lift) in [(-0.045, 0.035, shade, 0.032), (0.018, 0.041, edge, 0.052)]
            {
                let mut q = [
                    pos(0.06, lo, lift),
                    pos(0.06, hi, lift),
                    pos(0.98, hi, lift),
                    pos(0.98, lo, lift),
                ];
                if rear {
                    q.reverse();
                }
                house.panel(q, ink);
            }
        }
    }
}

pub(super) fn sign(house: &mut Structure<'_>, street: Elevation) {
    let h = street.wall * 0.5;
    house.block([4., 6.], [0., h], [0.23, street.setback + 0.01], TIMBER);
    house.block([4., 6.], [0., 0.22], [0.11, 0.24], IRON);
    house.block([4., 6.], [h - 0.13, h], [0.12, 0.24], Clinic.finishes().1);
    house.block([4.06, 5.94], [0.26, h - 0.16], [0.19, 0.24], GOLD);
    house.block([4.12, 5.88], [0.32, h - 0.22], [0.16, 0.20], IRON);
    for x in [4.23, 5.77] {
        for y in [0.44, h - 0.34] {
            house.block(
                [x - 0.04, x + 0.04],
                [y - 0.04, y + 0.04],
                [0.13, 0.17],
                GOLD,
            );
        }
    }
    // Increasing local depth goes north, so lift toward the street.
    heart(house, |x, y, lift| {
        [5. + x * 0.63, h * 0.5 + 0.12 + y * 0.63, 0.16 - lift * 0.63]
    });
}

const RED: Paint = [0.84, 0.035, 0.043];
const RIM: Paint = [0.52, 0.19, 0.044];

fn heart(house: &mut Structure<'_>, point: impl Fn(f32, f32, f32) -> [f32; 3]) {
    // Start at the cleft and walk counterclockwise as seen from the street.
    let outline: [[f32; 2]; 18] = [
        [0., 0.47],
        [-0.22, 0.76],
        [-0.50, 0.88],
        [-0.83, 0.81],
        [-1.05, 0.59],
        [-1.14, 0.30],
        [-1.09, 0.],
        [-0.91, -0.26],
        [-0.56, -0.57],
        [0., -1.07],
        [0.56, -0.57],
        [0.91, -0.26],
        [1.09, 0.],
        [1.14, 0.30],
        [1.05, 0.59],
        [0.83, 0.81],
        [0.50, 0.88],
        [0.22, 0.76],
    ];
    let ring = |i: usize, radius: f32, lift: f32| {
        let [x, y] = outline[i % outline.len()];
        point(x * radius, y * radius, lift)
    };
    for i in 0..outline.len() {
        for (r0, z0, r1, z1, color) in [
            (1.08, -0.01, 1.08, 0.075, RIM),
            (1.08, 0.075, 1., 0.12, GOLD),
            (1., 0.12, 0.86, 0.12, STONE),
            (0.86, 0.12, 0.81, 0.19, Clinic.finishes().1),
        ] {
            house.panel(
                [
                    ring(i, r0, z0),
                    ring(i + 1, r0, z0),
                    ring(i + 1, r1, z1),
                    ring(i, r1, z1),
                ],
                color,
            );
        }
    }
    let face = |i| ring(i, 0.81, 0.19);
    for i in (0..outline.len()).step_by(2) {
        house.panel(
            [point(0., 0., 0.19), face(i), face(i + 1), face(i + 2)],
            RED,
        );
    }
    let pulse = [
        [-0.67, 0.08],
        [-0.34, 0.08],
        [-0.18, 0.35],
        [0.045, -0.26],
        [0.24, 0.08],
        [0.67, 0.08],
    ];
    for edge in pulse.windows(2) {
        let [x0, y0] = edge[0];
        let [x1, y1] = edge[1];
        house.panel(
            [
                point(x0, y0 - 0.065, 0.2),
                point(x1, y1 - 0.065, 0.2),
                point(x1, y1 + 0.065, 0.2),
                point(x0, y0 + 0.065, 0.2),
            ],
            STONE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Clinic, Elevation, Facade, Structure, sign};
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn plaque_faces_the_street_and_clears_the_entry() {
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Clinic,
        };
        let street = Elevation::new(site, "MnWinona", [17, 7]);
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut surface = SurfaceMeshData::default();
        let mut house = Structure {
            surface: &mut surface,
            grid: &grid,
            west: 0.,
            south: 0.,
        };
        sign(&mut house, street);
        let mut pulse = false;
        for (&[x, y, z], normal) in surface.positions.iter().zip(&surface.normals) {
            assert!((4.0..=6.0).contains(&x));
            assert!((0.0..=street.wall * 0.5).contains(&y));
            assert!(z < 0.);
            if z > -0.037 {
                assert!(normal[2] > 0.999);
                pulse = true;
            }
        }
        assert!(pulse);
    }
}
