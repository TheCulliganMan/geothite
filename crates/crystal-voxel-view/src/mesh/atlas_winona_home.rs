//! Source-admitted original Winona player house. Keep the same eight-square
//! native lot, door pivot and cutaway ownership; build the red roof and crest.
use super::*;
#[path = "atlas_winona_home_art.rs"]
mod art;
const DARK: [f32; 3] = [0.11, 0.055, 0.046];
const WOOD: [f32; 3] = [0.39, 0.16, 0.073];
const GLASS: [f32; 3] = [0.045, 0.18, 0.25];
const LEAF: [f32; 3] = [0.08, 0.24, 0.12];
struct Home<'a> {
    out: &'a mut super::super::SurfaceMeshData,
    g: &'a GridGeometry,
    west: f32,
    south: f32,
}
impl Home<'_> {
    fn block(&mut self, l: f32, r: f32, b: f32, t: f32, a: f32, e: f32, k: [f32; 3]) {
        let u = self.g.tile_width;
        let v = self.g.tile_height;
        modeled_interiors::architecture_box(
            self.out,
            [
                self.west + l * u,
                self.west + r * u,
                b * v,
                t * v,
                self.south - e * v,
                self.south - a * v,
            ],
            k,
        );
    }
    fn panel(&mut self, q: [[f32; 3]; 4], k: [f32; 3]) {
        let p = q.map(|[x, y, d]| {
            Vec3::new(
                self.west + x * self.g.tile_width,
                y * self.g.tile_height,
                self.south - d * self.g.tile_height,
            )
        });
        let [a, b, c, _] = p;
        super::super::append_solid_quad(
            self.out,
            p.map(|v| v.to_array()),
            (b - a).cross(c - a).normalize().to_array(),
            [k[0], k[1], k[2], 1.],
        );
    }
    fn window(&mut self, l: f32, r: f32, b: f32, t: f32, d: f32, start: usize) {
        self.block(
            l - 0.08,
            r + 0.08,
            b - 0.08,
            t + 0.08,
            d - 0.04,
            d + 0.06,
            art::GOLD,
        );
        let a = self.out.positions.len();
        self.block(l, r, b, t, d - 0.07, d - 0.02, GLASS);
        let e = self.out.positions.len();
        crate::city_lights::mark_window(self.out, a..e, start, false);
        self.block(
            (l + r) * 0.5 - 0.05,
            (l + r) * 0.5 + 0.05,
            b,
            t,
            d - 0.09,
            d - 0.055,
            DARK,
        );
        self.block(
            l,
            r,
            (b + t) * 0.5 - 0.045,
            (b + t) * 0.5 + 0.045,
            d - 0.09,
            d - 0.055,
            DARK,
        );
        self.block(
            l - 0.10,
            r + 0.10,
            b - 0.14,
            b - 0.07,
            d - 0.11,
            d + 0.07,
            WOOD,
        );
    }
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    paintings: &mut northstar::Paintings,
    rect: [usize; 4],
    door: usize,
) -> bool {
    let [left, top, w, h] = rect;
    if (w, h, door) != (8, 8, 3) {
        return false;
    }
    let (west, _, _, _) = g.bounds(left, top);
    let (x, _, z, south) = g.bounds(left + door, top + h - 1);
    let snow = crate::minnesota::snow_at(mesh.snow_ground, "MnWinona", [15., 15.]) >= 0.5;
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut b = Home {
        out: &mut mesh.solid,
        g,
        west,
        south,
    };
    b.block(0.27, 7.73, 0., 0.30, 0.32, 7.58, DARK);
    b.block(0.36, 4.99, 0.30, 3.25, 0.42, 7.50, art::CREAM);
    b.block(4.99, 7.64, 0.30, 3.08, 0.88, 7.50, WOOD);
    // Exact two source roof volumes and their closed front/rear triangles.
    for (l, r, a, end, eave, ridge) in art::ROOFS {
        let center = (l + r) * 0.5;
        let front = a + 0.21;
        b.panel(
            [
                [l + 0.12, eave, front],
                [r - 0.12, eave, front],
                [center, ridge - 0.08, front],
                [center, ridge - 0.08, front],
            ],
            art::CREAM,
        );
        let d = end - 0.22;
        b.panel(
            [
                [r - 0.12, eave, d],
                [l + 0.12, eave, d],
                [center, ridge - 0.08, d],
                [center, ridge - 0.08, d],
            ],
            WOOD,
        );
        b.block(
            l + 0.07,
            r - 0.07,
            eave - 0.17,
            eave + 0.06,
            a + 0.13,
            a + 0.25,
            WOOD,
        );
        // Fine gable trim on both slopes follows the actual roof line.
        for (a0, a1) in [(l + 0.06, center), (center, r - 0.06)] {
            let y = |v: f32| ridge - 0.05 - (ridge - eave) * ((v - center) / (r - center)).abs();
            b.panel(
                [
                    [a0, y(a0) - 0.12, front - 0.05],
                    [a1, y(a1) - 0.12, front - 0.05],
                    [a1, y(a1) + 0.015, front - 0.05],
                    [a0, y(a0) + 0.015, front - 0.05],
                ],
                art::GOLD,
            );
        }
    }
    for (q, k) in art::roof(snow) {
        b.panel(q, k);
    }
    // Red fascia and actual central sun-star plaque, not the generic model window.
    for (q, k) in art::star([2.6, 4.0], 0.345) {
        b.panel(q, k);
    }
    b.block(2.48, 2.72, 3.88, 4.12, 0.30, 0.35, WOOD);
    for i in 0..8 {
        let y = 0.43 + i as f32 * 0.31;
        b.block(5.02, 7.65, y, y + 0.025, 0.85, 0.90, DARK);
    }
    b.window(0.72, 1.86, 1.04, 2.45, 0.42, start);
    b.window(5.46, 7.15, 0.94, 2.35, 0.88, start);
    // Retain the original asymmetric door pivot x=3; preserve depth threshold.
    b.block(2.17, 3.83, 0.30, 2.69, 0.32, 0.44, WOOD);
    b.block(2.30, 3.70, 0.30, 2.52, 0.25, 0.34, DARK);
    b.block(2.42, 3.58, 0.35, 2.39, 0.19, 0.27, [0.44, 0.13, 0.075]);
    b.window(2.54, 3.44, 1.46, 2.23, 0.19, start);
    b.block(3.39, 3.52, 0.96, 1.08, 0.13, 0.19, art::GOLD);
    b.block(2.18, 3.82, 0.07, 0.30, 0.05, 0.37, WOOD);
    for (l, r, d) in [(0.41, 1.82, 0.25), (5.23, 7.43, 0.55)] {
        b.block(l, r, 0.14, 0.46, d, d + 0.43, WOOD);
        for i in 0..4 {
            let c = l + (r - l) * (i as f32 + 0.5) / 4.;
            b.block(
                c - 0.11,
                c + 0.11,
                0.46,
                0.63,
                d + 0.06,
                d + 0.29,
                if snow { art::SNOW } else { LEAF },
            );
            if !snow {
                b.block(
                    c - 0.075,
                    c + 0.075,
                    0.62,
                    0.71,
                    d + 0.10,
                    d + 0.24,
                    [0.79, 0.19, 0.12],
                );
            }
        }
    }
    mesh.coverage_fade_ranges
        .push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::plinth_covered(mesh, g, rect, true, snow);
    super::super::mark_authored_rect(mesh, g, rect, "northstar/winona-home");
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_house_only_owns_its_native_lot_and_entry_in_both_seasons() {
        let g = GridGeometry {
            width: 20,
            height: 20,
            tile_width: 0.5,
            tile_height: 0.5,
            origin_x: -5.,
            origin_z: -5.,
        };
        for snow in [false, true] {
            let mut mesh = TerrainMeshData::default();
            mesh.snow_ground = Some(snow);
            mesh.authored_cells = vec![None; 400];
            let mut paintings = northstar::Paintings::default();
            assert!(!append(&mut mesh, &g, &mut paintings, [4, 4, 8, 8], 5));
            assert!(mesh.solid.positions.is_empty());
            assert!(append(&mut mesh, &g, &mut paintings, [4, 4, 8, 8], 3));
            let (x, _, z, _) = g.bounds(7, 11);
            let (west, _, north, _) = g.bounds(4, 4);
            let (_, east, _, south) = g.bounds(11, 11);
            assert_eq!(
                mesh.authored_cells
                    .iter()
                    .filter(|&&v| v == Some("northstar/winona-home"))
                    .count(),
                64
            );
            assert_eq!(mesh.rigid_buildings.len(), 1);
            assert_eq!(mesh.coverage_fade_ranges, mesh.solid.cutaway_ranges);
            assert_eq!(mesh.coverage_fade_ranges, mesh.depth_coverage_solid_ranges);
            assert_eq!(mesh.rigid_buildings[0].doorway, Vec2::new(x, z));
            let range = mesh.rigid_buildings[0].vertices.clone();
            assert!(
                mesh.solid.positions[range]
                    .iter()
                    .all(|p| p[0] >= west - 1e-5
                        && p[0] <= east + 1e-5
                        && p[2] >= north - 1e-5
                        && p[2] <= south + 1e-5)
            );
        }
    }
}
