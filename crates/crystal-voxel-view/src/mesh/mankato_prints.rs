//! Dimensional equivalents of just fourteen original Mankato source prints.
//! The original indexed art/ink identity is shared with the LCD renderer;
//! no generic floor stamp is reinterpreted and no gameplay object moves.
use super::*;
use crystal_render_api::{VisualTileSource, minnesota_places::MankatoPrint};
use std::f32::consts::{PI, TAU};

type Ink = [f32; 4];
struct TileArt<'a> {
    mesh: &'a mut SurfaceMeshData,
    west: f32,
    north: f32,
    scale: [f32; 3],
    base: f32,
    colors: [Ink; 4],
    snow: bool,
    seasoned: bool,
}
impl TileArt<'_> {
    fn point(&self, p: [f32; 3]) -> Vec3 {
        Vec3::new(
            self.west + p[0] * self.scale[0],
            self.base + p[1] * self.scale[1],
            self.north + p[2] * self.scale[2],
        )
    }
    fn tint(&self, i: usize) -> Ink {
        let c = self.colors[i];
        if !self.snow || self.seasoned {
            return c;
        }
        let f = if i < 2 { 0.42 } else { 0.25 };
        [
            c[0] * (1. - f) + 0.76 * f,
            c[1] * (1. - f) + 0.85 * f,
            c[2] * (1. - f) + 0.92 * f,
            1.,
        ]
    }
    fn triangle(&mut self, p: [[f32; 3]; 3], ink: Ink) {
        let mut v = p.map(|p| self.point(p));
        let mut n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        if n.length_squared() < 0.1 {
            return;
        }
        if n.y < 0. {
            v.swap(1, 2);
            n = -n;
        }
        let first = self.mesh.positions.len() as u32;
        self.mesh.positions.extend(v.map(|p| p.to_array()));
        self.mesh.normals.extend([n.to_array(); 3]);
        self.mesh.colors.extend([ink; 3]);
        self.mesh.uvs.extend([[0., 0.]; 3]);
        self.mesh
            .indices
            .extend_from_slice(&[first, first + 1, first + 2]);
    }
    fn flat(&mut self, p: &[[f32; 2]], height: f32, ink: Ink) {
        if p.len() < 3 {
            return;
        }
        for i in 1..p.len() - 1 {
            self.triangle([p[0], p[i], p[i + 1]].map(|p| [p[0], height, p[1]]), ink);
        }
    }
    fn oval(&mut self, c: [f32; 2], r: [f32; 2], h: f32, ink: Ink) {
        for i in 0..20 {
            let f = |i| {
                let a = i as f32 * TAU / 20.;
                [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
            };
            self.flat(&[c, f(i), f(i + 1)], h, ink);
        }
    }
    fn stroke(&mut self, a: [f32; 2], b: [f32; 2], width: f32, h: f32, ink: Ink) {
        let a = Vec2::from(a);
        let b = Vec2::from(b);
        let d = (b - a).normalize_or_zero();
        if d.length_squared() < 0.1 {
            return;
        }
        let q = Vec2::new(-d.y, d.x) * width * 0.5;
        self.flat(&[a - q, a + q, b + q, b - q].map(|v| v.to_array()), h, ink);
    }
    fn arch_line(&mut self, c: [f32; 2], r: [f32; 2], width: f32, h: f32, ink: Ink, full: bool) {
        let n = if full { 20 } else { 12 };
        let f = |i| {
            let a = i as f32 * (if full { TAU } else { PI }) / n as f32;
            [c[0] + r[0] * a.cos(), c[1] - r[1] * a.sin()]
        };
        for i in 0..n {
            self.stroke(f(i), f(i + 1), width, h, ink);
        }
    }
    fn slabs(&mut self) {
        // The original 32x16 drawing contains seven low, naturally broken
        // shale pieces. Keep their exact staggered positions, but give them
        // bevels and continuous stone contours instead of pixel rectangles.
        for (index, (x, z, rx, rz)) in [
            (6.8, 2.6, 5.0, 1.62),
            (24.2, 2.7, 4.6, 1.66),
            (4.6, 7.3, 3.0, 1.55),
            (17.5, 6.9, 5.15, 1.72),
            (28.7, 7.6, 1.6, 1.4),
            (10.5, 12.1, 4.7, 1.92),
            (25.4, 12.3, 3.6, 1.54),
        ]
        .into_iter()
        .enumerate()
        {
            let ring = |i: usize, r: f32, h: f32| {
                let a = i as f32 * TAU / 9.;
                let jitter = 0.91 + ((i * 7 + index * 13) % 6) as f32 * 0.028;
                [
                    x + rx * r * jitter * a.cos(),
                    h,
                    z + rz * r * jitter * a.sin(),
                ]
            };
            let top = 0.12 + index as f32 * 0.007;
            let pale = self.tint(0);
            let mid = self.tint(1);
            let dark = self.tint(2);
            for i in 0..9 {
                let j = (i + 1) % 9;
                let a = ring(i, 1., 0.);
                let b = ring(j, 1., 0.);
                let c = ring(i, 0.83, top);
                let d = ring(j, 0.83, top);
                self.triangle([a, b, d], dark);
                self.triangle([a, d, c], dark);
                self.triangle(
                    [[x, top + 0.016, z], c, d],
                    if (i + index) % 5 == 0 { pale } else { mid },
                );
            }
        }
    }

    fn rochester_seams(&mut self) {
        // The native six oblong worn limestone seams are FLUSH surface
        // details, not raised pallets or trip edges. Preserve their original
        // exact staggered positions and length with broken matte boundaries.
        let [light, mid, shadow, _] = [0, 1, 2, 3].map(|i| self.tint(i));
        for (i, (x, z, rx, rz)) in [
            (7.5, 2.5, 4.7, 1.30),
            (10.5, 6.5, 3.9, 1.35),
            (6.5, 11.5, 5.15, 1.32),
            (8.9, 16.5, 5.1, 1.33),
            (9.5, 21.5, 3.65, 1.22),
            (3.9, 26.5, 2.8, 1.20),
        ]
        .into_iter()
        .enumerate()
        {
            let ring = |j: usize, r: f32| {
                let a = TAU * j as f32 / 12.;
                let jitter = 0.89 + ((i * 11 + j * 7) % 7) as f32 * 0.026;
                [x + a.cos() * rx * r * jitter, z + a.sin() * rz * r * jitter]
            };
            for j in 0..12 {
                let k = (j + 1) % 12;
                // A shallow stone edge instead of a saturated solid border.
                self.flat(&[[x, z], ring(j, 1.), ring(k, 1.)], 0.008, shadow);
                self.flat(
                    &[[x, z], ring(j, 0.84), ring(k, 0.84)],
                    0.015,
                    if (i + j) % 7 == 0 { light } else { mid },
                );
            }
        }
    }
    fn service_seal(&mut self, shop: bool) {
        let [light, trim, ink, deep] = [0, 1, 2, 3].map(|i| self.tint(i));
        // Original open corners leave the actual paving visible. Keep their
        // positions; connect each into a slender L-shaped enamel border.
        for (x, z, dx, dz) in [
            (1.6, 1.6, 1., 1.),
            (14.4, 1.6, -1., 1.),
            (1.6, 14.4, 1., -1.),
            (14.4, 14.4, -1., -1.),
        ] {
            self.stroke([x, z], [x + 2.0 * dx, z], 0.55, 0.009, trim);
            self.stroke([x, z], [x, z + 1.8 * dz], 0.55, 0.009, trim);
            self.oval([x, z], [0.3, 0.3], 0.012, trim);
        }
        for z in [1.6, 14.4] {
            self.stroke([6., z], [10., z], 0.67, 0.009, deep);
        }
        if shop {
            // Actual green shopping-bag seal: open arch handle and broad
            // softly tapered bag, with a dark fold and pale rim.
            self.arch_line([8., 5.7], [1.8, 2.5], 0.85, 0.019, deep, false);
            self.arch_line([8., 5.7], [1.8, 2.5], 0.39, 0.024, light, false);
            let outline = [
                [4.1, 5.9],
                [11.9, 5.9],
                [11.45, 10.6],
                [10.85, 11.2],
                [5.15, 11.2],
                [4.55, 10.6],
            ];
            self.flat(&outline, 0.026, deep);
            let shape = [
                [4.65, 6.2],
                [11.35, 6.2],
                [10.9, 10.4],
                [10.5, 10.7],
                [5.5, 10.7],
                [5.1, 10.4],
            ];
            self.flat(&shape, 0.033, ink);
            self.stroke([5.0, 6.4], [11.0, 6.4], 0.44, 0.038, light);
            self.stroke([8., 6.7], [8., 10.4], 0.44, 0.038, deep);
            self.stroke([5.6, 7.1], [5.85, 9.5], 0.24, 0.039, trim);
        } else {
            // The native care heart is two rounded lobes narrowing to one
            // point. A fan anchored at the central hub is concave-safe.
            let outline = [
                [8., 4.5],
                [6.7, 3.55],
                [5.4, 3.65],
                [4.35, 4.5],
                [3.95, 5.8],
                [4.25, 7.2],
                [5.3, 8.65],
                [6.65, 10.1],
                [8., 11.1],
                [9.35, 10.1],
                [10.7, 8.65],
                [11.75, 7.2],
                [12.05, 5.8],
                [11.65, 4.5],
                [10.6, 3.65],
                [9.3, 3.55],
            ];
            let hub = [8., 6.25];
            let inset = outline.map(|p| {
                [
                    hub[0] + (p[0] - hub[0]) * 0.87,
                    hub[1] + (p[1] - hub[1]) * 0.87,
                ]
            });
            for i in 0..outline.len() {
                let j = (i + 1) % outline.len();
                self.flat(&[hub, outline[i], outline[j]], 0.019, deep);
                self.flat(&[hub, inset[i], inset[j]], 0.027, ink);
            }
            self.stroke([5.1, 4.95], [6.1, 4.35], 0.43, 0.035, light);
            self.stroke([9.4, 4.32], [10.4, 4.5], 0.36, 0.035, trim);
        }
    }
    fn braid(&mut self, anchor_x: i32) {
        // Original bronze road weave made of two shallow inlaid ribbons.
        // Source prints at 38 and 40 are consecutive 32px sections; use an
        // absolute phase so they join without another seam or interruption.
        let [gold, ivory, bronze, _] = [0, 1, 2, 3].map(|i| self.tint(i));
        let ribbon =
            |s: f32, x: f32| 4. + s * 1.53 * ((x + anchor_x as f32 * 16.) * TAU / 8.).sin();
        let mut segment = |s: f32, x: f32, r: f32, half: f32, h: f32, c: Ink| {
            let z = ribbon(s, x);
            let q = ribbon(s, r);
            self.flat(
                &[[x, z - half], [r, q - half], [r, q + half], [x, z + half]],
                h,
                c,
            );
        };
        for s in [-1., 1.] {
            let h = if s < 0. { 0.008 } else { 0.017 };
            for i in 0..64 {
                let x = i as f32 * 0.5;
                let r = x + 0.5;
                segment(s, x, r, 0.66, h, if s < 0. { bronze } else { gold });
                segment(s, x, r, 0.39, h + 0.004, if s < 0. { gold } else { ivory });
            }
        }
        // Alternate the over-under crossing. The overlaid segments use
        // exactly the same ribbon, never a separate block or raised trip lip.
        for cross in (0..=8).step_by(2) {
            let x = cross as f32 * 4.;
            let lo = (x - 1.).max(0.);
            let hi = (x + 1.).min(32.);
            let mut p = lo;
            while p < hi {
                let r = (p + 0.5).min(hi);
                segment(-1., p, r, 0.66, 0.026, bronze);
                segment(-1., p, r, 0.39, 0.030, ivory);
                p = r;
            }
        }
    }
    fn millwheel(&mut self) {
        let [gold, ivory, bronze, recess] = [0, 1, 2, 3].map(|i| self.tint(i));
        // Flush bronze/ivory civic inlay, not a physical wheel standing up.
        // Retain original round eight-spoke silhouette and compact center.
        self.oval([8., 8.], [7.4, 7.4], 0.006, recess);
        self.arch_line([8., 8.], [6.85, 6.85], 0.85, 0.014, gold, true);
        self.arch_line([8., 8.], [6.10, 6.10], 0.33, 0.020, bronze, true);
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            let p = [8. + a.cos() * 1.25, 8. + a.sin() * 1.25];
            let q = [8. + a.cos() * 5.9, 8. + a.sin() * 5.9];
            self.stroke(p, q, 0.93, 0.024, bronze);
            self.stroke(p, q, 0.55, 0.030, ivory);
        }
        self.oval([8., 8.], [1.65, 1.65], 0.033, gold);
        self.oval([8., 8.], [0.76, 0.76], 0.036, recess);
    }
    fn cup(&mut self) {
        let [pale, brass, plum, deep] = [0, 1, 2, 3].map(|i| self.tint(i));
        // Same lilac cup and bronze/pale original colors, a continuous
        // circular enamel inlay with thin brass edging instead of pixel bars.
        self.oval([8., 8.], [6.75, 6.75], 0.006, deep);
        self.arch_line([8., 8.], [6.1, 6.1], 0.48, 0.014, brass, true);
        // Handles lie behind the cup's curved bowl.
        self.arch_line([4.0, 5.6], [1.6, 1.7], 0.65, 0.021, pale, true);
        self.arch_line([12., 5.6], [1.6, 1.7], 0.65, 0.021, pale, true);
        let bowl = [
            [4.6, 4.0],
            [11.4, 4.0],
            [11.0, 6.4],
            [10.1, 8.2],
            [8.9, 9.2],
            [7.1, 9.2],
            [5.9, 8.2],
            [5.0, 6.4],
        ];
        self.flat(&bowl, 0.025, plum);
        self.stroke([4.5, 4.0], [11.5, 4.0], 0.65, 0.028, pale);
        for i in 1..bowl.len() {
            self.stroke(bowl[i - 1], bowl[i], 0.4, 0.029, brass);
        }
        self.stroke([8., 9.0], [8., 11.3], 0.86, 0.031, brass);
        self.stroke([5.6, 11.6], [10.4, 11.6], 0.86, 0.032, pale);
    }
    fn bridge(&mut self) {
        let [brass, pale, water, deep] = [0, 1, 2, 3].map(|i| self.tint(i));
        // The original two-square bridge emblem, remade as a smooth local
        // stone/enamel inlay with three recognizable limestone arches.
        let outline = [
            [2., 6.],
            [8., 4.6],
            [16., 3.0],
            [24., 4.6],
            [30., 6.],
            [30., 12.],
            [2., 12.],
        ];
        self.flat(&outline, 0.006, deep);
        let deck = [[2.8, 6.1], [8., 4.9], [16., 3.7], [24., 4.9], [29.2, 6.1]];
        for i in 1..deck.len() {
            self.stroke(deck[i - 1], deck[i], 0.62, 0.018, brass);
        }
        for x in [7.5, 16., 24.5] {
            self.arch_line([x, 10.8], [3.7, 4.0], 0.72, 0.025, pale, false);
            self.stroke([x - 3.7, 10.8], [x - 3.7, 11.8], 0.72, 0.025, pale);
            self.stroke([x + 3.7, 10.8], [x + 3.7, 11.8], 0.72, 0.025, pale);
        }
        self.stroke([2.5, 12.], [29.5, 12.], 0.56, 0.016, water);
        for x in [4., 11., 18., 25.] {
            self.stroke([x, 13.5], [x + 3., 13.5], 0.43, 0.013, water);
        }
    }
    fn leaf(&mut self, a: [f32; 3], b: [f32; 3], width: f32, ink: Ink) {
        let a = Vec3::from(a);
        let b = Vec3::from(b);
        let d = b - a;
        let side = Vec3::Y.cross(d).normalize_or_zero() * width;
        let m = a.lerp(b, 0.57) + Vec3::Y * 0.25;
        let l = m - side;
        let r = m + side;
        self.triangle([a, l, b].map(|v| v.to_array()), ink);
        self.triangle([a, b, r].map(|v| v.to_array()), ink);
    }
    fn aster(&mut self) {
        let flower = self.tint(if self.snow { 0 } else { 1 });
        if self.snow {
            for (x, z) in [(4., 5.), (10., 4.), (12., 12.)] {
                self.leaf([x, 0., z], [x + 0.6, 1.2, z - 0.6], 0.3, self.tint(2));
                self.oval([x + 0.6, z - 0.6], [0.45, 0.45], 0.02, flower);
            }
        } else {
            for (x, z, angle) in [(4., 5., 0.5), (10., 4., 1.5), (11.5, 11.5, 2.1)] {
                // Original asters stay walkable and only a few pixels high.
                let root = self.point([x, 0., z]);
                let u = self.scale[0].min(self.scale[2]) * 2.7;
                super::super::minnesota_gardens::perennial(self.mesh, root, u, angle, flower);
            }
        }
    }
    fn fern(&mut self) {
        for (j, (x, z)) in [(4., 11.), (9., 7.), (11., 4.)].into_iter().enumerate() {
            for i in 0..7 {
                let a = i as f32 * TAU / 7. + j as f32 * 0.9;
                let dir = Vec2::new(a.cos(), a.sin());
                let b = [x + dir.x * 2.2, 1.3, z + dir.y * 2.2];
                self.leaf([x, 0.05, z], b, 0.43, self.tint(2));
                for side in [-1., 1.] {
                    let d = Vec2::new(-dir.y, dir.x) * side;
                    self.leaf(
                        [x + dir.x * 0.75, 0.65, z + dir.y * 0.75],
                        [
                            x + dir.x * 1.55 + d.x * 0.48,
                            0.95,
                            z + dir.y * 1.55 + d.y * 0.48,
                        ],
                        0.27,
                        self.tint(1),
                    );
                }
            }
        }
    }
    fn route19_clover(&mut self) {
        // Three small rosettes, each with an actual rounded three-lobed
        // trifoliate canopy. No pixel-shaped opaque blocks.
        for (i, (x, z)) in [(4., 4.), (11., 6.), (8., 12.)].into_iter().enumerate() {
            for j in 0..3 {
                let a = j as f32 * TAU / 3. + i as f32 * 0.85;
                let d = Vec2::new(a.cos(), a.sin());
                let t = Vec2::new(-d.y, d.x);
                let at = |along: f32, side: f32, h: f32| {
                    [
                        x + d.x * along + t.x * side,
                        h,
                        z + d.y * along + t.y * side,
                    ]
                };
                let [dark, mid, lit] = [self.tint(3), self.tint(2), self.tint(1)];
                self.leaf(at(0., 0., 0.), at(1.09, 0., 0.48), 0.085, dark);
                let ring = [
                    at(0.64, 0., 0.43),
                    at(1.06, -0.65, 0.53),
                    at(1.65, -0.77, 0.63),
                    at(2.16, -0.35, 0.54),
                    at(2.20, 0., 0.49),
                    at(2.16, 0.35, 0.54),
                    at(1.65, 0.77, 0.63),
                    at(1.06, 0.65, 0.53),
                ];
                let hub = at(1.52, 0., 0.72);
                for k in 0..ring.len() {
                    self.triangle(
                        [hub, ring[k], ring[(k + 1) % ring.len()]],
                        if k < 3 || k == 7 { lit } else { mid },
                    );
                }
            }
        }
    }
    fn clover(&mut self) {
        for (i, (x, z)) in [(4., 4.), (11., 6.), (7., 11.)].into_iter().enumerate() {
            for j in 0..3 {
                let a = j as f32 * TAU / 3. + i as f32 * 0.8;
                let d = Vec2::new(a.cos(), a.sin());
                self.leaf(
                    [x, 0.2, z],
                    [x + d.x * 1.9, 1.1, z + d.y * 1.9],
                    0.73,
                    self.tint(1 + j % 2),
                );
            }
        }
    }
}

