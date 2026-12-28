//! Exact Winona field-station GLACIER_RAIL drawing: a low, wide timber
//! lodge with a cream-backed pine insignia and glazed east lookout.
use super::*;
#[path = "atlas_winona_field_art.rs"]
mod art;
const TIMBER: [f32; 3] = [0.285, 0.13, 0.068];
const GOLD: [f32; 3] = [0.81, 0.50, 0.15];
const CREAM: [f32; 3] = [0.86, 0.77, 0.55];
const DARK: [f32; 3] = [0.07, 0.045, 0.049];
const GLASS: [f32; 3] = [0.04, 0.20, 0.27];
const GREEN: [f32; 3] = [0.055, 0.24, 0.16];
struct House<'a> {
    out: &'a mut super::super::SurfaceMeshData,
    g: &'a GridGeometry,
    west: f32,
    south: f32,
}
impl House<'_> {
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
    fn window(&mut self, x: f32, y: f32, r: f32, t: f32, d: f32, start: usize) {
        self.block(
            x - r - 0.09,
            x + r + 0.09,
            y - 0.09,
            t + 0.09,
            d - 0.025,
            d + 0.09,
            GOLD,
        );
        let first = self.out.positions.len();
        self.block(x - r, x + r, y, t, d - 0.07, d - 0.02, GLASS);
        let end = self.out.positions.len();
        crate::city_lights::mark_window(self.out, first..end, start, false);
        self.block(x - 0.05, x + 0.05, y, t, d - 0.095, d - 0.054, DARK);
        self.block(
            x - r,
            x + r,
            (y + t) * 0.5 - 0.03,
            (y + t) * 0.5 + 0.03,
            d - 0.09,
            d - 0.05,
            DARK,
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
    if (w, h, door) != (12, 8, 5) {
        return false;
    }
    let (west, _, _, _) = g.bounds(left, top);
    let (x, _, z, south) = g.bounds(left + door, top + h - 1);
    let snow = crate::minnesota::snow_at(mesh.snow_ground, "MnWinona", [37., 39.]) >= 0.5;
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut b = House {
        out: &mut mesh.solid,
        g,
        west,
        south,
    };
    b.block(0.23, 11.77, 0., 0.42, 0.22, 7.78, DARK);
    b.block(0.35, 11.65, 0.42, 3.38, 0.72, 7.37, TIMBER);
    for j in 0..8 {
        let y = 0.48 + j as f32 * 0.34;
        b.block(0.34, 11.66, y, y + 0.028, 0.70, 0.74, DARK);
        b.block(0.34, 11.66, y, y + 0.028, 7.36, 7.40, DARK);
        for x in [0.35, 11.65] {
            b.block(x - 0.02, x + 0.02, y, y + 0.028, 0.73, 7.36, DARK);
        }
    }
    for x in [0.35, 11.65] {
        let mut q = [
            [x, 3.38, 0.34],
            [x, 4.32, 4.],
            [x, 3.38, 7.66],
            [x, 3.38, 4.],
        ];
        if x > 1. {
            q.reverse();
        }
        b.panel(q, TIMBER);
    }
    for (q, k) in art::roof(snow) {
        b.panel(q, k);
    }
    // Low eave and deep timber lintel in the original source.
    b.block(0.11, 11.89, 3.15, 3.40, 0.12, 0.81, DARK);
    b.block(0.16, 11.84, 3.10, 3.18, 0.12, 0.82, GOLD);
    if snow {
        b.block(0.19, 11.81, 3.40, 3.49, 0.16, 0.33, art::SNOW);
    }
    for x in [0.58, 3.30, 6.86, 9.22, 11.42] {
        b.block(x - 0.08, x + 0.08, 0.42, 3.12, 0.52, 0.72, GOLD);
    }
    for (x, r) in [(1.72, 0.91), (8.03, 0.86), (10.33, 0.75)] {
        b.window(x, 1.00, r, 2.69, 0.70, start);
    }
    let d = door as f32;
    b.block(d - 0.94, d + 0.94, 0.42, 2.84, 0.61, 0.81, GOLD);
    b.block(d - 0.77, d + 0.77, 0.45, 2.65, 0.54, 0.63, DARK);
    b.window(d, 1.45, 0.55, 2.43, 0.48, start);
    b.block(d + 0.52, d + 0.64, 0.96, 1.06, 0.40, 0.54, GOLD);
    // Native cream plaque is integral to the upper fascia, not a freestanding
    // generic emblem. Relief of the pine silhouette comprises eight rows.
    b.block(3.57, 6.37, 4.01, 5.78, 0.78, 1.12, DARK);
    b.block(3.68, 6.26, 4.13, 5.67, 0.67, 0.81, GOLD);
    b.block(3.81, 6.13, 4.25, 5.55, 0.62, 0.69, CREAM);
    let mut y = 5.48;
    for (r, h) in art::PINE_ROWS {
        let h = h * 0.88;
        b.block(4.97 - r, 4.97 + r, y - h, y, 0.55, 0.62, GREEN);
        y -= h;
    }
    if snow {
        b.block(3.59, 6.35, 5.78, 5.87, 0.77, 1.10, art::SNOW);
    }
    // The two actual rooftop volumes: western square cupola and long east
    // lookout with full glazing. They sit behind the plaque.
    b.block(0.85, 2.57, 3.67, 5.20, 1.72, 3.48, TIMBER);
    b.window(1.71, 4.43, 0.51, 4.95, 1.69, start);
    b.block(0.69, 2.73, 5.19, 5.42, 1.57, 3.63, art::SLATE);
    b.block(8.62, 11.24, 3.67, 5.22, 1.98, 4.65, TIMBER);
    for x in [9.10, 9.88, 10.66] {
        b.window(x, 4.44, 0.29, 5.03, 1.96, start);
    }
    b.block(8.48, 11.38, 5.22, 5.47, 1.84, 4.79, art::SLATE);
    if snow {
        b.block(0.72, 2.70, 5.42, 5.52, 1.60, 3.60, art::SNOW);
        b.block(8.52, 11.34, 5.47, 5.57, 1.89, 4.74, art::SNOW);
    }
    // Small existing station instrument retains its original landmark role
    // but is now seated at the rear roof instead of blocking the front sign.
    minnesota_skyline::append(
        &mut mesh.solid,
        "MnWinona",
        [18, 19],
        [
            west + 6.90 * g.tile_width,
            4.32 * g.tile_height,
            south - 4.0 * g.tile_height,
        ],
        0.48 * g.tile_height,
    );
    // The field station's complete real facade participates in the same
    // nearby-source-actor reveal as other outdoor buildings.
    mesh.coverage_fade_ranges.push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::plinth_covered(mesh, g, rect, false, snow);
    super::super::mark_authored_rect(mesh, g, rect, "northstar/field-station");
    true
}
