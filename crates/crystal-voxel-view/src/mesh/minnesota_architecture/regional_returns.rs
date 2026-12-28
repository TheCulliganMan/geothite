//! Regional side elevations replace the generic rectangular side-window
//! loop only after a complete native Civic / Mill / Harbor lot matched.
//! All relief lies inside the original blocked rectangle. The live street
//! painting and door, roof, rear decoration and cutaway ownership stay put.
use super::{
    CREAM, Civic, Facade, Harbor, IRON, Mill, Paint, SLATE, STONE, Structure, city_lights,
};

#[derive(Clone, Copy)]
struct Return {
    x: f32,
    sign: f32,
}
impl Return {
    fn p(self, d: f32, y: f32, offset: f32) -> [f32; 3] {
        [self.x + self.sign * offset, y, d]
    }
    fn patch(self, h: &mut Structure<'_>, d: [f32; 2], y: [f32; 2], offset: f32, paint: Paint) {
        let mut q = [
            self.p(d[0], y[0], offset),
            self.p(d[1], y[0], offset),
            self.p(d[1], y[1], offset),
            self.p(d[0], y[1], offset),
        ];
        if self.sign < 0. {
            q.reverse();
        }
        h.panel(q, paint);
    }
    fn block(self, h: &mut Structure<'_>, d: [f32; 2], y: [f32; 2], a: f32, b: f32, paint: Paint) {
        let mut span = [self.x + self.sign * a, self.x + self.sign * b];
        if span[0] > span[1] {
            span.swap(0, 1);
        }
        h.block(span, y, d, paint);
    }
    fn glass(self, h: &mut Structure<'_>, d: [f32; 2], y: [f32; 2], first: usize) {
        let start = h.surface.positions.len();
        self.patch(h, d, y, 0.074, [0.075, 0.27, 0.36]);
        h.surface.uvs[start..start + 4].fill([first as f32 / 16_777_216., city_lights::UV_BASE]);
    }
    fn arch(
        self,
        h: &mut Structure<'_>,
        center: f32,
        r: f32,
        lo: f32,
        spring: f32,
        rise: f32,
        masonry: Paint,
        first: usize,
    ) {
        // Recessed dark backing, one illuminated upper light behind a
        // segmented stone/brick arch. The voussoirs have a real reveal and
        // alternating slight pigment distinction, not an outline decal.
        self.block(
            h,
            [center - r - 0.055, center + r + 0.055],
            [lo, spring],
            0.012,
            0.055,
            IRON,
        );
        self.glass(
            h,
            [center - r + 0.06, center + r - 0.06],
            [lo + 0.06, spring - 0.015],
            first,
        );
        for i in 0..8 {
            let angle = |j: usize| j as f32 * std::f32::consts::PI / 8.;
            let point = |a: f32, extra: f32, depth: f32| {
                self.p(
                    center + (r + extra) * a.cos(),
                    spring + (rise + extra) * a.sin(),
                    depth,
                )
            };
            let [a, b] = [angle(i), angle(i + 1)];
            let mut dark = [
                self.p(center + r * a.cos(), spring - 0.02, 0.08),
                point(a, 0., 0.08),
                point(b, 0., 0.08),
                self.p(center + r * b.cos(), spring - 0.02, 0.08),
            ];
            // Quad is non-degenerate and lies within the arched upper light.
            if self.sign < 0. {
                dark.reverse();
            }
            h.panel(dark, [0.065, 0.22, 0.29]);
            let gap = 0.015;
            let [a, b] = [a + gap, b - gap];
            let mut outer = [
                point(a, 0., 0.165),
                point(a, 0.13, 0.165),
                point(b, 0.13, 0.165),
                point(b, 0., 0.165),
            ];
            let mut inside = [
                point(a, 0., 0.08),
                point(a, 0., 0.165),
                point(b, 0., 0.165),
                point(b, 0., 0.08),
            ];
            if self.sign < 0. {
                outer.reverse();
                inside.reverse();
            }
            let shade = if i == 3 || i == 4 {
                1.
            } else if i % 2 == 0 {
                0.88
            } else {
                0.95
            };
            h.panel(outer, masonry.map(|v| v * shade));
            h.panel(inside, masonry.map(|v| v * 0.64));
        }
        for u in [center - r, center + r] {
            self.block(
                h,
                [u - 0.063, u + 0.063],
                [lo, spring + 0.015],
                0.04,
                0.162,
                masonry,
            );
        }
        self.block(
            h,
            [center - r - 0.14, center + r + 0.14],
            [lo - 0.12, lo + 0.015],
            0.045,
            0.17,
            masonry,
        );
        self.block(
            h,
            [center - 0.025, center + 0.025],
            [lo + 0.04, spring + rise * 0.84],
            0.083,
            0.11,
            IRON,
        );
        self.block(
            h,
            [center - r + 0.04, center + r - 0.04],
            [spring - 0.055, spring + 0.012],
            0.081,
            0.12,
            IRON,
        );
    }
}