fn wheel_source(x: i32, y: i32, b: u16, glyph: u16) -> bool {
    (60..62).contains(&x)
        && (44..46).contains(&y)
        && b == 4
        && glyph == if x == 61 && y == 45 { 3 } else { 5 }
}

fn winona_slab_cell(s: &crystal_render_api::VisualTileSource, x: i32, y: i32) -> bool {
    if !(24..=25).contains(&y) {
        return false;
    }
    match x {
        30 | 31 => {
            s.tileset_id.as_ref() == "johto_glacier_rail"
                && s.metatile_id == 0xb1
                && s.tile_index == if x == 30 { 124 } else { 89 }
        }
        32 | 33 => {
            matches!(s.tileset_id.as_ref(), "johto" | "johto_glacier_rail")
                && s.metatile_id == 2
                && s.tile_index == 5
        }
        _ => false,
    }
}

// Original private-floor signatures; complete native recipes have verified
// Johto/modern indexed-art and collision aliases. No arbitrary lawn stamp.
fn boundary_braid_cell(s: &VisualTileSource, x: i32, y: i32) -> bool {
    let (raw, johto, modern, recipe) = match (x, y) {
        (48..=51, 34) => (0xe5, Some(0xfd), 0xa3, [6, 6, 6, 6]),
        (52..=55, 34) => (0xe3, None, 0xad, [5, 6, 6, 5]),
        (64..=67, 20) => (0xe6, Some(0xff), 0xac, [6, 6, 5, 5]),
        _ => return false,
    };
    let b = s.metatile_id;
    let c = x.rem_euclid(4) as u8;
    let r = y.rem_euclid(4) as u8;
    (match s.tileset_id.as_ref() {
        "mn_boundary_safari" => b == raw,
        "johto" => Some(b) == johto,
        "johto_modern" => b == modern,
        _ => false,
    }) && s.subtile_column == c
        && s.subtile_row == r
        && s.tile_index == recipe[c as usize]
}

