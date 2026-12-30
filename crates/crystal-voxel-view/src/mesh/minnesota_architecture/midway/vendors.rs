//! Dimensional small-vendor landmarks on the Fair's authenticated counter
//! addresses. Low canopy emblems keep faces and all of the service aisle free.
use super::{CHERRY, CREAM, GOLD, IRON, LAKE, MILK, PLUM, Paint, SUN, Structure, TEAL, Vec2};
const BARK: Paint = [0.36, 0.155, 0.053];
const LEAF: Paint = [0.18, 0.45, 0.09];
const BERRY: Paint = [0.52, 0.13, 0.32];
const SKY: Paint = [0.28, 0.69, 0.79];
#[derive(Clone, Copy)]
enum Goods {
    Berry,
    Water,
    Lemon,
    Milk,
    Crops,
    Bake,
    Gear,
    Feed,
    Snacks,
    Honey,
    Herbs,
    Craft,
    Apple,
    Blooms,
    Aid,
    Garden,
}
fn goods(address: [i32; 2]) -> Option<(&'static str, Paint, Goods)> {
    use Goods::*;
    Some(match address {
        [24, 8] => ("BERRY", PLUM, Berry),
        [34, 8] => ("WATER", LAKE, Water),
        [56, 22] => ("LEMON", SUN, Lemon),
        [64, 22] => ("MILK", LAKE, Milk),
        [72, 22] => ("CROPS", TEAL, Crops),
        [80, 22] => ("BAKE", CHERRY, Bake),
        [6, 38] => ("GEAR", LAKE, Gear),
        [14, 38] => ("FEED", TEAL, Feed),
        [6, 58] => ("SNACK", CHERRY, Snacks),
        [14, 58] => ("HONEY", SUN, Honey),
        [54, 40] => ("HERBS", TEAL, Herbs),
        [62, 40] => ("CRAFT", PLUM, Craft),
        [70, 40] => ("APPLE", CHERRY, Apple),
        [78, 40] => ("BLOOM", PLUM, Blooms),
        [78, 58] => ("AID", CHERRY, Aid),
        [86, 58] => ("GARDEN", TEAL, Garden),
        _ => return None,
    })
}
// Continuous sign-painter's monoline capitals. Coordinates describe a
// normalized 0..4 x 0..6 outline, with rounded angled bowls and joins;
// independent paths (e.g. crossbars) never depend on raster texel masks.
pub(super) fn glyph(c: u8) -> &'static [&'static [[f32; 2]]] {
    match c {
        b'A' => &[&[[0., 0.], [2., 6.], [4., 0.]], &[[0.9, 2.5], [3.1, 2.5]]],
        b'B' => &[
            &[
                [0., 0.],
                [0., 6.],
                [2.5, 6.],
                [3.75, 5.25],
                [3.75, 3.9],
                [2.5, 3.1],
                [0., 3.1],
            ],
            &[[2.5, 3.1], [4., 2.3], [4., 0.85], [2.6, 0.], [0., 0.]],
        ],
        b'C' => &[&[
            [4., 5.25],
            [3.25, 6.],
            [1., 6.],
            [0., 5.],
            [0., 1.],
            [1., 0.],
            [3.25, 0.],
            [4., 0.75],
        ]],
        b'D' => &[&[
            [0., 0.],
            [0., 6.],
            [2.4, 6.],
            [4., 4.6],
            [4., 1.4],
            [2.4, 0.],
            [0., 0.],
        ]],
        b'E' => &[
            &[[4., 6.], [0., 6.], [0., 0.], [4., 0.]],
            &[[0., 3.1], [3.3, 3.1]],
        ],
        b'F' => &[&[[0., 0.], [0., 6.], [4., 6.]], &[[0., 3.1], [3.3, 3.1]]],
        b'G' => &[&[
            [4., 5.25],
            [3.25, 6.],
            [1., 6.],
            [0., 5.],
            [0., 1.],
            [1., 0.],
            [3.25, 0.],
            [4., 0.75],
            [4., 2.7],
            [2.3, 2.7],
        ]],
        b'H' => &[
            &[[0., 0.], [0., 6.]],
            &[[4., 0.], [4., 6.]],
            &[[0., 3.1], [4., 3.1]],
        ],
        b'I' => &[
            &[[0.7, 0.], [3.3, 0.]],
            &[[2., 0.], [2., 6.]],
            &[[0.7, 6.], [3.3, 6.]],
        ],
        b'K' => &[&[[0., 0.], [0., 6.]], &[[4., 6.], [0.1, 2.8], [4., 0.]]],
        b'L' => &[&[[0., 6.], [0., 0.], [4., 0.]]],
        b'M' => &[&[[0., 0.], [0., 6.], [2., 3.2], [4., 6.], [4., 0.]]],
        b'N' => &[&[[0., 0.], [0., 6.], [4., 0.], [4., 6.]]],
        b'O' => &[&[
            [1., 0.],
            [0., 1.],
            [0., 5.],
            [1., 6.],
            [3., 6.],
            [4., 5.],
            [4., 1.],
            [3., 0.],
            [1., 0.],
        ]],
        b'P' => &[&[
            [0., 0.],
            [0., 6.],
            [2.7, 6.],
            [4., 5.],
            [4., 3.8],
            [2.7, 3.],
            [0., 3.],
        ]],
        b'Q' => &[
            &[[1., 0.], [0., 1.], [0., 5.], [1., 6.], [3., 6.], [4., 5.],
              [4., 1.], [3., 0.], [1., 0.]],
            &[[2.7, 1.5], [4.2, -0.35]],
        ],
        b'R' => &[
            &[
                [0., 0.],
                [0., 6.],
                [2.7, 6.],
                [4., 5.],
                [4., 3.8],
                [2.7, 3.],
                [0., 3.],
            ],
            &[[2.2, 3.], [4., 0.]],
        ],
        b'S' => &[&[
            [4., 5.4],
            [3.1, 6.],
            [1., 6.],
            [0., 5.1],
            [0., 3.8],
            [1., 3.],
            [3., 3.],
            [4., 2.2],
            [4., 0.9],
            [3., 0.],
            [0.8, 0.],
            [0., 0.6],
        ]],
        b'T' => &[&[[0., 6.], [4., 6.]], &[[2., 6.], [2., 0.]]],
        b'U' => &[&[[0., 6.], [0., 1.], [1., 0.], [3., 0.], [4., 1.], [4., 6.]]],
        b'W' => &[&[[0., 6.], [0.7, 0.], [2., 3.], [3.3, 0.], [4., 6.]]],
        b'Y' => &[&[[0., 6.], [2., 3.], [4., 6.]], &[[2., 3.], [2., 0.]]],
        b'Z' => &[&[[0., 6.], [4., 6.], [0., 0.], [4., 0.]]],
        _ => &[],
    }
}
/// Paint continuous joined strokes on the front face with smooth silhouettes.
/// Thin caps overlap only within the ink itself. This is world-space polygon
/// geometry, not a bitmap or a collection of bright little squares.
pub(super) fn paint_letter(
    h: &mut Structure<'_>,
    c: u8,
    origin: Vec2,
    scale: Vec2,
    d: f32,
    ink: Paint,
    reverse: bool,
) {
    let uv = |p: [f32; 2]| {
        origin
            + Vec2::new(
                (if reverse { 4. - p[0] } else { p[0] }) * scale.x,
                p[1] * scale.y,
            )
    };
    let radius = 0.43 * scale.x;
    let depth = if reverse { d + 0.001 } else { d - 0.001 };
    let face = |h: &mut Structure<'_>, v: [Vec2; 4]| {
        let mut poly = v.map(|p| [p.x, p.y, depth]);
        if reverse {
            poly.reverse();
        }
        h.panel(poly, ink);
    };
    for path in glyph(c) {
        for w in path.windows(2) {
            let (a, b) = (uv(w[0]), uv(w[1]));
            let n = (b - a).normalize().perp() * radius;
            face(h, [a - n, b - n, b + n, a + n]);
        }
        for &point in *path {
            let p = uv(point);
            for k in 0..8 {
                let unit = |i| {
                    let a = i as f32 * std::f32::consts::TAU / 8.;
                    Vec2::new(a.cos(), a.sin())
                };
                face(h, [p, p + unit(k) * radius, p + unit(k + 1) * radius, p]);
            }
        }
    }
}
// A painted enamel panel with real rounded letter strokes, a restrained
// edge bead and small brass screw heads. Daylight does not use emissive ink.
pub(super) fn label(h: &mut Structure<'_>, name: &str, color: Paint, center: Vec2, depth: f32) {
    let advance = 0.61;
    let width = name.len() as f32 * advance - 0.1;
    let ground = color.map(|c| 0.08 + c * 0.47);
    h.brick(center, depth + 0.08, [width + 0.68, 0.99, 0.22], IRON);
    h.brick(center, depth + 0.01, [width + 0.50, 0.84, 0.15], ground);
    for y in [-0.38, 0.38] {
        h.brick(
            center + Vec2::Y * y,
            depth - 0.035,
            [width + 0.50, 0.052, 0.10],
            GOLD,
        );
    }
    for side in [-1., 1.] {
        h.brick(
            center + Vec2::X * side * (width * 0.5 + 0.15),
            depth - 0.085,
            [0.067, 0.067, 0.04],
            GOLD,
        );
    }
    for (i, c) in name.bytes().enumerate() {
        let x = center.x - width * 0.5 + i as f32 * advance + 0.035;
        paint_letter(
            h,
            c,
            Vec2::new(x, center.y - 0.30),
            Vec2::new(0.11, 0.10),
            depth - 0.091,
            [0.94, 0.85, 0.68],
            false,
        );
    }
}

