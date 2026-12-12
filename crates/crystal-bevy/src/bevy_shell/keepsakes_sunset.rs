//! Winona at the last light. Eight-pixel terrain profiles and indivisible
//! horizontal steps give each bank its own speed at the native LCD resolution.

use image::{Rgba, RgbaImage};

type Ink = Rgba<u8>;

// Warm bands over the bluffs, cool shadows and the yellow of the river path.
// The inks use the expanded channels of a five-bit LCD palette.
const VIOLET: Ink = Rgba([140, 74, 123, 255]);
const ROSE: Ink = Rgba([222, 99, 107, 255]);
const CORAL: Ink = Rgba([255, 148, 90, 255]);
const APRICOT: Ink = Rgba([255, 206, 99, 255]);
const SUN: Ink = Rgba([255, 247, 181, 255]);
const MESA: Ink = Rgba([173, 74, 99, 255]);
const PLUM: Ink = Rgba([99, 57, 99, 255]);
const INDIGO: Ink = Rgba([57, 49, 90, 255]);
const INLET: Ink = Rgba([66, 90, 123, 255]);
const LILAC: Ink = Rgba([148, 123, 148, 255]);
const GLINT: Ink = Rgba([231, 132, 115, 255]);
const SHADOW: Ink = Rgba([24, 41, 66, 255]);
const PINE: Ink = Rgba([41, 99, 82, 255]);
const FERN: Ink = Rgba([107, 148, 66, 255]);
const GRASS: Ink = Rgba([214, 198, 82, 255]);
const CLAY: Ink = Rgba([156, 74, 66, 255]);
const SAND: Ink = Rgba([222, 132, 74, 255]);

/// Paints the full 160 by 144 riverbank before actors and palette fades.
/// The path travels one pixel left per 60 Hz tick. Feet land on scanline 120.
pub(super) fn draw(out: &mut RgbaImage, tick: u32) {
    let t = tick.min(600) as i32;
    let mut scene = Riverbank(out);
    scene.sky(t);
    scene.bluffs(0);
    scene.forest(0);
    scene.channel(t);
    scene.trail(t);
    scene.grasses(t * 2);
}

struct Riverbank<'a>(&'a mut RgbaImage);

// Rock strata, needles and pebbles stay fixed in world space as the camera pans.
fn fleck(x: i32, y: i32, n: i32) -> i32 {
    let bits = (x as u32).wrapping_mul(0x785fa093) ^ (y as u32).wrapping_mul(0x4ae6e123);
    ((bits ^ (bits >> 15)) % (n as u32)) as i32
}

// Join authored silhouette heights, with one control point per tile.
fn profile(x: i32, heights: &[i32]) -> i32 {
    let tile = (x / 8) as usize;
    let a = heights[tile % heights.len()];
    let b = heights[(tile + 1) % heights.len()];
    a + (b - a) * (x % 8) / 8
}

