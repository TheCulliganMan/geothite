//! Finish already-proven Ice Path floor paint at its original walking datum.
use super::*;
use bevy::prelude::Vec2;

// Sliding ice has its own opaque paint domain. It remains outside the wall
// cutaway and water animation paths while carrying map coordinates to the
// fragment shader, where fine frost is sampled without triangle-sized patches.
fn ice_uv(p: Vec3, g: &GridGeometry, origin: [i32; 2]) -> [f32; 2] {
    let mut uv = cave_cliff::rock_uv(p, g, origin, true);
    uv[1] += 500000.;
    uv
}

fn color(p: Vec3, ice: bool, g: &GridGeometry, origin: [i32; 2]) -> [f32; 4] {
    let x = (p.x - g.origin_x) / g.tile_width + origin[0] as f32;
    let z = (p.z - g.origin_z) / g.tile_height + origin[1] as f32;
    let broad = new_bark::meadow_noise(x * 0.23, z * 0.23);
    let fine = new_bark::meadow_noise(x * 2.1 + 13., z * 2.1 - 9.);
    if !ice {
        let cold = (broad * 1.3 + 0.45).clamp(0., 1.);
        let warm = Vec3::new(0.33, 0.305, 0.255);
        let slate = Vec3::new(0.27, 0.325, 0.345);
        let mineral = (x * 1.9 + z * 0.43 + broad * 7.).sin().abs();
        let vein = (1. - mineral / 0.08).clamp(0., 1.) * 0.035;
        let c = warm.lerp(slate, cold) + Vec3::splat(broad * 0.07 + fine * 0.018 + vein);
        return c.extend(1.).to_array();
    }
    let streak = (x * 0.71 - z * 0.48 + broad * 3.3).sin();
    let deep = Vec3::new(0.12, 0.43, 0.48);
    let clear = Vec3::new(0.38, 0.70, 0.71);
    // Grain stays below the broad translucent bands. Strong frost sampled at
    // mesh vertices forms isolated bright polygon patches at gameplay scale.
    let cloud = new_bark::meadow_noise(x * 0.68 + 37., z * 0.68 - 21.);
    let c = deep.lerp(
        clear,
        (0.50 + streak * 0.13 + broad * 0.35 + cloud * 0.25).clamp(0., 1.),
    ) + Vec3::splat(fine * 0.015);
    c.extend(1.).to_array()
}

/// Outdoor lake plates span thousands of native subtiles. A single quad per
/// cell and world-registered fragment detail preserve continuity and the exact
/// walking surface; the cave's 36-quad fracture mesh would be prohibitively large.
fn lake_pigment(p: Vec3, g: &GridGeometry, origin: [i32; 2]) -> [f32; 4] {
    let x = (p.x - g.origin_x) / g.tile_width + origin[0] as f32;
    let z = (p.z - g.origin_z) / g.tile_height + origin[1] as f32;
    let broad = new_bark::meadow_noise(x * 0.13 + 11., z * 0.17 - 19.);
    let streak = (x * 0.18 - z * 0.41 + broad * 4.).sin() * 0.09;
    // Clear mineral ice transmits blue-green below its snow-dusted surface.
    // Keep the value visibly below the snowy road even at midnight.
    Vec3::new(0.12, 0.32, 0.45)
        .lerp(
            Vec3::new(0.35, 0.59, 0.69),
            (0.49 + broad * 0.51 + streak).clamp(0., 1.),
        )
        .extend(1.)
        .to_array()
}
pub(super) fn append_lake(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    g: &GridGeometry,
    origin: [i32; 2],
) {
    let p = points.map(Vec3::from_array);
    append_quad_colors(
        out,
        points,
        [0., 1., 0.],
        p.map(|p| {
            let mut uv = ice_uv(p, g, origin);
            uv[1] += 300000.;
            uv
        }),
        p.map(|p| lake_pigment(p, g, origin)),
    );
}

/// A clipped shoreline polygon uses the same actual lake material and
/// shared coordinates as the intact sheet without a degenerate fourth corner.
pub(super) fn append_lake_triangle(
    out:&mut SurfaceMeshData,points:[Vec3;3],g:&GridGeometry,origin:[i32;2],
) {
    let n=(points[1]-points[0]).cross(points[2]-points[0]);
    if n.length_squared()<1e-8 {return;}
    let idx=out.positions.len() as u32;
    for p in points {
        out.positions.push(p.to_array());out.normals.push([0.,1.,0.]);
        let mut uv=ice_uv(p,g,origin);uv[1]+=300000.;out.uvs.push(uv);
        out.colors.push(lake_pigment(p,g,origin));
    }
    out.indices.extend([idx,idx+1,idx+2]);
}

