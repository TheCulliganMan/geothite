//! North light for the public buildings, shops and mills. Everything fits
//! between the existing rear wall and its eave, inside the same cutaway.

use std::f32::consts::TAU;

use super::{
    CREAM, Civic, Clinic, Elevation, Facade, Fair, GOLD, Gym, Harbor, IRON, Market, Mill, OXIDE,
    Paint, STONE, Structure, Style, city_lights,
};

const GLASS: Paint = [0.062, 0.253, 0.338];
const SLATE: Paint = [0.097, 0.141, 0.19];
const SNOW: Paint = [0.85, 0.926, 1.];

pub(super) fn append(house: &mut Structure<'_>, site: Facade, street: Elevation, town: &str) {
    if !matches!(
        site.style,
        Civic | Clinic | Fair | Gym | Harbor | Market | Mill
    ) {
        return;
    }
    let width = site.width as f32;
    let d = site.height as f32;
    let floors = ((site.height - site.roof_rows) / 4).max(1);
    let pitch = street.wall / floors as f32;
    let bays = (site.width / 4).max(1);
    let spacing = width / bays as f32;
    let (_, trim, accent) = site.style.finishes();
    let cap = if crate::minnesota::snowy(town) {
        SNOW
    } else {
        accent
    };

    // A dark water table under the sill course and two corner downpipes.
    house.block(
        [0.29, width - 0.29],
        [0., 0.37],
        [d - 0.37, d - 0.13],
        SLATE,
    );
    house.block(
        [0.23, width - 0.23],
        [0.37, 0.49],
        [d - 0.36, d - 0.1],
        accent,
    );
    house.block(
        [0.03, width - 0.03],
        [street.wall - 0.19, street.wall + 0.04],
        [d - 0.42, d - 0.012],
        trim,
    );
    for x in [0.53, width - 0.53] {
        house.block(
            [x - 0.083, x + 0.083],
            [0.11, street.wall],
            [d - 0.35, d - 0.078],
            IRON,
        );
        for y in [0.56, street.wall - 0.51] {
            house.block(
                [x - 0.117, x + 0.117],
                [y - 0.083, y + 0.083],
                [d - 0.36, d - 0.049],
                accent,
            );
        }
    }
    for bay in 0..bays {
        let x = spacing * (bay as f32 + 0.5);
        if bay > 0 {
            let pier = x - spacing * 0.5;
            let stone = match site.style {
                Civic => STONE,
                Mill => OXIDE,
                _ => trim,
            };
            house.block(
                [pier - 0.14, pier + 0.14],
                [0.46, street.wall - 0.16],
                [d - 0.38, d - 0.149],
                stone,
            );
            house.block(
                [pier - 0.23, pier + 0.23],
                [street.wall - 0.45, street.wall - 0.18],
                [d - 0.36, d - 0.089],
                accent,
            );
        }
        for floor in 0..floors {
            let base = floor as f32 * pitch;
            let sill = base + pitch * 0.23;
            let head = base + pitch * 0.79;
            let bay = Bay {
                x,
                d,
                sill,
                head,
                cap,
                style: site.style,
            };
            if site.style == Harbor {
                bay.porthole(house);
            } else {
                bay.glazing(house);
            }
        }
    }
}

struct Bay {
    x: f32,
    d: f32,
    sill: f32,
    head: f32,
    cap: Paint,
    style: Style,
}

impl Bay {
    // Two beveled rings seat a divided bull's-eye in the harbor wall.
    // The crossbars cover the small inner radius of the twelve glass facets.
    fn porthole(&self, house: &mut Structure<'_>) {
        let x = self.x;
        let y = (self.sill + self.head) * 0.5;
        let radius = ((self.head - self.sill) * 0.54).min(1.18);
        let d = self.d;
        let rim = |i: usize, r: f32, setback: f32| {
            let (sin, cos) = (TAU * (i % 12) as f32 / 12.).sin_cos();
            [x + radius * r * cos, y - radius * r * sin, d - setback]
        };
        let owner = house.surface.positions.len();
        for i in 0..12 {
            let j = i + 1;
            let start = house.surface.positions.len();
            house.panel(
                [
                    rim(i, 0.04, 0.22),
                    rim(i, 0.74, 0.22),
                    rim(j, 0.74, 0.22),
                    rim(j, 0.04, 0.22),
                ],
                GLASS,
            );
            city_lights::mark_window(house.surface, start..start + 4, owner, false);
            house.panel(
                [
                    rim(i, 0.74, 0.22),
                    rim(i, 0.79, 0.056),
                    rim(j, 0.79, 0.056),
                    rim(j, 0.74, 0.22),
                ],
                IRON,
            );
            house.panel(
                [
                    rim(i, 0.79, 0.056),
                    rim(i, 1., 0.36),
                    rim(j, 1., 0.36),
                    rim(j, 0.79, 0.056),
                ],
                GOLD,
            );
        }
        let half = radius * 0.78;
        house.block(
            [x - 0.066, x + 0.066],
            [y - half, y + half],
            [d - 0.26, d - 0.127],
            IRON,
        );
        house.block(
            [x - half, x + half],
            [y - 0.066, y + 0.066],
            [d - 0.27, d - 0.118],
            IRON,
        );
    }

