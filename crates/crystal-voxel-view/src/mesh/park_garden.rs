//! Rose Walk's original rectangular gardens. Each coping stone follows the
//! drawn edge, leaving the inner flower squares low enough to walk through.

use super::{PARK, boxy, flat, paint, park_source, snow, tint};
use crate::mesh::new_bark::{lattice, meadow_noise};
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData};
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
enum Planting {
    Foliage,
    Rose,
    Border,
}

fn planting(s: &VisualTileSource) -> Option<Planting> {
    if !park_source(s) || s.subtile_column >= 4 || s.subtile_row >= 4 {
        return None;
    }
    let glyphs: [u16; 16] = match s.metatile_id {
        0x1c => [55,56,56,56,71,3,1,3,71,3,3,1,71,3,3,3],
        0x1d => [56,56,56,56,3,3,1,3,3,1,3,1,1,3,3,3],
        0x1e => [56,56,56,57,1,3,3,73,3,1,3,73,3,3,1,73],
        0x20 => [71,1,3,1,71,3,1,3,71,3,3,1,71,3,1,3],
        0x21 => [3,3,3,1,3,3,3,3,3,3,3,3,1,3,3,3],
        0x22 => [3,3,3,73,1,3,3,73,3,3,3,73,1,3,3,73],
        0x24 => [71,1,3,1,71,3,1,3,71,3,3,3,87,88,88,88],
        0x25 => [3,3,3,3,1,3,1,3,3,1,3,3,88,88,88,88],
        0x26 => [3,3,3,73,1,3,1,73,3,1,3,73,88,88,88,89],
        _ => return None,
    };
    let i = usize::from(s.subtile_row) * 4 + usize::from(s.subtile_column);
    if glyphs[i] != s.tile_index {
        return None;
    }
    Some(match s.tile_index {
        1 => Planting::Foliage,
        3 => Planting::Rose,
        _ => Planting::Border,
    })
}

/// Mixed patches leave bare spaces between their tufts. The whole drawing
/// needs a continuous turf substrate, including those spaces.
pub(in crate::mesh) fn meadow(s: &VisualTileSource) -> bool {
    if !park_source(s) || s.subtile_column >= 4 || s.subtile_row >= 4 {
        return false;
    }
    let gaps: u16 = match s.metatile_id {
        3 => 0,
        0x65 => 0x4281,
        0x66 => 0x9042,
        0x6b => 0x1418,
        _ => return false,
    };
    let bit = 1 << (4 * s.subtile_row + s.subtile_column);
    s.tile_index == if gaps & bit == 0 { 4 } else { 1 }
}

// A mortared red brick plinth, a golden limestone coping with a narrow
// recessed bronze line and four raised corner stones.
fn coping(
    out: &mut SurfaceMeshData,
    b: [f32; 4],
    base: f32,
    glyph: u16,
    variation: f32,
    winter: bool,
) {
    let [w, e, n, s] = b;
    let u = (e - w).min(s - n);
    let corner = matches!(glyph, 55 | 57 | 87 | 89);
    let height = if corner { 0.46 } else { 0.32 };
    let block = |out: &mut SurfaceMeshData, inset: f32, y: f32, top: f32, color| {
        let d = inset * u;
        boxy(out, [w + d, e - d, base + y * u, base + top * u, n + d, s - d], color);
    };
    flat(out, b, base, [0.23, 0.145, 0.075, 1.]);
    block(out, 0.072, -0.02, 0.14, [0.35, 0.192, 0.102, 1.]);
    block(out, 0.084, 0.14, height - 0.12, tint([0.56, 0.205, 0.112, 1.], variation));
    block(out, 0.025, height - 0.12, height - 0.028, tint([0.74, 0.56, 0.325, 1.], variation));
    block(out, 0.048, height - 0.028, height, tint([0.89, 0.74, 0.48, 1.], variation));
    if winter {
        block(out, 0.06, height, height + 0.061 * variation, [0.84, 0.91, 0.97, 1.]);
        return;
    }
    let bronze = [0.365, 0.21, 0.072, 1.];
    if corner {
        block(out, 0.172, height, height + 0.025, bronze);
        block(out, 0.244, height + 0.025, height + 0.055, [0.94, 0.57, 0.085, 1.]);
        return;
    }
    let y = base + height * u;
    let strip = if matches!(glyph, 71 | 73) {
        [w + 0.45 * u, e - 0.45 * u, y, y + 0.012 * u, n + 0.058 * u, s - 0.058 * u]
    } else {
        [w + 0.058 * u, e - 0.058 * u, y, y + 0.012 * u, n + 0.45 * u, s - 0.45 * u]
    };
    boxy(out, strip, bronze);
}