// A seasonal ice edge has a frosted fracture lip against either real bank
// or the remaining flowing channel. Never invent a neighbour at a streaming
// boundary or treat an authored fishing hole as a river. The frost reaches
// inward less than one visual cell; ice support and collision stay exact.
fn lake_shore_distance(p: Vec3, g: &GridGeometry, cells: &[&VisualTile]) -> f32 {
    let q = Vec2::new(
        (p.x - g.origin_x) / g.tile_width,
        (p.z - g.origin_z) / g.tile_height,
    );
    let mut nearest = f32::INFINITY;
    for z in q.y.floor() as i32 - 1..=q.y.floor() as i32 + 1 {
        for x in q.x.floor() as i32 - 1..=q.x.floor() as i32 + 1 {
            if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
                continue;
            }
            let Some(t) = cells.get(z as usize * g.width + x as usize) else {
                continue;
            };
            if matches!(
                t.source.tileset_id.as_ref(),
                "mn_live_ice" | "mn_live_ice_hole"
            ) {
                continue;
            }
            let flowing = crate::profile::shape_for_source(&t.source) == CellShape::Water;
            if !flowing && !matches!(
                new_bark::ground_material(&t.source),
                Some(
                    new_bark::GroundMaterial::Lawn
                        | new_bark::GroundMaterial::Path
                        | new_bark::GroundMaterial::Shore
                        | new_bark::GroundMaterial::Pavers
                        | new_bark::GroundMaterial::Stone
                        | new_bark::GroundMaterial::Bank
                )
            ) {
                continue;
            }
            let lo = Vec2::new(x as f32, z as f32);
            nearest = nearest.min((q - q.clamp(lo, lo + Vec2::ONE)).length());
        }
    }
    nearest
}
fn lake_shore_pigment(
    q: Vec3,
    g: &GridGeometry,
    origin: [i32; 2],
    cells: &[&VisualTile],
) -> [f32; 4] {
    let x = (q.x - g.origin_x) / g.tile_width + origin[0] as f32;
    let z = (q.z - g.origin_z) / g.tile_height + origin[1] as f32;
    let grain = new_bark::meadow_noise(x * 2.4 + 12., z * 2.4 - 17.);
    let width = 0.34 + grain * 0.18;
    let t = (1. - lake_shore_distance(q, g, cells) / width).clamp(0., 1.);
    let frost = t * t * (3. - 2. * t) * (0.82 + grain * 0.13);
    let base = Vec3::from_array(lake_pigment(q, g, origin)[..3].try_into().unwrap());
    base.lerp(
        Vec3::new(0.60, 0.72, 0.78) + Vec3::splat(grain * 0.08),
        frost,
    )
    .extend(1.)
    .to_array()
}
pub(super) fn append_lake_shore(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    g: &GridGeometry,
    origin: [i32; 2],
    cells: &[&VisualTile],
) {
    let p = points.map(Vec3::from_array);
    if !p.iter().any(|&q| lake_shore_distance(q, g, cells) < 0.55) {
        append_lake(out, points, g, origin);
        return;
    }
    let point = |u: usize, v: usize| {
        p[0].lerp(p[3], u as f32 / 4.)
            .lerp(p[1].lerp(p[2], u as f32 / 4.), v as f32 / 4.)
    };
    for v in 0..4 {
        for u in 0..4 {
            let quad = [
                point(u, v),
                point(u, v + 1),
                point(u + 1, v + 1),
                point(u + 1, v),
            ];
            append_quad_colors(
                out,
                quad.map(|q| q.to_array()),
                [0., 1., 0.],
                quad.map(|q| {
                    let mut uv = ice_uv(q, g, origin);
                    uv[1] += 300000.;
                    uv
                }),
                quad.map(|q| lake_shore_pigment(q, g, origin, cells)),
            );
        }
    }
}

