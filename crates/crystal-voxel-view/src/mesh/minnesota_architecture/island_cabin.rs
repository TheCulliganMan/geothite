//! The Root Beer Cabin on the preserve island. Weathered siding, narrow
//! screened porch windows and a low bench recall Dorothy Molter's Point Cabin.

use bevy::math::Vec2;

use super::{Facade, GridGeometry, Paint, Structure, TerrainMeshData};
use crate::mesh::{mark_authored_rect, northstar};
use crate::scenery_finish::material_uv;

const CEDAR: Paint = [0.197, 0.108, 0.062];
const BARK: Paint = [0.067, 0.041, 0.026];
const SILVER: Paint = [0.443, 0.417, 0.333];
const MOSS: Paint = [0.101, 0.181, 0.119];
const SCREEN: Paint = [0.021, 0.044, 0.046];

fn weather(paint: Paint, index: usize) -> Paint {
    let grain = [0.78, 1.05, 0.91, 0.85, 1.15, 0.9, 0.98];
    paint.map(|c| c * grain[index % grain.len()])
}

fn shell(h: &mut Structure<'_>) {
    h.block([0.42, 7.58], [0., 3.54], [1.12, 5.68], BARK);
    // The end grain of each side log sits proud of the face boards.
    for i in 0..11 {
        let y = 0.13 + i as f32 * 0.31;
        let depth = if i % 2 == 0 { 0.84 } else { 0.95 };
        let wood = weather(CEDAR, i);
        for x in [0.48, 7.52] {
            h.block([x - 0.15, x + 0.15], [y, y + 0.294], [depth, 5.73], wood);
            h.block([x - 0.12, x + 0.12], [y + 0.02, y + 0.27], [depth - 0.02, depth],
                weather([0.31, 0.205, 0.121], i));
        }
    }
    for i in 0..22 {
        let x = 0.64 + i as f32 * 0.306;
        let wood = weather(CEDAR, i);
        for depth in [[1.02, 1.13], [5.65, 5.74]] {
            h.block([x, x + 0.292], [0.11, 3.54], depth, wood);
        }
    }
    // Rough-sawn vertical boards give way to horizontal gable courses.
    for i in 0..6 {
        let y = 3.47 + i as f32 * 0.235;
        let inset = 0.37 + i as f32 * 0.63;
        h.block([inset, 8. - inset], [y, y + 0.23], [0.94, 5.76], weather(CEDAR, i));
    }
}

fn windows(h: &mut Structure<'_>, start: f32, count: usize) {
    let end = start + count as f32 * 1.03;
    h.block([start - 0.1, end + 0.1], [1.15, 3.06], [0.83, 1.04], SILVER);
    h.block([start - 0.17, end + 0.17], [1.04, 1.19], [0.67, 1.04], CEDAR);
    for i in 0..count {
        let x = start + i as f32 * 1.03;
        h.block([x + 0.04, x + 0.99], [1.29, 2.94], [0.78, 0.86], SCREEN);
        for j in 0..3 {
            let y = 1.33 + j as f32 * 0.54;
            let tint = weather([0.056, 0.121, 0.119], i + j);
            h.block([x + 0.08, x + 0.96], [y, y + 0.49], [0.765, 0.79], tint);
        }
        h.block([x + 0.49, x + 0.54], [1.3, 2.95], [0.73, 0.8], BARK);
    }
}

fn porch(h: &mut Structure<'_>) {
    windows(h, 0.79, 1);
    windows(h, 4.16, 3);
    h.block([1.97, 4.03], [0.1, 3.23], [0.86, 1.04], SILVER);
    h.block([2.11, 3.89], [0.1, 3.08], [0.805, 0.91], BARK);
    h.block([2.22, 3.78], [1.35, 2.97], [0.76, 0.815], SCREEN);
    for i in 0..5 {
        let x = 2.2 + 0.32 * i as f32;
        h.block([x, x + 0.3], [0.18, 1.2], [0.76, 0.83], weather(CEDAR, i));
    }
    h.block([3.53, 3.72], [1.2, 1.36], [0.61, 0.82], [0.62, 0.32, 0.08]);
    h.block([1.88, 4.12], [0., 0.13], [0., 1.06], [0.309, 0.254, 0.181]);
    for x in [4.52, 6.74] {
        h.block([x, x + 0.19], [0., 0.61], [0.18, 0.78], BARK);
    }
    h.block([4.32, 7.1], [0.57, 0.73], [0.12, 0.84], [0.38, 0.182, 0.059]);
}

fn roof(h: &mut Structure<'_>, snow: bool) {
    for side in [-1., 1.] {
        let eave = 4. + side * 3.97;
        let slope = |lo, hi, near, far| {
            let mut face = [[4., lo, near], [eave, hi, near], [eave, hi, far], [4., lo, far]];
            if side < 0. {
                face.reverse();
            }
            face
        };
        let mut underside = slope(4.83, 3.35, 0.06, 5.975);
        underside.reverse();
        h.panel(underside, BARK);
        for i in 0..13 {
            let d = 0.06 + i as f32 * 0.455;
            let color = if snow { [0.79, 0.872, 0.913] } else { weather(MOSS, i) };
            h.panel(slope(5.04, 3.56, d, d + 0.455), color);
            h.panel(slope(5.065, 3.585, d, d + 0.04), weather(color, 0));
        }
        for d in [0.06, 5.975] {
            let mut trim = [[4., 4.83, d], [eave, 3.35, d], [eave, 3.56, d], [4., 5.04, d]];
            if (side < 0.) != (d > 3.) {
                trim.reverse();
            }
            h.panel(trim, SILVER);
        }
        h.block([eave - 0.03, eave + 0.03], [3.35, 3.56], [0.06, 5.98], BARK);
    }
    h.block([3.9, 4.1], [4.96, 5.1], [0.06, 5.98], if snow { SILVER } else { MOSS });
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let row = site.top + site.height - 1;
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, row);
    let start = mesh.solid.positions.len();
    let mut house = Structure { surface: &mut mesh.solid, grid, west, south };
    shell(&mut house);
    porch(&mut house);
    roof(&mut house, snow);
    mesh.solid.uvs[start..].fill(material_uv(0.85, 0.));
    paintings.link_reveal(mesh, start, paintings.surface.positions.len(), Vec2::new(x, z));
    mark_authored_rect(mesh, grid, [site.left, site.top, site.width, site.height], "northstar/street-front");
}
