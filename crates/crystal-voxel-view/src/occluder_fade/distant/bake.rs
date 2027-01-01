//! Orthographic CPU bake. A tile stores premultiplied linear pigment above
//! the corresponding local normal and signed depth. One clear texel around
//! each silhouette keeps bilinear samples inside their own frame.
use super::{
    Extent3d, Image, ImageSampler, RenderAssetUsages, Source, TextureDimension, TextureFormat,
};
use bevy::math::{Vec2, Vec3};

const GRID: usize = 9;

fn basis(x: usize, y: usize) -> [Vec3; 3] {
    let a = (x as f32 - 4.) * 0.125;
    let b = (y as f32 - 4.) * 0.125;
    let front = Vec3::new(a + b, 1. - (a + b).abs() - (a - b).abs(), a - b).normalize();
    let right = Vec3::Y.cross(front).try_normalize().unwrap_or(Vec3::X);
    [right, front.cross(right), front]
}

pub(super) fn atlas(source: &Source) -> Image {
    let side = if source.building { 128 } else { 96 };
    let pitch = GRID * side;
    let layer = pitch * pitch * 4;
    let mut pixels = vec![0; layer * 2];
    let mut depth = vec![f32::NEG_INFINITY; side * side];
    let positions: Vec<_> = source
        .positions
        .iter()
        .map(|&p| (Vec3::from_array(p) - source.center) / source.radius)
        .collect();
    let mut projected = vec![Vec3::ZERO; positions.len()];
    let byte = |v: f32| (255. * v.clamp(0., 1.) + 0.5) as u8;
    for row in 0..GRID {
        for col in 0..GRID {
            depth.fill(f32::NEG_INFINITY);
            let [right, up, front] = basis(col, row);
            for (p, out) in positions.iter().zip(&mut projected) {
                *out = Vec3::new(
                    (p.dot(right) + 1.) * 0.5 * side as f32,
                    (p.dot(up) + 1.) * 0.5 * side as f32,
                    p.dot(front),
                );
            }
            for tri in source.indices.chunks_exact(3) {
                let [i, j, k] = [tri[0], tri[1], tri[2]].map(|v| v as usize);
                let [a, b, c] = [projected[i], projected[j], projected[k]];
                let ab = (b - a).truncate();
                let ac = (c - a).truncate();
                let area = ab.perp_dot(ac);
                if area.abs() < 0.00001 {
                    continue;
                }
                let min = a.min(b).min(c).ceil() - Vec3::ONE;
                let max = a.max(b).max(c).min(Vec3::splat((side - 1) as f32));
                let normal = (positions[j] - positions[i])
                    .cross(positions[k] - positions[i])
                    .normalize_or_zero()
                    * area.signum();
                let normal = (normal * 0.5 + Vec3::splat(0.5)).to_array().map(byte);
                for y in min.y as usize..=max.y as usize {
                    for x in min.x as usize..=max.x as usize {
                        let v = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - a.truncate();
                        let s = v.perp_dot(ac) / area;
                        let t = ab.perp_dot(v) / area;
                        if s.min(t) < 0. || s + t > 1. {
                            continue;
                        }
                        let z = a.z + s * (b.z - a.z) + t * (c.z - a.z);
                        if z <= depth[y * side + x] {
                            continue;
                        }
                        depth[y * side + x] = z;
                        let index = ((row * side + y) * pitch + col * side + x) * 4;
                        for channel in 0..3 {
                            pixels[index + channel] = byte(
                                source.colors[i][channel] * (1. - s - t)
                                    + source.colors[j][channel] * s
                                    + source.colors[k][channel] * t,
                            );
                            pixels[layer + index + channel] = normal[channel];
                        }
                        pixels[index + 3] = 255;
                        pixels[layer + index + 3] = byte(z * 0.5 + 0.5);
                    }
                }
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: pitch as u32,
            height: (pitch * 2) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}