/// The river's source-authenticated liquid neighbor is not the same as a
/// dry shore. A narrow wet translucent lip, broken frost and pressure seam
/// are carried entirely inside the original ice slab; its walk plane stays
/// unchanged. Real edge faces retain their outward normal.
fn current_distance(p:Vec3,g:&GridGeometry,cells:&[&VisualTile])->f32 {
    let q=Vec2::new((p.x-g.origin_x)/g.tile_width,(p.z-g.origin_z)/g.tile_height);
    let mut distance=f32::INFINITY;
    for z in q.y.floor()as i32-1..=q.y.floor()as i32+1 {for x in q.x.floor()as i32-1..=q.x.floor()as i32+1 {
        if x<0||z<0||x>=g.width as i32||z>=g.height as i32{continue;}
        let t=cells[z as usize*g.width+x as usize];
        if shape_for_source(&t.source)!=CellShape::Water {continue;}
        let lo=Vec2::new(x as f32,z as f32);distance=distance.min((q-q.clamp(lo,lo+Vec2::ONE)).length());
    }}distance
}
pub(super) fn append_river_shore(out:&mut SurfaceMeshData,points:[[f32;3];4],g:&GridGeometry,origin:[i32;2],cells:&[&VisualTile]) {
    let p=points.map(Vec3::from_array);
    if !p.iter().any(|&q|current_distance(q,g,cells)<0.45){append_lake_shore(out,points,g,origin,cells);return;}
    let point=|u:usize,v:usize|p[0].lerp(p[3],u as f32/8.).lerp(p[1].lerp(p[2],u as f32/8.),v as f32/8.);
    let color=|q:Vec3| {
        let x=(q.x-g.origin_x)/g.tile_width+origin[0]as f32;let z=(q.z-g.origin_z)/g.tile_height+origin[1]as f32;
        let grain=new_bark::meadow_noise(x*3.2+11.,z*3.2-7.);
        let edge=current_distance(q,g,cells);let lip=0.10+grain*0.045;let frost=0.23+grain*0.08;
        let base=Vec3::from_array(lake_pigment(q,g,origin)[..3].try_into().unwrap());
        if !edge.is_finite() {return base.extend(1.).to_array();}
        let wet=(1.-edge/lip).clamp(0.,1.);let crest=(1.-(edge-frost).abs()/0.15).clamp(0.,1.);
        base.lerp(Vec3::new(0.58,0.73,0.78),crest*(0.72+grain*0.19)).lerp(Vec3::new(0.055,0.20,0.25),wet*0.90).extend(1.).to_array()
    };
    for v in 0..8 {for u in 0..8 {let q=[point(u,v),point(u,v+1),point(u+1,v+1),point(u+1,v)];
        append_quad_colors(out,q.map(|p|p.to_array()),[0.,1.,0.],q.map(|p|{let mut uv=ice_uv(p,g,origin);uv[1]+=300000.;uv}),q.map(color));
    }}
}
/// No vertical plank of lake-top pigment may replace the thin natural side
/// of the river ice. Shade a dark wet toe and frost lip with actual normal.
pub(super) fn append_river_face(out:&mut SurfaceMeshData,points:[[f32;3];4],normal:[f32;3],g:&GridGeometry,origin:[i32;2]) {
    let top=points.iter().map(|p|p[1]).fold(f32::NEG_INFINITY,f32::max);let bottom=points.iter().map(|p|p[1]).fold(f32::INFINITY,f32::min);
    let colors=points.map(|p| {let t=((p[1]-bottom)/(top-bottom).max(0.001)).clamp(0.,1.);let x=(p[0]-g.origin_x)/g.tile_width+origin[0]as f32;let z=(p[2]-g.origin_z)/g.tile_height+origin[1]as f32;
        let grain=new_bark::meadow_noise(x*2.7+5.,z*2.7-7.);
        Vec3::new(0.05,0.16,0.20).lerp(Vec3::new(0.45,0.65,0.73),t*(0.75+grain*0.16)).extend(1.).to_array()
    });append_quad_colors(out,points,normal,[[0.;2];4],colors);
}