impl Riverbank<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for v in y.max(0)..(y + h).min(144) {
            for u in x.max(0)..(x + w).min(160) {
                self.0.put_pixel(u as u32, v as u32, c);
            }
        }
    }

    fn sky(&mut self, t: i32) {
        for (y, h, c) in [
            (0, 8, VIOLET),
            (8, 12, ROSE),
            (20, 13, CORAL),
            (33, 24, APRICOT),
        ] {
            self.rect(0, y, 160, h, c);
        }
        // The undersides of the long clouds catch the sun.
        let drift = t / 24;
        for (x, y, w, h, c) in [
            (0, 6, 40, 2, ROSE),
            (31, 5, 14, 2, ROSE),
            (43, 7, 11, 1, ROSE),
            (73, 7, 39, 1, ROSE),
            (88, 6, 15, 1, ROSE),
            (141, 6, 45, 2, ROSE),
            (7, 12, 17, 1, CORAL),
            (18, 11, 34, 2, CORAL),
            (21, 10, 16, 1, CORAL),
            (35, 13, 28, 1, CORAL),
            (66, 14, 10, 1, CORAL),
            (135, 16, 31, 2, CORAL),
            (150, 14, 27, 2, CORAL),
            (166, 12, 14, 2, CORAL),
            (53, 18, 43, 2, CORAL),
            (70, 17, 10, 1, CORAL),
            (0, 19, 30, 1, CORAL),
            (8, 17, 10, 2, CORAL),
            (4, 27, 29, 1, APRICOT),
            (9, 25, 18, 2, APRICOT),
            (16, 24, 5, 1, APRICOT),
            (29, 28, 18, 1, APRICOT),
            (43, 29, 9, 1, APRICOT),
            (39, 32, 41, 1, APRICOT),
            (52, 31, 11, 1, APRICOT),
            (126, 30, 31, 3, APRICOT),
            (148, 28, 38, 5, APRICOT),
            (159, 26, 12, 2, APRICOT),
        ] {
            self.rect(x - drift, y, w, h, c);
        }
        // A hand-stepped disc keeps the edge equally crisp on every platform.
        let cx = 114;
        let cy = 34;
        for (y, r) in [
            20, 20, 20, 20, 20, 19, 19, 19, 18, 18, 17, 17, 16, 15, 14, 13, 12, 11, 9, 7, 4,
        ]
        .into_iter()
        .enumerate()
        {
            for offset in [-(y as i32), y as i32] {
                self.rect(cx - r, cy + offset, 2 * r + 1, 1, SUN);
            }
        }
        // Thin streaks pass in front of the disc, never flashing on and off.
        self.rect(79 - drift, 30, 24, 1, APRICOT);
        self.rect(122 - drift, 39, 43, 1, APRICOT);
        self.rect(139 - drift, 38, 16, 1, APRICOT);
        self.rect(96 - drift, 44, 17, 1, APRICOT);
    }

    fn bluffs(&mut self, t: i32) {
        let x0 = t / 24;
        for x in 0..160 {
            let u = x + x0;
            let top = profile(
                u,
                &[
                    38, 39, 39, 42, 46, 46, 43, 41, 42, 45, 47, 45, 46, 48, 48, 48, 47, 42, 39, 38,
                    40, 42, 42, 43,
                ],
            );
            self.rect(x, top, 1, 65 - top, CORAL);
            let ridge = profile(
                u,
                &[
                    43, 44, 45, 46, 49, 49, 47, 45, 48, 49, 51, 48, 50, 53, 54, 54, 50, 46, 43, 44,
                    46, 47, 48, 48,
                ],
            )
            .max(48);
            self.rect(x, ridge, 1, 65 - ridge, ROSE);
        }
        // Sugar Loaf and its broken crown above the tree line.
        let dx = t / 12;
        for x in 0..160 {
            let u = x + dx;
            let top = profile(
                u,
                &[
                    48, 47, 46, 47, 48, 46, 45, 45, 42, 44, 49, 54, 57, 57, 58, 59, 60, 59, 57, 55,
                    52, 50, 47, 46, 48, 49, 50, 50,
                ],
            )
            .min(56);
            self.rect(x, top, 1, 66 - top, MESA);
            let lip = (top + 2 + fleck(u / 5, 4, 4)).max(48);
            self.rect(x, lip, 1, 72 - lip, PLUM);
            if u % 13 < 5 {
                self.rect(x, top + 2, 1, 2, MESA);
            }
            if u % 23 < 3 {
                self.rect(x, lip, 1, 4, MESA);
            }
        }
        let rock = 61 - dx;
        for (y, left, w) in [
            (26, 3, 4),
            (27, 2, 7),
            (28, 1, 9),
            (29, 0, 10),
            (30, 0, 10),
            (31, 0, 9),
            (32, 1, 8),
            (33, 1, 8),
            (34, 1, 8),
            (35, 1, 9),
            (36, 0, 10),
            (37, 0, 10),
            (38, -1, 12),
            (39, -1, 13),
            (40, -3, 17),
            (41, -5, 22),
            (42, -6, 25),
            (43, -7, 26),
            (44, -9, 29),
            (45, -10, 32),
            (46, -11, 35),
            (47, -12, 37),
            (48, -14, 40),
        ] {
            self.rect(rock + left, y, w, 1, PLUM);
            self.rect(rock + left + w - 3, y, 3, 1, MESA);
        }
        for (x, y, w, h, c) in [
            (8, 28, 2, 3, CORAL),
            (6, 30, 2, 5, MESA),
            (7, 33, 2, 3, CORAL),
            (4, 36, 5, 1, MESA),
            (8, 38, 2, 4, CORAL),
            (7, 41, 5, 3, MESA),
            (2, 42, 3, 1, MESA),
            (-3, 44, 6, 2, MESA),
            (-6, 46, 4, 2, MESA),
            (6, 45, 2, 2, MESA),
        ] {
            self.rect(rock + x, y, w, h, c);
        }
    }

    fn tree(&mut self, x: i32, y: i32, h: i32, c: Ink) {
        let h = h.min(y - if c == SHADOW { 56 } else { 48 });
        self.rect(x, y - h, 1, h, c);
        for i in 2..h {
            let r = i / 5 + if i % 4 == 3 { 1 } else { 0 };
            self.rect(x - r, y - h + i, 2 * r + 1, 1, c);
            if i % 4 == 3 && i > 4 {
                self.rect(x - r - 1, y - h + i + 1, 2, 1, c);
                self.rect(x + r, y - h + i + 1, 2, 1, c);
            }
        }
    }

    fn forest(&mut self, t: i32) {
        let dx = t / 7;
        for x in -8..168 {
            let u = x + dx + 32;
            let top = profile(
                u,
                &[
                    61, 60, 58, 59, 60, 58, 56, 56, 57, 59, 62, 65, 66, 67, 68, 67, 68, 66, 64, 65,
                    63, 64, 62, 61, 62, 59, 57, 56, 55, 57, 58, 58,
                ],
            );
            self.rect(x, top, 1, 72 - top, INDIGO);
            if u % 3 == 0 {
                self.tree(x, top + 2, 4 + fleck(u, 9, 6), INDIGO);
            }
            if u % 17 == 0 {
                self.tree(x, top + 2, 10 + fleck(u, 4, 6), INDIGO);
            }
        }
        // Nearer pine stands slide past the bases of the bluffs.
        for x in -8..168 {
            let u = x + t / 5 + 32;
            let stand = profile(
                u,
                &[
                    3, 6, 12, 15, 16, 10, 7, 4, 3, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 7, 8, 6, 3,
                    3, 2, 6, 10, 13, 10, 5, 3, 1, 0, 0, 2, 6, 10, 5,
                ],
            );
            self.rect(x, 72 - stand / 2, 1, stand / 2, SHADOW);
            if stand > 2 && u % 5 == 0 {
                self.tree(x, 72, stand + fleck(u, 7, 9), SHADOW);
            }
        }
    }

    fn channel(&mut self, t: i32) {
        self.rect(0, 72, 160, 24, INLET);
        self.rect(0, 75, 160, 5, LILAC);
        self.rect(0, 72, 160, 2, INDIGO);
        // A gap in the deep blue reflections leaves room for the warmer
        // palette. The highlights advance in four-frame cels.
        let cx = 114;
        for y in 72..96 {
            let u = t / 4;
            let d = y - 72;
            for i in -1..9 {
                let world = i * 24 + fleck(y, i, 14);
                let x = (world - u + 24).rem_euclid(240) - 24;
                let w = 3 + fleck(i, y, 14);
                let c = if y < 80 {
                    INLET
                } else if (i + d) % 3 == 0 {
                    LILAC
                } else {
                    INDIGO
                };
                self.rect(x, y, w, 1, c);
            }
            let left = 80 + fleck(y, 9, 7);
            let right = 143 - fleck(y, 5, 9);
            self.rect(left, y, right - left, 1, INLET);
            for x in [left - 6, right - 1] {
                self.rect(x, y, 7, 1, if d % 2 == 0 { GLINT } else { INLET });
            }
            let phase =
                [0, 1, 3, 4, 5, 5, 4, 3, 1, 0, -2, -4, -4, -2][((y * 5 + t / 6) % 14) as usize];
            let width = 24 - d / 2 + fleck(y, 2, 7);
            let a = (cx - width + phase).max(80);
            let b = (cx + width + phase).min(143);
            if d % 4 != 3 {
                self.rect(a, y, b - a, 1, GLINT);
            }
            let core = width / 2 + phase / 2;
            if d % 3 != 1 {
                self.rect(cx - core + phase, y, core * 2, 1, APRICOT);
            }
            if d % 3 == 0 {
                self.rect(cx + phase - 7, y, 11, 1, SUN);
            }
            if d % 3 == 1 {
                self.rect(cx + phase - 13, y, 8, 1, APRICOT);
                self.rect(cx - phase + 7, y, 5, 1, APRICOT);
            }
        }
        for (x, y, offset) in [(88, 77, 0), (122, 88, 20), (100, 92, 38), (135, 81, 51)] {
            let age = (t + offset) % 80;
            if age < 20 {
                let r = if (5..15).contains(&age) { 2 } else { 1 };
                self.rect(x - r, y, r * 2 + 1, 1, SUN);
                self.rect(x, y - r, 1, r * 2 + 1, SUN);
            }
        }
    }

    fn trail(&mut self, t: i32) {
        self.rect(0, 96, 160, 16, PINE);
        self.rect(0, 102, 160, 10, FERN);
        self.rect(0, 109, 160, 3, GRASS);
        self.rect(0, 112, 160, 32, SAND);
        self.rect(0, 112, 160, 2, CLAY);
        self.rect(0, 126, 160, 10, CLAY);
        // The far edge of the bank slides more slowly than the path.
        for x in -20..161 {
            let u = x + t * 2 / 3;
            if u % 11 == 0 {
                let y = 97 + fleck(u, 2, 4);
                self.rect(x, y + 3, 10, 3, FERN);
                self.rect(x + 3, y + 1, 5, 3, FERN);
                self.rect(x + 4, y, 3, 1, FERN);
                self.rect(x + 1, y + 2, 2, 1, FERN);
                self.rect(x + 2, y + 3, 5, 1, GRASS);
                self.rect(x + 6, y + 2, 2, 1, GRASS);
                self.rect(x + 4, y + 5, 7, 1, PINE);
                self.rect(x + 6, y + 6, 2, 1, PINE);
            }
        }
        for x in -24..161 {
            let u = x + t;
            if u % 19 == 0 {
                let y = 106 + fleck(u, 4, 3);
                self.rect(x, y, 4, 2, GRASS);
                self.rect(x + 4, y - 1, 2, 2, GRASS);
                self.rect(x + 7, 109, 7, 1, FERN);
                self.rect(x + 9, 110, 3, 1, FERN);
                self.rect(x + 13, 108, 3, 1, PINE);
                self.rect(x + 15, 107, 1, 1, PINE);
                self.rect(x + 10, 112, 7, 1, SAND);
            }
            if u % 53 == 0 {
                let y = 103 + fleck(4, u, 4);
                for i in 0..4 {
                    self.rect(x + i * 3, y + 1 - (i % 2), 2, 1, APRICOT);
                    self.rect(x + i * 3, y + 2 - (i % 2), 1, 1, PINE);
                }
            }
            if u % 29 == 0 {
                let y = 115 + fleck(u, 1, 9);
                self.rect(x, y, 3 + fleck(u, 9, 6), 1, APRICOT);
                self.rect(x + 2, y + 1, 3, 1, CLAY);
                self.rect(x + 8, y + 1, 1, 1, CLAY);
                self.rect(x + 11, 125, 9, 2, SAND);
                self.rect(x + 4, 126, 5, 1, CLAY);
                self.rect(x + 6, 127, 6, 1, APRICOT);
                self.rect(x + 12, 114, 8, 1, APRICOT);
                self.rect(x + 17, 115, 5, 1, CLAY);
            }
        }
    }

    fn grasses(&mut self, dx: i32) {
        self.rect(0, 135, 160, 9, SHADOW);
        for x in -18..161 {
            let u = x + dx;
            if u % 7 != 0 {
                continue;
            }
            let y = 132 + fleck(u / 7, 8, 4);
            self.rect(x, y + 3, 9, 3, PINE);
            self.rect(x + 2, y + 1, 4, 4, PINE);
            self.rect(x + 1, y, 2, 2, PINE);
            self.rect(x + 5, y, 2, 3, PINE);
            self.rect(x + 6, y - 1, 2, 2, PINE);
            self.rect(x + 1, y - 1, 1, 1, FERN);
            self.rect(x + 6, y - 2, 2, 2, FERN);
            self.rect(x + 5, y, 1, 1, FERN);
            self.rect(x + 2, y + 1, 2, 1, FERN);
            self.rect(x + 7, y + 1, 2, 1, FERN);
            self.rect(x + 4, y + 4, 3, 2, SHADOW);
            self.rect(x + 2, y + 3, 2, 1, SHADOW);
            self.rect(x + 1, y + 8, 5, 1, PINE);
            if u % 35 == 0 {
                self.rect(x + 3, y + 6, 3, 3, FERN);
                self.rect(x + 2, y + 5, 2, 2, FERN);
                self.rect(x + 6, y + 5, 2, 2, FERN);
            }
        }
    }
}
