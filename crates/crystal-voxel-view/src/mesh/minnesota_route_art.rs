use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use super::new_bark::meadow_noise;
use bevy::prelude::{IVec2, Vec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};
use std::{collections::HashMap, f32::consts::TAU};
#[path = "park_parterre.rs"]
mod park_parterre;
#[path = "park_garden.rs"]
pub(super) mod park_garden;
#[path = "park_hedge_model.rs"]
mod park_hedge_model;
#[path = "farm_props.rs"]
mod farm_props;
#[path = "field_rows.rs"]
mod field_rows;
#[path = "park_balustrade.rs"]
mod park_balustrade;

const PARK: &str = "MnR04C00R00";
const FARM: &str = "MnR02C00R00";
const LIMESTONE: [f32; 4] = [0.67, 0.54, 0.37, 1.];

fn owner<'a>(frame: &'a VisualWorldFrame, t: &VisualTile) -> &'a str {
    frame.scenery_map_at(t.column, t.row)
}
fn local(frame: &VisualWorldFrame, t: &VisualTile) -> IVec2 {
    frame.scenery_grid_origin_at(t.column, t.row) + IVec2::new(t.column as i32, t.row as i32)
}
fn snow(frame: &VisualWorldFrame, map: &str, point: IVec2) -> bool {
    crate::minnesota::frame_snow_cover(frame, map, [point.x as f32, point.y as f32]) >= 0.5
}
fn park_source(s: &VisualTileSource) -> bool {
    matches!(s.tileset_id.as_ref(), "park" | "mn_river_park")
}
fn hedge_cell(s: &VisualTileSource) -> bool {
    park_source(s)
        && s.metatile_id == 6
        && s.subtile_column < 4
        && s.subtile_row < 4
        && s.tile_index == 0x0c + u16::from(s.subtile_column) + 16 * u16::from(s.subtile_row)
}
// Block 01 is the original level park path (FLOOR in all four core
// quadrants). The live 2D painter uses it for ashlar, two bronze medallions
// and the timber promenade bridge. Reject partial/replaced native courses.
fn park_walk_source(s: &VisualTileSource) -> bool {
    const GLYPHS: [u16; 16] = [0, 0x16, 0, 0x16, 6, 0, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0];
    park_source(s)
        && s.metatile_id == 1
        && s.subtile_row < 4
        && s.subtile_column < 4
        && s.tile_index == GLYPHS[usize::from(s.subtile_row) * 4 + usize::from(s.subtile_column)]
}
/// The walkable halves of the two mixed gold-rim blocks have exactly
/// the same ashlar glyphs in the original park. Their other half remains
/// protected physical stone coping; never paint the water or railing.
fn park_dressed_walk(s:&VisualTileSource)->bool{
    if park_walk_source(s){return true;}
    if !park_source(s)||s.subtile_column>=4||s.subtile_row>=4{return false;}
    // Original notices use three limestone quadrants around the board.
    if matches!(s.metatile_id, 0x15 | 0x17) {
        let (x, y) = (s.subtile_column, s.subtile_row);
        if (s.metatile_id == 0x15 && x < 2 && y < 2)
            || (s.metatile_id == 0x17 && x >= 2 && y >= 2)
        {
            return false;
        }
        return s.tile_index == [0, 22, 6, 0][usize::from((x % 2) + 2 * (y % 2))];
    }
    let y=match s.metatile_id {0x40 if s.subtile_row>=2=>s.subtile_row-2,0x43 if s.subtile_row<2=>s.subtile_row,_=>return false};
    let art:[u16;8]=[0,22,0,22,6,0,6,0];s.tile_index==art[usize::from(y)*4+usize::from(s.subtile_column)]
}
/// Four living plants share the lawn of block 05. They keep their own
/// animation even when the park sheet aliases the regional drawing.
pub(super) fn formal_rose(map: &str, source: &VisualTileSource) -> bool {
    map == PARK
        && park_source(source)
        && source.metatile_id == 5
        && source.tile_index == 3
        && matches!(
            (source.subtile_column, source.subtile_row),
            (1, 1) | (3, 1) | (0, 2) | (2, 2)
        )
}

/// Exact native formal lawn phases are derived from the same authored 2D
/// park painter (glyphs 1 AND 2, both lawn in these blocks). The legacy
/// catalogue misclassified $02 and the $67..69/$6c mixed grass as path.
/// The canonical park alias is allowed only inside this source-owned map.
pub(super) fn formal_lawn_source(s:&VisualTileSource)->bool {
    if !park_source(s)||s.subtile_column>=4||s.subtile_row>=4{return false;}
    let (glyphs, mask):([u16;16],u16)=match s.metatile_id{
        2=>([2;16],0xffff),
        4=>([1;16],0xffff),
        5=>([1,1,1,1,1,3,1,3,3,1,3,1,1,1,1,1],0xfa5f),
        0x19=>([1,1,1,1,1,1,1,1,35,36,35,36,51,52,51,52],0x00ff),
        0x67=>([1,1,1,1,2,1,1,2,2,2,2,2,2,2,2,2],0xffff),
        0x68=>([2,2,1,1,2,2,2,1,2,2,1,1,2,2,2,1],0xffff),
        0x69=>([2,2,2,2,2,2,2,2,1,2,2,1,1,1,1,1],0xffff),
        0x6c=>([1,2,2,2,1,2,2,2,1,1,2,2,1,1,2,2],0xffff),
        0x73 => ([2; 16], 0xff33),
        _=>return false,
    };
    let i=usize::from(s.subtile_row)*4+usize::from(s.subtile_column);
    (mask&(1<<i))!=0&&s.tile_index==glyphs[i]
}
pub(super) fn surviving_masonry(frame:&VisualWorldFrame,t:&VisualTile)->bool{
    if owner(frame,t)!=PARK||!park_dressed_walk(&t.source){return false;}
    let p=local(frame,t);let on_row=(36..40).contains(&p.y);
    !(on_row&&(44..72).contains(&p.x)
      || ((48..52).contains(&p.x)||(64..68).contains(&p.x))&&(20..24).contains(&p.y)
      || on_row&&((8..12).contains(&p.x)||(100..104).contains(&p.x)))
}
fn field(s: &VisualTileSource) -> bool {
    if s.tileset_id.as_ref() != "mn_prairie_kanto"
        || !matches!(s.tile_index, 0x11 | 0x80 | 0x81)
        || s.subtile_column >= 4
        || s.subtile_row >= 4
    {
        return false;
    }
    let mask = match s.metatile_id {
        0x28 => 0xcccc,
        0x2c | 0x80 => 0xffff,
        0x9b => 0xf900,
        0x9c => 0x006f,
        0x9d => 0x3311,
        0x9e => 0x8c8c,
        0x9f => 0x33ff,
        0xa0 => 0xff33,
        0xa2 => 0xcc33,
        0xa3 | 0xa4 => 0x3300,
        0xa5 => 0x0033,
        _ => 0,
    };
    mask & (1 << (s.subtile_row * 4 + s.subtile_column)) != 0
}
fn paint(mesh: &mut SurfaceMeshData, p: [Vec3; 4], color: [f32; 4]) {
    let vectors = [
        (p[1] - p[0], p[3] - p[0]),
        (p[1] - p[0], p[2] - p[0]),
        (p[2] - p[0], p[3] - p[0]),
    ];
    let n = vectors
        .into_iter()
        .map(|(a, b)| a.cross(b))
        .find(|n| n.length_squared() > 1e-10)
        .unwrap_or(Vec3::ZERO)
        .normalize_or_zero();
    if n.length_squared() < 0.5 {
        return;
    }
    append_quad_colors(
        mesh,
        p.map(|v| v.to_array()),
        n.to_array(),
        [[0.; 2]; 4],
        [color; 4],
    );
}
fn tint(c: [f32; 4], n: f32) -> [f32; 4] {
    [c[0] * n, c[1] * n, c[2] * n, c[3]]
}
fn flat(mesh: &mut SurfaceMeshData, b: [f32; 4], y: f32, c: [f32; 4]) {
    let [w, e, n, s] = b;
    paint(
        mesh,
        [
            Vec3::new(w, y, n),
            Vec3::new(w, y, s),
            Vec3::new(e, y, s),
            Vec3::new(e, y, n),
        ],
        c,
    );
}
fn boxy(mesh: &mut SurfaceMeshData, b: [f32; 6], c: [f32; 4]) {
    super::modeled_interiors::architecture_box(mesh, b, [c[0], c[1], c[2]]);
}
// Fine, disjoint ashlar courses anchored to regional source units rather
// than the viewport. Limestone is deliberately cooler than the soil.
pub(in crate::mesh) fn park_ashlar(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    let [w, e, n, s] = b;
    let dx = e - w;
    let dz = s - n;
    let clip = |a: [f32; 4]| [a[0].max(w), a[1].min(e), a[2].max(n), a[3].min(s)];
    let base = if snow {
        [0.75, 0.83, 0.90, 1.]
    } else {
        [0.65, 0.62, 0.54, 1.]
    };
    let joint = if snow {
        [0.58, 0.70, 0.78, 1.]
    } else {
        [0.39, 0.40, 0.36, 1.]
    };
    let frame = if snow {
        [0.61, 0.75, 0.82, 1.]
    } else {
        [0.46, 0.46, 0.38, 1.]
    };
    let lower = if p.y == 36 { n + dz * 0.32 } else { n };
    let upper = if p.y == 39 { s - dz * 0.32 } else { s };
    if lower > n {
        flat(mesh, [w, e, n, lower], 0., frame);
    }
    if upper < s {
        flat(mesh, [w, e, upper, s], 0., frame);
    }
    let cell = [w, e, lower, upper];
    let local_w = p.x as f32;
    let local_n = p.y as f32;
    let stone_x = 2.25;
    let stone_z = 1.5;
    let gap = 0.032;
    let bevel = 0.024;
    for iz in ((local_n / stone_z).floor() as i32)..=((local_n + 1.) / stone_z).floor() as i32 {
        let qn = n + (iz as f32 * stone_z - local_n) * dz;
        let qs = qn + stone_z * dz;
        let offset = if iz.rem_euclid(2) == 0 {
            0.
        } else {
            stone_x * 0.5
        };
        for ix in (((local_w - offset) / stone_x).floor() as i32)
            ..=(((local_w + 1. - offset) / stone_x).floor() as i32)
        {
            let qw = w + (ix as f32 * stone_x + offset - local_w) * dx;
            let qe = qw + stone_x * dx;
            let strip = |mesh: &mut SurfaceMeshData, a: [f32; 4], c| {
                let b = clip([a[0], a[1], a[2].max(cell[2]), a[3].min(cell[3])]);
                if b[1] > b[0] && b[3] > b[2] {
                    flat(mesh, b, 0., c);
                }
            };
            let grain =
                ((ix.wrapping_mul(73) ^ iz.wrapping_mul(113)).rem_euclid(13) as f32 - 6.) * 0.009;
            let stone = tint(base, 1. + grain);
            strip(mesh, [qw,qe,qn,qn+gap*dz],joint);
            strip(mesh, [qw,qw+gap*dx,qn+gap*dz,qs],joint);
            strip(mesh, [qw+gap*dx,qe,qn+gap*dz,qn+(gap+bevel)*dz],tint(stone,1.09));
            strip(mesh, [qw+gap*dx,qw+(gap+bevel)*dx,qn+(gap+bevel)*dz,qs],tint(stone,1.06));
            strip(mesh, [qw+(gap+bevel)*dx,qe,qn+(gap+bevel)*dz,qs],stone);
        }
    }
}