/// A native fishing square is exactly 2x2 source subtiles. Each quarter
/// models its own part of the bored circular opening and joins the other
/// quarters without needing all four visible at the camera edge. Every
/// vertex stays within that native marker; navigation remains unchanged.
pub(super) fn append_lake_hole(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    g: &GridGeometry,
    origin: [i32; 2],
    quadrant: [u8; 2],
) {
    append_lake_hole_on_shore(out, points, g, origin, quadrant, &[]);
}
pub(super) fn append_lake_hole_on_shore(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    g: &GridGeometry,
    origin: [i32; 2],
    quadrant: [u8; 2],
    cells: &[&VisualTile],
) {
    let x = points.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let z = points.iter().map(|p| p[2]).fold(f32::INFINITY, f32::min);
    let sx = if quadrant[0] == 0 { -1. } else { 1. };
    let sz = if quadrant[1] == 0 { -1. } else { 1. };
    let center = Vec3::new(
        x + if sx < 0. { g.tile_width } else { 0. },
        points[0][1],
        z + if sz < 0. { g.tile_height } else { 0. },
    );
    let unit = g.tile_width.min(g.tile_height);
    let ray = |i: usize| {
        let a = i as f32 * std::f32::consts::FRAC_PI_2 / 6.;
        Vec2::new(a.cos().max(0.) * sx, a.sin().max(0.) * sz)
    };
    let at = |d: Vec2, r: f32, y: f32| {
        center + Vec3::new(d.x * g.tile_width * r, y * unit, d.y * g.tile_height * r)
    };
    let flat = |p: [Vec3; 4]| {
        let mut v = p;
        if (v[1] - v[0]).cross(v[2] - v[0]).y < 0. {
            v.reverse();
        }
        v.map(|p| p.to_array())
    };
    for i in 0..6 {
        let a = ray(i);
        let b = ray(i + 1);
        let outer = [
            at(a, 1. / a.abs().max_element(), 0.),
            at(b, 1. / b.abs().max_element(), 0.),
        ];
        // Actual sheet remains continuous outside snow chips.
        let rim = [at(a, 0.64, 0.), at(b, 0.64, 0.)];
        let sheet = flat([outer[0], outer[1], rim[1], rim[0]]);
        let q = sheet.map(Vec3::from_array);
        append_quad_colors(
            out,
            sheet,
            [0., 1., 0.],
            q.map(|p| {
                let mut uv = ice_uv(p, g, origin);
                uv[1] += 300000.;
                uv
            }),
            q.map(|p| lake_shore_pigment(p, g, origin, cells)),
        );
        let crest = [at(a, 0.53, 0.078), at(b, 0.53, 0.078)];
        let inner = [at(a, 0.43, 0.018), at(b, 0.43, 0.018)];
        for (p, color) in [
            ([rim[0], rim[1], crest[1], crest[0]], [0.47, 0.70, 0.75, 1.]),
            (
                [crest[0], crest[1], inner[1], inner[0]],
                [0.12, 0.31, 0.41, 1.],
            ),
            // The dark liquid is recessed relative to the cut ice's lip,
            // but never changes the native actor support or global waterline.
            (
                [
                    inner[0],
                    inner[1],
                    center + Vec3::Y * unit * 0.018,
                    center + Vec3::Y * unit * 0.018,
                ],
                [0.018, 0.085, 0.115, 1.],
            ),
        ] {
            append_quad_colors(out, flat(p), [0., 1., 0.], [[0.; 2]; 4], [color; 4]);
        }
    }
}

pub(super) fn append(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    ice: bool,
    g: &GridGeometry,
    origin: [i32; 2],
) {
    append_blended(out, points, ice, g, origin, &[]);
}

