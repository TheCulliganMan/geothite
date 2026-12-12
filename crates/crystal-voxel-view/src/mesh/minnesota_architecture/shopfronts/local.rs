//! Upper rooms carried on the local storefronts. The building frame and
//! the existing cutaway own these faces, including their inset glazing.

use super::{
    COPPER, CREAM, GLASS, GRANITE, HONEY, IRON, OXIDE, Paint, SKY, SLATE, SPRUCE, STONE, Structure,
    TIMBER, glass,
};

const SNOW: Paint = [0.83, 0.91, 0.98];

pub(super) fn finish(house: &mut Structure<'_>, town: &str, door: [i32; 2], eave: f32) {
    match (town, door) {
        ("MnMoorhead", [17, 7]) => conservatory(house, eave),
        ("MnMoorhead", [25, 11]) => mill_wings(house, eave),
        ("MnInternationalFalls", [9, 7]) => weather_lantern(house, eave),
        ("MnInternationalFalls", [23, 9]) => border_clock(house, eave),
        ("MnGrandRapids", [9, 21] | [29, 29]) => mill_lights(house, eave, door == [29, 29]),
        ("MnStCloud", [7, 9] | [15, 9]) => granite_piers(house, eave, door == [15, 9]),
        ("MnEly", [11, 21] | [27, 27]) => lodge_gable(house, eave, door == [27, 27]),
        _ => {}
    }
}

// Barrel glazing on the recessed clinic floor. The end panes, bent
// copper ribs and top facets all follow the same cross section.
fn conservatory(house: &mut Structure<'_>, h: f32) {
    let base = h + 1.81;
    let bow = [
        (1.14, 0.26),
        (1.52, 0.89),
        (2.66, 1.53),
        (4., 1.73),
        (5.34, 1.53),
        (6.48, 0.89),
        (6.86, 0.26),
    ];
    for (i, edge) in bow.windows(2).enumerate() {
        let [(a, y), (b, z)] = [edge[0], edge[1]];
        for depth in [2.39, 5.61] {
            let mut pane = [
                [a, base, depth],
                [b, base, depth],
                [b, base + z, depth],
                [a, base + y, depth],
            ];
            if depth > 4. {
                pane.reverse();
            }
            house.panel(pane, if i % 2 == 0 { GLASS } else { COPPER });
        }
        let skin = |near, far, lift| {
            [
                [a, base + y + lift, near],
                [b, base + z + lift, near],
                [b, base + z + lift, far],
                [a, base + y + lift, far],
            ]
        };
        house.panel(
            skin(2.32, 5.68, 0.),
            if i < 3 { SKY } else { [0.16, 0.51, 0.53] },
        );
        for d in [2.32, 3.39, 4.46, 5.53] {
            house.panel(skin(d, d + 0.15, 0.036), SPRUCE);
        }
    }
    for (x, height) in bow {
        house.block(
            [x - 0.052, x + 0.052],
            [base, base + height],
            [2.30, 2.41],
            SPRUCE,
        );
    }
    for a in [1.08, 6.80] {
        house.block([a, a + 0.12], [base, base + 0.27], [2.35, 5.65], COPPER);
    }
}

// Keep the market's native windmill and its swept blade area clear.
// Two raised grain galleries flank the mill, below the tips of the sails.
fn mill_wings(house: &mut Structure<'_>, h: f32) {
    for x in [0.91, 7.09] {
        let top = h + 2.26;
        house.block([x - 0.57, x + 0.57], [h + 0.21, top], [0.84, 5.88], CREAM);
        glass(house, [x - 0.4, x + 0.4], [h + 1.12, top - 0.14], 0.82);
        for s in [-1., 1.] {
            let a = x + s * 0.69;
            let mut roof = [
                [a, top, 0.71],
                [x, top + 0.61, 0.71],
                [x, top + 0.61, 5.97],
                [a, top, 5.97],
            ];
            let mut gable = [
                [a, top - 0.11, 0.78],
                [x, top - 0.11, 0.78],
                [x, top + 0.61, 0.78],
                [a, top, 0.78],
            ];
            if s > 0. {
                roof.reverse();
                gable.reverse();
            }
            house.panel(roof, SPRUCE);
            house.panel(gable, OXIDE);
            gable.reverse();
            house.panel(gable.map(|[u, v, _]| [u, v, 5.88]), OXIDE);
        }
    }
}