// The path and both fishing platforms use the same four-plot span.
// Each wide plank owns one full course in the deck material, so the
// paired pegs and the grain continue across the middle of the span.
pub(super) fn park_board(mesh: &mut SurfaceMeshData, b: [f32; 4], p: IVec2, snow: bool) {
    use crate::scenery_finish::{DECK_TIMBER_BASE, TOWN_TIMBER_BASE};

    let [w, e, n, s] = b;
    let u = e - w;
    let v = s - n;
    let (wood, seam) = if snow {
        ([0.75, 0.82, 0.84, 1.], [0.53, 0.62, 0.65, 1.])
    } else {
        ([0.47, 0.302, 0.164, 1.], [0.16, 0.091, 0.052, 1.])
    };
    let timber = |out: &mut SurfaceMeshData, bounds: [f32; 4], color, sill: bool| {
        let first = out.positions.len();
        flat(out, bounds, 0., color);
        for (point, uv) in out.positions[first..].iter().zip(&mut out.uvs[first..]) {
            let x = (point[0] - w) / u;
            let z = (point[2] - n) / v;
            *uv = if sill {
                let along = ((p.x - 48).rem_euclid(20) as f32 + x) * 0.65;
                [1. + z * 0.7, TOWN_TIMBER_BASE + along]
            } else {
                let across = (p.x.rem_euclid(21) as f32 + x) * (2. / 3.);
                let along = (p.y.rem_euclid(4) as f32 + z) * 2.1;
                [across, DECK_TIMBER_BASE + along]
            };
        }
    };
    let north = if matches!(p.y, 20 | 36) { n + v * 0.16 } else { n };
    let south = if matches!(p.y, 23 | 39) { s - v * 0.16 } else { s };
    for (lo, hi) in [(n, north), (south, s)] {
        if hi > lo {
            timber(mesh, [w, e, lo, hi], tint(wood, 0.81), true);
        }
    }
    for i in 0..2 {
        let x0 = w + u * (i as f32 * 0.5);
        let x1 = x0 + u * 0.5;
        let board = p.x * 2 + i;
        let age = 0.86 + board.wrapping_mul(37).rem_euclid(11) as f32 * 0.025;
        let color = tint(wood, age);
        if board.rem_euclid(3) == 0 && p.y.rem_euclid(4) == 1 + board.rem_euclid(2) {
            // A staggered butt joint replaces the short portion of timber.
            let mid = (north + south) * 0.5;
            let (lo, hi) = (mid - v * 0.0175, mid + v * 0.0175);
            timber(mesh, [x0, x1, north, lo], color, false);
            flat(mesh, [x0, x1, lo, hi], 0., seam);
            timber(mesh, [x0, x1, hi, south], tint(color, 0.96), false);
        } else {
            timber(mesh, [x0, x1, north, south], color, false);
        }
    }
}

pub(super) fn ellipsoid(
    mesh: &mut SurfaceMeshData,
    center: Vec3,
    radius: Vec3,
    color: [f32; 4],
    n: usize,
) {
    let rows = if n >= 12 { 10 } else { 6 };
    let p = |row: usize, col: usize| {
        let v = std::f32::consts::PI * (row as f32 / rows as f32);
        let a = TAU * (col as f32 / n as f32);
        center
            + Vec3::new(
                a.cos() * v.sin() * radius.x,
                v.cos() * radius.y,
                a.sin() * v.sin() * radius.z,
            )
    };
    for row in 0..rows {
        for col in 0..n {
            let mut points = [
                p(row, col),
                p(row, col + 1),
                p(row + 1, col + 1),
                p(row + 1, col),
            ];
            if row == 0 {
                points = [
                    p(row, col),
                    p(row + 1, col + 1),
                    p(row + 1, col),
                    p(row + 1, col),
                ];
            }
            if row == rows - 1 {
                points = [
                    p(row, col),
                    p(row, col + 1),
                    p(row + 1, col),
                    p(row + 1, col),
                ];
            }
            let mid = points.iter().copied().sum::<Vec3>() * 0.25 - center;
            if (points[1] - points[0])
                .cross(points[3] - points[0])
                .dot(mid)
                < 0.
            {
                points.reverse();
            }
            let shade = 0.94 + 0.08 * (row as f32 / rows as f32).cos();
            paint(mesh, points, tint(color, shade));
        }
    }
}

/// Shallow cultivated beds and separate cut straw. Their topology follows
/// only the verified Prairie Farm source phases, never encounter wheat.
/// World coordinates keep facets joined through camera/chunk boundaries.
fn furrow(
    mesh: &mut SurfaceMeshData,
    b: [f32; 4],
    point: IVec2,
    base: f32,
    snow: bool,
    soil: bool,
    edges: [bool; 4],
) {
    let [w, e, n, s] = b;
    let unit = (e - w).min(s - n);
    let east = point.x >= 64;
    let loam = if soil {
        Vec3::new(0.40, 0.213, 0.091)
    } else {
        Vec3::new(0.565, 0.347, 0.147)
    };
    let margin = if snow {
        [0.79, 0.855, 0.90, 1.]
    } else {
        [0.61, 0.475, 0.290, 1.]
    };
    // Spend facets on the actual soil grooves, not smooth stubble floor.
    // Native farm has many more stubble glyphs than cultivated soil: this
    // distribution reduces total mesh quads despite the finer soil profile.
    let (nx, nz) = if !soil { (2, 2) } else if east { (8, 2) } else { (2, 8) };
    let vertex = |i: usize, j: usize| {
        let fx = i as f32 / nx as f32;
        let fz = j as f32 / nz as f32;
        let x = point.x as f32 + fx;
        let z = point.y as f32 + fz;
        let (along, across) = if east { (z, x + 0.25) } else { (x, z) };
        let soil_patch = meadow_noise(x * 0.63 + 19., z * 0.63 - 7.);
        let crumb = meadow_noise(x * 3.53 - 13., z * 3.53);
        let wave = 0.5 + 0.5 * (TAU * field_rows::phase(along, across)).cos();
        let edge = |on: bool, v: f32| if on { (v * 1.8).clamp(0., 1.) } else { 1. };
        let taper = edge(edges[0], fz)
            .min(edge(edges[1], 1. - fx))
            .min(edge(edges[2], 1. - fz))
            .min(edge(edges[3], fx));
        // Cool moist earth collects in the troughs. Keep a ragged margin
        // of straw and volunteer grass on the field side of the boundary.
        let ridge = if soil { wave * (0.91 + 0.16 * crumb) } else { 0. };
        let bank = (1. - taper) * (0.52 + 0.55 * soil_patch + 0.26 * crumb);
        let duff = Vec3::new(0.394, 0.37, 0.098);
        let earth = loam.lerp(duff, bank) * (0.74 + 0.32 * ridge + 0.24 * soil_patch + 0.18 * crumb);
        let paint = if snow {
            let drift = (0.96 - 0.13 * wave + soil_patch * 0.09).clamp(0., 1.);
            earth.lerp(Vec3::new(0.81, 0.88, 0.93), drift)
        } else {
            earth
        };
        (
            Vec3::new(
                w + (e - w) * fx,
                base + unit * 0.038 * ridge * taper,
                n + (s - n) * fz,
            ),
            Vec3::from_array([margin[0], margin[1], margin[2]])
                .lerp(paint, taper)
                .extend(1.)
                .to_array(),
            [66000. + x, -60000. + z],
        )
    };
    for i in 0..nx {
        for j in 0..nz {
            let q = [vertex(i, j),vertex(i, j + 1),vertex(i + 1, j + 1),vertex(i + 1, j)];
            let p = q.map(|v| v.0);
            let normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or_zero();
            append_quad_colors(
                mesh,
                p.map(|v| v.to_array()),
                normal.to_array(),
                q.map(|v| v.2),
                q.map(|v| v.1),
            );
        }
    }
    // Only the native CUT-straw phases get occasional tiny broken stems.
    // Keep them much shorter than encounter grass, below the step height,
    // with no extra support/collision, even in snowy harvested fields.
    let seed = (point.x as u32).wrapping_mul(747796405) ^ (point.y as u32).wrapping_mul(2891336453);
    if !soil && seed % 5 == 0 {
        let straw = if snow { [0.62,0.51,0.32,1.] } else { [0.68,0.48,0.245,1.] };
        for k in 0..2 {
            let fx = 0.29 + k as f32 * 0.30 + ((seed >> (7+k)) & 7) as f32 * 0.012;
            let fz = 0.34 + ((seed >> (16+k*3)) & 7) as f32 * 0.042;
            let x = w + (e-w)*fx; let z = n + (s-n)*fz;
            let (dx,dz) = if east {(0.014,0.038)} else {(0.038,0.014)};
            let h = unit * if snow {0.028} else {0.052};
            paint(mesh,[Vec3::new(x-unit*dx,base,z-unit*dz),Vec3::new(x+unit*dx,base,z+unit*dz),
                Vec3::new(x+unit*(dx+0.014),base+h,z+unit*dz),Vec3::new(x-unit*(dx-0.014),base+h,z-unit*dz)],straw);
        }
    }
}
fn hedges(mesh: &mut SurfaceMeshData, b: [f32; 4], exposed: [bool; 4], snow: bool, point: IVec2) {
    let [w, e, n, s] = b;
    let u = (e - w) * 0.25;
    let turf = if snow {
        [0.77, 0.88, 0.93, 1.]
    } else {
        [0.36, 0.58, 0.25, 1.]
    };
    let stone = if snow {
        [0.68, 0.76, 0.81, 1.]
    } else {
        LIMESTONE
    };
    let turf_start=mesh.positions.len();
    flat(mesh,b,0.,turf);
    for (pos,uv) in mesh.positions[turf_start..].iter().zip(&mut mesh.uvs[turf_start..]) {
        *uv=[66000.+point.x as f32+(pos[0]-w)/u,-90000.+point.y as f32+(pos[2]-n)/((s-n)*0.25)];
    }
    let [top, right, bottom, left] = exposed;
    let inset = |edge| if edge { 0.23 * u } else { 0. };
    let bounds = [
        w + inset(left),
        e - inset(right),
        n + inset(top),
        s - inset(bottom),
    ];
    let [a, b, c, d] = bounds;
    // Native continuous bed on its original blocked plot, with a soil
    // interior and dressed limestone coping. The lower mortar course is
    // continuous; separately chamfer-like inset cap stones and joints are
    // only on exposed sides (no false box separating adjoining hedges).
    let soil=if snow {[0.72,0.83,0.88,1.]}else{[0.28,0.21,0.13,1.]};
    flat(mesh,bounds,0.18*u,soil);
    let side_z0=c+if top{0.22*u}else{0.};let side_z1=d-if bottom{0.22*u}else{0.};
    for (visible,horizontal,bb) in [
        (top,true,[a,b,c,c+0.22*u]),(bottom,true,[a,b,d-0.22*u,d]),
        (left,false,[a,a+0.22*u,side_z0,side_z1]),(right,false,[b-0.22*u,b,side_z0,side_z1]),
    ] {
        if !visible||bb[1]<=bb[0]||bb[3]<=bb[2]{continue;}
        boxy(mesh,[bb[0],bb[1],0.,0.19*u,bb[2],bb[3]],tint(stone,0.82));
        let length=if horizontal{bb[1]-bb[0]}else{bb[3]-bb[2]};let count=(length/(u*0.90)).ceil().max(1.)as usize;
        for j in 0..count {
            let a0=length*j as f32/count as f32;let a1=length*(j+1)as f32/count as f32;let g=0.013*u;
            let mut c=bb;if horizontal{c[0]+=a0+g;c[1]=bb[0]+a1-g;}else{c[2]+=a0+g;c[3]=bb[2]+a1-g;}
            if c[1]<=c[0]||c[3]<=c[2]{continue;}
            let v=tint(stone,0.95+0.04*((point.x+point.y+j as i32).rem_euclid(3))as f32);
            boxy(mesh,[c[0],c[1],0.19*u,0.225*u,c[2],c[3]],v);
            let inset=0.025*u;
            if c[1]-c[0]>2.*inset&&c[3]-c[2]>2.*inset{
                boxy(mesh,[c[0]+inset,c[1]-inset,0.225*u,0.25*u,c[2]+inset,c[3]-inset],tint(v,1.06));
            }
        }
    }
    // The authenticated whole rose plot uses an original low clipped
    // plant model. The fallback is retained only if model input is absent.
    if park_hedge_model::append(mesh,bounds,u,point,snow) {return;}
    let foliage = if snow {
        [0.22, 0.37, 0.40, 1.]
    } else {
        [0.09, 0.27, 0.10, 1.]
    };
    for j in 0..3 {
        for i in 0..3 {
            let x = a + (b - a) * (i as f32 + 0.5) / 3.;
            let z = c + (d - c) * (j as f32 + 0.5) / 3.;
            let radius = Vec3::new((b - a) / 6.1, 0.53 * u, (d - c) / 6.1);
            let root = Vec3::new(x, 0.49 * u, z);
            ellipsoid(
                mesh,
                root,
                radius,
                tint(foliage, 0.94 + 0.09 * ((i + j) % 3) as f32),
                8,
            );
            if snow {
                ellipsoid(
                    mesh,
                    root + Vec3::Y * 0.35 * u,
                    radius * Vec3::new(0.83, 0.36, 0.8),
                    [0.82, 0.91, 0.94, 1.],
                    8,
                );
            } else if (i + 2 * j) % 3 != 1 {
                super::minnesota_gardens::perennial(
                    mesh,
                    root + Vec3::Y * 0.35 * u,
                    u * 0.42,
                    (i + j) as f32,
                    [0.82, 0.11, 0.24, 1.],
                );
            }
        }
    }
}

