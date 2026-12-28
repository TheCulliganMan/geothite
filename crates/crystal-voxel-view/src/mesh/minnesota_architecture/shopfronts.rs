//! Four bays, west to east: display, entrance, painted trade sign, display.
//! The local sheet carries the heart or shopping bag either over the door
//! or on the roof. Keep both placements readable through the portico.

mod local;
mod returns;

use std::f32::consts::{FRAC_PI_2, PI};

use super::{
    COPPER, CREAM, Clinic, Elevation, Facade, GOLD, IRON, Market, OXIDE, Paint, SLATE, SPRUCE,
    STONE, Structure, TIMBER,
};
use crate::city_lights;
use crate::mesh::{SurfaceMeshData, append_quad};

const GLASS: Paint = [0.044, 0.218, 0.302];
const SKY: Paint = [0.42, 0.75, 0.79];
const HONEY: Paint = [0.72, 0.34, 0.091];
const GRANITE: Paint = [0.38, 0.34, 0.36];

#[derive(Clone, Copy)]
enum Front {
    Arcade,
    Canopy,
    Truss,
    Pavilion,
}

#[derive(Clone, Copy)]
enum Display {
    Recess,
    Bay,
    Bow,
    Corner,
}

struct Shop {
    front: Front,
    display: Display,
    pier: Paint,
    frame: Paint,
    enamel: Paint,
    market: bool,
    back: f32,
    top: f32,
}

pub(super) fn roof_emblem(town: &str, door: [i32; 2]) -> bool {
    matches!(
        (town, door),
        ("MnWinona", [17, 7] | [7, 23])
            | ("MnDuluth", [69, 31] | [79, 39])
            | ("MnMinneapolis", [63, 25] | [71, 25])
            | ("MnStPaul", [13, 41] | [21, 33])
            | ("MnGrandMarais", [15, 9] | [21, 9])
            | ("MnBrainerd", [9, 21] | [19, 21])
            | ("MnMankato", [21, 11] | [33, 21])
    )
}

fn wall_emblem(town: &str) -> bool {
    matches!(
        town,
        "MnBemidji"
            | "MnDetroitLakes"
            | "MnEly"
            | "MnGrandRapids"
            | "MnInternationalFalls"
            | "MnLeechLake"
            | "MnMoorhead"
            | "MnRochester"
            | "MnStCloud"
    )
}

// Lift the sign bay to the plane of the shop windows. Leaving it at
// the back of the reveal hides the last letter in an oblique view.
pub(super) fn lettering(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    paint: &mut SurfaceMeshData,
) {
    let right = site.door + 2;
    let row = site.top + site.height - 2;
    let (u0, _, v0, _) = house.grid.uv(site.left + right, row);
    let (_, u1, _, v1) = house.grid.uv(site.left + right + 1, row + 1);
    let height = street.wall * 0.5;
    let left = right as f32;
    let edge = left + 2.;
    house.block(
        [left, edge],
        [0., height],
        [0.16, street.setback + 0.01],
        site.style.finishes().1,
    );
    let [x0, x1] = [left, edge].map(|x| house.west + x * house.grid.tile_width);
    let y = height * house.grid.tile_height;
    let z = house.south - 0.14 * house.grid.tile_height;
    append_quad(
        paint,
        [[x1, 0., z], [x1, y, z], [x0, y, z], [x0, 0., z]],
        [0., 0., 1.],
        [[u1, v1], [u1, v0], [u0, v0], [u0, v1]],
        street.wall_tint,
    );
}

/// The wall-mounted versions of the heart and bag would be half hidden
/// beneath the deep eave. Carry their live atlas square out to the pier line.
pub(super) fn emblem(
    house: &mut Structure<'_>,
    site: Facade,
    town: &str,
    paint: &mut SurfaceMeshData,
) {
    if !matches!(site.style, Clinic | Market) || !wall_emblem(town) {
        return;
    }
    house.trade_sign(
        paint,
        [site.left + site.door, site.top + site.roof_rows],
        [2.15, 3.85],
        [2.37, 4.07],
        0.095,
    );
}