// Rounded produce and bottle profiles are deliberately low-poly, matching the
// authored 3D street's painted bright roofs rather than generic abstract signs.
fn jar(h: &mut Structure<'_>, x: f32, base: f32, color: Paint, cap: Paint, height: f32) {
    h.turned(
        Vec2::new(x, base),
        5.18,
        &[
            [0., 0.26],
            [0.1, 0.34],
            [height - 0.23, 0.34],
            [height - 0.09, 0.2],
            [height, 0.2],
        ],
        color,
    );
    h.turned(
        Vec2::new(x, base),
        5.18,
        &[
            [height - 0.08, 0.23],
            [height + 0.035, 0.23],
            [height + 0.045, 0.015],
        ],
        cap,
    );
}
fn crop(h: &mut Structure<'_>, x: f32, base: f32, color: Paint) {
    h.turned(
        Vec2::new(x, base),
        5.15,
        &[
            [0., 0.11],
            [0.08, 0.31],
            [0.43, 0.36],
            [0.59, 0.18],
            [0.61, 0.03],
        ],
        color,
    );
    h.brick(Vec2::new(x, base + 0.7), 5.15, [0.06, 0.21, 0.06], LEAF);
}
fn basket(h: &mut Structure<'_>, color: Paint) {
    h.brick(Vec2::new(4., 3.85), 5.15, [2.55, 0.57, 1.18], BARK);
    for x in [3., 3.66, 4.33, 5.] {
        crop(h, x, 4.13, color);
    }
    h.brick(Vec2::new(4., 3.97), 4.53, [2.68, 0.13, 0.12], GOLD);
}
fn plant(h: &mut Structure<'_>, color: Paint, flower: bool) {
    for (i, x) in [3.15, 4., 4.85].into_iter().enumerate() {
        h.turned(
            Vec2::new(x, 3.7),
            5.15,
            &[[0., 0.26], [0.4, 0.35], [0.46, 0.35]],
            BARK,
        );
        let stem = Vec2::new(x, 4.54 + if i == 1 { 0.19 } else { 0. });
        h.bar(Vec2::new(x, 4.12), stem, 5.15, 0.10, LEAF);
        for d in [-1., 1.] {
            h.bar(
                Vec2::new(x, 4.23),
                Vec2::new(x + d * 0.25, 4.51),
                5.15,
                0.13,
                color,
            );
        }
        if flower {
            for j in 0..5 {
                h.brick(
                    stem + super::radial(j, 5) * 0.215,
                    5.15,
                    [0.25, 0.25, 0.22],
                    color,
                );
            }
            h.brick(stem, 5.0, [0.19; 3], SUN);
        }
    }
}
/// At player eye height the counters need recognizable merchandise, not
/// empty slabs. The exact two end caps of the blocked native counter are
/// the only support; keep the central service bay completely empty.
pub(super) fn countercraft(h: &mut Structure<'_>, address: [i32; 2], width: usize) -> bool {
    if width != 8 {
        return false;
    }
    let Some((name, ink, kind)) = goods(address) else {
        return false;
    };
    use Goods::*;
    // Recessed tongue-and-groove joinery with a contrasting lower skirting.
    h.block([0.10, 7.90], [0.07, 0.14], [0.045, 0.10], BARK);
    for j in 0..8 {
        let a = 0.18 + j as f32 * 0.97;
        h.block([a, a + 0.68], [0.20, 0.48], [0.055, 0.11], ink);
        h.block([a, a + 0.039], [0.20, 0.48], [0.02, 0.10], CREAM);
    }
    h.block([0.14, 7.86], [0.49, 0.57], [0.025, 0.105], CREAM);
    let garden = address[1] == 40;
    let (height, depth) = if garden { (3.35, 2.67) } else { (3.18, 3.08) };
    label(h, name, ink, Vec2::new(4., height), depth);
    match kind {
        Herbs => super::kitchen::trays(h, 0., "Herbs"),
        Craft => super::kitchen::trays(h, 0., "Craft"),
        _ => baskets(h, kind, ink),
    }
    true
}