fn curved_tube(
    mesh: &mut SurfaceMeshData,
    points: &[Vec3],
    thickness: f32,
    depth: f32,
    c: [f32; 4],
) {
    let rings = points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let axis = (points[(i + 1).min(points.len() - 1)] - points[i.saturating_sub(1)])
                .normalize_or_zero();
            let radial = Vec3::Z.cross(axis).normalize_or_zero();
            std::array::from_fn::<_, 12, _>(|j| {
                let a = TAU * j as f32 / 12.;
                p + Vec3::Z * a.cos() * depth + radial * a.sin() * thickness
            })
        })
        .collect::<Vec<_>>();
    for pair in rings.windows(2) {
        for i in 0..12 {
            let j = (i + 1) % 12;
            let mut points = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let center = (pair[0].iter().copied().sum::<Vec3>()
                + pair[1].iter().copied().sum::<Vec3>())
                / 24.;
            let radial = points.iter().copied().sum::<Vec3>() * 0.25 - center;
            if (points[1] - points[0])
                .cross(points[3] - points[0])
                .dot(radial)
                < 0.
            {
                points.reverse();
            }
            paint(
                mesh,
                points,
                tint(c, 0.78 + 0.22 * ((i as f32 + 2.) * TAU / 12.).sin().abs()),
            );
        }
    }
}

fn sculpture(mesh: &mut SurfaceMeshData, at: Vec3, u: f32, snow: bool) {
    if super::minnesota_architecture::south_districts::mobility_authored::append_spoon(
        mesh, at, u, snow,
    ) {
        return;
    }
    // Spoonbridge fallback, if the authored binary is unavailable: a bowed silver handle meets a wide, upward-tilted bowl,
    // cradling one lacquered cherry. Shape is original, not a flat texture.
    let silver = [0.80, 0.88, 0.92, 1.];
    let points = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.;
            at + Vec3::new(
                0.25 + t * 7.7,
                0.20 + 1.70 * (std::f32::consts::PI * t).sin() + 0.55 * t,
                0.,
            ) * u
        })
        .collect::<Vec<_>>();
    curved_tube(mesh, &points, 0.18 * u, 0.34 * u, silver);
    let bowl = at + Vec3::new(8.55, 0.95, 0.) * u;
    // The bowl rises toward the cherry; an inner depression and pale rim
    // are modeled as connected concentric elliptical surfaces.
    let axis = Vec3::new(0.91, 0.42, 0.);
    let up = Vec3::new(-0.42, 0.91, 0.);
    let sample = |r: f32, j: usize, offset: f32| {
        let a = TAU * j as f32 / 24.;
        bowl + u
            * (axis * (r * 1.90 * a.cos())
                + Vec3::Z * (r * 0.94 * a.sin())
                + up * (0.38 * r * r + offset))
    };
    for k in 0..4 {
        for i in 0..24 {
            let r0 = k as f32 / 4.;
            let r1 = (k + 1) as f32 / 4.;
            let p = [
                sample(r0, i, 0.05),
                sample(r0, i + 1, 0.05),
                sample(r1, i + 1, 0.05),
                sample(r1, i, 0.05),
            ];
            paint(
                mesh,
                p,
                if k == 3 {
                    silver
                } else {
                    [0.60, 0.74, 0.82, 1.]
                },
            );
            let p = [
                sample(r1, i, -0.14),
                sample(r1, i + 1, -0.14),
                sample(r0, i + 1, -0.14),
                sample(r0, i, -0.14),
            ];
            paint(mesh, p, [0.40, 0.51, 0.63, 1.]);
        }
    }
    for i in 0..24 {
        paint(
            mesh,
            [
                sample(1., i + 1, -0.14),
                sample(1., i, -0.14),
                sample(1., i, 0.05),
                sample(1., i + 1, 0.05),
            ],
            silver,
        );
    }
    let cherry = bowl + u * Vec3::new(0.55, 1.45, 0.);
    ellipsoid(
        mesh,
        cherry,
        Vec3::new(1.10, 1.12, 1.02) * u,
        [0.72, 0.035, 0.095, 1.],
        18,
    );
    let stem = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.;
            cherry + Vec3::new(-0.40 * t * t, 0.94 + 1.32 * t, -0.21 * t) * u
        })
        .collect::<Vec<_>>();
    curved_tube(mesh, &stem, 0.075 * u, 0.075 * u, [0.16, 0.08, 0.07, 1.]);
    if snow {
        // A dusting along the handle, not a frozen cherry or discarded art.
        let top = points
            .iter()
            .map(|p| *p + Vec3::Y * 0.12 * u)
            .collect::<Vec<_>>();
        curved_tube(mesh, &top, 0.075 * u, 0.22 * u, [0.87, 0.94, 0.98, 1.]);
    }
}
// The old fence sat at x49/66.5 within the water glyph mask. The new
// bronze fence follows the true WALL-only outside edge of the ornament,
// including its posts and bars. Relative to raw central pool origin 52,44.
pub(super) const CHERRY_RAILS:[[[f32;2];2];3]=[
    [[-3.55,-1.55],[-3.55,11.55]],
    [[15.55,-1.55],[15.55,11.55]],
    [[-3.55,11.55],[15.55,11.55]],
];
fn cherry_rail(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, u: f32, snow: bool, shared_corners:bool) {
    // Smaller grounded posts and a warm, restrained bronze rail. The
    // original park hoop/rail decoration remains recognizable; no rustic
    // chunky timber beams cutting across the cherry's reflection.
    let wood = [0.25, 0.20, 0.10, 1.];
    let cap = if snow {
        [0.85, 0.92, 0.95, 1.]
    } else {
        [0.43, 0.32, 0.15, 1.]
    };
    let steps = ((b - a).length() / u / 2.).round().max(1.) as usize;
    let points = (0..=steps)
        .map(|i| a.lerp(b, i as f32 / steps as f32))
        .collect::<Vec<_>>();
    for (i,&p) in points.iter().enumerate() {
        if shared_corners && (i==0 || i==steps) {continue;}
        boxy(
            mesh,
            [
                p.x - 0.070 * u,
                p.x + 0.070 * u,
                p.y - 0.13 * u,
                p.y + 0.71 * u,
                p.z - 0.070 * u,
                p.z + 0.070 * u,
            ],
            wood,
        );
        boxy(
            mesh,
            [
                p.x - 0.11 * u,
                p.x + 0.11 * u,
                p.y + 0.71 * u,
                p.y + 0.78 * u,
                p.z - 0.11 * u,
                p.z + 0.11 * u,
            ],
            cap,
        );
    }
    for h in [0.25, 0.57] {
        let elevated = points
            .iter()
            .map(|p| *p + Vec3::Y * h * u)
            .collect::<Vec<_>>();
        // Use boxes for a real timber rail (not a stretched flat drawing).
        for pair in elevated.windows(2) {
            let x = pair[0].x.min(pair[1].x);
            let xx = pair[0].x.max(pair[1].x);
            let z = pair[0].z.min(pair[1].z);
            let zz = pair[0].z.max(pair[1].z);
            boxy(
                mesh,
                [
                    x - 0.041 * u,
                    xx + 0.041 * u,
                    pair[0].y - 0.037 * u,
                    pair[0].y + 0.037 * u,
                    z - 0.041 * u,
                    zz + 0.041 * u,
                ],
                cap,
            );
        }
    }
}