pub(super) fn append(
    surface: &Surface<'_>,
    out: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    region: Option<&VisualSourceRegion>,
    print: Print,
) -> bool {
    let owner = region.map_or(surface.frame.map_id.as_ref(), |r| r.map_id.as_ref());
    let winona = owner == "MnWinona" && minnesota_places::winona_forecourt_slabs(&print);
    let winona_service = if owner == "MnWinona" {
        minnesota_places::winona_service_seal(&print)
    } else {
        None
    };
    let moorhead = if owner == "MnMoorhead" {
        minnesota_places::moorhead_paving_seal(&print)
    } else {
        None
    };
    let route19 = minnesota_places::route19_native_herb(owner, &print);
    let boundary = minnesota_places::boundary_braid(owner, &print);
    let rochester = owner == "MnRochester" && minnesota_places::rochester_stone_seams(&print);
    if owner != "MnMankato"
        && !winona
        && !rochester
        && winona_service.is_none()
        && moorhead.is_none()
        && route19.is_none()
        && !boundary
    {
        return false;
    }
    let kind = if winona || rochester {
        None
    } else if boundary {
        Some(MankatoPrint::Braid)
    } else if route19.is_some() {
        route19
    } else if moorhead.is_some() {
        moorhead
    } else if winona_service.is_some() {
        winona_service
    } else {
        minnesota_places::mankato_print(&print)
    };
    let slabs = winona || minnesota_places::mankato_slab_print(&print);
    if kind.is_none() && !slabs && !rochester {
        return false;
    }
    let origin = region.map_or(IVec2::ZERO, |r| r.origin);
    let local = IVec2::new(print.x, print.y) * 2;
    let start = local + origin - surface.frame.grid_origin;
    let width = (print.art[0].len() / 8) as i32;
    let height = (print.art.len() / 8) as i32;
    let g = surface.grid;
    // This complete original FLOOR footprint is non-priority and unwarped.
    // At a crop/changed source the whole replacement is withheld, never
    // partially placed over a wall, water, live NPC or unsupported grade.
    if start.x < 0
        || start.y < 0
        || start.x + width > g.width as i32
        || start.y + height > g.height as i32
    {
        return true;
    }
    let wheel = moorhead.is_none() && matches!(kind, Some(MankatoPrint::Millwheel));
    let (b, glyph) = if slabs
        || rochester
        || matches!(
            kind,
            Some(
                MankatoPrint::Cup
                    | MankatoPrint::Arch
                    | MankatoPrint::Braid
                    | MankatoPrint::Care
                    | MankatoPrint::Shop
            )
        ) {
        (1, 6)
    } else {
        (2, 5)
    };
    let index = |x: i32, y: i32| (start.y + y) as usize * g.width + (start.x + x) as usize;
    let first = index(0, 0);
    let base = surface.heights[first];
    let unit = g.tile_width.min(g.tile_height);
    if !base.is_finite()
        || !(0..height).all(|y| {
            (0..width).all(|x| {
                let i = index(x, y);
                let t = cells[i];
                let s = &t.source;
                surface.frame.source_region_at(t.column, t.row) == region
                    && surface.frame.source_map_at(t.column, t.row) == owner
                    && !t.priority
                    && (if winona {
                        winona_slab_cell(s, local.x + x, local.y + y)
                    } else if boundary {
                        boundary_braid_cell(s, local.x + x, local.y + y)
                    } else if route19.is_some() {
                        matches!(s.tileset_id.as_ref(), "mn_outdoor_johto_stairs" | "johto")
                            && s.metatile_id == 2
                            && s.tile_index == 5
                    } else if moorhead.is_some() {
                        s.tileset_id.as_ref() == "johto_modern"
                            && s.metatile_id == 6
                            && s.tile_index == 47
                    } else if winona_service.is_some() {
                        matches!(s.tileset_id.as_ref(), "johto_glacier_rail" | "johto")
                            && s.metatile_id == 1
                            && s.tile_index == 6
                    } else if rochester {
                        matches!(s.tileset_id.as_ref(), "johto" | "johto_modern")
                            && s.metatile_id == 1
                            && s.tile_index == 6
                    } else if wheel {
                        s.tileset_id.as_ref() == "johto"
                            && wheel_source(local.x + x, local.y + y, s.metatile_id, s.tile_index)
                    } else {
                        s.tileset_id.as_ref() == "johto"
                            && s.metatile_id == b
                            && s.tile_index == glyph
                    })
                    && [s.subtile_column, s.subtile_row]
                        == [
                            (local.x + x).rem_euclid(4) as u8,
                            (local.y + y).rem_euclid(4) as u8,
                        ]
                    && (matches!(
                        surface.shapes[i],
                        CellShape::Flat | CellShape::PlaneAt { height: 0. }
                    ) || (wheel
                        && s.tile_index == 3
                        && matches!(
                            surface.shapes[i],
                            CellShape::Cutout {
                                solid: crate::profile::SolidKind::Flower,
                                ..
                            }
                        )))
                    && (surface.heights[i] - base).abs() < unit * 0.005
            })
        })
    {
        return true;
    }
    // Also refuse a grade interpolated within source cells, not only changes
    // between their center supports. All current fourteen native source prints
    // are flat and the newly drawn motifs are themselves level.
    if let Some(field) = &surface.field {
        let (w, _, n, _) = g.bounds(start.x as usize, start.y as usize);
        let (_, e, _, s) = g.bounds(
            (start.x + width - 1) as usize,
            (start.y + height - 1) as usize,
        );
        let v = [
            Vec2::new(w, n),
            Vec2::new(e, n),
            Vec2::new(e, s),
            Vec2::new(w, s),
        ];
        let center = (v[0] + v[2]) * 0.5;
        let level = field.height(center);
        if v.into_iter()
            .any(|p| (field.height(p.lerp(center, 0.001)) - level).abs() > unit * 0.006)
        {
            return true;
        }
    }
    let (west, _, north, _) = g.bounds(start.x as usize, start.y as usize);
    let scale = [g.tile_width / 8., g.tile_height / 8., g.tile_height / 8.];
    let mut colors = print
        .inks
        .map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
    let snow = crate::minnesota::frame_snow_cover(
        surface.frame,
        owner,
        [local.x as f32 + 1., local.y as f32 + 1.],
    ) >= 0.5;
    if winona {
        // Actual local sedimentary stepping stones, not distant blocks of
        // bright gold. Winter covers their exposed upper faces while the
        // original shallow stone edges remain readable.
        colors = if snow {
            [
                [0.87, 0.92, 0.95, 1.],
                [0.75, 0.82, 0.86, 1.],
                [0.53, 0.59, 0.61, 1.],
                [0.34, 0.39, 0.42, 1.],
            ]
        } else {
            [
                [0.68, 0.61, 0.46, 1.],
                [0.51, 0.43, 0.32, 1.],
                [0.34, 0.29, 0.23, 1.],
                [0.22, 0.18, 0.15, 1.],
            ]
        };
    }
    if rochester {
        // LCD original is a subtle warm limestone seam near the civic court,
        // not saturated yellow slats. Reduce color contrast softly while
        // retaining its original relative light/dark pigments.
        for c in &mut colors {
            let l = c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
            for v in &mut c[..3] {
                *v = *v * 0.48 + l * 0.52;
            }
        }
    }
    if boundary {
        // The native bronze trail paint has weathered into muted cedar-sand.
        // Keep the ivory over/under weave readable without a neon bitmap.
        colors = [
            [0.52, 0.41, 0.26, 1.],
            [0.66, 0.57, 0.40, 1.],
            [0.39, 0.30, 0.19, 1.],
            [0.24, 0.19, 0.14, 1.],
        ];
    }
    let mut scale = scale;
    // The authentic frost print remains visible as low dormant foliage.
    // No blooming wide summer leaves or square blue bitmap in winter.
    if route19.is_some() && snow {
        colors = minnesota_places::seasonal_ground_inks(&print, true, false, false)
            .expect("original native frost herb pigments")
            .map(|[r, g, b]| Color::srgb_u8(r, g, b).to_linear().to_f32_array());
        scale[1] *= 0.52;
    }
    let mut art = TileArt {
        mesh: out,
        west,
        north,
        scale,
        base: base + scale[1] * INK_LIFT,
        colors,
        snow: snow && !winona,
        seasoned: route19.is_some() && snow,
    };
    match kind {
        Some(MankatoPrint::Cup) => art.cup(),
        Some(MankatoPrint::Millwheel) => art.millwheel(),
        Some(MankatoPrint::Braid) => art.braid(print.x),
        Some(MankatoPrint::Care) => art.service_seal(false),
        Some(MankatoPrint::Shop) => art.service_seal(true),
        Some(MankatoPrint::Arch) => art.bridge(),
        Some(MankatoPrint::Aster) => art.aster(),
        Some(MankatoPrint::Fern) => art.fern(),
        Some(MankatoPrint::Clover) if route19.is_some() => art.route19_clover(),
        Some(MankatoPrint::Clover) => art.clover(),
        None if slabs => art.slabs(),
        None if rochester => art.rochester_seams(),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};
    #[test]
    fn real_mankato_prints_have_smooth_geometry_on_exact_floor_and_veto_changes() {
        let mut prints = Vec::new();
        minnesota_places::draw("MnMankato", &mut |p| {
            if minnesota_places::mankato_print(&p).is_some() {
                prints.push(p);
            }
        });
        assert_eq!(prints.len(), 14);
        for print in prints {
            let kind = minnesota_places::mankato_print(&print).unwrap();
            let width = (print.art[0].len() / 8) as u32;
            let height = (print.art.len() / 8) as u32;
            let (b, glyph) = if matches!(
                kind,
                MankatoPrint::Cup
                    | MankatoPrint::Arch
                    | MankatoPrint::Braid
                    | MankatoPrint::Care
                    | MankatoPrint::Shop
            ) {
                (1, 6)
            } else {
                (2, 5)
            };
            let mut f = frame(
                width,
                height,
                (0..width * height)
                    .map(|i| {
                        let x = i % width + print.x as u32 * 2;
                        let y = i / width + print.y as u32 * 2;
                        let (b, glyph) = if kind == MankatoPrint::Millwheel {
                            (4, if x == 61 && y == 45 { 3 } else { 5 })
                        } else {
                            (b, glyph)
                        };
                        source_with_tile(b, (x % 4) as u8, (y % 4) as u8, glyph)
                    })
                    .collect(),
            );
            f.map_id = "MnMankato".into();
            f.grid_origin = IVec2::new(print.x * 2, print.y * 2);
            let grid = GridGeometry {
                width: width as usize,
                height: height as usize,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let render = |f: &VisualWorldFrame, print: Print| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let heights = vec![0.; cells.len()];
                let shapes = vec![CellShape::Flat; cells.len()];
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &shapes,
                    heights: &heights,
                };
                let mut out = SurfaceMeshData::default();
                let handled = append(&view, &mut out, &cells, None, print);
                (handled, out)
            };
            let (handled, out) = render(&f, print);
            assert!(handled);
            assert!(out.indices.len() > 12, "{kind:?}");
            for [x, y, z] in out.positions {
                assert!(
                    x >= 0.
                        && x <= width as f32 * 8.
                        && z >= 0.
                        && z <= height as f32 * 8.
                        && y >= 0.
                        && y < 8.,
                    "{kind:?}: {x},{y},{z}"
                );
                if matches!(
                    kind,
                    MankatoPrint::Cup
                        | MankatoPrint::Arch
                        | MankatoPrint::Millwheel
                        | MankatoPrint::Braid
                        | MankatoPrint::Care
                        | MankatoPrint::Shop
                ) {
                    assert!(y < 0.1);
                }
            }
            f.tiles[0].priority = true;
            assert!(render(&f, print).1.indices.is_empty());
            f.tiles[0].priority = false;
            f.tiles[0].source.tile_index ^= 1;
            assert!(render(&f, print).1.indices.is_empty());
            f.tiles[0].source.tile_index ^= 1;
            let mut altered = print;
            altered.inks[0][0] ^= 1;
            assert!(!render(&f, altered).0, "not the authentic pigment identity");
        }
    }
    #[test]
    fn exact_rochester_three_worn_path_seams_remain_flush_and_source_bound() {
        let mut prints = Vec::new();
        minnesota_places::draw("MnRochester", &mut |p| {
            if minnesota_places::rochester_stone_seams(&p) {
                prints.push(p);
            }
        });
        assert_eq!(prints.len(), 3);
        for print in prints {
            let w = 2usize;
            let h = 4usize;
            let mut f = frame(
                w as u32,
                h as u32,
                (0..w * h)
                    .map(|i| {
                        let x = print.x * 2 + (i % w) as i32;
                        let y = print.y * 2 + (i / w) as i32;
                        let mut s = source_with_tile(1, (x % 4) as u8, (y % 4) as u8, 6);
                        s.tileset_id = "johto_modern".into();
                        s
                    })
                    .collect(),
            );
            f.map_id = "MnRochester".into();
            f.grid_origin = IVec2::new(print.x * 2, print.y * 2);
            let grid = GridGeometry {
                width: w,
                height: h,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let run = |f: &VisualWorldFrame| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let heights = vec![0.; cells.len()];
                let shapes = vec![CellShape::Flat; cells.len()];
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &shapes,
                    heights: &heights,
                };
                let mut out = SurfaceMeshData::default();
                assert!(append(&view, &mut out, &cells, None, print));
                out
            };
            f.snow_ground = Some(false);
            let clear = run(&f);
            f.snow_ground = Some(true);
            let snow = run(&f);
            assert_eq!(clear.positions, snow.positions);
            assert_ne!(clear.colors, snow.colors);
            assert_eq!(clear.positions.len(), 432);
            assert!(clear.positions.iter().all(|p| p[0] > 0.
                && p[0] < 16.
                && p[2] > 0.
                && p[2] < 32.
                && p[1] < 0.1));
            f.tiles[0].source.tile_index = 5;
            assert!(run(&f).positions.is_empty());
        }
    }
    #[test]
    fn route19_exact_six_native_herbs_replace_pixel_stamps_in_both_seasons() {
        let mut plots = Vec::new();
        minnesota_places::draw("MnR19C00R00", &mut |p| {
            if let Some(k) = minnesota_places::route19_native_herb("MnR19C00R00", &p) {
                plots.push((p, k));
            }
        });
        assert_eq!(plots.len(), 6);
        for (p, k) in plots {
            let x = p.x * 2;
            let y = p.y * 2;
            let mut f = frame(
                2,
                2,
                (0..4)
                    .map(|i| {
                        let mut s = source_with_tile(
                            2,
                            ((x + i % 2) % 4) as u8,
                            ((y + i / 2) % 4) as u8,
                            5,
                        );
                        s.tileset_id = "mn_outdoor_johto_stairs".into();
                        s
                    })
                    .collect(),
            );
            f.map_id = "MnR19C00R00".into();
            f.grid_origin = IVec2::new(x, y);
            let grid = GridGeometry {
                width: 2,
                height: 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let run = |f: &VisualWorldFrame| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &[CellShape::Flat; 4],
                    heights: &[0.; 4],
                };
                let mut out = SurfaceMeshData::default();
                assert!(append(&view, &mut out, &cells, None, p));
                out
            };
            f.snow_ground = Some(false);
            let warm = run(&f);
            f.snow_ground = Some(true);
            let cold = run(&f);
            assert!(!warm.indices.is_empty() && !cold.indices.is_empty());
            assert_ne!(warm.colors, cold.colors);
            assert!(cold.positions.iter().all(|v| v[1] >= 0. && v[1] < 1.2));
            if k == MankatoPrint::Clover {
                assert!(
                    warm.positions
                        .iter()
                        .all(|v| v[0] > 0. && v[0] < 16. && v[2] > 0. && v[2] < 16.)
                );
                assert!(warm.positions.iter().any(|v| v[1] > 0.5));
                assert_eq!(warm.indices, cold.indices);
                assert!(
                    cold.positions
                        .iter()
                        .zip(&warm.positions)
                        .all(|(c, w)| c[0] == w[0] && c[2] == w[2] && c[1] <= w[1])
                );
            }
            for t in &mut f.tiles {
                t.source.tileset_id = "johto".into();
            }
            assert_eq!(cold.positions, run(&f).positions);
            f.tiles[0].source.tile_index = 6;
            assert!(run(&f).positions.is_empty());
            assert!(minnesota_places::route19_native_herb("MnR19C00R01", &p).is_none());
        }
    }
    #[test]
    fn boundary_three_native_braids_preserve_source_alias_and_flush_season_geometry() {
        let mut plots = Vec::new();
        minnesota_places::draw("MnBoundaryWaters", &mut |p| {
            if minnesota_places::boundary_braid("MnBoundaryWaters", &p) {
                plots.push(p);
            }
        });
        assert_eq!(plots.len(), 3);
        for p in plots {
            let x = p.x * 2;
            let y = p.y * 2;
            let (raw, johto, modern, recipe) = match (p.x, p.y) {
                (24, 17) => (0xe5, Some(0xfd), 0xa3, [6, 6, 6, 6]),
                (26, 17) => (0xe3, None, 0xad, [5, 6, 6, 5]),
                (32, 10) => (0xe6, Some(0xff), 0xac, [6, 6, 5, 5]),
                _ => unreachable!(),
            };
            let mut f = frame(
                4,
                1,
                (0..4)
                    .map(|i| {
                        let mut s = source_with_tile(raw, i as u8, (y % 4) as u8, recipe[i]);
                        s.tileset_id = "mn_boundary_safari".into();
                        s
                    })
                    .collect(),
            );
            f.map_id = "MnBoundaryWaters".into();
            f.grid_origin = IVec2::new(x, y);
            let grid = GridGeometry {
                width: 4,
                height: 1,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let run = |f: &VisualWorldFrame| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &[CellShape::Flat; 4],
                    heights: &[0.; 4],
                };
                let mut out = SurfaceMeshData::default();
                assert!(append(&view, &mut out, &cells, None, p));
                out
            };
            f.snow_ground = Some(false);
            let clear = run(&f);
            assert!(!clear.indices.is_empty());
            f.snow_ground = Some(true);
            let snow = run(&f);
            assert_eq!(clear.positions, snow.positions);
            assert_eq!(clear.indices, snow.indices);
            assert_ne!(clear.colors, snow.colors);
            assert!(
                clear
                    .positions
                    .iter()
                    .all(|q| (0.0..=32.).contains(&q[0]) && q[2] > 0. && q[2] < 8. && q[1] < 0.1)
            );
            for t in &mut f.tiles {
                t.source.tileset_id = "johto_modern".into();
                t.source.metatile_id = modern;
            }
            assert_eq!(snow.positions, run(&f).positions);
            if let Some(b) = johto {
                for t in &mut f.tiles {
                    t.source.tileset_id = "johto".into();
                    t.source.metatile_id = b;
                }
                assert_eq!(snow.positions, run(&f).positions);
            }
            f.tiles[0].source.tile_index = 7;
            assert!(run(&f).positions.is_empty());
        }
    }

    #[test]
    fn moorhead_original_round_mill_and_service_seals_use_exact_floor_recipe() {
        let mut prints = Vec::new();
        minnesota_places::draw("MnMoorhead", &mut |p| {
            if let Some(k) = minnesota_places::moorhead_paving_seal(&p) {
                prints.push((p, k));
            }
        });
        assert_eq!(prints.len(), 3);
        for (p, k) in prints {
            let x = p.x * 2;
            let y = p.y * 2;
            let mut f = frame(
                2,
                2,
                (0..4)
                    .map(|i| {
                        let mut s = source_with_tile(
                            6,
                            ((x + i % 2) % 4) as u8,
                            ((y + i / 2) % 4) as u8,
                            47,
                        );
                        s.tileset_id = "johto_modern".into();
                        s
                    })
                    .collect(),
            );
            f.map_id = "MnMoorhead".into();
            f.grid_origin = IVec2::new(x, y);
            let grid = GridGeometry {
                width: 2,
                height: 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let run = |f: &VisualWorldFrame| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &[CellShape::Flat; 4],
                    heights: &[0.; 4],
                };
                let mut out = SurfaceMeshData::default();
                assert!(append(&view, &mut out, &cells, None, p));
                out
            };
            f.snow_ground = Some(false);
            let clear = run(&f);
            f.snow_ground = Some(true);
            let winter = run(&f);
            let tris = match k {
                MankatoPrint::Millwheel => 172,
                MankatoPrint::Care => 136,
                MankatoPrint::Shop => 162,
                _ => unreachable!(),
            };
            assert_eq!(clear.indices.len(), tris * 3);
            assert_eq!(clear.positions, winter.positions);
            assert_ne!(clear.colors, winter.colors);
            assert!(clear.positions.iter().all(|p| p[0] > 0.
                && p[0] < 16.
                && p[2] > 0.
                && p[2] < 16.
                && p[1] >= 0.
                && p[1] < 0.1));
            f.tiles[0].source.tile_index = 6;
            assert!(run(&f).positions.is_empty());
        }
    }
    #[test]
    fn winona_exact_clinic_and_market_seals_are_flush_and_preserve_snow_pigment() {
        let mut prints = Vec::new();
        minnesota_places::draw("MnWinona", &mut |p| {
            if minnesota_places::winona_service_seal(&p).is_some() {
                prints.push(p);
            }
        });
        assert_eq!(prints.len(), 2);
        for p in prints {
            let x = p.x * 2;
            let y = p.y * 2;
            let mut f = frame(
                2,
                2,
                (0..4)
                    .map(|i| {
                        let mut s = source_with_tile(
                            1,
                            ((x + i % 2) % 4) as u8,
                            ((y + i / 2) % 4) as u8,
                            6,
                        );
                        s.tileset_id = "johto_glacier_rail".into();
                        s
                    })
                    .collect(),
            );
            f.map_id = "MnWinona".into();
            f.grid_origin = IVec2::new(x, y);
            let grid = GridGeometry {
                width: 2,
                height: 2,
                tile_width: 8.,
                tile_height: 8.,
                origin_x: 0.,
                origin_z: 0.,
            };
            let render = |f: &VisualWorldFrame| {
                let cells = f.tiles.iter().collect::<Vec<_>>();
                let view = Surface {
                    frame: f,
                    grid: &grid,
                    field: None,
                    shapes: &[CellShape::Flat; 4],
                    heights: &[0.; 4],
                };
                let mut out = SurfaceMeshData::default();
                assert!(append(&view, &mut out, &cells, None, p));
                out
            };
            f.snow_ground = Some(false);
            let clear = render(&f);
            f.snow_ground = Some(true);
            let snow = render(&f);
            assert!(clear.indices.len() > 200);
            assert_eq!(clear.positions, snow.positions);
            assert_ne!(clear.colors, snow.colors);
            assert!(clear.positions.iter().all(|p| p[0] > 0.
                && p[0] < 16.
                && p[2] > 0.
                && p[2] < 16.
                && p[1] >= 0.
                && p[1] < 0.1));
            for t in &mut f.tiles {
                t.source.tileset_id = "johto".into();
            }
            assert_eq!(snow.positions, render(&f).positions);
            f.tiles[0].source.tile_index = 5;
            assert!(render(&f).positions.is_empty());
            let mut moved = p;
            moved.x += 1;
            assert!(minnesota_places::winona_service_seal(&moved).is_none());
        }
    }

    #[test]
    fn actual_winona_clinic_slabs_preserve_seven_low_stones_and_dont_replace_wharf_print() {
        let mut prints = Vec::new();
        minnesota_places::draw("MnWinona", &mut |p| {
            if minnesota_places::winona_forecourt_slabs(&p) {
                prints.push(p);
            }
        });
        assert_eq!(prints.len(), 1);
        let print = prints[0];
        assert_eq!((print.x, print.y), (15, 12));
        let sources = (0..8)
            .map(|i| {
                let x = 30 + i % 4;
                let y = 24 + i / 4;
                let (b, g) = match x {
                    30 => (0xb1, 124),
                    31 => (0xb1, 89),
                    _ => (2, 5),
                };
                let mut s = source_with_tile(b, (x % 4) as u8, (y % 4) as u8, g);
                if x < 32 {
                    s.tileset_id = "johto_glacier_rail".into();
                }
                assert!(winona_slab_cell(&s, x, y));
                s
            })
            .collect();
        let mut f = frame(4, 2, sources);
        f.map_id = "MnWinona".into();
        f.grid_origin = IVec2::new(30, 24);
        let g = GridGeometry {
            width: 4,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let render = |f: &VisualWorldFrame, print: Print| {
            let cells = f.tiles.iter().collect::<Vec<_>>();
            let view = Surface {
                frame: f,
                grid: &g,
                field: None,
                shapes: &[CellShape::Flat; 8],
                heights: &[0.; 8],
            };
            let mut m = SurfaceMeshData::default();
            let handled = append(&view, &mut m, &cells, None, print);
            (handled, m)
        };
        f.snow_ground = Some(false);
        let (handled, a) = render(&f, print);
        assert!(handled);
        assert_eq!(a.indices.len(), 7 * 9 * 3 * 3);
        assert!(a.positions.iter().all(|p| p[0] >= 0.
            && p[0] < 32.
            && p[2] >= 0.
            && p[2] < 16.
            && p[1] >= 0.
            && p[1] < 0.3));
        f.snow_ground = Some(true);
        let (_, b) = render(&f, print);
        assert_eq!(a.positions, b.positions);
        assert_ne!(a.colors, b.colors);
        f.tiles[0].source.tile_index ^= 1;
        assert!(render(&f, print).1.positions.is_empty());
        let mut unrelated = print;
        unrelated.x = 20;
        unrelated.y = 20;
        assert!(!render(&f, unrelated).0);
    }
}