fn radial(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0., angle.sin())
}

fn petal(out: &mut SurfaceMeshData, mut points: [Vec3; 4], pigment: [f32; 4]) {
    if (points[1] - points[0]).cross(points[3] - points[0]).y < 0. {
        points.reverse();
    }
    paint(out, points, pigment);
}

// Overlapping cupped petals read as a rosette at walking distance. The
// tips lift into the light and the folded undersides keep a darker color.
fn bloom(out: &mut SurfaceMeshData, heart: Vec3, u: f32, angle: f32, dye: [f32; 4]) {
    for (count, span, lift, spin) in [(6, 0.235, 0.09, 0.), (4, 0.143, 0.136, 0.72)] {
        for i in 0..count {
            let axis = radial(angle + spin + TAU * i as f32 / count as f32);
            let tangent = axis.cross(Vec3::Y);
            let outer = heart + (span * axis + lift * Vec3::Y) * u;
            let lip = outer + (axis * 0.024 + Vec3::Y * 0.051) * u;
            let curl = (tangent * span * 0.62 - axis * 0.042) * u;
            let side = outer + curl;
            let left = outer - curl - axis * 0.07 * u;
            let inner = heart + (axis * 0.044 + Vec3::Y * 0.012) * u;
            petal(out, [heart, left, outer, side], tint(dye, 0.73 + 0.06 * i as f32));
            petal(out, [inner, side, lip, left], tint(dye, 1.06 + 0.045 * i as f32));
        }
    }
    let c = heart + Vec3::Y * (0.145 * u);
    let x = Vec3::X * (0.071 * u);
    let z = Vec3::Z * (0.071 * u);
    petal(out, [c - x, c + z, c + x, c - z], [1., 0.65, 0.08, 1.]);
}

pub(in crate::mesh) fn rose(
    mesh: &mut TerrainMeshData,
    b: [f32; 4],
    p: IVec2,
    base: f32,
    winter: bool,
    flowering: bool,
) {
    let [w, e, n, s] = b;
    let u = (e - w).min(s - n);
    let seed = lattice(p.x + 101, p.y - 14);
    let lean = lattice(p.y - 81, p.x + 47);
    let rotation = seed * TAU;
    let center = Vec3::new((w + e) * 0.5, base, (n + s) * 0.5);
    let root = center + (radial(rotation) * 0.079 + Vec3::Y * 0.012) * u;
    let out = &mut mesh.animated_solid;
    let first = out.positions.len();
    let height = if winter { 0.12 } else { 0.32 + lean * 0.126 };
    let crown = root + Vec3::Y * (height * u);
    for j in 0..10 {
        let axis = radial(rotation + j as f32 * 2.4);
        let side = axis.cross(Vec3::Y);
        let spread = if j < 5 { 0.445 } else { 0.326 };
        let start = if j < 5 { root } else { root.lerp(crown, 0.45) };
        let tip = crown + (axis * spread - Vec3::Y * (0.086 * (j % 3) as f32)) * u;
        let fold = start.lerp(tip, 0.61) + Vec3::Y * (0.096 * u);
        let wing = side * (0.132 * u);
        let pigment = if winter {
            [0.40, 0.21, 0.10, 1.]
        } else if j < 5 {
            [0.031, 0.175, 0.066, 1.]
        } else {
            [0.107, 0.326, 0.071, 1.]
        };
        let width = if winter { 0.15 } else { 1. };
        for k in [-1., 1.] {
            let edge = fold + wing * k * width - Vec3::Y * (0.067 * u);
            petal(out, [start, fold, tip, edge], tint(pigment, 0.84 + 0.22 * seed + k * 0.154));
        }
    }
    if flowering {
        let center = crown + (Vec3::Y * 0.045 + radial(rotation + 1.8) * 0.054) * u;
        if winter {
            for i in 0..3 {
                let p = center + radial(rotation + 2.1 * i as f32) * 0.081 * u;
                super::ellipsoid(out, p, Vec3::splat(0.051 * u), [0.67, 0.055, 0.033, 1.], 4);
            }
        } else {
            let band = meadow_noise(p.x as f32 * 0.19, p.y as f32 * 0.19);
            let dye = if band > 0.58 {
                [1., 0.68, 0.43, 1.]
            } else if band > 0.44 {
                [0.97, 0.158, 0.244, 1.]
            } else {
                [0.8, 0.025, 0.112, 1.]
            };
            bloom(out, center, u * (0.9 + seed * 0.24), rotation, dye);
        }
    }
    crate::flower::mark_sway(out, first, base);
}