fn rail(mesh: &mut SurfaceMeshData, a: Vec3, b: Vec3, u: f32, snow: bool) {
    let wood = [0.38, 0.19, 0.08, 1.];
    let cap = if snow {
        [0.85, 0.92, 0.95, 1.]
    } else {
        [0.70, 0.43, 0.19, 1.]
    };
    let steps = ((b - a).length() / u / 2.).round().max(1.) as usize;
    let points = (0..=steps)
        .map(|i| a.lerp(b, i as f32 / steps as f32))
        .collect::<Vec<_>>();
    for &p in &points {
        boxy(
            mesh,
            [
                p.x - 0.10 * u,
                p.x + 0.10 * u,
                p.y,
                p.y + 0.83 * u,
                p.z - 0.10 * u,
                p.z + 0.1 * u,
            ],
            wood,
        );
        boxy(
            mesh,
            [
                p.x - 0.14 * u,
                p.x + 0.14 * u,
                p.y + 0.83 * u,
                p.y + 0.93 * u,
                p.z - 0.14 * u,
                p.z + 0.14 * u,
            ],
            cap,
        );
    }
    for h in [0.30, 0.66] {
        let elevated = points
            .iter()
            .map(|p| *p + Vec3::Y * h * u)
            .collect::<Vec<_>>();
        // Use boxes for a real timber rail (not a stretched flat drawing).
        for pair in elevated.windows(2) {
            let x = pair[0].x.min(pair[1].x);
            let xx = pair[0].x.max(pair[1].x);
            let z = pair[0].z.min(pair[1].z);
            let zz = pair[0].z.max(pair[1].z);
            boxy(
                mesh,
                [
                    x - 0.065 * u,
                    xx + 0.065 * u,
                    pair[0].y - 0.06 * u,
                    pair[0].y + 0.06 * u,
                    z - 0.065 * u,
                    zz + 0.065 * u,
                ],
                cap,
            );
        }
    }
}

// The native R2 crossing's original rail/board/rail source courses.
// Every cell must agree with the authored 2D painter before we replace it.
fn crossing_source(x: i32, y: i32, s: &VisualTileSource) -> bool {
    if !matches!(s.tileset_id.as_ref(), "mn_prairie_kanto" | "kanto") || !(56..=71).contains(&x) {
        return false;
    }
    let col = (x - 56) as u16;
    let expected = match y {
        44 => (0x51, 0x2a + col % 2),
        45 => (0x51, 0x3a + col % 2),
        46..=47 => (0x51, 0x2c),
        48..=51 => (0x31, 0x39),
        52..=53 => (0x77, 0x39),
        54 => (0x77, 0x0e),
        55 => (0x77, 0x55),
        _ => return false,
    };
    (s.metatile_id, s.tile_index) == expected
        && s.subtile_column == x.rem_euclid(4) as u8
        && s.subtile_row == y.rem_euclid(4) as u8
}
fn timber_crossing(
    mesh: &mut SurfaceMeshData,
    west: f32,
    north: f32,
    base: f32,
    u: f32,
    snow: bool,
) {
    let plank = if snow {
        [0.77, 0.85, 0.89, 1.]
    } else {
        [0.60, 0.35, 0.15, 1.]
    };
    let edge = [0.35, 0.17, 0.07, 1.];
    // Each north/south board has the same native walk support. The gaps
    // are seams on a dark structural backing, not new collision holes.
    boxy(
        mesh,
        [
            west,
            west + 16. * u,
            base - 0.15 * u,
            base - 0.025 * u,
            north + 2. * u,
            north + 10. * u,
        ],
        edge,
    );
    for i in 0..16 {
        let x = west + i as f32 * u;
        boxy(
            mesh,
            [
                x + 0.022 * u,
                x + 0.978 * u,
                base - 0.10 * u,
                base,
                north + 2. * u,
                north + 10. * u,
            ],
            tint(plank, 0.94 + 0.035 * (i % 4) as f32),
        );
    }
    for z in [north + 1.3 * u, north + 10.7 * u] {
        let a = Vec3::new(west + 0.11 * u, base, z);
        let b = Vec3::new(west + 15.89 * u, base, z);
        rail(mesh, a, b, u * 1.12, snow);
        for j in 0..7 {
            let x = west + (0.2 + j as f32 * 2.2) * u;
            let p = Vec3::new(x, base + 0.20 * u, z);
            let q = p + Vec3::new(1.7 * u, 0.67 * u, 0.);
            curved_tube(mesh, &[p, q], 0.065 * u, 0.065 * u, edge);
        }
    }
    // Discrete pilings below the span preserve the visible open drain.
    for x in [west + 4. * u, west + 12. * u] {
        for z in [north + 2.35 * u, north + 9.65 * u] {
            boxy(
                mesh,
                [
                    x - 0.20 * u,
                    x + 0.20 * u,
                    base - 0.65 * u,
                    base - 0.05 * u,
                    z - 0.22 * u,
                    z + 0.22 * u,
                ],
                edge,
            );
        }
    }
}


