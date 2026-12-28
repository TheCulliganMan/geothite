//! The native white heart seal and small projecting first-aid cross.

use super::{Clinic, Elevation, Facade, IRON, Structure, TIMBER};
#[path = "winona_clinic_badge_art.rs"]
mod badge;

pub(super) fn applies(town: &str, site: Facade) -> bool {
    town == "MnWinona"
        && site.style == Clinic
        && site.width == 8
        && site.height == 8
        && site.door == 2
        && site.roof_rows == 4
        && !site.double
        && !site.west_sign
}

pub(super) fn roof(house: &mut Structure<'_>, eave: f32, run: f32, rise: f32) {
    let length = run.hypot(rise);
    let (sin, cos) = (rise / length, run / length);
    // White circular seal stays on the true red metal slope, centered at
    // the native 32px anchor. Weather never removes its own enamel.
    for (q, k) in badge::medallion() {
        let q = q.map(|[x, y, lift]| {
            let along = length * 0.46 + y;
            [
                4. + x,
                eave + along * sin + lift * cos,
                along * cos - lift * sin,
            ]
        });
        house.panel(q, k);
    }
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
            if !rear && (0.28..=0.72).contains(&u) {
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
    // Original clinic LCD x=64-10, y=height-17. A small square ivory
    // first-aid plate on a cedar post, rather than a second giant heart.
    // It stays on the blocked right facade, well clear of the true entry.
    let x = 6.75;
    let y = 2.125;
    let cream = [0.91, 0.94, 0.97];
    let red = [0.78, 0.025, 0.055];
    house.block(
        [x - 0.09, x + 0.09],
        [0., y + 0.55],
        [0.20, street.setback + 0.01],
        TIMBER,
    );
    house.block([x - 0.14, x + 0.14], [0., 0.12], [0.16, 0.32], IRON);
    house.block(
        [x - 0.64, x + 0.64],
        [y - 0.64, y + 0.64],
        [0.10, 0.25],
        IRON,
    );
    house.block(
        [x - 0.55, x + 0.55],
        [y - 0.55, y + 0.55],
        [0.075, 0.105],
        cream,
    );
    // Three disjoint red bars form the native plus without z-fighting at
    // its centre. The plate is enamel, not new lettering or collision.
    house.block(
        [x - 0.16, x + 0.16],
        [y - 0.41, y + 0.41],
        [0.048, 0.075],
        red,
    );
    for (a, b) in [(-0.41, -0.16), (0.16, 0.41)] {
        house.block([x + a, x + b], [y - 0.16, y + 0.16], [0.048, 0.075], red);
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
        let mut cross = false;
        for (&[x, y, z], normal) in surface.positions.iter().zip(&surface.normals) {
            assert!((6.10..=7.40).contains(&x));
            assert!((0.0..=2.77).contains(&y));
            assert!(z < 0.);
            if z > -0.049 && normal[2] > 0.999 {
                cross = true;
            }
        }
        assert!(cross);
    }
}