    fn glazing(&self, house: &mut Structure<'_>) {
        let Self {
            x,
            d,
            sill,
            head,
            cap,
            style,
        } = *self;
        let (_, trim, accent) = style.finishes();
        let half = match style {
            Mill => 1.14,
            Civic | Gym => 0.86,
            _ => 0.78,
        };
        let (a, b) = (x - half, x + half);
        let h = head - sill;
        let owner = house.surface.positions.len();
        house.block(
            [a - 0.11, b + 0.11],
            [sill - 0.03, head + 0.07],
            [d - 0.37, d - 0.215],
            IRON,
        );
        let first = house.surface.positions.len();
        house.panel(
            [
                [a, sill, d - 0.193],
                [a, head, d - 0.193],
                [b, head, d - 0.193],
                [b, sill, d - 0.193],
            ],
            GLASS,
        );
        // North glass warms with the other rooms at dusk, without creating
        // another street-facing area light for each window.
        city_lights::mark_window(house.surface, first..first + 4, owner, false);
        let frame = match style {
            Mill => IRON,
            Clinic | Market => STONE,
            _ => trim,
        };
        let bars: &[f32] = match style {
            Mill => &[-0.57, 0., 0.57],
            Gym => &[-0.38, 0.38],
            _ => &[0.],
        };
        for offset in bars {
            let xx = x + offset;
            house.block(
                [xx - 0.048, xx + 0.048],
                [sill, head],
                [d - 0.22, d - 0.139],
                frame,
            );
        }
        let rail = sill + h * 0.65;
        house.block(
            [a, b],
            [rail - 0.053, rail + 0.053],
            [d - 0.21, d - 0.12],
            frame,
        );
        let span = [a - 0.21, b + 0.21];
        house.block(span, [sill - 0.11, sill + 0.04], [d - 0.36, d - 0.024], cap);
        house.block(
            span,
            [head - 0.03, head + 0.14],
            [d - 0.36, d - 0.04],
            frame,
        );
        match style {
            Clinic | Market | Fair => {
                for at in [a - 0.34, b + 0.34] {
                    house.block(
                        [at - 0.203, at + 0.203],
                        [sill, head],
                        [d - 0.37, d - 0.18],
                        trim,
                    );
                    for height in [sill + 0.14, head - 0.14] {
                        house.block(
                            [at - 0.21, at + 0.21],
                            [height - 0.05, height + 0.05],
                            [d - 0.2, d - 0.106],
                            accent,
                        );
                    }
                }
            }
            Civic | Gym => {
                for at in [a - 0.09, b + 0.09] {
                    house.block(
                        [at - 0.083, at + 0.083],
                        [sill, head],
                        [d - 0.28, d - 0.117],
                        CREAM,
                    );
                }
                house.panel(
                    [
                        [a - 0.21, head + 0.14, d - 0.04],
                        [x - 0.08, head + 0.44, d - 0.18],
                        [x + 0.08, head + 0.44, d - 0.18],
                        [b + 0.21, head + 0.14, d - 0.04],
                    ],
                    cap,
                );
                house.block(
                    [x - 0.12, x + 0.12],
                    [head - 0.09, head + 0.29],
                    [d - 0.31, d - 0.018],
                    GOLD,
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Vec3;

    use super::{Civic, Clinic, Elevation, Facade, Fair, Gym, Harbor, Market, Mill, Structure};
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn north_windows_stay_under_the_eave_and_face_away_from_the_street() {
        let grid = GridGeometry {
            width: 40,
            height: 32,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for (style, width, height) in [
            (Civic, 16, 16),
            (Mill, 20, 16),
            (Harbor, 12, 8),
            (Clinic, 8, 8),
            (Market, 8, 8),
            (Gym, 12, 8),
            (Fair, 28, 8),
        ] {
            let site = Facade {
                left: 0,
                top: 0,
                width,
                height,
                roof_rows: 4,
                door: 2,
                double: false,
                west_sign: false,
                style,
            };
            let street = Elevation::new(site, "MnBemidji", [12, 17]);
            let mut surface = SurfaceMeshData::default();
            let mut house = Structure {
                surface: &mut surface,
                grid: &grid,
                west: 0.,
                south: 0.,
            };
            super::append(&mut house, site, street, "MnBemidji");
            let back = height as f32 * 8.;
            let right = width as f32 * 8.;
            let mut panes = 0;
            for (i, &[x, y, z]) in surface.positions.iter().enumerate() {
                assert!((0.0..=right).contains(&x) && (-back..=0.).contains(&z) && y >= 0.);
                assert!(z <= -back + 4. && y <= (street.wall + 0.05) * 8.);
                if surface.uvs[i][1] == crate::city_lights::UV_BASE + 0.25 {
                    assert!(Vec3::from_array(surface.normals[i]).dot(Vec3::NEG_Z) > 0.999);
                    panes += 1;
                }
            }
            let facets = if style == Harbor { 12 } else { 1 };
            assert_eq!(panes, facets * 4 * (width / 4) * ((height - 4) / 4));
            for &[a, b, c] in surface.indices.as_chunks::<3>().0 {
                let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(surface.positions[i as usize]));
                assert!(
                    (q - p)
                        .cross(r - p)
                        .normalize()
                        .dot(Vec3::from_array(surface.normals[a as usize]))
                        > 0.999
                );
            }
        }
    }
}