/// Append before generic trees. The original plot identities and full
/// native footprint must still match; no inference from palette/collision.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
    reserved: &[bool],
) {
    if cells.len() != claimed.len()
        || cells.len() != reserved.len()
        || cells.len() != g.width * g.height
    {
        return;
    }
    farm_props::append(mesh, frame, cells, g, claimed, reserved);
    let park: HashMap<_, _> = cells
        .iter()
        .enumerate()
        .filter(|(_, t)| owner(frame, t) == PARK)
        .map(|(i, t)| (local(frame, t), i))
        .collect();
    let farm: HashMap<_, _> = cells
        .iter()
        .enumerate()
        .filter(|(_, t)| owner(frame, t) == FARM)
        .map(|(i, t)| (local(frame, t), i))
        .collect();
    let free = |i: usize, claimed: &[bool]| !reserved[i] && !claimed[i];
    let ordered = |map: &HashMap<IVec2, usize>| {
        let mut points = map.iter().map(|(&p, &i)| (p, i)).collect::<Vec<_>>();
        points.sort_by_key(|(p, _)| (p.y, p.x));
        points
    };
    for (p, i) in ordered(&farm) {
        let t = cells[i];
        if !field(&t.source)
            || t.priority
            || !free(i, claimed)
            || mesh.authored_cells[i].is_some()
            || ((56..=71).contains(&p.x) && (44..=55).contains(&p.y))
        {
            continue;
        }
        let soil = t.source.tile_index == 0x11;
        let edges = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X].map(|off| {
            (p.x >= 64) != ((p + off).x >= 64)
                || farm.get(&(p + off)).is_some_and(|j| {
                    let source = &cells[*j].source;
                    !field(source) || soil != (source.tile_index == 0x11)
                })
        });
        let b = g.bounds(i % g.width, i / g.width);
        let bounds = [b.0, b.1, b.2, b.3];
        let base = mesh.footing_heights[i];
        let winter = snow(frame, FARM, p);
        furrow(&mut mesh.solid, bounds, p, base, winter, soil, edges);
        if soil {
            field_rows::sow(&mut mesh.solid, bounds, p, base, winter, edges);
        }
        claimed[i] = true;
        mesh.authored_cells[i] = Some("northstar/prairie-furrow");
    }
    let bridge_start = IVec2::new(56, 44);
    if let Some(&origin) = farm.get(&bridge_start) {
        let complete = (0..192)
            .map(|j| bridge_start + IVec2::new(j % 16, j / 16))
            .map(|p| {
                farm.get(&p).copied().filter(|&i| {
                    free(i, claimed)
                        && mesh.authored_cells[i].is_none()
                        && crossing_source(p.x, p.y, &cells[i].source)
                })
            })
            .collect::<Option<Vec<_>>>();
        if let Some(plot) = complete {
            let base = mesh.footing_heights[plot[2 * 16]];
            if (2..10).all(|row| {
                (0..16).all(|col| (mesh.footing_heights[plot[row * 16 + col]] - base).abs() < 0.001)
            }) {
                let (w, _, n, _) = g.bounds(origin % g.width, origin / g.width);
                timber_crossing(
                    &mut mesh.solid,
                    w,
                    n,
                    base,
                    g.tile_width.min(g.tile_height),
                    snow(frame, FARM, bridge_start),
                );
                for i in plot {
                    claimed[i] = true;
                    mesh.authored_cells[i] = Some("northstar/prairie-timber-crossing");
                }
            }
        }
    }
    // The exact native R4 park route has a 5-block bridge deck and
    // two 4x4 compass tiles. Finish the authentic source plots before the
    // generic limestone pass can flatten the wood and bronze into sand.
    let complete_walk = |start: IVec2, w: i32, h: i32| {
        (0..w * h).all(|j| {
            park.get(&(start + IVec2::new(j % w, j / w)))
                .is_some_and(|i| {
                    park_walk_source(&cells[*i].source)
                        && !cells[*i].priority
                        && free(*i, claimed)
                        && mesh.authored_cells[*i].is_none()
                        && mesh.footing_heights[*i].abs() < 0.001
                })
        })
    };
    let deck = complete_walk(IVec2::new(48, 36), 20, 4);
    let west = complete_walk(IVec2::new(44, 36), 4, 4);
    let east = complete_walk(IVec2::new(68, 36), 4, 4);
    if !park.is_empty() && std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some() {
        eprintln!(
            "northstar formal park native path: bridge={deck} west-compass={west} east-compass={east}"
        );
    }
    for (p, i) in ordered(&park) {
        let source = &cells[i].source;
        if free(i, claimed)
            && mesh.authored_cells[i].is_none()
            && park_garden::append(mesh, frame, source, g, p, i)
        {
            claimed[i] = true;
            continue;
        }
        // Each end of the bridge shares a block with the ornamental
        // railing. Both rows of the authenticated FLOOR half are dressed
        // stone, including the edge with the original drawing priority.
        let landing = matches!(p.x, 48..=51 | 64..=67)
            && matches!((source.metatile_id, p.y), (0x40, 34..=35) | (0x43, 40..=41));
        if !park_dressed_walk(source)
            || (!landing && (cells[i].priority || mesh.footing_heights[i].abs() > 0.001))
            || !free(i, claimed)
            || mesh.authored_cells[i].is_some()
        {
            continue;
        }
        let b: [f32; 4] = g.bounds(i % g.width, i / g.width).into();
        let snowy = snow(frame, PARK, p);
        let on_row = (36..40).contains(&p.y);
        let label = if on_row && (44..48).contains(&p.x) && west {
            super::new_bark::minnesota_mosaic::Inlay::compass_section(
                &mut mesh.solid,
                b,
                p.x - 46,
                p.y - 38,
                snowy,
            );
            "northstar/park-compass"
        } else if on_row && (68..72).contains(&p.x) && east {
            super::new_bark::minnesota_mosaic::Inlay::compass_section(
                &mut mesh.solid,
                b,
                p.x - 70,
                p.y - 38,
                snowy,
            );
            "northstar/park-compass"
        } else if on_row && (48..68).contains(&p.x) && deck {
            park_board(&mut mesh.solid, b, p, snowy);
            "northstar/park-boardwalk"
        } else if on_row && (44..72).contains(&p.x) {
            // Do not paint half of an incomplete landmark or cross an
            // authored actor/warp/prop reservation.
            continue;
        } else if (((48..52).contains(&p.x) || (64..68).contains(&p.x)) && (20..24).contains(&p.y))
            || (on_row && ((8..12).contains(&p.x) || (100..104).contains(&p.x)))
        {
            // The two tiny original fishing piers and directional stone
            // arrows retain their own source drawing.
            continue;
        } else {
            let first = mesh.solid.positions.len();
            park_ashlar(&mut mesh.solid, b, p, snowy);
            // Dressed park limestone, not a borrowed cliff-rock relief map.
            // The same paver pigment chart already serves the southern
            // parterre paths; use continuous real source-space coordinates.
            for (position, uv) in mesh.solid.positions[first..].iter().zip(&mut mesh.solid.uvs[first..]) {
                *uv=[66000.+p.x as f32+(position[0]-b[0])/g.tile_width,
                    -80000.+p.y as f32+(position[2]-b[2])/g.tile_height];
            }
            "northstar/park-ashlar"
        };
        claimed[i] = true;
        mesh.authored_cells[i] = Some(label);
    }
    // Source-owned low turf is geometry, not the bright green authored 2D
    // atlas tile stretched across a world-space terrace. Do not wait for
    // generic donor inference, which misses the canonical park alias.
    super::new_bark::append_formal_park_lawns(mesh,frame,cells,g,claimed,reserved);
    let full = |p: IVec2| {
        p!=IVec2::new(24,56) // native old oak at (block 6,14)
        && (0..16).all(|j| park.get(&(p+IVec2::new(j%4,j/4))).is_some_and(|i| {
            let s=&cells[*i].source;
            hedge_cell(s)&&s.subtile_column==j as u8%4&&s.subtile_row==j as u8/4
        }))
    };
    for (p, i) in ordered(&park) {
        if p.x.rem_euclid(4) != 0 || p.y.rem_euclid(4) != 0 || !full(p) {
            continue;
        }
        let plot = (0..16)
            .map(|j| park[&(p + IVec2::new(j % 4, j / 4))])
            .collect::<Vec<_>>();
        if plot
            .iter()
            .any(|&j| !free(j, claimed) || mesh.authored_cells[j].is_some())
        {
            continue;
        }
        let exposed = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X].map(|d| !full(p + 4 * d));
        let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
        hedges(
            &mut mesh.solid,
            [w, w + 4. * g.tile_width, n, n + 4. * g.tile_height],
            exposed,
            snow(frame, PARK, p),
            p,
        );
        for j in plot {
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/rose-parterre");
        }
    }
    // 0x6d..72 are the custom southern mixed rose/FLOOR quadrants,
    // not original whole-block hedge plots. Their exact source draws
    // require real low planted strips and unchanged limestone paths.
    park_parterre::append(mesh,frame,cells,g,&park,claimed,reserved);
    // Three native 4x4 water blocks wide, two deep. The 2D spoon artwork
    // overlays this pond only. Place the sculpture exactly in the lower pool.
    let start = IVec2::new(52, 44);
    if let Some(&i) = park.get(&start)
        && (0..96).all(|j| {
            park.get(&(start + IVec2::new(j % 12, j / 12)))
                .is_some_and(|i| {
                    let s = &cells[*i].source;
                    (park_source(s)
                        || matches!(
                            s.tileset_id.as_ref(),
                            "mn_live_ice" | "mn_live_ice_hole" | "mn_live_water"
                        ))
                        && s.metatile_id == 7
                        && s.tile_index == 0x14
                })
        })
    {
        let (w, _, n, _) = g.bounds(i % g.width, i / g.width);
        let u = g.tile_height.min(g.tile_width);
        let winter = snow(frame, PARK, start);
        let sculpture_start = mesh.solid.uvs.len();
        sculpture(
            &mut mesh.solid,
            Vec3::new(w + 0.3 * u, -0.08 * u, n + 3.8 * u),
            u,
            winter,
        );
        for uv in &mut mesh.solid.uvs[sculpture_start..] {
            if !super::park_basin::sculpture_owned(*uv) {
                *uv=super::park_basin::SCULPTURE;
            }
        }
        let rail_start=mesh.solid.uvs.len();
        for (i,[a,b]) in CHERRY_RAILS.into_iter().enumerate() {
            let position=|p:[f32;2]|Vec3::new(w+p[0]*u,0.,n+p[1]*u);
            cherry_rail(&mut mesh.solid,position(a),position(b),u,winter,i==2);
        }
        mesh.solid.uvs[rail_start..].fill(super::park_basin::CHERRY_RAIL_TAG);
        // The basin seats the sculpture and the railing independently.
        // Keep the full assemblies rigid until that pass. Otherwise every
        // post and beam bends to follow the submerged shore underneath.
        mesh.rigid_buildings.push(super::rigid_buildings::Building {
            vertices: sculpture_start..mesh.solid.positions.len(),
            doorway: Vec2::new(w, n),
        });
    }
}

// Exact native 2603 R4 pack: flanking blocks 0x40/43 and the three
// central 0x46/47 blocks have the same two gold rail glyph rows, in
// opposite phases. Only the exact glyph and row match authorizes a
// coping replacement; decorative gold elsewhere retains its native art.
fn gold_coping_source(s: &VisualTileSource) -> bool {
    if !park_source(s) || s.subtile_column >= 4 || s.subtile_row >= 4 {
        return false;
    }
    let row = match s.metatile_id {
        0x43 | 0x46 if s.subtile_row >= 2 => s.subtile_row - 2,
        0x40 | 0x47 if s.subtile_row < 2 => s.subtile_row,
        _ => return false,
    };
    s.tile_index == 0x23 + u16::from(row) * 16 + u16::from(s.subtile_column % 2)
}

// This is the non-liquid shoreline outline from actual pack metatiles.
// Glyph 0x14 remains native live water and is handled by the basin fitter.
fn blue_coping_source(s: &VisualTileSource) -> bool {
    if !park_source(s) || s.tile_index != 0x15 || s.subtile_column >= 4 || s.subtile_row >= 4 {
        return false;
    }
    let (x, y) = (s.subtile_column, s.subtile_row);
    match s.metatile_id {
        0x08 => match y {
            0 => x > 0,
            1 => x < 2,
            _ => x == 0,
        },
        0x09 => match y {
            0 => x < 3,
            1 => x > 1,
            _ => x == 3,
        },
        0x0c => match y {
            0 | 1 => x == 0,
            2 => x < 2,
            _ => x > 0,
        },
        0x0d => match y {
            0 | 1 => x == 3,
            2 => x > 1,
            _ => x < 3,
        },
        0x41 => x == 0,
        0x42 => x == 3,
        0x44 => y == 0,
        0x45 => y == 3,
        _ => false,
    }
}
fn basin_footprint(p: IVec2) -> bool {
    (48..68).contains(&p.x) && ((12..36).contains(&p.y) || (40..56).contains(&p.y))
}
fn boundary_ring(p: IVec2) -> bool {
    if !(46..70).contains(&p.x) || !((10..37).contains(&p.y) || (39..58).contains(&p.y)) {
        return false;
    }
    p.x < 50
        || p.x >= 66
        || p.y < 15
        || (31..37).contains(&p.y)
        || (39..45).contains(&p.y)
        || p.y >= 52
}
fn native_pool_cell(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    owner(frame, t) == PARK
        && basin_footprint(local(frame, t))
        && (blue_coping_source(&t.source)
            || gold_coping_source(&t.source)
            || (t.source.tile_index == 0x14
                && matches!(t.source.metatile_id, 7 | 8 | 9 | 0x0c | 0x0d | 0x40..=0x47)
                && (park_source(&t.source)
                    || matches!(
                        t.source.tileset_id.as_ref(),
                        "mn_live_water" | "mn_live_ice" | "mn_live_ice_hole"
                    ))))
}
fn adjacent_basin(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    i: usize,
) -> bool {
    if owner(frame, cells[i]) != PARK || !boundary_ring(local(frame, cells[i])) {
        return false;
    }
    let (x, z) = (i % g.width, i / g.width);
    for dz in -1..=1 {
        for dx in -1..=1 {
            let (cx, cz) = (x as isize + dx, z as isize + dz);
            if cx >= 0
                && cz >= 0
                && cx < g.width as isize
                && cz < g.height as isize
                && native_pool_cell(frame, cells[cz as usize * g.width + cx as usize])
            {
                return true;
            }
        }
    }
    false
}