fn baskets(h: &mut Structure<'_>, kind: Goods, ink: Paint) {
    use Goods::*;
    for side in [false, true] {
        let center = if side { 6.80 } else { 1.20 };
        h.block(
            [center - 0.68, center + 0.68],
            [0.745, 0.84],
            [0.45, 1.49],
            BARK,
        );
        h.block(
            [center - 0.62, center + 0.62],
            [0.84, 0.90],
            [0.48, 0.57],
            CREAM,
        );
        for i in 0..3 {
            let x = center + (i as f32 - 1.) * 0.36;
            match kind {
                Milk | Water | Lemon | Honey => {
                    let c = match kind {
                        Milk => MILK,
                        Water => SKY,
                        Lemon => SUN,
                        _ => GOLD,
                    };
                    h.turned(
                        Vec2::new(x, 0.84),
                        0.98,
                        &[
                            [0., 0.10],
                            [0.08, 0.13],
                            [0.32, 0.13],
                            [0.39, 0.07],
                            [0.47, 0.07],
                        ],
                        c,
                    );
                    h.turned(Vec2::new(x, 0.84), 0.98, &[[0.45, 0.09], [0.5, 0.09]], ink);
                }
                Berry | Apple | Crops | Bake | Snacks => {
                    let c = match kind {
                        Berry => BERRY,
                        Apple => CHERRY,
                        Crops => LEAF,
                        _ => SUN,
                    };
                    h.turned(
                        Vec2::new(x, 0.84),
                        0.98,
                        &[
                            [0., 0.06],
                            [0.065, 0.16],
                            [0.19, 0.18],
                            [0.26, 0.11],
                            [0.28, 0.02],
                        ],
                        c,
                    );
                }
                Blooms | Garden => {
                    h.turned(
                        Vec2::new(x, 0.84),
                        0.98,
                        &[[0., 0.10], [0.19, 0.15], [0.21, 0.15]],
                        BARK,
                    );
                    h.brick(Vec2::new(x, 1.13), 0.98, [0.055, 0.22, 0.055], LEAF);
                    h.brick(
                        Vec2::new(x, 1.26),
                        0.98,
                        [0.18, 0.14, 0.15],
                        if matches!(kind, Blooms) { PLUM } else { LEAF },
                    );
                }
                Herbs | Craft => return,
                Feed | Gear | Aid => {
                    let c = if matches!(kind, Aid) { MILK } else { ink };
                    h.brick(Vec2::new(x, 1.02), 0.98, [0.27, 0.36, 0.41], c);
                    h.brick(Vec2::new(x, 1.09), 0.765, [0.18, 0.08, 0.055], CREAM);
                }
            }
        }
    }
}

