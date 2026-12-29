//! Kettlurk's living waterfall surface. Real source loft rings carry the
//! longitudinal advection coordinate; white native pigment controls foam
//! coverage. Only the Kettlurk battle instance opts into these textures.
//! Kettlurk alone receives an advected broad caustic/whitewater texture.
//! Opaque depth protects layered closed lofts; the living spectral spray
//! uses separate tiny translucent rig-rooted particles.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::TAU;

const WIDTH: usize = 128;
const HEIGHT: usize = 64;

// All four indigenous inks remain unchanged. Redistribute the *mixtures*
// only on the flowing body, with the actual authored crests controlling
// white aeration. Broad broken navy/white areas had read as solid marbled
// stone rather than one translucent-looking mass of water in native QA.
// Do not lighten the separate eyes, orbital contours or horns.
pub(crate) fn liquid_pigment(label: &str, weights: [f32; 3]) -> [f32; 3] {
    let [white, cyan, indigo] = weights;
    let (white_transfer, indigo_transfer) = match label {
        "narrow angular spectral eye socket" | "tiny pointed spectral gaze"
        | "sharp angled brow blade" | "swept horn" | "forked crown crest" => return weights,
        "surface foam eddy ribbon" | "raised blade of spiral foam" | "foaming foot spur"
        | "arm whitewater seam" | "palm whitewater seam" => (0.015, 0.30),
        "upper current arm" => (0.43, 0.36),
        "webbed palm" => (0.75, 0.60),
        "curved web finger" => (0.23, 0.50),
        l if l.starts_with("jagged base spray blade") => (0.15, 0.42),
        "dark angular inner current cut" | "dark angular upper current cut" => (0.10, 0.33),
        "angular water mask" => (0.10, 0.30),
        "interwoven current" => (0.10, 0.50),
        "slanted neck and shoulder surge" => (0.12, 0.36),
        _ => (0.38, 0.38),
    };
    let w = white * white_transfer;
    let d = indigo * indigo_transfer;
    [white - w, cyan + w + d, indigo - d]
}

/// The authored Blender generator writes collapsed end caps and equal
/// cross-section rings. Keep t continuous along that *actual* current,
/// not world-space projection (which would crawl across articulated skin).
pub(crate) fn loft_ring_t(vertex: usize, n: usize, sides: usize) -> f32 {
    assert!(n > 2 && (n - 2) % sides == 0);
    if vertex == 0 {
        0.
    } else if vertex == n - 1 {
        1.
    } else {
        (1 + (vertex - 1) / sides) as f32 / (1 + (n - 2) / sides) as f32
    }
}

/// Register a branch at the actual nearest point of its bearing water loft,
/// rather than guessing from the old wrist hinge. The same source ring drives
/// material advection and skin ownership in the live model.
pub(crate) fn nearest_loft_ring(parent: &[[f32; 3]], sides: usize, root: [f32; 3]) -> (usize, f32) {
    let root = Vec3::from_array(root);
    let nearest = parent.iter().enumerate().min_by(|(_, a), (_, b)| {
        Vec3::from_array(**a).distance_squared(root)
            .total_cmp(&Vec3::from_array(**b).distance_squared(root))
    }).expect("bearing water loft").0;
    (nearest, loft_ring_t(nearest, parent.len(), sides))
}

fn loft_length(points: &[[f32; 3]], sides: usize) -> f32 {
    let rows = 1 + (points.len() - 2) / sides;
    let mut previous = Vec3::from_array(points[0]);
    let mut length = 0.;
    for row in 1..rows {
        let start = 1 + (row - 1) * sides;
        let center = points[start..start + sides].iter()
            .map(|p| Vec3::from_array(*p))
            .sum::<Vec3>() / sides as f32;
        length += previous.distance(center);
        previous = center;
    }
    length + previous.distance(Vec3::from_array(points[points.len() - 1]))
}

/// The six hooked fingers continue the advancing curtain instead of flashing
/// on independent arbitrary phases. Arc length determines each ribbon's
/// wavelength, so the wave crosses the palm and carries into its fingers.
pub(crate) fn finger_uv(
    parent: &[[f32; 3]], parent_part: usize,
    finger: &[[f32; 3]], pigments: &[[f32; 3]],
) -> Vec<[f32; 2]> {
    let (_, root) = nearest_loft_ring(parent, 20, finger[0]);
    let end = root + loft_length(finger, 16) / loft_length(parent, 20);
    loft_uv_with_span("curved web finger", parent_part, pigments, Some((root, end)))
}

pub(crate) fn loft_uv(label: &str, part: usize, pigments: &[[f32; 3]]) -> Vec<[f32; 2]> {
    loft_uv_with_span(label, part, pigments, None)
}