pub(super) fn finish(
    house: &mut Structure<'_>,
    site: Facade,
    street: Elevation,
    town: &str,
    door: [i32; 2],
) {
    use Display::{Bay, Bow, Corner, Recess};
    use Front::{Arcade, Canopy, Pavilion, Truss};

    // The two businesses on each street share a construction tradition.
    // Their shop windows differ in sill height, projection and joinery.
    let (front, display, pier, frame) = match town {
        "MnStPaul" => (Arcade, Bow, STONE, SPRUCE),
        "MnWinona" => (Arcade, Bay, OXIDE, TIMBER),
        "MnStCloud" => (Arcade, Recess, GRANITE, IRON),
        "MnMankato" => (Arcade, Corner, CREAM, OXIDE),
        "MnDuluth" => (Canopy, Corner, SLATE, IRON),
        "MnGrandMarais" => (Canopy, Bay, OXIDE, CREAM),
        "MnDetroitLakes" => (Canopy, Bow, STONE, COPPER),
        "MnMoorhead" => (Canopy, Recess, OXIDE, SPRUCE),
        "MnBrainerd" => (Truss, Corner, TIMBER, HONEY),
        "MnGrandRapids" => (Truss, Bow, OXIDE, TIMBER),
        "MnLeechLake" => (Truss, Bay, HONEY, SPRUCE),
        "MnEly" => (Truss, Recess, SLATE, TIMBER),
        "MnMinneapolis" => (Pavilion, Corner, IRON, COPPER),
        "MnRochester" => (Pavilion, Bow, STONE, COPPER),
        "MnBemidji" => (Pavilion, Bay, CREAM, SLATE),
        "MnInternationalFalls" => (Pavilion, Recess, SLATE, IRON),
        _ => (Truss, Recess, TIMBER, SPRUCE),
    };
    let shop = Shop {
        front,
        display,
        pier,
        frame,
        enamel: site.style.finishes().1,
        market: site.style == Market,
        back: street.setback,
        top: street.wall,
    };
    let roof_badge = roof_emblem(town, door);
    shop.entrance(house, roof_badge);
    if wall_emblem(town) {
        house.block(
            [2., 4.],
            [2.28, street.wall],
            [0.16, street.setback],
            shop.enamel,
        );
        house.block([2.10, 3.90], [2.33, 4.11], [0.12, 0.16], STONE);
    }
    for center in [1., 7.] {
        shop.window(house, center);
    }
    // Above the lettering, set the transom farther back than its neighbors.
    // A deep shelf over the sign would shade it out at the normal camera pitch.
    match shop.front {
        Arcade => shop.arcade(house),
        Canopy => shop.canvas(house),
        Truss => shop.trusses(house),
        Pavilion => shop.pavilion(house),
    }
    returns::append(house, &shop);
    local::finish(house, town, door, street.wall + 0.2, street.snowy);
}

impl Shop {
    fn entrance(&self, house: &mut Structure<'_>, roof_badge: bool) {
        let back = self.back;
        // Keep the glass and door hardware in the last tenth of the
        // reveal. The threshold spans the two source cells as before.
        for x in [2.05, 3.83] {
            house.block([x, x + 0.12], [0., 2.03], [back - 0.085, back], self.frame);
        }
        house.block([2.17, 3.83], [0.07, 0.17], [back - 0.04, back], HONEY);
        house.block([2.17, 3.83], [1.91, 2.03], [back - 0.06, back], self.frame);
        if self.market {
            // A timber door with a single broad light and raised panels.
            self.door_leaf(house, [2.21, 3.79], 3.62);
            for a in [2.32, 3.07] {
                house.block(
                    [a, a + 0.60],
                    [0.27, 0.51],
                    [back - 0.053, back - 0.026],
                    HONEY,
                );
            }
        } else {
            // Paired push doors leave a wider opening at the clinic.
            self.door_leaf(house, [2.21, 2.98], 2.82);
            self.door_leaf(house, [3.02, 3.79], 3.18);
        }
        // A flush stone tread catches the light beneath the porch.
        house.panel(
            [
                [2.015, 0.016, 0.06],
                [3.985, 0.016, 0.06],
                [3.985, 0.016, back],
                [2.015, 0.016, back],
            ],
            CREAM,
        );
        if roof_badge {
            self.porch(house);
        } else {
            house.block([1.85, 4.], [2.09, 2.21], [0.39, back], self.enamel);
            house.block([1.82, 4.], [2.21, 2.28], [0.355, back], STONE);
        }
    }