pub(in crate::mesh) fn tufts(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    p: IVec2,
    i: usize,
) {
    use crate::grass_blades::{PatchKind, append_styled_patch};
    use crate::mesh::new_bark::{minnesota_landscape, seedheads};

    let (x, y) = (i % g.width, i / g.width);
    let base = mesh.footing_heights[i];
    let joined = [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dx, dy)| {
        let (Some(x), Some(y)) = (x.checked_add_signed(dx), y.checked_add_signed(dy)) else {
            return false;
        };
        if x >= g.width || y >= g.height {
            return false;
        }
        let j = y * g.width + x;
        let t = cells[j];
        super::owner(frame, t) == PARK && meadow(&t.source) && t.source.tile_index == 4
            && (base - mesh.footing_heights[j]).abs() < 0.001
    });
    let (w, e, n, s) = g.bounds(x, y);
    let first = mesh.solid.positions.len();
    let kind = PatchKind::ParkShort;
    append_styled_patch(
        &mut mesh.solid,
        [w, e, n, s],
        base,
        kind.overworld_height(g.tile_height, PARK),
        p.to_array(),
        ((w + e) * 0.5 / g.tile_width).hypot((n + s) * 0.5 / g.tile_height) < 10.,
        joined,
        kind,
    );
    minnesota_landscape::blades_ground(
        &mut mesh.solid, first, PARK, p.to_array(), g.tile_height, frame.snow_ground,
    );
    seedheads(
        &mut mesh.solid, PARK, p.to_array(), [w, e, n, s], base, frame.snow_ground,
    );
}

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    source: &VisualTileSource,
    g: &GridGeometry,
    p: IVec2,
    i: usize,
) -> bool {
    let Some(planting) = planting(source) else {
        return false;
    };
    let base = mesh.footing_heights[i];
    if !base.is_finite() || p.x.rem_euclid(4) != i32::from(source.subtile_column)
        || p.y.rem_euclid(4) != i32::from(source.subtile_row)
    {
        return false;
    }
    let b = g.bounds(i % g.width, i / g.width).into();
    let winter = snow(frame, PARK, p);
    let variance = 0.94 + 0.11 * lattice(p.x + 6, p.y - 1);
    let label = if planting == Planting::Border {
        coping(&mut mesh.solid, b, base, source.tile_index, variance, winter);
        "northstar/rose-walk-coping"
    } else {
        let color = if winter { [0.75, 0.84, 0.91, 1.] } else { [0.205, 0.122, 0.067, 1.] };
        flat(&mut mesh.solid, b, base, tint(color, variance));
        rose(mesh, b, p, base, winter, planting == Planting::Rose);
        "northstar/rose-walk-planting"
    };
    mesh.authored_cells[i] = Some(label);
    true
}
