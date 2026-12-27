use super::{GridGeometry, SurfaceMeshData, TerrainMeshData, append_quad_colors};
use bevy::prelude::{IVec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};
use std::{collections::HashMap, f32::consts::TAU};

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
fn ellipsoid(mesh: &mut SurfaceMeshData, center: Vec3, radius: Vec3, color: [f32; 4], n: usize) {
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

/// Gentle raised crop ridges use world-space phases. No elevation/support
/// or movement changes. Ends taper beside real tracks and encounter grass.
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
    let pale = if snow {
        [0.78, 0.86, 0.90, 1.]
    } else if soil {
        [0.55, 0.28, 0.095, 1.]
    } else {
        [0.73, 0.45, 0.17, 1.]
    };
    let (nx, nz) = if east { (4, 2) } else { (2, 4) };
    let vertex = |i: usize, j: usize| {
        let fx = i as f32 / nx as f32;
        let fz = j as f32 / nz as f32;
        let across = if east {
            point.x as f32 * 8. + fx * 8. + 2.
        } else {
            point.y as f32 * 8. + fz * 8.
        };
        let wave = 0.5 + 0.5 * (TAU * across / 10.).cos();
        let edge = |on: bool, v: f32| if on { (v * 4.).clamp(0., 1.) } else { 1. };
        let taper = edge(edges[0], fz)
            .min(edge(edges[1], 1. - fx))
            .min(edge(edges[2], 1. - fz))
            .min(edge(edges[3], fx));
        (
            Vec3::new(
                w + (e - w) * fx,
                base + unit * 0.075 * wave * taper,
                n + (s - n) * fz,
            ),
            tint(pale, 0.83 + 0.17 * wave),
        )
    };
    for i in 0..nx {
        for j in 0..nz {
            let q = [
                vertex(i, j),
                vertex(i, j + 1),
                vertex(i + 1, j + 1),
                vertex(i + 1, j),
            ];
            let p = q.map(|v| v.0);
            let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
            append_quad_colors(
                mesh,
                p.map(|v| v.to_array()),
                normal.to_array(),
                [[0.; 2]; 4],
                q.map(|v| v.1),
            );
        }
    }
}
fn hedges(mesh: &mut SurfaceMeshData, b: [f32; 4], exposed: [bool; 4], snow: bool) {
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
    flat(mesh, b, 0., turf);
    let [top, right, bottom, left] = exposed;
    let inset = |edge| if edge { 0.23 * u } else { 0. };
    let bounds = [
        w + inset(left),
        e - inset(right),
        n + inset(top),
        s - inset(bottom),
    ];
    let [a, b, c, d] = bounds;
    // Limestone perimeter is connected, not a grid of separate flower boxes.
    flat(mesh, bounds, 0.18 * u, stone);
    for (visible, bb) in [
        (top, [a, b, c, c + 0.22 * u]),
        (bottom, [a, b, d - 0.22 * u, d]),
        (left, [a, a + 0.22 * u, c, d]),
        (right, [b - 0.22 * u, b, c, d]),
    ] {
        if visible {
            boxy(mesh, [bb[0], bb[1], 0., 0.25 * u, bb[2], bb[3]], stone);
        }
    }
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
    // Spoonbridge: a bowed silver handle meets a wide, upward-tilted bowl,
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
        let edges = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X].map(|off| {
            (p.x >= 64) != ((p + off).x >= 64)
                || farm
                    .get(&(p + off))
                    .is_some_and(|j| !field(&cells[*j].source))
        });
        let b = g.bounds(i % g.width, i / g.width);
        furrow(
            &mut mesh.solid,
            [b.0, b.1, b.2, b.3],
            p,
            mesh.footing_heights[i],
            snow(frame, FARM, p),
            t.source.tile_index == 0x11,
            edges,
        );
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
        );
        for j in plot {
            claimed[j] = true;
            mesh.authored_cells[j] = Some("northstar/rose-parterre");
        }
    }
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
        sculpture(
            &mut mesh.solid,
            Vec3::new(w + 0.3 * u, -0.08 * u, n + 3.8 * u),
            u,
            winter,
        );
        for (a, b) in [
            (
                Vec3::new(w - 3. * u, 0., n - 1.5 * u),
                Vec3::new(w - 3. * u, 0., n + 9.5 * u),
            ),
            (
                Vec3::new(w + 14.5 * u, 0., n - 1.5 * u),
                Vec3::new(w + 14.5 * u, 0., n + 9.5 * u),
            ),
            (
                Vec3::new(w - 3. * u, 0., n + 9.5 * u),
                Vec3::new(w + 14.5 * u, 0., n + 9.5 * u),
            ),
        ] {
            rail(&mut mesh.solid, a, b, u, winter);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
                    let (block, glyph) = if park_hedge || oak {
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
        assert_eq!(claimed.iter().filter(|&&v| v).count(), 32);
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
        hedges(&mut m, [0., 32., 0., 32.], [true, false, true, true], false);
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
        let mut m = SurfaceMeshData::default();
        furrow(
            &mut m,
            [0., 8., 0., 8.],
            IVec2::new(2, 0),
            0.,
            false,
            false,
            [false; 4],
        );
        let before = m
            .positions
            .iter()
            .filter(|v| v[2] == 8.)
            .cloned()
            .collect::<Vec<_>>();
        let off = m.positions.len();
        furrow(
            &mut m,
            [0., 8., 8., 16.],
            IVec2::new(2, 1),
            0.,
            false,
            false,
            [false; 4],
        );
        let next = m.positions[off..]
            .iter()
            .filter(|v| v[2] == 8.)
            .collect::<Vec<_>>();
        assert!(before.iter().all(|v| next.contains(&v)));
        assert!(m.positions.iter().all(|v| v[1] >= 0. && v[1] <= 0.6));
    }
}