    fn door_leaf(&self, house: &mut Structure<'_>, [a, b]: [f32; 2], pull: f32) {
        let d = self.back;
        let (sill, material) = if self.market {
            (0.62, TIMBER)
        } else {
            (0.32, IRON)
        };
        house.block([a, b], [0.18, 1.89], [d - 0.031, d], material);
        glass(house, [a + 0.10, b - 0.10], [sill, 1.79], d - 0.044);
        let y = if self.market { 1.39 } else { 1.01 };
        house.block(
            [a + 0.08, b - 0.08],
            [y, y + 0.085],
            [d - 0.061, d - 0.026],
            self.enamel,
        );
        house.block(
            [pull - 0.045, pull + 0.045],
            [0.67, 1.14],
            [d - 0.098, d - 0.024],
            GOLD,
        );
        house.panel(
            [
                [a + 0.14, y - 0.38, d - 0.053],
                [a + 0.23, y - 0.38, d - 0.053],
                [a + 0.49, y - 0.07, d - 0.053],
                [a + 0.40, y - 0.07, d - 0.053],
            ],
            SKY,
        );
    }

    // Where the native badge is on the roof, the center bay can open
    // into a high transom. Carry the local roof profile over the door.
    fn porch(&self, house: &mut Structure<'_>) {
        let profile: &[[f32; 2]] = match self.front {
            Front::Arcade => &[
                [2., 2.43],
                [2.2, 2.81],
                [2.63, 3.05],
                [3.37, 3.05],
                [3.8, 2.81],
                [4., 2.43],
            ],
            Front::Canopy => &[[2., 2.43], [2.39, 2.81], [3.61, 2.81], [4., 2.43]],
            Front::Truss => &[[2., 2.43], [3., 3.26], [4., 2.43]],
            Front::Pavilion => &[[2., 2.68], [4., 2.68]],
        };
        let back = self.back;
        for edge in profile.windows(2) {
            let [[a, y], [b, z]] = [edge[0], edge[1]];
            let d = back - 0.22;
            house.panel([[a, 2.08, d], [b, 2.08, d], [b, z, d], [a, y, d]], GLASS);
            house.panel(
                [[a, y, d], [b, z, d], [b, z, 0.065], [a, y, 0.065]],
                self.frame,
            );
            house.panel(
                [
                    [a, y, 0.065],
                    [b, z, 0.065],
                    [b, z + 0.15, 0.065],
                    [a, y + 0.15, 0.065],
                ],
                self.enamel,
            );
            house.panel(
                [
                    [a, y + 0.15, 0.065],
                    [b, z + 0.15, 0.065],
                    [b, z + 0.15, back],
                    [a, y + 0.15, back],
                ],
                STONE,
            );
        }
        let peak = profile[profile.len() / 2][1];
        house.block(
            [2.945, 3.055],
            [2.08, peak],
            [back - 0.30, back - 0.21],
            self.frame,
        );
    }