pub(super) fn append(
    h: &mut Structure<'_>,
    site: Facade,
    wall: f32,
    back: f32,
    x: f32,
    sign: f32,
    first: usize,
) -> bool {
    if !matches!(site.style, Civic | Mill | Harbor) || !(12..=16).contains(&site.height) {
        return false;
    }
    let s = Return { x, sign };
    let start = back + 0.30;
    let end = site.height as f32 - 0.57;
    let span = end - start;
    if span < 3.0 {
        return false;
    }
    let floors = ((site.height - site.roof_rows) / 4).max(1);
    let pitch = wall / floors as f32;
    let target = if site.style == Harbor {
        3.1
    } else if site.style == Civic {
        3.55
    } else {
        2.95
    };
    let n = ((span / target).round() as usize).max(1);
    let step = span / n as f32;
    let (siding, trim, original_accent) = site.style.finishes();
    let accent = if site.style == Harbor {
        [0.22, 0.34, 0.37]
    } else {
        original_accent
    };
    let masonry = if site.style == Civic {
        CREAM
    } else if site.style == Mill {
        [0.43, 0.195, 0.115]
    } else {
        SLATE
    };
    s.block(
        h,
        [start, end],
        [0., 0.38],
        0.025,
        0.136,
        if site.style == Mill { IRON } else { masonry },
    );
    s.block(h, [start, end], [0.38, 0.51], 0.025, 0.172, accent);
    // Believable irregular shallow masonry courses on wall between the
    // window bays; narrow panel relief, not a giant grid of raised bricks.
    for story in 0..floors {
        let y = story as f32 * pitch;
        let lo = y + pitch * 0.25;
        let head = y + pitch * 0.79;
        let spring = head - (pitch * 0.14).min(0.48);
        let radius = step * if site.style == Harbor { 0.33 } else { 0.27 };
        let (panel, course) = if site.style == Mill {
            (0.86, 0.285)
        } else if site.style == Civic {
            (1.12, 0.46)
        } else {
            (0.74, 0.42)
        };
        let low = (y + 0.10).max(0.51);
        let high = y + pitch - 0.10;
        if story > 0 {
            s.block(
                h,
                [start, end],
                [y - 0.05, y + 0.09],
                0.035,
                0.152,
                if site.style == Civic { STONE } else { trim },
            );
        }
        // Broad ashlar blocks / running brickwork / ribbed harbor cladding.
        // Only expose these near actual facade surface; no new ownership.
        let mut row = 0;
        let mut bottom = low;
        while bottom < high - 0.08 {
            let top = (bottom + course).min(high);
            let mut left = start - if row % 2 == 0 { 0. } else { panel * 0.5 };
            let mut idx = 0;
            while left < end - 0.05 {
                let a = (left + 0.025).max(start);
                let b = (left + panel - 0.025).min(end);
                let window = (0..n).any(|i| {
                    let c = start + (i as f32 + 0.5) * step;
                    b > c - radius - 0.16
                        && a < c + radius + 0.16
                        && top > lo - 0.13
                        && bottom < head + 0.15
                });
                if !window && b - a > 0.06 {
                    let tone = 0.86 + ((idx * 7 + row * 3 + story * 11) % 9) as f32 * 0.016;
                    s.patch(
                        h,
                        [a, b],
                        [bottom + 0.018, top - 0.018],
                        0.035,
                        siding.map(|v| v * tone),
                    );
                }
                left += panel;
                idx += 1;
            }
            bottom = top;
            row += 1;
        }
        for i in 0..n {
            let c = start + (i as f32 + 0.5) * step;
            if site.style == Harbor {
                // Wide marine workshop glazing and steel head/lintel.
                s.block(
                    h,
                    [c - radius - 0.07, c + radius + 0.07],
                    [lo - 0.03, head + 0.04],
                    0.016,
                    0.055,
                    IRON,
                );
                s.glass(h, [c - radius, c + radius], [lo, head], first);
                for d in [c - radius, c, c + radius] {
                    s.block(h, [d - 0.04, d + 0.04], [lo, head], 0.084, 0.139, trim);
                }
                for yy in [lo + (head - lo) * 0.40, head] {
                    s.block(
                        h,
                        [c - radius, c + radius],
                        [yy - 0.034, yy + 0.045],
                        0.084,
                        0.137,
                        trim,
                    );
                }
                s.block(
                    h,
                    [c - radius - 0.12, c + radius + 0.12],
                    [lo - 0.12, lo],
                    0.035,
                    0.167,
                    accent,
                );
            } else {
                s.arch(h, c, radius, lo, spring, head - spring, masonry, first);
            }
            // Stone pilaster / brick pier / steel rib, rooted at the
            // sill course rather than floating behind the window.
            if i > 0 {
                let d = start + i as f32 * step;
                let half = if site.style == Civic { 0.18 } else { 0.12 };
                s.block(h, [d - half, d + half], [low, high], 0.032, 0.12, masonry);
                if site.style == Civic {
                    for yy in [low, high - 0.12] {
                        s.block(
                            h,
                            [d - half - 0.05, d + half + 0.05],
                            [yy, yy + 0.12],
                            0.032,
                            0.168,
                            STONE,
                        );
                    }
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{GridGeometry, SurfaceMeshData};

    #[test]
    fn native_public_return_profiles_are_bounded_and_window_light_faces_outward() {
        let grid = GridGeometry {
            width: 16,
            height: 16,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut counts = Vec::new();
        for style in [Civic, Mill, Harbor] {
            for sign in [-1., 1.] {
                let mut surface = SurfaceMeshData::default();
                let site = Facade {
                    left: 0,
                    top: 0,
                    height: 16,
                    width: 16,
                    roof_rows: 4,
                    door: 4,
                    double: false,
                    west_sign: false,
                    style,
                };
                assert!(append(
                    &mut Structure {
                        surface: &mut surface,
                        grid: &grid,
                        west: 0.,
                        south: 0.,
                    },
                    site,
                    10.69,
                    0.93,
                    if sign < 0. { 0.2 } else { 15.8 },
                    sign,
                    0
                ));
                let mut panes = 0;
                for (i, &[x, y, z]) in surface.positions.iter().enumerate() {
                    assert!((0.0..=128.).contains(&x) && (0.0..=85.52).contains(&y));
                    assert!(z < -0.93 * 8. && z > -128.);
                    assert!(x < 1.61 || x > 126.39);
                    if surface.uvs[i][1] == city_lights::UV_BASE {
                        panes += 1;
                        assert!(surface.normals[i][0] * sign > 0.99);
                    }
                }
                assert!(panes >= 12 * 4);
                assert!(surface.positions.len() < 5000, "bounded per elevation");
                if sign < 0. {
                    counts.push(surface.positions.len());
                }
            }
        }
        assert_ne!(counts[0], counts[1]);
        assert_ne!(counts[1], counts[2]);
    }
}
