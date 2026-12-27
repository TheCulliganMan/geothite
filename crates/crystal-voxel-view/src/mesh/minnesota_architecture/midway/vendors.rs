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
fn font(c: u8) -> [u8; 5] {
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [7, 4, 4, 4, 7],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [7, 4, 5, 5, 7],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [7, 5, 5, 5, 7],
        b'P' => [7, 5, 7, 4, 4],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [7, 4, 7, 1, 7],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'W' => [5, 5, 7, 7, 5],
        b'Y' => [5, 5, 2, 2, 2],
        _ => [0; 5],
    }
}
// Flat luminous lettering uses 1 quad per pixel, not dozens of tiny cubes.
// Readable front-facing enamel lettering and metal framing, mounted in
// front of (never behind) the actual fabric canopy.
pub(super) fn label(h: &mut Structure<'_>, name: &str, color: Paint, center: Vec2, depth: f32) {
    let unit = 0.145;
    let width = (name.len() * 4 - 1) as f32 * unit;
    h.brick(center, depth + 0.08, [width + 0.63, 0.96, 0.22], IRON);
    h.brick(center, depth + 0.01, [width + 0.43, 0.82, 0.15], color);
    h.brick(
        center + Vec2::Y * 0.39,
        depth - 0.035,
        [width + 0.49, 0.058, 0.10],
        GOLD,
    );
    for side in [-1., 1.] {
        h.bulb(
            center + Vec2::X * side * (width * 0.5 + 0.21),
            depth - 0.09,
            0.09,
            MILK,
        );
    }
    for (i, c) in name.bytes().enumerate() {
        for (y, bits) in font(c).into_iter().enumerate() {
            for x in 0..3 {
                if bits & (4 >> x) == 0 {
                    continue;
                }
                let a = center.x - width * 0.5 + (i * 4 + x) as f32 * unit;
                let b = center.y + 0.34 - y as f32 * unit;
                let start = h.surface.positions.len();
                let d = depth - 0.095;
                h.panel(
                    [
                        [a, b - unit, d],
                        [a + unit * 0.91, b - unit, d],
                        [a + unit * 0.91, b, d],
                        [a, b, d],
                    ],
                    MILK,
                );
                h.surface.uvs[start..].fill([0., crate::city_lights::UV_BASE + 2.]);
            }
        }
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
    // Small shallow baskets and service trays read from a walk-up camera,
    // rather than oversized props or another obstruction across the door.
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
                Milk | Water | Lemon | Honey | Herbs => {
                    let c = match kind {
                        Milk => MILK,
                        Water => SKY,
                        Lemon => SUN,
                        Honey => GOLD,
                        _ => LEAF,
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
                Feed | Gear | Craft | Aid => {
                    let c = if matches!(kind, Aid) { MILK } else { ink };
                    h.brick(Vec2::new(x, 1.02), 0.98, [0.27, 0.36, 0.41], c);
                    h.brick(Vec2::new(x, 1.09), 0.765, [0.18, 0.08, 0.055], CREAM);
                }
            }
        }
    }
    // At the actual front awning line, the name stays legible in the
    // normal walk-up camera instead of being hidden by the fabric roof.
    label(h, name, ink, Vec2::new(4., 3.02), 1.37);
    true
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
    fn craft_counters_keep_goods_on_the_native_blocked_end_caps() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 1.,
            tile_height: 1.,
            origin_x: 0.,
            origin_z: 0.,
        };
        for address in [[56, 22], [64, 22], [80, 22], [54, 40], [78, 58], [86, 58]] {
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
                && z >= -1.76
                && z <= 0.
                && y >= 0.
                && (y < 1.4 || y >= 2.53 && y < 3.55)));
            assert!(
                surface
                    .positions
                    .iter()
                    .all(|&[x, y, _]| y < 0.745 || y >= 2.53 || !(2.0..6.0).contains(&x))
            );
            assert!(
                surface
                    .uvs
                    .iter()
                    .any(|v| v[1] > crate::city_lights::UV_BASE)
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