    fn window(&self, house: &mut Structure<'_>, x: f32) {
        let sill = if self.market { 0.36 } else { 0.57 };
        let near = if self.market { 0.19 } else { 0.31 };
        let return_depth = self.back - 0.22;
        let side = if x < 2. { 1. } else { -1. };
        // Use the same plan for the glazing, apron and drip edge. The two
        // end returns of a corner window face away from the entrance.
        let points: &[(f32, f32)] = match self.display {
            Display::Recess => &[(-0.8, return_depth), (0.8, return_depth)],
            Display::Bay => &[
                (-0.8, return_depth),
                (-0.5, near),
                (0.5, near),
                (0.8, return_depth),
            ],
            Display::Bow => &[
                (-0.8, return_depth),
                (-0.64, near + 0.18),
                (-0.26, near),
                (0.26, near),
                (0.64, near + 0.18),
                (0.8, return_depth),
            ],
            Display::Corner => &[
                (-0.8, return_depth),
                (-0.53 + side * 0.16, near),
                (0.53 + side * 0.16, near),
                (0.8, return_depth),
            ],
        };

        for edge in points.windows(2) {
            let [(a, d), (b, e)] = [edge[0], edge[1]];
            let face = |lo: f32, hi: f32, offset: f32| {
                [
                    [x + a, lo, d - offset],
                    [x + b, lo, e - offset],
                    [x + b, hi, e - offset],
                    [x + a, hi, d - offset],
                ]
            };
            house.panel(face(0., sill, 0.), self.pier);
            house.panel(face(sill - 0.1, sill, 0.043), CREAM);
            house.panel(
                [
                    [x + a, sill, d - 0.043],
                    [x + b, sill, e - 0.043],
                    [x + b, sill, e],
                    [x + a, sill, d],
                ],
                STONE,
            );
            let first = house.surface.positions.len();
            house.panel(face(sill, 2.04, 0.), GLASS);
            city_lights::mark_window(house.surface, first..first + 4, first, false);
            let rail = if self.market { 1.62 } else { 1.42 };
            house.panel(face(rail, rail + 0.09, 0.022), self.frame);
            house.panel(face(1.87, 2.04, 0.015), self.enamel);
            // Sky reflections follow each facet rather than bridging corners.
            let stripe = |u: f32, y: f32| [x + a + (b - a) * u, y, d + (e - d) * u - 0.012];
            house.panel(
                [
                    stripe(0.1, rail - 0.48),
                    stripe(0.22, rail - 0.48),
                    stripe(0.59, rail - 0.08),
                    stripe(0.47, rail - 0.08),
                ],
                SKY,
            );
        }
        for &(offset, d) in points {
            let u = x + offset;
            house.block(
                [u - 0.042, u + 0.042],
                [sill, 2.04],
                [d - 0.07, d + 0.025],
                self.frame,
            );
        }
        if matches!(self.display, Display::Recess) {
            for u in [x - 0.38, x + 0.38] {
                house.block(
                    [u - 0.044, u + 0.044],
                    [sill, 2.04],
                    [return_depth - 0.067, self.back],
                    self.frame,
                );
            }
        }
        for u in [x - 0.88, x + 0.88] {
            house.block(
                [u - 0.10, u + 0.10],
                [0., 2.04],
                [0.33, self.back],
                self.pier,
            );
            house.block(
                [u - 0.12, u + 0.12],
                [0., 0.26],
                [0.23, self.back],
                self.frame,
            );
        }
        house.block(
            [x - 0.99, x + 0.99],
            [2.04, 2.17],
            [near - 0.08, self.back],
            self.frame,
        );
    }