fn loft_uv_with_span(
    label: &str, part: usize, pigments: &[[f32; 3]], branch_span: Option<(f32, f32)>,
) -> Vec<[f32; 2]> {
    let n = pigments.len();
    let sides = match label {
        "surface foam eddy ribbon" => 10,
        "arm whitewater seam" | "palm whitewater seam" => 8,
        "narrow angular spectral eye socket"
        | "tiny pointed spectral gaze"
        | "sharp angled brow blade"
        | "swept horn" | "forked crown crest" => return vec![[0., 0.015]; n],
        "curved web finger"
        | "foaming foot spur"
        | "dark angular inner current cut"
        | "dark angular upper current cut" => 16,
        "raised blade of spiral foam" => {
            if (n - 2) % 20 == 0 {
                20
            } else {
                18
            }
        }
        _ if label.starts_with("jagged base spray blade") => 16,
        "interwoven current"
        | "slanted neck and shoulder surge"
        | "angular water mask"
        | "upper current arm"
        | "webbed palm"
        | "lower current leg"
        | "braced water foot" => 20,
        _ => panic!("unregistered Kettlurk flow loft {label}"),
    };
    assert!(
        n > 2 && (n - 2) % sides == 0,
        "Kettlurk loft topology {label}"
    );
    // Each current and its two actual raised eddy seams share phase and
    // longitudinal span. The other lobes are independently articulated
    // streams, staggered so the entire monster does not flash in unison.
    let (lo, hi, phase) = match (label, part) {
        ("interwoven current", 0) => (0., 1., 0.14),
        ("interwoven current", 3) => (0., 1., 0.53),
        ("surface foam eddy ribbon", 1) => (0.17, 0.88, 0.14),
        ("surface foam eddy ribbon", 2) => (0.25, 0.82, 0.14),
        ("surface foam eddy ribbon", 4) => (0.17, 0.88, 0.53),
        ("surface foam eddy ribbon", 5) => (0.25, 0.82, 0.53),
        // This replacement loft is authored bottom-to-top. Flow from the
        // upper point down through its triangular crashing wash instead.
        ("raised blade of spiral foam", 7) => (1., 0., 0.14),
        ("arm whitewater seam", 19 | 20) => (0.12, 0.92, (18_f32 * 0.173).fract()),
        ("arm whitewater seam", 31 | 32) => (0.12, 0.92, (30_f32 * 0.173).fract()),
        _ => (0., 1., (part as f32 * 0.173).fract()),
    };
    let (lo, hi) = branch_span.unwrap_or((lo, hi));
    pigments
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let (t, angle) = if i == 0 {
                (0., 0.)
            } else if i == n - 1 {
                (1., 0.)
            } else {
                (
                    loft_ring_t(i, n, sides),
                    ((i - 1) % sides) as f32 / sides as f32 * TAU,
                )
            };
            // White foam stays matte. Indigo and cyan are deep water; the
            // cross-section angle breaks the advancing ripple into curls.
            let white = liquid_pigment(label, *w)[0].clamp(0., 1.);
            let foam = if matches!(label, "surface foam eddy ribbon" | "arm whitewater seam" | "palm whitewater seam") {
                // A true raised continuous ribbon should never be
                // classified as trough just because its rim is cyan.
                0.92 + 0.08 * white
            } else {
                white.powf(1.2)
            };
            let y = (0.18 + 0.68 * foam + 0.048 * angle.cos()).clamp(0.09, 0.94);
            [(lo + (hi - lo) * t) * 1.75 + phase, y]
        })
        .collect()
}