// Sample distances to authenticated material cells, rather than fading each
// tile independently. Shared edges receive the same frost color and the field
// remains fixed when the published grid scrolls. No support geometry changes.
fn blended_color(
    p: Vec3,
    ice: bool,
    g: &GridGeometry,
    origin: [i32; 2],
    cells: &[&VisualTile],
) -> [f32; 4] {
    let local = Vec2::new(
        (p.x - g.origin_x) / g.tile_width,
        (p.z - g.origin_z) / g.tile_height,
    );
    let mut seam = f32::INFINITY;
    let mut wall = f32::INFINITY;
    for z in local.y.floor() as i32 - 2..=local.y.floor() as i32 + 1 {
        for x in local.x.floor() as i32 - 2..=local.x.floor() as i32 + 1 {
            if x < 0 || z < 0 || x >= g.width as i32 || z >= g.height as i32 {
                continue;
            }
            let Some(tile) = cells.get(z as usize * g.width + x as usize) else {
                continue;
            };
            if tile.source.tileset_id.as_ref() != "ice_path" {
                continue;
            }
            let distance = (local
                - local.clamp(
                    Vec2::new(x as f32, z as f32),
                    Vec2::new(x as f32 + 1., z as f32 + 1.),
                ))
            .length();
            let material = new_bark::ice_path_ground_material(&tile.source);
            if matches!(
                material,
                Some(new_bark::GroundMaterial::Ice | new_bark::GroundMaterial::Stone)
            ) && (material == Some(new_bark::GroundMaterial::Ice)) != ice
            {
                seam = seam.min(distance);
            }
            if crate::ice_path::rock_mass_local(&tile.source).is_some() {
                wall = wall.min(distance);
            }
        }
    }
    let x = local.x + origin[0] as f32;
    let z = local.y + origin[1] as f32;
    let noise = new_bark::meadow_noise;
    let width = 0.65 + noise(x * 1.2 + 43., z * 1.2 - 17.) * 0.30;
    let feather = |d: f32| {
        let t = (1. - d / width).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let base = Vec3::from_array(color(p, ice, g, origin)[..3].try_into().unwrap());
    let frost =
        Vec3::new(0.41, 0.60, 0.61) + Vec3::splat(noise(x * 0.68 + 37., z * 0.68 - 21.) * 0.045);
    let c = base
        .lerp(frost, feather(seam))
        .lerp(Vec3::new(0.39, 0.51, 0.54), feather(wall) * 0.75);
    c.extend(1.).to_array()
}

pub(super) fn append_blended(
    out: &mut SurfaceMeshData,
    points: [[f32; 3]; 4],
    ice: bool,
    g: &GridGeometry,
    origin: [i32; 2],
    cells: &[&VisualTile],
) {
    let sample = |u: usize, v: usize| {
        let u = u as f32 / 6.;
        let v = v as f32 / 6.;
        Vec3::from_array(points[0])
            .lerp(Vec3::from_array(points[3]), u)
            .lerp(
                Vec3::from_array(points[1]).lerp(Vec3::from_array(points[2]), u),
                v,
            )
    };
    for v in 0..6 {
        for u in 0..6 {
            let p = [
                sample(u, v),
                sample(u, v + 1),
                sample(u + 1, v + 1),
                sample(u + 1, v),
            ];
            append_quad_colors(
                out,
                p.map(|p| p.to_array()),
                [0., 1., 0.],
                p.map(|p| {
                    if ice {
                        ice_uv(p, g, origin)
                    } else {
                        cave_cliff::floor_uv(p, g, origin, true)
                    }
                }),
                p.map(|p| blended_color(p, ice, g, origin, cells)),
            );
        }
    }
    if ice {
        fractures(out, points, g, origin);
    }
}

fn site(cell: Vec2) -> Vec2 {
    cell + Vec2::new(
        new_bark::meadow_noise(cell.x * 17. + 61., cell.y * 13. - 33.) + 0.5,
        new_bark::meadow_noise(cell.x * 11. - 47., cell.y * 19. + 29.) + 0.5,
    )
}

/// Clip Voronoi bisectors directly instead of interpolating a narrow bright
/// band between coarse vertices. Neighbouring source cells share the lines.
fn fractures(out: &mut SurfaceMeshData, points: [[f32; 3]; 4], g: &GridGeometry, origin: [i32; 2]) {
    let to_map = |p: [f32; 3]| {
        Vec2::new(
            (p[0] - g.origin_x) / g.tile_width + origin[0] as f32,
            (p[2] - g.origin_z) / g.tile_height + origin[1] as f32,
        ) / 3.7
    };
    let min = to_map(points[0]);
    let max = to_map(points[2]);
    let cell = ((min + max) * 0.5).floor();
    let mut sites = Vec::new();
    for z in -2..=2 {
        for x in -2..=2 {
            sites.push(site(cell + Vec2::new(x as f32, z as f32)));
        }
    }
    for (i, &a) in sites.iter().enumerate() {
        for &b in &sites[i + 1..] {
            let mid = (a + b) * 0.5;
            let d = (b - a).perp().normalize_or_zero();
            if d == Vec2::ZERO {
                continue;
            }
            let mut interval = [-4_f32, 4_f32];
            let mut clip = |n: Vec2, limit: f32| {
                let denom = n.dot(d);
                let value = limit - n.dot(mid);
                if denom.abs() < 0.000001 {
                    return value >= -0.000001;
                }
                if denom > 0. {
                    interval[1] = interval[1].min(value / denom);
                } else {
                    interval[0] = interval[0].max(value / denom);
                }
                interval[0] < interval[1]
            };
            let valid = clip(Vec2::NEG_X, -min.x)
                && clip(Vec2::X, max.x)
                && clip(Vec2::NEG_Y, -min.y)
                && clip(Vec2::Y, max.y)
                && sites
                    .iter()
                    .filter(|&&c| c != a && c != b)
                    .all(|&c| clip(c - a, (c.length_squared() - a.length_squared()) * 0.5));
            if !valid || interval[1] - interval[0] < 0.0001 {
                continue;
            }
            let world = |q: Vec2| {
                Vec3::new(
                    (q.x * 3.7 - origin[0] as f32) * g.tile_width + g.origin_x,
                    points[0][1] + g.tile_height * 0.0001,
                    (q.y * 3.7 - origin[1] as f32) * g.tile_height + g.origin_z,
                )
            };
            let p = world(mid + d * interval[0]);
            let q = world(mid + d * interval[1]);
            let half = (q - p).cross(Vec3::Y).normalize() * g.tile_width * 0.005;
            // Clamp strip corners to the exact source face; no line leaks into a
            // neighbouring rock, stair, ladder or unknown texture sample.
            let clamp = |p: Vec3| {
                [
                    p.x.clamp(points[0][0], points[2][0]),
                    p.y,
                    p.z.clamp(points[0][2], points[2][2]),
                ]
            };
            append_quad_colors(
                out,
                [
                    clamp(p + half),
                    clamp(q + half),
                    clamp(q - half),
                    clamp(p - half),
                ],
                [0., 1., 0.],
                [[0.; 2]; 4],
                [[0.41, 0.62, 0.66, 1.]; 4],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frost_crosses_authenticated_ice_stone_joins_without_touching_support() {
        let g = GridGeometry {
            width: 2,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let tiles = [
            VisualTile {
                column: 0,
                row: 0,
                animation_frames: None,
                priority: false,
                texture: Default::default(),
                source: VisualTileSource {
                    tileset_id: "ice_path".into(),
                    metatile_id: 0x02,
                    subtile_column: 1,
                    subtile_row: 0,
                    tile_index: 0x19,
                },
            },
            VisualTile {
                column: 1,
                row: 0,
                animation_frames: None,
                priority: false,
                texture: Default::default(),
                source: VisualTileSource {
                    tileset_id: "ice_path".into(),
                    metatile_id: 0x1f,
                    subtile_column: 0,
                    subtile_row: 0,
                    tile_index: 0xc6,
                },
            },
        ];
        let cells = tiles.iter().collect::<Vec<_>>();
        let p = Vec3::new(8., 0., 4.);
        assert_eq!(
            blended_color(p, false, &g, [20, 30], &cells),
            blended_color(p, true, &g, [20, 30], &cells)
        );
        for ice in [false, true] {
            let side = if ice { 1. } else { -1. };
            let a = blended_color(p + Vec3::X * side * 0.001, ice, &g, [20, 30], &cells);
            let b = blended_color(p, ice, &g, [20, 30], &cells);
            assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.001));
            let mut mesh = SurfaceMeshData::default();
            let x = if ice { 8. } else { 0. };
            append_blended(
                &mut mesh,
                [[x, 0., 0.], [x, 0., 8.], [x + 8., 0., 8.], [x + 8., 0., 0.]],
                ice,
                &g,
                [20, 30],
                &cells,
            );
            assert!(mesh.positions.iter().all(|p| p[1] >= 0. && p[1] <= 0.00081));
        }
        let mut moved = g;
        moved.origin_x -= 8.;
        assert_eq!(
            blended_color(p, false, &g, [20, 30], &cells),
            blended_color(p - Vec3::X * 8., false, &moved, [20, 30], &cells)
        );
        let mut unknown = tiles;
        unknown[1].source.tile_index = 0x00;
        let unknown = unknown.iter().collect::<Vec<_>>();
        assert_eq!(
            blended_color(p, false, &g, [20, 30], &unknown),
            color(p, false, &g, [20, 30])
        );
    }
    #[test]
    fn finish_is_continuous_and_stays_on_the_source_plane() {
        let g = GridGeometry {
            width: 4,
            height: 4,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -16.,
            origin_z: -16.,
        };
        let mut moved = g;
        moved.origin_x -= 8.;
        moved.origin_z += 16.;
        for ice in [false, true] {
            let p = Vec3::new(-5., 0., 7.);
            assert_eq!(
                ice_uv(p, &g, [20, 30]),
                ice_uv(p + Vec3::new(-8., 0., 16.), &moved, [20, 30])
            );
            assert_eq!((ice_uv(p, &g, [20, 30])[1] / 100000.).round(), 8.);
            assert_eq!(
                color(p, ice, &g, [20, 30]),
                color(p + Vec3::new(-8., 0., 16.), ice, &moved, [20, 30])
            );
            let mut mesh = SurfaceMeshData::default();
            append(
                &mut mesh,
                [[0., 0., 0.], [0., 0., 8.], [8., 0., 8.], [8., 0., 0.]],
                ice,
                &g,
                [20, 30],
            );
            assert!(mesh.positions.iter().take(144).all(|p| p[1] == 0.));
            assert!(
                mesh.positions
                    .iter()
                    .all(|p| (0. ..=0.00081).contains(&p[1])
                        && (0. ..=8.).contains(&p[0])
                        && (0. ..=8.).contains(&p[2]))
            );
            assert!(
                mesh.colors
                    .iter()
                    .all(|c| c[3] == 1. && c.iter().all(|v| (0. ..=1.).contains(v)))
            );
        }
        let mut field = SurfaceMeshData::default();
        fractures(
            &mut field,
            [[0., 0., 0.], [0., 0., 64.], [64., 0., 64.], [64., 0., 0.]],
            &g,
            [20, 30],
        );
        assert!(
            !field.indices.is_empty(),
            "a large ice field contains continuous fractures"
        );
        for tri in field.indices.chunks_exact(3) {
            let p = [tri[0], tri[1], tri[2]].map(|i| Vec3::from_array(field.positions[i as usize]));
            assert!(
                (p[1] - p[0]).cross(p[2] - p[0]).y >= 0.,
                "fractures face the camera above the floor"
            );
        }
    }
}

#[cfg(test)]
mod lake_tests {
    use super::*;
    #[test]
    fn lake_frost_only_follows_known_dry_edge_and_keeps_exact_plane() {
        let g = GridGeometry {
            width: 3,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let make = |column, tileset: &str, glyph| VisualTile {
            column,
            row: 0,
            animation_frames: None,
            priority: false,
            texture: Default::default(),
            source: VisualTileSource {
                tileset_id: tileset.into(),
                metatile_id: 1,
                subtile_column: 0,
                subtile_row: 0,
                tile_index: glyph,
            },
        };
        let tiles = [
            make(0, "johto", 5),
            make(1, "mn_live_ice", 0x14),
            make(2, "mn_live_ice_hole", 0x14),
        ];
        let cells = tiles.iter().collect::<Vec<_>>();
        let dry_edge = Vec3::new(8., 0., 4.);
        let far = Vec3::new(16., 0., 4.);
        assert_eq!(lake_shore_distance(dry_edge, &g, &cells), 0.);
        assert!(lake_shore_distance(far, &g, &cells) >= 1.);
        assert!(
            lake_shore_pigment(dry_edge, &g, [0, 0], &cells)[0]
                > lake_pigment(dry_edge, &g, [0, 0])[0] + 0.2
        );
        assert_eq!(
            lake_shore_pigment(far, &g, [0, 0], &cells),
            lake_pigment(far, &g, [0, 0])
        );
        let mut mesh = SurfaceMeshData::default();
        append_lake_shore(
            &mut mesh,
            [[8., 0., 0.], [8., 0., 8.], [16., 0., 8.], [16., 0., 0.]],
            &g,
            [0, 0],
            &cells,
        );
        assert_eq!(mesh.indices.len(), 16 * 6);
        assert!(
            mesh.positions
                .iter()
                .all(|p| p[1] == 0. && (8. ..=16.).contains(&p[0]))
        );
        let mut unknown = SurfaceMeshData::default();
        append_lake_shore(
            &mut unknown,
            [[16., 0., 0.], [16., 0., 8.], [24., 0., 8.], [24., 0., 0.]],
            &g,
            [0, 0],
            &cells,
        );
        assert_eq!(unknown.indices.len(), 6);
    }
    #[test]
    fn flowing_channel_has_a_frosted_lip_at_the_exact_ice_datum() {
        let g = GridGeometry {width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
        let make = |column, id: &str| VisualTile {
            column,row:0,animation_frames:None,priority:false,texture:Default::default(),
            source:VisualTileSource {tileset_id:id.into(),metatile_id:1,subtile_column:0,subtile_row:0,tile_index:0x14},
        };
        let tiles=[make(0,"mn_live_ice"),make(1,"mn_live_water")];
        let cells=tiles.iter().collect::<Vec<_>>();
        let edge=Vec3::new(8.,0.,4.);
        let inside=Vec3::new(0.,0.,4.);
        assert_eq!(lake_shore_distance(edge,&g,&cells),0.);
        assert!(lake_shore_distance(inside,&g,&cells)>=1.);
        assert!(lake_shore_pigment(edge,&g,[0,0],&cells)[0]>lake_pigment(edge,&g,[0,0])[0]+0.2);
        let mut mesh=SurfaceMeshData::default();
        append_lake_shore(&mut mesh,[[0.,0.,0.],[0.,0.,8.],[8.,0.,8.],[8.,0.,0.]],&g,[0,0],&cells);
        assert_eq!(mesh.indices.len(),16*6);
        assert!(mesh.positions.iter().all(|p|p[1]==0.&&(0. ..=8.).contains(&p[0])));
    }

    #[test]
    fn native_fishing_quarters_fit_the_two_by_two_marker_and_share_corner() {
        let g = GridGeometry {
            width: 2,
            height: 2,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = SurfaceMeshData::default();
        for z in 0..2 {
            for x in 0..2 {
                let (w, e, n, s) = g.bounds(x, z);
                append_lake_hole(
                    &mut mesh,
                    [[w, 0., n], [w, 0., s], [e, 0., s], [e, 0., n]],
                    &g,
                    [0, 0],
                    [x as u8, z as u8],
                );
            }
        }
        assert!(mesh.positions.iter().all(|p| p[0] >= -0.001
            && p[0] <= 16.001
            && p[2] >= -0.001
            && p[2] <= 16.001
            && p[1] >= 0.
            && p[1] < 0.65));
        assert!(
            mesh.positions
                .iter()
                .any(|p| (p[0] - 8.).abs() < 0.001 && (p[2] - 8.).abs() < 0.001 && p[1] > 0.)
        );
        assert!(mesh.colors.iter().any(|c| c[0] < 0.02 && c[2] > 0.10));
        assert!(mesh.colors.iter().any(|c| c[0] > 0.45 && c[2] > 0.70));
    }
}

#[cfg(test)]
#[test]
fn current_ice_lip_is_low_with_real_normals_and_an_unchanged_walk_plane() {
    let g=GridGeometry{width:2,height:1,tile_width:8.,tile_height:8.,origin_x:0.,origin_z:0.};
    let make=|column,id:&str|VisualTile{column,row:0,animation_frames:None,priority:false,texture:Default::default(),source:VisualTileSource{tileset_id:id.into(),metatile_id:1,subtile_column:0,subtile_row:0,tile_index:0x14}};
    let tiles=[make(0,"mn_live_ice"),make(1,"mn_live_water")];let cells=tiles.iter().collect::<Vec<_>>();
    let mut top=SurfaceMeshData::default();append_river_shore(&mut top,[[0.,0.,0.],[0.,0.,8.],[8.,0.,8.],[8.,0.,0.]],&g,[0,0],&cells);
    assert_eq!(top.indices.len(),8*8*6);assert!(top.positions.iter().all(|p|p[1]==0.&&(0. ..=8.).contains(&p[0])));
    assert!(top.positions.iter().zip(&top.colors).any(|(p,c)|p[0]==8.&&c[0]<0.14));
    assert!(top.positions.iter().zip(&top.colors).any(|(p,c)|p[0]==6.&&c[0]>0.35));
    let mut edge=SurfaceMeshData::default();append_river_face(&mut edge,[[8.,-0.5,8.],[8.,0.,8.],[8.,0.,0.],[8.,-0.5,0.]],[1.,0.,0.],&g,[0,0]);
    assert!(edge.normals.iter().all(|n|*n==[1.,0.,0.]));assert!(edge.positions.iter().all(|p|(-0.5..=0.).contains(&p[1])));
}