    // Half-round lights under a deep masonry soffit. Each stone in the
    // archivolt has its own visible underside and a radial joint.
    fn arcade(&self, house: &mut Structure<'_>) {
        let spring = self.top - 1.1;
        for x in [1., 5., 7.] {
            let near = if x == 5. { 0.70 } else { 0.23 };
            let inset = self.back - 0.115;
            let base = if x == 5. { 2.29 } else { 2.17 };
            for u in [x - 0.89, x + 0.89] {
                house.block(
                    [u - 0.105, u + 0.105],
                    [base, self.top],
                    [near + 0.06, self.back],
                    self.pier,
                );
                house.block(
                    [u - 0.11, u + 0.11],
                    [spring - 0.11, spring],
                    [near - 0.065, near + 0.065],
                    CREAM,
                );
            }
            glass(house, [x - 0.79, x + 0.79], [base, spring], inset);
            house.block(
                [x - 0.8, x + 0.8],
                [spring - 0.11, spring],
                [near + 0.12, self.back],
                self.frame,
            );
            let count = if self.market { 7 } else { 9 };
            for piece in 0..count {
                let angle = |i: i32| PI * (i as f32 / count as f32 - 0.5);
                let (l, r) = (angle(piece), angle(piece + 1));
                let arc = |a: f32, radius: f32, d: f32| {
                    [x + radius * a.sin(), spring + radius * a.cos(), d]
                };
                let face = if piece == count / 2 {
                    near - 0.064
                } else {
                    near
                };
                let shade = if piece == count / 2 {
                    self.enamel
                } else if piece % 2 == 0 {
                    self.pier
                } else {
                    CREAM
                };
                let (a, b) = (arc(l, 0.77, face), arc(r, 0.77, face));
                let (c, d) = (arc(r, 0.99, face), arc(l, 0.99, face));
                house.panel([a, b, c, d], shade);
                house.panel([a, arc(l, 0.77, inset), arc(r, 0.77, inset), b], self.frame);
                house.panel(
                    [d, c, arc(r, 0.99, self.back), arc(l, 0.99, self.back)],
                    self.pier,
                );
                // Close the fan with a continuous curve behind its shadow line.
                // The extra overlap below the spring keeps both end quads convex.
                let p = arc(l, 0.77, inset);
                let q = arc(r, 0.77, inset);
                house.panel(
                    [
                        [p[0], spring - 0.055, inset],
                        [q[0], spring - 0.055, inset],
                        q,
                        p,
                    ],
                    if piece % 2 == 0 { SKY } else { COPPER },
                );
            }
            house.block(
                [x - 0.995, x + 0.995],
                [self.top - 0.11, self.top],
                [near - 0.035, self.back],
                self.frame,
            );
        }
    }

    // The dockside awning bends in section, with a taut upper sheet,
    // nearly vertical leading edge and a sewn hem across the scallops.
    fn canvas(&self, house: &mut Structure<'_>) {
        for (left, width) in [(0.05, 1.9), (4.05, 3.9)] {
            let stripes = if self.market { 7 } else { 5 };
            let pitch = width / stripes as f32;
            let foot = self.top - if self.market { 1.02 } else { 0.90 };
            let point = |x: f32, i: i32| {
                let t = i as f32 * FRAC_PI_2 / 5.;
                [
                    x,
                    foot + (self.top - 0.12 - foot) * t.cos(),
                    self.back - (self.back - 0.07) * t.sin(),
                ]
            };
            for i in 0..stripes {
                let a = left + i as f32 * pitch;
                let b = a + pitch;
                let color = if i % 2 == 0 { self.enamel } else { CREAM };
                for j in 0..5 {
                    house.panel(
                        [point(a, j + 1), point(b, j + 1), point(b, j), point(a, j)],
                        color,
                    );
                }
                for (lo, hi, drop_a, drop_b) in [
                    (0., 0.25, 0.08, 0.18),
                    (0.25, 0.75, 0.18, 0.18),
                    (0.75, 1., 0.18, 0.08),
                ] {
                    let (x, y) = (a + pitch * lo, a + pitch * hi);
                    house.panel(
                        [
                            [x, foot - drop_a, 0.07],
                            [y, foot - drop_b, 0.07],
                            [y, foot, 0.07],
                            [x, foot, 0.07],
                        ],
                        color,
                    );
                }
            }
            for u in [left, left + width - 0.07] {
                house.block(
                    [u, u + 0.07],
                    [foot - 0.06, foot + 0.035],
                    [0.085, self.back],
                    self.frame,
                );
            }
        }
    }