// A snow hood and a polygonal observation room over the weather clinic.
// The tapered skirt intersects the north pitch below the window band.
fn weather_lantern(house: &mut Structure<'_>, h: f32) {
    let ring = |i: usize, radius: f32, y: f32| {
        let angle = (i as f32 - 0.5) * std::f32::consts::FRAC_PI_4;
        [
            6.6 + radius * angle.sin(),
            h + y,
            2.51 - radius * angle.cos(),
        ]
    };
    for i in 0..8 {
        let course = |r0, y0, r1, y1| {
            [
                ring(i, r0, y0),
                ring(i + 1, r0, y0),
                ring(i + 1, r1, y1),
                ring(i, r1, y1),
            ]
        };
        house.panel(course(1.37, 0.18, 1.08, 3.02), SLATE);
        house.panel(course(1.08, 3.02, 1.21, 3.24), SNOW);
        let first = house.surface.positions.len();
        house.panel(
            course(1.21, 3.24, 1.21, 4.48),
            if i % 2 == 0 { SKY } else { GLASS },
        );
        super::city_lights::mark_window(house.surface, first..first + 4, first, false);
        let [x, _, d] = ring(i, 1.21, 0.);
        house.block(
            [x - 0.052, x + 0.052],
            [h + 3.19, h + 4.54],
            [d - 0.052, d + 0.052],
            IRON,
        );
        house.panel(course(1.21, 4.48, 1.38, 4.62), OXIDE);
        house.panel(course(1.38, 4.62, 0.29, 5.22), SNOW);
    }
    house.block([6.30, 6.90], [h + 5.16, h + 5.33], [2.21, 2.81], IRON);
}

// The Border Clock occupies the recessed gable under the water tower.
// A brass bezel surrounds an enamel face divided into three flat pieces.
fn border_clock(house: &mut Structure<'_>, h: f32) {
    let y = h + 1.66;
    let dial = |x: f32, dy: f32| [4. + x, y + dy, 0.034];
    house.block([3.03, 4.97], [y - 0.92, y + 0.92], [0.05, 0.35], IRON);
    let corners = [
        (-0.37, -0.89),
        (0.37, -0.89),
        (0.89, -0.37),
        (0.89, 0.37),
        (0.37, 0.89),
        (-0.37, 0.89),
        (-0.89, 0.37),
        (-0.89, -0.37),
    ];
    for i in 0..8 {
        let at = |j: usize, scale: f32| {
            let (u, v) = corners[j % 8];
            [4. + u * scale, y + v * scale, 0.022]
        };
        house.panel(
            [at(i, 1.18), at(i + 1, 1.18), at(i + 1, 1.), at(i, 1.)],
            HONEY,
        );
    }
    for (a, b, l, r) in [
        (-0.89, -0.37, 0.37, 0.89),
        (-0.37, 0.37, 0.89, 0.89),
        (0.37, 0.89, 0.89, 0.37),
    ] {
        house.panel([dial(a, -l), dial(b, -r), dial(b, r), dial(a, l)], STONE);
    }
    house.panel(
        [
            [3.93, y, 0.009],
            [4.07, y, 0.009],
            [4.07, y + 0.71, 0.009],
            [3.93, y + 0.71, 0.009],
        ],
        IRON,
    );
    house.panel(
        [
            [3.42, y + 0.25, 0.005],
            [4., y - 0.08, 0.005],
            [4.06, y + 0.06, 0.005],
            [3.48, y + 0.39, 0.005],
        ],
        IRON,
    );
}

