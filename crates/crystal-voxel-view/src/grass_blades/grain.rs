//! Native Minnesota standing grain, not a yellow meadow recolour. The host
//! authenticates the complete private TALL_GRASS drawing before normalizing
//! the opaque blade glyphs to the existing Johto/Kanto grass identities.
//! The four crop maps use only those drawings; gaps retain their lawn shape.
use super::random;
use crate::mesh::SurfaceMeshData;
use bevy::prelude::Vec3;
use crystal_render_api::VisualTileSource;

pub(crate) fn native_crop(map: &str, s: &VisualTileSource) -> bool {
    if s.subtile_column >= 4 || s.subtile_row >= 4 {
        return false;
    }
    match (map, s.tileset_id.as_ref(), s.metatile_id, s.tile_index) {
        ("MnR02C00R00", "kanto", 0x0b, 0x52) => true,
        ("MnR16C00R00" | "MnR16C01R00" | "MnFieldMargin", "johto", 3, 4) => true,
        _ => false,
    }
}

// Each blade is a rooted, two-sided triangle routed through the existing
// grass material, including vertex sway and battle-only scenery trimming.
fn triangle(out: &mut SurfaceMeshData, p: [Vec3; 3], colors: [[f32; 3]; 3], base: f32) {
    let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
    if normal.length_squared() < 0.5 {
        return;
    }
    for back in [false, true] {
        let first = out.positions.len() as u32;
        for i in if back { [0, 2, 1] } else { [0, 1, 2] } {
            let c = colors[i];
            out.positions.push(p[i].to_array());
            out.normals
                .push((if back { -normal } else { normal }).to_array());
            out.colors.push([c[0], c[1], c[2], 1.]);
            out.uvs.push([84000., (p[i].y - base).max(0.)]);
        }
        out.indices.extend([first, first + 1, first + 2]);
    }
}
fn quad(out: &mut SurfaceMeshData, p: [Vec3; 4], colors: [[f32; 3]; 4], base: f32) {
    triangle(
        out,
        [p[0], p[1], p[2]],
        [colors[0], colors[1], colors[2]],
        base,
    );
    triangle(
        out,
        [p[0], p[2], p[3]],
        [colors[0], colors[2], colors[3]],
        base,
    );
}
fn pigment(c: [f32; 3], seed: f32, frost: f32) -> [f32; 3] {
    std::array::from_fn(|i| {
        ((c[i] * (0.87 + seed * 0.25)) * (1. - frost) + [0.78, 0.83, 0.87][i] * frost).clamp(0., 1.)
    })
}