    // Paired rafters and a short king post over each cedar-framed light.
    fn trusses(&self, house: &mut Structure<'_>) {
        for x in [1., 5., 7.] {
            let near = if x == 5. { 0.68 } else { 0.26 };
            let plate = if self.market { 2.72 } else { 2.58 };
            let ridge = self.top - 0.27;
            glass(
                house,
                [x - 0.87, x + 0.87],
                [plate, self.top],
                self.back - 0.08,
            );
            for u in [x - 0.9, x + 0.9] {
                house.block(
                    [u - 0.09, u + 0.09],
                    [plate, self.top],
                    [near, self.back],
                    self.pier,
                );
            }
            house.block(
                [x - 0.98, x + 0.98],
                [plate - 0.15, plate],
                [near - 0.07, self.back],
                self.frame,
            );
            house.block(
                [x - 0.07, x + 0.07],
                [plate, ridge],
                [near + 0.04, self.back],
                self.frame,
            );
            for (a, b, low, high) in [(x - 0.98, x, plate, ridge), (x, x + 0.98, ridge, plate)] {
                let d = near - 0.08;
                let h = 0.22;
                house.panel(
                    [[a, low, d], [b, high, d], [b, high + h, d], [a, low + h, d]],
                    self.frame,
                );
                house.panel(
                    [
                        [a, low + h, d],
                        [b, high + h, d],
                        [b, high + h, self.back],
                        [a, low + h, self.back],
                    ],
                    CREAM,
                );
                house.panel(
                    [
                        [a, low, d],
                        [a, low, self.back],
                        [b, high, self.back],
                        [b, high, d],
                    ],
                    self.pier,
                );
            }
            house.block(
                [x - 0.11, x + 0.11],
                [ridge - 0.01, ridge + 0.14],
                [near - 0.14, near],
                self.enamel,
            );
        }
    }

    // Ribbon windows and a cantilevered sunshade, interrupted only at
    // the native emblem. Copper mullions carry through to the soffit.
    fn pavilion(&self, house: &mut Structure<'_>) {
        for (a, b) in [(0.05, 1.98), (4.02, 7.95)] {
            let high = self.top - 0.24;
            let low = if self.market { 2.59 } else { 2.78 };
            glass(house, [a, b], [low, high], self.back - 0.16);
            let panes = if a < 2. { 3 } else { 6 };
            let pitch = (b - a - 0.14) / panes as f32;
            for i in 0..=panes {
                let u = a + 0.07 + pitch * i as f32;
                house.block(
                    [u - 0.05, u + 0.05],
                    [low, high],
                    [0.53, self.back],
                    self.frame,
                );
            }
            house.block([a, b], [high, self.top], [0.21, self.back], self.pier);
            let d = if a < 2. { 0.07 } else { 0.59 };
            house.block([a, b], [low - 0.12, low], [d, self.back], self.enamel);
            house.block([a, b], [low, low + 0.065], [d - 0.045, d + 0.30], STONE);
        }
    }
}

fn glass(house: &mut Structure<'_>, [a, b]: [f32; 2], [lo, hi]: [f32; 2], depth: f32) {
    let first = house.surface.positions.len();
    house.panel(
        [
            [a, lo, depth],
            [b, lo, depth],
            [b, hi, depth],
            [a, hi, depth],
        ],
        GLASS,
    );
    city_lights::mark_window(house.surface, first..first + 4, first, false);
}

#[cfg(test)]
mod tests {
    use super::super::{Clinic, Elevation, Facade, Market, Structure, Style};
    use super::{emblem, finish, lettering};
    use crate::city_lights;
    use crate::mesh::{GridGeometry, SurfaceMeshData};
    use bevy::prelude::Vec3;