// Sawtooth roofs over the paper mill district. A short vertical
// lantern and a long pitched weather face make a single sawtooth.
fn mill_lights(house: &mut Structure<'_>, h: f32, market: bool) {
    let n = if market { 3 } else { 2 };
    let width = if market { 1.64 } else { 1.35 };
    let (a, b) = (4. - width, 4. + width);
    let low = h + 3.02;
    let high = h + if market { 4.87 } else { 5.13 };
    let pitch = 5.84 / n as f32;
    for i in 0..n {
        let d = 1.06 + i as f32 * pitch;
        house.panel(
            [[a, low, d], [b, low, d], [b, high, d], [a, high, d]],
            OXIDE,
        );
        glass(
            house,
            [a + 0.19, b - 0.19],
            [h + 3.93, high - 0.12],
            d - 0.024,
        );
        house.block(
            [3.93, 4.07],
            [h + 3.91, high],
            [d - 0.06, d + 0.015],
            TIMBER,
        );
        let end = d + pitch;
        for x in [a, b] {
            let mut wall = [[x, low, d], [x, low, end], [x, h + 3.86, end], [x, high, d]];
            if x < 4. {
                wall.reverse();
            }
            house.panel(wall, OXIDE);
        }
        house.panel(
            [
                [a, high, d],
                [b, high, d],
                [b, h + 3.86, end],
                [a, h + 3.86, end],
            ],
            SNOW,
        );
        house.panel(
            [
                [a, high + 0.04, d],
                [b, high + 0.04, d],
                [b, high + 0.04, d + 0.14],
                [a, high + 0.04, d + 0.14],
            ],
            TIMBER,
        );
    }
    house.block([a, b], [low, h + 3.86], [6.89, 6.93], OXIDE);
}

// The two wings of the butterfly roof terminate against stepped quarry
// stone. Only the market gets the pair, like bookends to its arcade.
fn granite_piers(house: &mut Structure<'_>, h: f32, market: bool) {
    let height = h + if market { 3.45 } else { 4.11 };
    let piers: &[f32] = if market { &[0.9, 7.1] } else { &[7.1] };
    for &x in piers {
        house.block(
            [x - 0.74, x + 0.74],
            [h - 0.04, height],
            [0.042, 1.69],
            GRANITE,
        );
        for u in [x - 0.64, x + 0.64] {
            house.block(
                [u - 0.14, u + 0.14],
                [h, height - 0.34],
                [0.005, 1.81],
                SLATE,
            );
        }
        glass(house, [x - 0.4, x + 0.4], [h + 0.57, height - 0.45], 0.028);
        house.block(
            [x - 0.054, x + 0.054],
            [h + 0.49, height - 0.39],
            [0.01, 0.066],
            STONE,
        );
        house.block(
            [x - 0.86, x + 0.86],
            [height - 0.37, height - 0.15],
            [0.002, 1.85],
            CREAM,
        );
        house.block(
            [x - 0.53, x + 0.53],
            [height - 0.08, height + 0.31],
            [0.27, 1.45],
            COPPER,
        );
    }
}

// A timbered cross gable opens straight through the long east snow slope.
// Its ridge falls into the main roof before the center bearing.
fn lodge_gable(house: &mut Structure<'_>, h: f32, market: bool) {
    let center = if market { 3.12 } else { 4.65 };
    let half = if market { 2.03 } else { 1.72 };
    let peak = h + if market { 3.22 } else { 3.45 };
    let foot = h + 0.56;
    let low = h + 1.62;
    for s in [-1., 1.] {
        let end = center + s * half;
        let mut roof = [
            [7.98, low, end],
            [7.98, peak, center],
            [5.09, peak, center],
            [5.09, low, end],
        ];
        let mut face = [
            [7.84, foot, end],
            [7.84, foot, center],
            [7.84, peak, center],
            [7.84, low, end],
        ];
        let mut trim = [
            [7.98, low - 0.19, end],
            [7.98, peak - 0.19, center],
            [7.98, peak, center],
            [7.98, low, end],
        ];
        let mut cheek = [
            [5.09, foot, end],
            [7.84, foot, end],
            [7.84, low, end],
            [5.09, low, end],
        ];
        if s > 0. {
            roof.reverse();
            face.reverse();
            trim.reverse();
            cheek.reverse();
        }
        house.panel(roof, SNOW);
        house.panel(face, GLASS);
        house.panel(trim, SPRUCE);
        house.panel(cheek, TIMBER);
        let d = center + s * half * 0.68;
        let top = low + (peak - low) * 0.32;
        house.block([7.81, 7.93], [foot, top], [d - 0.076, d + 0.076], HONEY);
    }
    house.block(
        [7.75, 7.96],
        [foot, peak - 0.09],
        [center - 0.10, center + 0.10],
        TIMBER,
    );
    house.block(
        [7.71, 7.97],
        [foot, foot + 0.18],
        [center - half, center + half],
        HONEY,
    );
}