// Only ornamental source cells whose raw collision is WALL. Block 40/43's
// other half remains the actual FLOOR, including the public boardwalk.
pub(super) fn blocked_coping(frame: &VisualWorldFrame, t: &VisualTile) -> bool {
    let p = local(frame, t);
    if owner(frame, t) != PARK || !basin_footprint(p) || !park_source(&t.source) {
        return false;
    }
    let s = &t.source;
    let (bx, bz) = (p.x.div_euclid(4), p.y.div_euclid(4));
    if [s.subtile_column, s.subtile_row] != [p.x.rem_euclid(4) as u8, p.y.rem_euclid(4) as u8] {
        return false;
    }
    let expected = match (bx, bz) {
        (12, 3) => 0x08,
        (16, 3) => 0x09,
        (13..=15, 3) => 0x44,
        (12, 4..=7 | 11..=12) => 0x41,
        (16, 4..=7 | 11..=12) => 0x42,
        (12 | 16, 8) => 0x40,
        (13..=15, 8) => 0x46,
        (12 | 16, 10) => 0x43,
        (13..=15, 10) => 0x47,
        (12, 13) => 0x0c,
        (16, 13) => 0x0d,
        (13..=15, 13) => 0x45,
        _ => return false,
    };
    s.metatile_id == expected
        && (gold_coping_source(s)
            || blue_coping_source(s)
            || (s.tile_index == 0
                && matches!(
                    (expected, s.subtile_column, s.subtile_row),
                    (8, 0, 0) | (9, 3, 0) | (0x0c, 0, 3) | (0x0d, 3, 3)
                )))
}
/// Preserve any face extending into a neighboring real movement lane.
fn contained_coping(points: [Vec3; 3], g: &GridGeometry, mask: &[bool]) -> bool {
    let unit = g.tile_width.min(g.tile_height);
    let p = (points[0] + points[1] + points[2]) / 3.;
    let inside = |x: f32, z: f32| {
        [-1., 0., 1.].into_iter().any(|dx| {
            [-1., 0., 1.].into_iter().any(|dz| {
                super::new_bark::cell_at(g, x + dx * unit * 0.0004, z + dz * unit * 0.0004)
                    .is_some_and(|i| mask.get(i) == Some(&true))
            })
        })
    };
    let inset = |v: Vec3| v.lerp(p, 0.0003);
    points
        .into_iter()
        .chain([
            (points[0] + points[1]) * 0.5,
            (points[1] + points[2]) * 0.5,
            (points[2] + points[0]) * 0.5,
            p,
        ])
        .map(inset)
        .all(|v| inside(v.x, v.z))
        && points
            .iter()
            .all(|v| (v.x - p.x).abs() < unit * 2.1 && (v.z - p.z).abs() < unit * 2.1)
}
fn low_coping(points: [Vec3; 3], base: f32, unit: f32) -> [Vec3; 3] {
    points.map(|p| p.with_y(p.y.clamp(base - unit * 0.16, base - unit * 0.015)))
}
fn cap_coping(
    mesh: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    mask: &[bool],
    plaza: f32,
) {
    let unit = g.tile_width.min(g.tile_height);
    let cap = plaza + unit * 0.035;
    for (i, &matched) in mask.iter().enumerate() {
        if !matched {
            continue;
        }
        let t = cells[i];
        let p = local(frame, t);
        let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
        let snowy = snow(frame, PARK, p);
        let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
        // Continuous dressed coping top, entirely inside original blocked
        // land; the actual wet and walking support planes stay unchanged.
        let a = Vec3::new(w, cap, n);
        let b = Vec3::new(w, cap, s);
        let c = Vec3::new(e, cap, s);
        let d = Vec3::new(e, cap, n);
        limestone_courses(mesh, [a, b, c], g, origin, snowy);
        limestone_courses(mesh, [a, c, d], g, origin, snowy);
        for (dx, dz, v, q) in [(-1, 0, b, a), (1, 0, d, c), (0, -1, a, d), (0, 1, c, b)] {
            let (x, z) = ((i % g.width) as isize + dx, (i / g.width) as isize + dz);
            if x < 0 || z < 0 || x >= g.width as isize || z >= g.height as isize {
                continue;
            }
            if mask[z as usize * g.width + x as usize] {
                continue;
            }
            let low = plaza - unit * 0.16;
            limestone_courses(mesh, [v, q, q.with_y(low)], g, origin, false);
            limestone_courses(mesh, [v, q.with_y(low), v.with_y(low)], g, origin, false);
        }
    }
}