    type Street = (&'static str, [i32; 2], Option<[i32; 2]>);
    const STREETS: [Street; 16] = [
        ("MnStPaul", [13, 41], Some([21, 33])),
        ("MnWinona", [17, 7], Some([7, 23])),
        ("MnStCloud", [7, 9], Some([15, 9])),
        ("MnMankato", [21, 11], Some([33, 21])),
        ("MnDuluth", [69, 31], Some([79, 39])),
        ("MnGrandMarais", [15, 9], Some([21, 9])),
        ("MnDetroitLakes", [33, 9], Some([39, 17])),
        ("MnMoorhead", [17, 7], Some([25, 11])),
        ("MnBrainerd", [9, 21], Some([19, 21])),
        ("MnGrandRapids", [9, 21], Some([29, 29])),
        ("MnLeechLake", [11, 13], Some([9, 35])),
        ("MnEly", [11, 21], Some([27, 27])),
        ("MnMinneapolis", [63, 25], Some([71, 25])),
        ("MnRochester", [15, 7], Some([29, 9])),
        ("MnBemidji", [31, 9], Some([41, 19])),
        ("MnInternationalFalls", [9, 7], Some([23, 9])),
    ];

    fn build(
        town: &str,
        door: [i32; 2],
        style: Style,
    ) -> (SurfaceMeshData, SurfaceMeshData, Elevation) {
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style,
        };
        let grid = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let street = Elevation::new(site, town, door);
        let mut surface = SurfaceMeshData::default();
        let mut house = Structure {
            surface: &mut surface,
            grid: &grid,
            west: 0.,
            south: 0.,
        };
        finish(&mut house, site, street, town, door);
        let mut paint = SurfaceMeshData::default();
        let mut sign = SurfaceMeshData::default();
        let mut mounting = SurfaceMeshData::default();
        lettering(
            &mut Structure {
                surface: &mut mounting,
                grid: &grid,
                west: 0.,
                south: 0.,
            },
            site,
            street,
            &mut sign,
        );
        assert_eq!(sign.uvs, [[0.75, 1.], [0.75, 0.75], [0.5, 0.75], [0.5, 1.]]);
        assert!(
            sign.positions
                .iter()
                .all(|&[x, y, z]| (4.0..=6.).contains(&x) && y <= street.wall * 0.5 && z > -0.16)
        );
        emblem(&mut house, site, town, &mut paint);
        (surface, paint, street)
    }

    #[test]
    fn each_street_has_distinct_massing_and_lit_displays() {
        let mut plans = Vec::new();
        for (town, clinic, market) in STREETS {
            for (style, door) in [(Clinic, Some(clinic)), (Market, market)] {
                let Some(door) = door else { continue };
                let (mesh, _, street) = build(town, door, style);
                assert!(!plans.contains(&mesh.positions), "{town} repeated a shop");
                for bay in [0.0..2., 6.0..8.] {
                    assert!(
                        mesh.positions
                            .iter()
                            .zip(&mesh.uvs)
                            .any(|(&[x, y, z], uv)| bay.contains(&x)
                                && -z <= street.setback
                                && y < 2.
                                && uv[1] == city_lights::UV_BASE),
                        "{town} dark display"
                    );
                }
                plans.push(mesh.positions);
            }
        }
    }