/// Fraction of one periodic texture traverse. Quantized to at most 30
/// material updates per second; replay/reduce-motion never changes poses.
pub(super) fn phase(elapsed: f32, reduced: bool) -> Affine2 {
    let time = if reduced || !elapsed.is_finite() {
        0.
    } else {
        (elapsed.max(0.) * 30.).floor() / 30.
    };
    Affine2::from_translation(Vec2::new(-(time * 0.62).rem_euclid(1.), 0.))
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Debug)]
struct WaveSample {
    albedo: f32,
    roughness: f32,
    glint: f32,
}
fn sample(u: f32, v: f32) -> WaveSample {
    // A flat protected row is used for the spectral eye and brow meshes.
    let surface = smooth(0.045, 0.09, v);
    let foam = smooth(0.47, 0.80, v);
    // Long waterfall threads follow U (the actual moving longitudinal loft).
    // Slow unequal pulses run along them; this is downstream current and
    // fine pale capillaries, not transverse metallic marbling.
    let along = TAU * (u * 2. + v * 0.68 + 0.035 * (TAU * v * 2.).sin());
    let fine = TAU * (u * 5. + v * 1.4 + 0.028 * (TAU * v).sin());
    let pulse = (0.5 + 0.5 * along.cos()).powf(1.8);
    let threads = (0.5 + 0.5 * (TAU * (v * 13. + 0.18*(TAU*u*2.).sin())).cos()).powf(3.);
    let glint = pulse;
    let capillary = threads * (0.4+0.6*(0.5+0.5*fine.sin()).powf(2.));
    let streaming = (0.5 + 0.5 * (TAU * (v*7. + 0.09*(TAU*u*3.).sin())).sin()).powf(2.);
    let caustic = (0.74*glint+0.16*capillary+0.10*streaming).clamp(0.,1.);
    // The white lip forms a continuously connected frothy band; its fine
    // stirring modulates the edge, not the entire cyan body.
    let foam_ripple = 0.56 + 0.44 * (0.5 + 0.5 * fine.cos());
    WaveSample {
        albedo: 1. - surface * ((1. - foam) * (0.34 - 0.32 * caustic)
            + foam * (0.19 * (1. - foam_ripple))),
        roughness: (1. - surface) * 0.94
            + surface * ((1. - foam) * (0.71 + 0.09 * (1. - caustic)) + foam * 0.85),
        // Soft cyan scattered light through the body, with narrow
        // advancing highlights instead of hard black/glossy contrast.
        glint: surface * (1. - foam) * (0.37 + 0.42 * glint + 0.15 * capillary + 0.06 * streaming),
    }
}
fn byte(v: f32) -> u8 {
    (v.clamp(0., 1.) * 255.).round() as u8
}

fn image(data: Vec<u8>, srgb: bool) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..ImageSamplerDescriptor::linear()
    });
    if srgb {
        crate::texture_filtering::mipmap(&mut image, None);
    } else {
        // Linear-data roughness levels must not be gamma converted.
        let (mut w, mut h) = (WIDTH, HEIGHT);
        let mut offset = 0;
        let data = image.data.as_mut().expect("flow data");
        while w > 1 || h > 1 {
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let mut next = Vec::with_capacity(nw * nh * 4);
            for y in 0..nh {
                for x in 0..nw {
                    let mut sum = 0u32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let at = offset
                                + ((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 4
                                + 1;
                            sum += u32::from(data[at]);
                        }
                    }
                    next.extend([255, ((sum + 2) / 4) as u8, 0, 255]);
                }
            }
            offset = data.len();
            data.extend(next);
            w = nw;
            h = nh;
            image.texture_descriptor.mip_level_count += 1;
        }
    }
    image
}