pub(super) fn clip_course(
    poly: &[Vec3],
    project: impl Fn(Vec3) -> f32,
    edge: f32,
    above: bool,
) -> Vec<Vec3> {
    if poly.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut previous = *poly.last().unwrap();
    let mut pv = project(previous) - edge;
    for &p in poly {
        let v = project(p) - edge;
        if (pv >= 0.) != (v >= 0.) {
            let t = (pv / (pv - v)).clamp(0., 1.);
            let q = previous.lerp(p, t);
            // Only the geometric plane is clipped; the source triangle
            // boundary never generates a new mortar joint or diagonal seam.
            out.push(q);
        }
        if if above { v >= 0. } else { v <= 0. } {
            out.push(p);
        }
        previous = p;
        pv = v;
    }
    out
}
fn stone_poly(
    mesh: &mut SurfaceMeshData,
    poly: &[Vec3],
    n: Vec3,
    lift: f32,
    color: Vec3,
    g: &GridGeometry,
    origin: [i32; 2],
) {
    if poly.len() < 3 {
        return;
    }
    for j in 1..poly.len() - 1 {
        let points = [poly[0], poly[j], poly[j + 1]];
        if (points[1] - points[0])
            .cross(points[2] - points[0])
            .length_squared()
            < 1e-8
        {
            continue;
        }
        let base = mesh.positions.len() as u32;
        for p in points {
            let p = (p + n * lift).to_array();
            mesh.positions.push(p);
            mesh.normals.push(n.to_array());
            mesh.uvs
                .push(super::new_bark::ledge_finish::cliff_material_uv(
                    p, g, origin,
                ));
            mesh.colors.push([color.x, color.y, color.z, 1.]);
        }
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
}
fn limestone_courses(
    mesh: &mut SurfaceMeshData,
    points: [Vec3; 3],
    g: &GridGeometry,
    origin: [i32; 2],
    snow: bool,
) {
    let n = (points[1] - points[0])
        .cross(points[2] - points[0])
        .normalize_or_zero();
    if n.length_squared() < 0.5 {
        return;
    }
    let unit = g.tile_width.min(g.tile_height);
    let cap = n.y.abs() > 0.72;
    let horizontal_x = cap || n.z.abs() > n.x.abs();
    let proj_x = |p: Vec3| {
        if horizontal_x {
            (p.x - g.origin_x) / unit + origin[0] as f32
        } else {
            (p.z - g.origin_z) / unit + origin[1] as f32
        }
    };
    let proj_y = |p: Vec3| {
        if cap {
            (p.z - g.origin_z) / unit + origin[1] as f32
        } else {
            p.y / unit
        }
    };
    let mortar = if snow && cap {
        Vec3::new(0.63, 0.73, 0.79)
    } else {
        Vec3::new(0.28, 0.29, 0.26)
    };
    let stone = if snow && cap {
        Vec3::new(0.80, 0.88, 0.93)
    } else if cap {
        Vec3::new(0.65, 0.61, 0.52)
    } else {
        Vec3::new(0.47, 0.45, 0.38)
    };
    stone_poly(mesh, &points, n, 0., mortar, g, origin);
    let step_x = if cap { 1.4 } else { 1.2 };
    let step_y = if cap { 0.94 } else { 0.48 };
    let min_y = points
        .iter()
        .map(|&p| proj_y(p))
        .fold(f32::INFINITY, f32::min);
    let max_y = points
        .iter()
        .map(|&p| proj_y(p))
        .fold(f32::NEG_INFINITY, f32::max);
    for row in (min_y / step_y).floor() as i32..=(max_y / step_y).floor() as i32 {
        let y = row as f32 * step_y;
        let offset = if row.rem_euclid(2) == 0 {
            0.
        } else {
            step_x * 0.5
        };
        let min_x = points
            .iter()
            .map(|&p| proj_x(p))
            .fold(f32::INFINITY, f32::min);
        let max_x = points
            .iter()
            .map(|&p| proj_x(p))
            .fold(f32::NEG_INFINITY, f32::max);
        for col in
            ((min_x - offset) / step_x).floor() as i32..=((max_x - offset) / step_x).floor() as i32
        {
            let x = col as f32 * step_x + offset;
            let tone = 0.93
                + ((row.wrapping_mul(79) ^ col.wrapping_mul(37)).rem_euclid(13) as f32) * 0.012;
            // Two nested rectangular stone courses produce a real small
            // chamfered relief. The dark mortar backing is the original
            // source face, and all edges are clipped to that exact hull.
            for (gap, lift, mul) in [(0.024, 0.007, 0.80), (0.055, 0.022, 1.0)] {
                let q = clip_course(&points, &proj_x, x + gap, true);
                let q = clip_course(&q, &proj_x, x + step_x - gap, false);
                let q = clip_course(&q, &proj_y, y + gap, true);
                let q = clip_course(&q, &proj_y, y + step_y - gap, false);
                stone_poly(mesh, &q, n, lift * unit, stone * (tone * mul), g, origin);
            }
        }
    }
}
fn steep_bank(points: [Vec3; 3], unit: f32) -> bool {
    let n = (points[1] - points[0])
        .cross(points[2] - points[0])
        .normalize_or_zero();
    let rise = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max)
        - points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let width = [
        points[0] - points[1],
        points[1] - points[2],
        points[2] - points[0],
    ]
    .into_iter()
    .map(|p| p.with_y(0.).length())
    .fold(0., f32::max);
    n.length_squared() > 0.5 && n.y.abs() < 0.82 && rise > unit * 0.21 && width > unit * 0.42
}
fn convert_coping(
    source: &mut SurfaceMeshData,
    solid: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    mask: &[bool],
    custom: &[bool],
    plaza: f32,
) -> usize {
    let mut preserve = Vec::with_capacity(source.indices.len());
    let mut replaced = 0;
    for triangle in source.indices.chunks_exact(3) {
        let ids = [
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        ];
        let points = ids.map(|i| Vec3::from_array(source.positions[i]));
        let sample = super::new_bark::sampled_cell(&ids.map(|i| source.uvs[i]), g);
        let Some(i) = sample.filter(|&i| i < cells.len()) else {
            preserve.extend_from_slice(triangle);
            continue;
        };
        let t = cells[i];
        let exact = owner(frame, t) == PARK
            && !custom[i]
            && basin_footprint(local(frame, t))
            && (gold_coping_source(&t.source) || blue_coping_source(&t.source));
        // Liquid 0x14 is strictly reserved to the basin pass.
        let ramp = !custom[i] && t.source.tile_index != 0x14
            && steep_bank(points, g.tile_height)
            && adjacent_basin(frame, cells, g, i);
        if !exact && !ramp {
            preserve.extend_from_slice(triangle);
            continue;
        }
        let origin = frame.scenery_grid_origin_at(t.column, t.row).to_array();
        let points = if contained_coping(points, g, mask) {
            low_coping(points, plaza, g.tile_width.min(g.tile_height))
        } else {
            points
        };
        limestone_courses(solid, points, g, origin, snow(frame, PARK, local(frame, t)));
        replaced += 1;
    }
    source.indices = preserve;
    replaced
}
fn convert_solid_ramps(
    mesh: &mut SurfaceMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    mask: &[bool],
    custom: &[bool],
    plaza: f32,
) -> usize {
    let indices = std::mem::take(&mut mesh.indices);
    let mut preserve = Vec::with_capacity(indices.len());
    let mut replaced = 0;
    for tri in indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let points = ids.map(|i| Vec3::from_array(mesh.positions[i]));
        let middle = (points[0] + points[1] + points[2]) / 3.;
        let i = super::new_bark::cell_at(g, middle.x, middle.z);
        // Existing rails, the Spoonbridge, props and tree trunks are not
        // broad sloping grass surfaces. Limit conversion to terrain-sized
        // green slopes at the authenticated basin edge.
        let green = ids.iter().all(|&i| {
            let c = mesh.colors[i];
            c[1] > c[0] * 1.045 && c[1] > c[2] * 1.08
        });
        if let Some(i) = i.filter(|&i| i < cells.len())
            && !custom[i]
            && green
            && steep_bank(points, g.tile_height)
            && adjacent_basin(frame, cells, g, i)
        {
            let t = cells[i];
            let points = if contained_coping(points, g, mask) {
                low_coping(points, plaza, g.tile_width.min(g.tile_height))
            } else {
                points
            };
            limestone_courses(
                mesh,
                points,
                g,
                frame.scenery_grid_origin_at(t.column, t.row).to_array(),
                snow(frame, PARK, local(frame, t)),
            );
            replaced += 1;
        } else {
            preserve.extend_from_slice(tri);
        }
    }
    preserve.append(&mut mesh.indices);
    mesh.indices = preserve;
    replaced
}
pub(in crate::mesh) fn finish_park_coping(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> usize {
    if frame.map_id.as_ref() != PARK || cells.len() != g.width * g.height {
        return 0;
    }
    let mask = cells
        .iter()
        .enumerate()
        .map(|(i,t)| blocked_coping(frame, t) && mesh.authored_cells.get(i).copied().flatten()!=Some(super::park_basin::CHERRY_LANDSCAPE) && mesh.authored_cells.get(i).copied().flatten()!=Some(super::park_basin::NORTH_POOL_LANDSCAPE))
        .collect::<Vec<_>>();
    let plaza = super::park_basin::plaza_level(frame, cells, mesh).unwrap_or(0.);
    let custom=cells.iter().enumerate().map(|(i,_)|mesh.authored_cells.get(i).copied().flatten()==Some(super::park_basin::CHERRY_LANDSCAPE)).collect::<Vec<_>>();
    let ramps = convert_solid_ramps(&mut mesh.solid, frame, cells, g, &mask, &custom, plaza);
    let faces = convert_coping(
        &mut mesh.textured,
        &mut mesh.solid,
        frame,
        cells,
        g,
        &mask,
        &custom,
        plaza,
    ) + convert_coping(
        &mut mesh.animated_textured,
        &mut mesh.solid,
        frame,
        cells,
        g,
        &mask,
        &custom,
        plaza,
    );
    cap_coping(&mut mesh.solid, frame, cells, g, &mask, plaza);
    park_balustrade::append(mesh, frame, cells, g, plaza);
    if std::env::var_os("CRYSTAL_RENDER_WATER_BANK_TRACE").is_some() {
        eprintln!(
            "northstar formal park limestone: {faces} atlas triangles, {ramps} planar grass triangles; low coping {} blocked cells at plaza {plaza}",
            mask.iter().filter(|&&v| v).count()
        );
    }
    ramps + faces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_coping_only_fits_exact_native_blocked_trim_and_keeps_the_datum() {
        use crate::mesh::tests::{frame, source_with_tile};
        let g = GridGeometry {
            width: 20,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        // Native bottom of upper pool (row 8), then real promenade (row 9).
        // The outer blocks 40 have WALL only on their north half.
        let mut f = frame(
            20,
            8,
            (0usize..160)
                .map(|i| {
                    let (x, z) = (i % 20, i / 20);
                    let b = if z < 4 {
                        if x / 4 == 0 || x / 4 == 4 { 0x40 } else { 0x46 }
                    } else {
                        1
                    };
                    let glyph = match b {
                        0x40 => [35, 36, 35, 36, 51, 52, 51, 52, 0, 22, 0, 22, 6, 0, 6, 0]
                            [(z % 4) * 4 + x % 4],
                        0x46 => [
                            20, 20, 20, 20, 20, 20, 20, 20, 35, 36, 35, 36, 51, 52, 51, 52,
                        ][(z % 4) * 4 + x % 4],
                        _ => [0, 22, 0, 22, 6, 0, 6, 0, 0, 22, 0, 22, 6, 0, 6, 0]
                            [(z % 4) * 4 + x % 4],
                    };
                    let mut source = source_with_tile(b, (x % 4) as u8, (z % 4) as u8, glyph);
                    source.tileset_id = "mn_river_park".into();
                    source
                })
                .collect(),
        );
        f.map_id = PARK.into();
        f.grid_origin = IVec2::new(48, 32);
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let mask = cells
            .iter()
            .map(|t| blocked_coping(&f, t))
            .collect::<Vec<_>>();
        assert_eq!(mask.iter().filter(|&&v| v).count(), 40);
        assert!(mask[0] && !mask[4] && !mask[40] && mask[44]);
        assert!(mask[80..].iter().all(|v| !*v));
        let high = [
            Vec3::new(0., 15., 0.),
            Vec3::new(0., 3., 8.),
            Vec3::new(8., 12., 8.),
        ];
        assert!(contained_coping(high, &g, &mask));
        let outside = [high[0], high[1], Vec3::new(40., 12., 24.)];
        assert!(!contained_coping(outside, &g, &mask));
        let low = low_coping(high, 0., 8.);
        for (old, new) in high.into_iter().zip(low) {
            assert_eq!([old.x, old.z], [new.x, new.z]);
            assert!(new.y <= 0. && new.y >= -1.28);
        }
        let mut mesh = TerrainMeshData {
            footing_heights: vec![0.; 160],
            ..Default::default()
        };
        cap_coping(&mut mesh.solid, &f, &cells, &g, &mask, 0.);
        assert!(!mesh.solid.positions.is_empty());
        assert!(
            mesh.solid
                .positions
                .iter()
                .all(|p| p[1] > -1.5 && p[1] < 0.5)
        );
        assert!(mesh.footing_heights.iter().all(|&h| h == 0.));
        for face in mesh.solid.indices.chunks_exact(3) {
            let q = face.iter().fold(Vec3::ZERO, |v, &i| {
                v + Vec3::from_array(mesh.solid.positions[i as usize])
            }) / 3.;
            // Relief may overhang a face by <0.022U but never spans a second cell.
            assert!((-0.18..128.18).contains(&q.x) || (128.0..160.18).contains(&q.x));
            assert!(q.z >= -0.18 && q.z <= 32.18);
        }
    }

    #[test]
    fn gold_rail_conversion_requires_the_actual_source_recipe() {
        for (metatile, first) in [(0x40, 0), (0x43, 2), (0x46, 2), (0x47, 0)] {
            for y in 0..4 {
                for x in 0..4 {
                    let s = VisualTileSource {
                        tileset_id: "mn_river_park".into(),
                        metatile_id: metatile,
                        tile_index: if y >= first && y < first + 2 {
                            0x23 + 16 * u16::from(y - first) + u16::from(x % 2)
                        } else {
                            0x14
                        },
                        subtile_column: x,
                        subtile_row: y,
                    };
                    assert_eq!(gold_coping_source(&s), y >= first && y < first + 2);
                    let mut altered = s.clone();
                    altered.tile_index = 0x14;
                    assert!(!gold_coping_source(&altered));
                    altered = s.clone();
                    altered.metatile_id = 1;
                    assert!(!gold_coping_source(&altered));
                }
            }
        }
    }

    #[test]
    fn original_park_blue_outline_is_not_a_water_surface() {
        for (id, rows) in [
            (8, [0b1110, 0b0011, 0b0001, 0b0001]),
            (9, [0b0111, 0b1100, 0b1000, 0b1000]),
            (0x0c, [1, 1, 3, 14]),
            (0x0d, [8, 8, 12, 7]),
            (0x41, [1; 4]),
            (0x42, [8; 4]),
            (0x44, [15, 0, 0, 0]),
            (0x45, [0, 0, 0, 15]),
        ] {
            for y in 0..4 {
                for x in 0..4 {
                    let s = VisualTileSource {
                        tileset_id: "mn_river_park".into(),
                        metatile_id: id,
                        tile_index: 0x15,
                        subtile_column: x,
                        subtile_row: y,
                    };
                    assert_eq!(blue_coping_source(&s), rows[y as usize] & (1 << x) != 0);
                    let mut live = s;
                    live.tile_index = 0x14;
                    assert!(!blue_coping_source(&live));
                }
            }
        }
    }
    #[test]
    fn limestone_courses_keep_the_exact_trim_footprint_and_real_relief() {
        let mut mesh = SurfaceMeshData::default();
        let grid = GridGeometry {
            width: 1,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        limestone_courses(
            &mut mesh,
            [Vec3::ZERO, Vec3::Z * 8., Vec3::X * 8.],
            &grid,
            [48, 36],
            false,
        );
        assert!(
            mesh.positions
                .iter()
                .all(|p| p[0] >= -0.001 && p[2] >= -0.001 && p[0] + p[2] <= 8.001)
        );
        assert!(mesh.positions.iter().any(|p| p[1] > 0.10));
        assert!(mesh.positions.iter().all(|p| p[1] < 0.18));
        assert!(mesh.indices.len() > 9);
    }

    #[test]
    fn exact_native_park_source_claims_only_hedges_and_keeps_oak_and_pool() {
        use bevy::prelude::{Handle, UVec2, Vec2};
        let w = 112;
        let h = 72;
        let mut frame = VisualWorldFrame::default();
        frame.map_id = PARK.into();
        frame.grid_size = UVec2::new(w, h);
        frame.tile_size = Vec2::splat(8.);
        frame.snow_ground = Some(false);
        frame.tiles = (0..h)
            .flat_map(|y| {
                (0..w).map(move |x| {
                    let park_hedge = (x / 4 == 3 || x / 4 == 4) && y / 4 == 1;
                    let oak = x / 4 == 6 && y / 4 == 14;
                    let pool = (52..64).contains(&x) && (44..52).contains(&y);
                    let bridge = (44..72).contains(&x) && (36..40).contains(&y);
                    let (block, glyph) = if bridge {
                        (
                            1,
                            [0, 0x16, 0, 0x16, 6, 0, 6, 0, 0, 0x16, 0, 0x16, 6, 0, 6, 0]
                                [(y % 4 * 4 + x % 4) as usize],
                        )
                    } else if park_hedge || oak {
                        (6, 0x0c + x % 4 + 16 * (y % 4))
                    } else if pool {
                        (7, 0x14)
                    } else {
                        (2, 1)
                    };
                    VisualTile {
                        column: x,
                        row: y,
                        texture: Handle::default(),
                        animation_frames: None,
                        priority: false,
                        source: VisualTileSource {
                            tileset_id: "park".into(),
                            metatile_id: block as u16,
                            tile_index: glyph as u16,
                            subtile_column: (x % 4) as u8,
                            subtile_row: (y % 4) as u8,
                        },
                    }
                })
            })
            .collect();
        let count = (w * h) as usize;
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        let geometry = GridGeometry {
            width: w as usize,
            height: h as usize,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = TerrainMeshData {
            authored_cells: vec![None; count],
            footing_heights: vec![0.; count],
            ..Default::default()
        };
        let mut claimed = vec![false; count];
        append(
            &mut mesh,
            &frame,
            &cells,
            &geometry,
            &mut claimed,
            &vec![false; count],
        );
        assert_eq!(claimed.iter().filter(|&&v| v).count(), 32 + 112);
        assert_eq!(
            mesh.authored_cells[36 * w as usize + 44],
            Some("northstar/park-compass")
        );
        assert_eq!(
            mesh.authored_cells[36 * w as usize + 48],
            Some("northstar/park-boardwalk")
        );
        assert_eq!(
            mesh.authored_cells[36 * w as usize + 68],
            Some("northstar/park-compass")
        );
        assert!(
            !claimed[56 * w as usize + 24],
            "standalone oak belongs to old native canopy"
        );
        assert!(
            !claimed[44 * w as usize + 52],
            "sculpture leaves animated water ownership intact"
        );
        assert!(
            mesh.solid
                .positions
                .iter()
                .any(|p| p[0] > 52. * 8. && p[0] < 64. * 8. && p[1] > 24.),
            "actual volumetric cherry above lower pond"
        );
        assert!(mesh.footing_heights.iter().all(|h| *h == 0.));
    }

    #[test]
    fn canonical_park_alias_is_modeled_as_turf_at_the_existing_datum() {
        use bevy::prelude::{Handle,UVec2,Vec2};
        let mut frame=VisualWorldFrame::default();frame.map_id=PARK.into();frame.grid_size=UVec2::splat(4);frame.tile_size=Vec2::splat(8.);frame.snow_ground=Some(false);
        frame.tiles=(0..16).map(|i|VisualTile{column:i%4,row:i/4,texture:Handle::default(),animation_frames:None,priority:i==1,source:VisualTileSource{tileset_id:"park".into(),metatile_id:2,tile_index:if i==2{3}else{2},subtile_column:(i%4)as u8,subtile_row:(i/4)as u8}}).collect();
        let g=GridGeometry{width:4,height:4,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};let cells=frame.tiles.iter().collect::<Vec<_>>();
        let mut mesh=TerrainMeshData{footing_heights:vec![6.;16],authored_cells:vec![None;16],..Default::default()};mesh.authored_cells[3]=Some("authored/model");
        let mut claimed=vec![false;16];let reserved=vec![false;16];
        super::super::new_bark::append_formal_park_lawns(&mut mesh,&frame,&cells,&g,&mut claimed,&reserved);
        assert_eq!(claimed.iter().filter(|&&b|b).count(),13);assert!(!claimed[1]&&!claimed[2]&&!claimed[3]);assert_eq!(mesh.authored_cells[3],Some("authored/model"));assert_eq!(mesh.footing_heights,vec![6.;16]);
        assert!(mesh.solid.positions.iter().any(|p|p[1]>6.2));assert!(mesh.solid.positions.iter().all(|p|p[1]>=6.&&p[1]<8.));
    }
    #[test]
    fn formal_lawn_recognizes_the_real_two_lawn_glyphs_but_never_rose_or_water() {
        for bank in ["park","mn_river_park"] {
            for (block,glyph,expected_count) in [(2,2,16),(4,1,16),(5,1,12),(0x19,1,8)] {
                let mut count=0;
                for y in 0..4 {for x in 0..4 {let s=VisualTileSource{tileset_id:bank.into(),metatile_id:block,tile_index:glyph,subtile_column:x,subtile_row:y};if formal_lawn_source(&s){count+=1;}let mut other=s;other.tile_index=3;assert!(!formal_lawn_source(&other));}}
                assert_eq!(count,expected_count);
            }
            let mut s=VisualTileSource{tileset_id:bank.into(),metatile_id:0x67,tile_index:2,subtile_column:0,subtile_row:2};
            assert!(formal_lawn_source(&s));s.metatile_id=7;s.tile_index=0x14;assert!(!formal_lawn_source(&s));
            s.metatile_id=6;s.tile_index=1;assert!(!formal_lawn_source(&s));
        }
    }
    #[test]
    fn park_ashlar_and_boards_are_disjoint_level_native_floor() {
        let area = |m: &SurfaceMeshData| {
            m.indices
                .chunks_exact(3)
                .map(|ids| {
                    let [a, b, c] =
                        [ids[0], ids[1], ids[2]].map(|i| Vec3::from_array(m.positions[i as usize]));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f32>()
        };
        let bounds = [0., 8., 0., 8.];
        for snowy in [false, true] {
            for point in [
                IVec2::new(5, 8),
                IVec2::new(10, 36),
                IVec2::new(19, 39),
                IVec2::new(55, 37),
            ] {
                for draw in [
                    park_ashlar as fn(&mut SurfaceMeshData, [f32; 4], IVec2, bool),
                    park_board,
                ] {
                    let mut m = SurfaceMeshData::default();
                    draw(&mut m, bounds, point, snowy);
                    assert!(
                        (area(&m) - 64.).abs() < 0.025,
                        "whole original floor, no overlaps"
                    );
                    assert!(m.positions.iter().all(|p| p[1] == 0.
                        && (0.0..=8.0).contains(&p[0])
                        && (0.0..=8.0).contains(&p[2])));
                    if draw as usize == park_board as usize {
                        assert!(m.uvs.iter().any(|&uv|crate::scenery_finish::town_timber_coordinates(uv).is_some()));
                        assert!(m.uvs.iter().all(|&uv|uv==[0.;2] || crate::scenery_finish::town_timber_coordinates(uv).is_some()));
                    }
                }
            }
        }
        let mut source = VisualTileSource {
            tileset_id: "park".into(),
            metatile_id: 1,
            tile_index: 0x16,
            subtile_column: 1,
            subtile_row: 0,
        };
        assert!(park_walk_source(&source));
        source.tile_index = 0x14;
        assert!(!park_walk_source(&source));
        let mut mixed=VisualTileSource{tileset_id:"mn_river_park".into(),metatile_id:0x40,tile_index:0,subtile_column:0,subtile_row:2};
        assert!(park_dressed_walk(&mixed));mixed.subtile_row=0;assert!(!park_dressed_walk(&mixed));
        source.tile_index = 0x16;
        source.metatile_id = 7;
        assert!(!park_walk_source(&source));
    }

    #[test]
    fn timber_crossing_keeps_walk_surface_and_native_rail_signatures() {
        let mut source = VisualTileSource {
            tileset_id: "kanto".into(),
            metatile_id: 0x51,
            tile_index: 0x2a,
            subtile_column: 0,
            subtile_row: 0,
        };
        assert!(crossing_source(56, 44, &source));
        source.tile_index = 0x2b;
        assert!(!crossing_source(56, 44, &source));
        let mut m = SurfaceMeshData::default();
        timber_crossing(&mut m, 0., 0., 0., 8., false);
        assert!(
            m.positions
                .iter()
                .any(|p| p[1] == 0. && p[2] >= 16. && p[2] <= 80.)
        );
        assert!(m.positions.iter().all(|p| p.iter().all(|v| v.is_finite())));
        assert!(m.positions.iter().any(|p| p[1] < 0.));
    }

    #[test]
    fn crop_quadrants_do_not_invent_terrain() {
        let mut s = VisualTileSource {
            tileset_id: "mn_prairie_kanto".into(),
            metatile_id: 0x28,
            tile_index: 0x11,
            subtile_column: 0,
            subtile_row: 0,
        };
        assert!(!field(&s));
        s.subtile_column = 2;
        assert!(field(&s));
        s.metatile_id = 0x82;
        assert!(!field(&s));
        s.metatile_id = 0x28;
        s.tile_index = 0x14;
        assert!(!field(&s));
    }
    #[test]
    fn dimensional_park_remains_inside_block_and_pond() {
        let mut m = SurfaceMeshData::default();
        hedges(&mut m, [0., 32., 0., 32.], [true, false, true, true], false,IVec2::ZERO);
        assert!(m.positions.iter().all(|p| p.iter().all(|x| x.is_finite())
            && p[0] >= 0.
            && p[0] <= 32.
            && p[2] >= 0.
            && p[2] <= 32.));
        assert!(m.positions.iter().any(|p| p[1] > 4.));
        let mut s = SurfaceMeshData::default();
        sculpture(&mut s, Vec3::new(0., 0., 0.), 8., false);
        assert!(s.positions.iter().any(|p| p[1] > 24.));
        assert!(s.positions.iter().all(|p| p.iter().all(|x| x.is_finite())
            && p[0] >= 0.
            && p[0] < 96.
            && p[2].abs() < 16.));
    }
    #[test]
    fn furrows_join_at_world_phase_and_do_not_raise_support() {
        for snow in [false,true] {
            for soil in [false,true] {
                for x in [2,70] {
                    let mut m=SurfaceMeshData::default();
                    furrow(&mut m,[0.,8.,0.,8.],IVec2::new(x,0),0.,snow,soil,[false;4]);
                    let first=m.positions.len();
                    furrow(&mut m,[0.,8.,8.,16.],IVec2::new(x,1),0.,snow,soil,[false;4]);
                    for (i,p) in m.positions[..first].iter().enumerate().filter(|(_,p)|p[2]==8.) {
                        assert!(m.positions[first..].iter().enumerate().any(|(j,q)| {
                            q==p && m.colors[first+j]==m.colors[i]
                        }),"visible coordinate seam at {x} snow={snow} soil={soil}");
                    }
                    assert!(m.positions.iter().all(|v| v[1]>=0. && v[1]<=0.5));
                    if soil { assert!(m.positions.iter().any(|v|v[1]>0.13)); }
                }
            }
        }
    }
    #[test]
    fn harvested_straw_and_cultivated_soil_are_distinct_and_join_flush() {
        for snow in [false,true] {
            let mut m=SurfaceMeshData::default();
            furrow(&mut m,[0.,8.,0.,8.],IVec2::new(2,0),0.,snow,true,[false,false,true,false]);
            let split=m.positions.len();
            furrow(&mut m,[0.,8.,8.,16.],IVec2::new(2,1),0.,snow,false,[true,false,false,false]);
            assert!(m.positions.iter().filter(|v|v[2]==8.).all(|v|v[1]==0.));
            let soil_edge=m.positions[..split].iter().enumerate().find(|(_,p)|p[2]==8.).unwrap().0;
            let straw_edge=m.positions[split..].iter().position(|p|p[2]==8.).unwrap()+split;
            assert_eq!(m.colors[soil_edge],m.colors[straw_edge]);
            assert!(m.positions[..split].iter().any(|p|p[1]>0.11));
            assert!(m.positions[split..].iter().filter(|p|p[2]==8.).all(|p|p[1]==0.));
            assert!(m.positions.len()-split<=24,"cut straw must not cost as much as the grooves");
        }
    }
}