    #[test]
    fn recessed_entry_and_native_lettering_stay_clear() {
        for (town, clinic, market) in STREETS {
            for (style, door) in [(Clinic, Some(clinic)), (Market, market)] {
                let Some(door) = door else { continue };
                let (mesh, _, street) = build(town, door, style);
                for &[x, y, z] in &mesh.positions {
                    assert!(
                        (0.0..=8.).contains(&x)
                            && (0.0..=10.).contains(&y)
                            && (0.0..=7.54).contains(&-z),
                        "{town} off lot {x} {y} {z}"
                    );
                    if -z > street.setback && y <= street.wall {
                        assert!(
                            !(0.2..=7.8).contains(&x),
                            "{town} end wall passed through the shell"
                        );
                    }
                    if y > 0.02 && y < 2.05 {
                        assert!(!(4.0..6.).contains(&x), "{town} covered lettering");
                        assert!(
                            x <= 2. || x >= 4. || -z >= street.setback - 0.1,
                            "{town} blocked recess"
                        );
                    }
                    // Project back to the wall along the default 45-degree
                    // north-facing view. A lintel can hide letters even if
                    // its own vertices are all above the printed sign.
                    if x > 4. && x < 6. {
                        assert!(y - z - street.setback >= 1.90, "{town} shaded lettering");
                    }
                }
                for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                    let [p, q, r] = [a, b, c].map(|i| Vec3::from_array(mesh.positions[i as usize]));
                    let normal = Vec3::from_array(mesh.normals[a as usize]);
                    assert!(
                        (q - p).cross(r - p).normalize().dot(normal) > 0.999,
                        "{town} bad face at {p:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn side_lights_face_out_and_entrances_have_their_own_glazing() {
        for (town, clinic, market) in STREETS {
            for (style, door) in [(Clinic, Some(clinic)), (Market, market)] {
                let Some(door) = door else { continue };
                let (mut mesh, _, street) = build(town, door, style);
                let panes = mesh
                    .positions
                    .iter()
                    .zip(&mesh.uvs)
                    .filter(|(p, uv)| {
                        uv[1] == city_lights::UV_BASE && p[1] < 2. && (2.1..3.9).contains(&p[0])
                    })
                    .count();
                assert_eq!(panes, if style == Clinic { 8 } else { 4 }, "{town} door");
                let side_vertices = mesh
                    .positions
                    .iter()
                    .filter(|p| -p[2] > street.setback && p[1] <= street.wall)
                    .count();
                assert!(side_vertices <= 192 * 4, "{town} side wall face budget");

                // Light collection applies a minimum area in world units.
                for point in &mut mesh.positions {
                    *point = point.map(|v| v * 8.);
                }
                let lights = city_lights::collect(&mesh);
                let count = |direction: f32| {
                    lights
                        .iter()
                        .filter(|light| {
                            light.direction.x == direction
                                && light.position.z < -street.setback * 8.
                        })
                        .count()
                };
                assert!((2..=3).contains(&count(1.)), "{town} east windows");
                assert_eq!(count(-1.), count(1.), "{town} west windows");
            }
        }
    }

    #[test]
    fn upper_rooms_are_confined_to_their_address_and_clear_the_mill_sails() {
        let mut addresses = 0;
        for (town, clinic, market) in STREETS {
            for (style, door) in [(Clinic, Some(clinic)), (Market, market)] {
                let Some(door) = door else { continue };
                let (mesh, _, street) = build(town, door, style);
                let upper = mesh
                    .positions
                    .iter()
                    .filter(|p| p[1] > street.wall)
                    .collect::<Vec<_>>();
                if upper.is_empty() {
                    continue;
                }
                addresses += 1;
                assert!(matches!(
                    town,
                    "MnGrandRapids" | "MnStCloud" | "MnEly" | "MnMoorhead" | "MnInternationalFalls"
                ));
                assert!(upper.len() <= 104 * 4, "{town} upper face budget");
                assert!(upper.iter().all(|p| p[1] >= street.wall + 0.15));
                if town == "MnMoorhead" && style == Market {
                    assert!(upper.iter().all(|p| (p[0] - 4.).abs() >= 2.35));
                }
            }
        }
        assert_eq!(addresses, 10);
    }

    #[test]
    fn wall_emblems_keep_their_atlas_square_below_the_eave() {
        let mut count = 0;
        for (town, clinic, market) in STREETS {
            for (style, door) in [(Clinic, Some(clinic)), (Market, market)] {
                let Some(door) = door else { continue };
                let (_, paint, street) = build(town, door, style);
                if !paint.positions.is_empty() {
                    count += 1;
                    assert_eq!(
                        paint.uvs,
                        [[0.5, 0.75], [0.5, 0.5], [0.25, 0.5], [0.25, 0.75]]
                    );
                    assert!(
                        paint
                            .positions
                            .iter()
                            .all(|&[_, y, z]| y - z < street.wall + 0.04)
                    );
                }
            }
        }
        assert_eq!(count, 18);
    }
}