#[derive(Clone)]
pub(super) struct Surface {
    albedo: Handle<Image>,
    roughness: Handle<Image>,
    glints: Handle<Image>,
}
impl Surface {
    pub(super) fn new(images: &mut Assets<Image>) -> Self {
        let (mut base, mut rough, mut glow) = (
            Vec::with_capacity(WIDTH * HEIGHT * 4),
            Vec::with_capacity(WIDTH * HEIGHT * 4),
            Vec::with_capacity(WIDTH * HEIGHT * 4),
        );
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let v = sample(
                    (x as f32 + 0.5) / WIDTH as f32,
                    (y as f32 + 0.5) / HEIGHT as f32,
                );
                let b = byte(v.albedo);
                base.extend([b, b, b, 255]);
                rough.extend([255, byte(v.roughness), 0, 255]);
                // Material emission uses the creature's own palette ink
                // (including alternate palettes), rather than baking cyan.
                let g = byte(v.glint);
                glow.extend([g, g, g, 255]);
            }
        }
        Self {
            albedo: images.add(image(base, true)),
            roughness: images.add(image(rough, false)),
            glints: images.add(image(glow, true)),
        }
    }
    pub(super) fn glow(
        &self,
        enabled: bool,
        lit: bool,
        flash: f32,
        palette: Option<crystal_render_api::VisualPokemonModelPalette>,
    ) -> LinearRgba {
        if enabled && lit {
            let ink = palette
                .map_or([98, 205, 238], |p| p.appearance[1])
                .map(crate::pokemon_appearance::linear);
            LinearRgba::new(
                0.075 + 0.50 * ink[0],
                0.075 + 0.73 * ink[1],
                0.075 + 0.73 * ink[2],
                1.,
            )
        } else {
            LinearRgba::new(flash, flash, flash, 1.)
        }
    }
    pub(super) fn needs_update(
        &self,
        m: &StandardMaterial,
        enabled: bool,
        lit: bool,
        uv: Affine2,
    ) -> bool {
        let wet = enabled && lit;
        m.base_color_texture.as_ref() != enabled.then_some(&self.albedo)
            || m.metallic_roughness_texture.as_ref() != wet.then_some(&self.roughness)
            || m.emissive_texture.as_ref() != wet.then_some(&self.glints)
            || m.perceptual_roughness != if wet { 1. } else { 0.92 }
            || m.reflectance != if wet { 0.06 } else { 0.15 }
            || m.diffuse_transmission != if wet { 0.63 } else { 0. }
            || m.ior != if wet { 1.333 } else { 1.5 }
            || m.uv_transform != if enabled { uv } else { Affine2::IDENTITY }
    }
    pub(super) fn apply(&self, m: &mut StandardMaterial, enabled: bool, lit: bool, uv: Affine2) {
        let wet = enabled && lit;
        m.base_color_texture = enabled.then(|| self.albedo.clone());
        m.metallic_roughness_texture = wet.then(|| self.roughness.clone());
        m.emissive_texture = wet.then(|| self.glints.clone());
        m.perceptual_roughness = if wet { 1. } else { 0.92 };
        m.reflectance = if wet { 0.06 } else { 0.15 };
        // A stronger internally scattered cyan water lobe. Closed lofts
        // retain depth writes and opaque eyes/contour; independent spray
        // supplies true translucent edges rather than unsafe self-sorting.
        m.diffuse_transmission = if wet { 0.63 } else { 0. };
        m.ior = if wet { 1.333 } else { 1.5 };
        m.uv_transform = if enabled { uv } else { Affine2::IDENTITY };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kettlurk_current_flow_material_is_periodic_foam_matte_and_phase_safe() {
        let mut lo = 1.;
        let mut hi = 0.;
        let mut crest_lo = 1.;
        let mut crest_hi = 0.;
        let mut water_lo=1.;
        let mut water_hi=0.;
        for i in 0..128 {
            let t = i as f32 / 128.;
            let water = sample(t, 0.25);
            let foam = sample(t, 0.88);
            let eye = sample(t, 0.015);
            assert!(water.roughness < foam.roughness);
            assert!(water.roughness >= 0.71, "broad moving water must not read as glossy ribbon");
            assert!(foam.glint < 0.005);
            assert_eq!(eye.glint, 0.);
            assert_eq!(eye.albedo, 1.);
            assert_eq!(eye.roughness,0.94);
            water_lo=f32::min(water_lo,water.albedo);
            water_hi=f32::max(water_hi,water.albedo);
            assert!((sample(t + 1., 0.25).glint - water.glint).abs() < 0.0001);
            lo = f32::min(lo, water.glint);
            hi = f32::max(hi, water.glint);
            crest_lo = f32::min(crest_lo, foam.albedo);
            crest_hi = f32::max(crest_hi, foam.albedo);
        }
        assert!(
            hi - lo > 0.33 && lo > 0.36,
            "water carries a luminous baseline and actual moving bright current"
        );
        assert!(crest_hi - crest_lo > 0.04);
        assert!(water_hi-water_lo>0.22,"native-scale broad advancing water caustic must not be a static marbled statue");
        assert!(crest_lo > 0.90, "continuous pale surf cannot break into dark patches");
        assert_ne!(phase(0., false), phase(0.5, false));
        assert_eq!(phase(1., true), phase(0., true));
        assert_eq!(phase(0.001, false), phase(0.02, false));
        let mut images = Assets::<Image>::default();
        let surface = Surface::new(&mut images);
        assert_eq!(images.len(), 3);
        for handle in [&surface.albedo, &surface.roughness, &surface.glints] {
            assert_eq!(
                images
                    .get(handle)
                    .unwrap()
                    .texture_descriptor
                    .mip_level_count,
                8
            );
        }
        let mut material = StandardMaterial::default();
        let uv = phase(0.5, false);
        surface.apply(&mut material, true, true, uv);
        assert!(
            material.metallic_roughness_texture.is_some() && material.emissive_texture.is_some()
        );
        assert!(!surface.needs_update(&material, true, true, uv));
        assert_eq!(material.diffuse_transmission, 0.63);
        assert_eq!(material.alpha_mode, AlphaMode::Opaque);
        assert_eq!(material.reflectance, 0.06);
        assert_eq!(material.ior, 1.333);
        assert_eq!(material.specular_transmission, 0.);
        surface.apply(&mut material, false, true, uv);
        assert!(material.base_color_texture.is_none() && material.emissive_texture.is_none());
        assert_eq!(material.uv_transform, Affine2::IDENTITY);
        assert_eq!(material.diffuse_transmission, 0.);
        assert_eq!(material.ior, 1.5);
        surface.apply(&mut material, true, false, uv);
        assert!(
            material.base_color_texture.is_some()
                && material.metallic_roughness_texture.is_none()
                && material.emissive_texture.is_none()
        );
    }
}