pub(super) fn stripe(address: [i32; 2]) -> Option<Paint> {
    goods(address).map(|(_, c, _)| c)
}
pub(super) fn append(h: &mut Structure<'_>, address: [i32; 2], width: usize) -> bool {
    if width != 8 {
        return false;
    }
    let Some((_, color, g)) = goods(address) else {
        return false;
    };
    // A shallow enclosed roof display bed ties each dimensional emblem to
    // its actual canopy; no floating merchandise, poles or serving blockage.
    h.brick(Vec2::new(4., 3.25), 5.17, [2.88, 0.84, 1.25], color);
    h.brick(Vec2::new(4., 3.67), 5.17, [3.02, 0.11, 1.36], CREAM);
    h.brick(Vec2::new(4., 2.9), 5.17, [3.02, 0.12, 1.36], IRON);
    use Goods::*;
    match g {
        Berry => basket(h, BERRY),
        Apple => basket(h, CHERRY),
        Water => {
            for (i, x) in [3.26, 4., 4.74].into_iter().enumerate() {
                jar(h, x, 3.72, SKY, LAKE, 1.03 + if i == 1 { 0.2 } else { 0. });
            }
        }
        Milk => {
            for x in [3.38, 4.62] {
                jar(h, x, 3.72, MILK, LAKE, 1.2);
            }
        }
        Honey => {
            for x in [3.38, 4.62] {
                jar(h, x, 3.75, SUN, BARK, 0.78);
            }
        }
        Lemon => {
            jar(h, 4., 3.74, SUN, CREAM, 1.18);
            crop(h, 3.18, 3.7, SUN);
            crop(h, 4.82, 3.7, SUN);
        }
        Crops => {
            basket(h, LEAF);
            for x in [3.5, 4.5] {
                h.bar(Vec2::new(x, 4.4), Vec2::new(x, 4.93), 5.15, 0.14, SUN);
            }
        }
        Bake => {
            for (x, y) in [(3.28, 3.72), (4.72, 3.72), (4., 4.18)] {
                h.turned(
                    Vec2::new(x, y),
                    5.15,
                    &[[0., 0.39], [0.12, 0.47], [0.46, 0.39], [0.54, 0.08]],
                    GOLD,
                );
                h.brick(Vec2::new(x, y + 0.27), 4.75, [0.22, 0.08, 0.07], CREAM);
            }
        }
        Snacks => {
            h.hoop(Vec2::new(3.51, 4.26), 5.15, 0.51, 0.17, GOLD);
            h.hoop(Vec2::new(4.49, 4.26), 5.15, 0.51, 0.17, GOLD);
            h.bar(
                Vec2::new(3.1, 3.94),
                Vec2::new(4.88, 4.58),
                5.15,
                0.17,
                BARK,
            );
        }
        Gear => {
            h.brick(Vec2::new(4., 4.24), 5.15, [1.73, 1.12, 0.87], LAKE);
            h.brick(Vec2::new(4., 4.75), 5.15, [1.59, 0.28, 0.96], TEAL);
            for x in [3.45, 4.55] {
                h.brick(Vec2::new(x, 4.24), 4.67, [0.18, 0.91, 0.09], CREAM);
                h.brick(Vec2::new(x, 4.05), 4.59, [0.28, 0.23, 0.12], GOLD);
            }
        }
        Feed => {
            for x in [3.42, 4.58] {
                h.turned(
                    Vec2::new(x, 3.7),
                    5.15,
                    &[
                        [0., 0.36],
                        [0.17, 0.49],
                        [0.77, 0.49],
                        [0.94, 0.29],
                        [1.02, 0.35],
                    ],
                    CREAM,
                );
                h.brick(Vec2::new(x, 4.26), 4.65, [0.5, 0.28, 0.06], TEAL);
            }
        }
        Herbs => plant(h, LEAF, false),
        Garden => plant(h, TEAL, false),
        Blooms => plant(h, PLUM, true),
        Craft => {
            for (x, ink) in [(3.3, PLUM), (4., TEAL), (4.7, CHERRY)] {
                h.turned(
                    Vec2::new(x, 3.72),
                    5.15,
                    &[
                        [0., 0.33],
                        [0.08, 0.41],
                        [0.15, 0.30],
                        [0.62, 0.30],
                        [0.68, 0.41],
                        [0.75, 0.33],
                    ],
                    ink,
                );
            }
        }
        Aid => {
            h.brick(Vec2::new(4., 4.2), 5.15, [1.58, 0.98, 0.82], MILK);
            h.brick(Vec2::new(4., 4.2), 4.68, [0.25, 0.72, 0.12], CHERRY);
            h.brick(Vec2::new(4., 4.2), 4.68, [0.72, 0.25, 0.12], CHERRY);
            h.brick(Vec2::new(4., 4.79), 5.15, [0.73, 0.14, 0.28], IRON);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{GridGeometry, SurfaceMeshData};
    #[test]
    fn all_native_signs_have_continuous_finite_vector_letters() {
        for c in b"BERRYWATERLEMONMILKCROPSBAKEGEARFEEDSNACKHONEYHERBSCRAFTAPPLEBLOOMAIDGARDENCOOKIEPRETZCURDSROOTCREAMPICKLEKETTLEGRANDSTANDDAIRYBARNFAIR" {
            let paths=glyph(*c);
            assert!(!paths.is_empty(),"missing letter {}",*c as char);
            assert!(paths.iter().all(|p|p.len()>=2 && p.windows(2).all(|w|w[0]!=w[1])));
        }
        assert!(glyph(b'N').iter().any(|p| {
            p.windows(2)
                .any(|w| w[0][0] != w[1][0] && w[0][1] != w[1][1])
        }));
    }
    #[test]
    fn craft_counters_keep_goods_on_the_native_blocked_end_caps() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for address in [[56, 22], [64, 22], [80, 22], [54, 40], [62, 40], [78, 58], [86, 58]] {
            let mut surface = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut surface,
                grid: &g,
                west: 0.,
                south: 0.,
            };
            assert!(!countercraft(&mut h, address, 7));
            assert!(countercraft(&mut h, address, 8));
            assert!(surface.positions.iter().all(|&[x, y, z]| x >= 0.
                && x <= 8.
                && z <= 0.
                && y >= 0.
                && ((y < 2.11 && z >= -1.76) || (2.67..3.86).contains(&y) && z <= -2.56)));
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|&[x, y, _]| y < 0.745 || y >= 2.53 || !(2.0..6.0).contains(&x))
            );
            assert!(
                surface
                    .colors
                    .iter()
                    .zip(&surface.positions)
                    .any(|(c, p)| c[..3] == [0.94, 0.85, 0.68] && p[1] > 2.7 && p[2] <= -2.56)
            );
        }
    }

    #[test]
    fn sixteen_native_vendor_landmarks_clear_active_service_lanes() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut counts = Vec::new();
        for address in [
            [24, 8],
            [34, 8],
            [56, 22],
            [64, 22],
            [72, 22],
            [80, 22],
            [6, 38],
            [14, 38],
            [6, 58],
            [14, 58],
            [54, 40],
            [62, 40],
            [70, 40],
            [78, 40],
            [78, 58],
            [86, 58],
        ] {
            let mut surface = SurfaceMeshData::default();
            let mut h = Structure {
                surface: &mut surface,
                grid: &g,
                west: 0.,
                south: 0.,
            };
            assert!(!append(&mut h, address, 7));
            assert!(h.surface.positions.is_empty());
            assert!(append(&mut h, address, 8));
            assert!(
                h.surface
                    .positions
                    .iter()
                    .all(|&[x, y, z]| (0.0..=8.).contains(&x)
                        && y > 2.5
                        && (-6.0..=-4.0).contains(&z)),
                "{address:?}"
            );
            assert!(h.surface.normals.iter().flatten().all(|v| v.is_finite()));
            assert!(
                !h.surface
                    .uvs
                    .iter()
                    .any(|v| v[1] > crate::city_lights::UV_BASE),
                "roof props no longer carry the obstructed signage"
            );
            counts.push(h.surface.positions.len());
        }
        counts.sort_unstable();
        counts.dedup();
        assert!(counts.len() >= 9);
    }
}