pub(crate) fn append_crop(
    out: &mut SurfaceMeshData,
    b: [f32; 4],
    base: f32,
    at: [i32; 2],
    detailed: bool,
    snow: f32,
) {
    let [w, e, n, s] = b;
    let u = (e - w).min(s - n);
    // Sparse paired stalks along ordered furrows; each source hole remains
    // empty, and every root is inside its native opaque blade cell.
    let rows = if detailed { 3 } else { 2 };
    let cols = if detailed { 3 } else { 2 };
    for r in 0..rows {
        for c in 0..cols {
            let i = (r * cols + c) as u32;
            let seed = random(at[0], at[1], 31 + i * 19);
            let rnd = |offset| random(at[0], at[1], 71 + i * 19 + offset);
            let fx = 0.20 + 0.60 * (c as f32 + 0.25 + rnd(0) * 0.5) / cols as f32;
            let fz = 0.14 + 0.72 * (r as f32 + 0.22 + rnd(1) * 0.56) / rows as f32;
            let root = Vec3::new(w + (e - w) * fx, base, n + (s - n) * fz);
            let mature = 1. - snow.clamp(0., 1.);
            let h = u * ((0.37 + seed * 0.24) + (0.84 + seed * 0.29) * mature);
            let angle = rnd(2) * std::f32::consts::TAU;
            let f = Vec3::new(angle.cos(), 0., angle.sin());
            let side = Vec3::new(-f.z, 0., f.x);
            let stem = u * (0.014 + seed * 0.010);
            let bend = f * u * (0.045 + seed * 0.025);
            let mid = root + Vec3::Y * (h * 0.55) + bend * 0.30;
            let neck = root + Vec3::Y * (h * 0.76) + bend * 0.72;
            let crown = root + Vec3::Y * h + bend;
            let soil = pigment([0.31, 0.20, 0.063], seed, snow * 0.32);
            let straw = pigment([0.66, 0.40, 0.091], seed, snow * 0.54);
            let gold = pigment([0.92, 0.63, 0.18], seed, snow * 0.70);
            let light = pigment([1.0, 0.83, 0.39], seed, snow * 0.76);
            // Two crossed slim round-looking stem flanges, not a solid grass leaf.
            for axis in [side, f] {
                quad(
                    out,
                    [
                        root - axis * stem,
                        root + axis * stem,
                        mid + axis * stem * 0.72,
                        mid - axis * stem * 0.72,
                    ],
                    [soil, soil, straw, straw],
                    base,
                );
                quad(
                    out,
                    [
                        mid - axis * stem * 0.72,
                        mid + axis * stem * 0.72,
                        neck + axis * stem * 0.45,
                        neck - axis * stem * 0.45,
                    ],
                    [straw, straw, gold, gold],
                    base,
                );
            }
            // Narrow folded lance leaves branch from the stem instead of growing
            // in a giant low palm fan. Frosted plants leave their short dry stems.
            for (j, dir) in [side, -side].into_iter().enumerate() {
                let node = root + Vec3::Y * (h * (0.28 + j as f32 * 0.17)) + bend * 0.20;
                let tip = node + dir * u * (0.11 + 0.04 * seed) + Vec3::Y * (h * 0.24);
                let ridge = node.lerp(tip, 0.46) + Vec3::Y * (u * 0.035);
                triangle(
                    out,
                    [node - f * stem * 1.8, ridge, tip],
                    [straw, gold, gold],
                    base,
                );
                triangle(
                    out,
                    [node + f * stem * 1.8, tip, ridge],
                    [straw, gold, light],
                    base,
                );
            }
            // Mature wheat's compact spindle of opposing kernels and tapering
            // awns: recognisable round grain heads, no floating circular discs.
            if mature > 0.25 {
                let head = (crown - neck).length();
                let radius = u * (0.041 + seed * 0.016);
                for k in 0..if detailed { 4 } else { 3 } {
                    let levels = if detailed { 4. } else { 3. };
                    let t = (k as f32 + 0.3) / levels;
                    let ctr = neck.lerp(crown, t);
                    let next = neck.lerp(crown, (k as f32 + 0.93) / levels);
                    let ramp = (1. - (t - 0.44).abs() * 0.9).max(0.48);
                    for dir in [side, -side, f, -f] {
                        let bulb = ctr.lerp(next, 0.40) + dir * radius * ramp;
                        let rib = ctr.lerp(next, 0.58) + dir * radius * ramp * 0.62;
                        triangle(out, [ctr, bulb, next], [straw, gold, light], base);
                        triangle(out, [ctr, next, rib], [straw, light, gold], base);
                    }
                }
                for dir in [side, -side] {
                    let tip = crown + dir * u * 0.038 + Vec3::Y * (head * 0.18);
                    triangle(
                        out,
                        [crown - f * stem, crown + f * stem, tip],
                        [gold, light, light],
                        base,
                    );
                }
            } else {
                triangle(
                    out,
                    [neck - side * stem, neck + side * stem, crown],
                    [straw, gold, light],
                    base,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_wheat_owner_scope_and_geometry() {
        let mut src = VisualTileSource {
            tileset_id: "kanto".into(),
            metatile_id: 0x0b,
            subtile_column: 0,
            subtile_row: 0,
            tile_index: 0x52,
        };
        assert!(native_crop("MnR02C00R00", &src));
        assert!(!native_crop("MnR01C00R00", &src));
        src.tileset_id = "johto".into();
        src.metatile_id = 3;
        src.tile_index = 4;
        for map in ["MnR16C00R00", "MnR16C01R00", "MnFieldMargin"] {
            assert!(native_crop(map, &src));
        }
        assert!(!native_crop("MnFormerShores", &src));
        src.tile_index = 5;
        assert!(!native_crop("MnFieldMargin", &src));
        let mut a = SurfaceMeshData::default();
        let mut b = SurfaceMeshData::default();
        append_crop(&mut a, [0., 8., 0., 8.], 2., [17, 23], true, 0.);
        append_crop(&mut b, [0., 8., 0., 8.], 2., [17, 23], true, 1.);
        let height = |s: &SurfaceMeshData| s.positions.iter().map(|p| p[1]).fold(0., f32::max);
        assert!(height(&a) > 11. && height(&a) < 17.);
        assert!(height(&b) < 8.);
        assert!(a.positions.iter().chain(&b.positions).all(|p| p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.
            && p[1] >= 2.));
        assert!(a.uvs.iter().all(|uv| uv[0] == 84000.));
        assert!(a.uvs.iter().any(|uv| uv[1] == 0.));
        assert!(a.normals.iter().flatten().all(|v| v.is_finite()));
        assert!(a.indices.len() > b.indices.len());
        assert!(a.colors.iter().all(|c| c[0] >= c[1] && c[1] >= c[2]));
    }
}
