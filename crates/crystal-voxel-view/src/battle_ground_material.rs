//! Original battlefield PBR surface sets. These textures are relative to the
//! authored stage pigment, and never enter an actor, HUD or source effect.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use crystal_render_api::VisualBattleEnvironment as Env;

pub(super) const COUNT: usize = 7;
const WOODLAND: usize = 0;
const BEACH: usize = 1;
const ICE: usize = 2;
const SLATE: usize = 3;
pub(super) const BRULE_BASALT: usize = 4;
pub(super) const BRULE_SHELF: usize = 5;
pub(super) const BRULE_FALLS: usize = 6;
pub(super) fn slot(env: Env) -> Option<usize> {
    Some(match env {
        Env::Meadow | Env::Forest => WOODLAND,
        Env::Water => BEACH,
        Env::Ice => ICE,
        Env::Cave => SLATE,
        Env::Interior => return None,
    })
}
macro_rules! maps {
    ($key:literal) => {
        [
            include_bytes!(concat!(
                "../../../assets/terrain/battle/",
                $key,
                "-albedo.png"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../../../assets/terrain/battle/",
                $key,
                "-normal.png"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../../../assets/terrain/battle/",
                $key,
                "-roughness.png"
            ))
            .as_slice(),
        ]
    };
}
fn encoded(slot: usize) -> [&'static [u8]; 3] {
    match slot {
        WOODLAND => maps!("woodland"),
        BEACH => maps!("shore"),
        ICE => maps!("ice"),
        SLATE => maps!("slate"),
        BRULE_BASALT => maps!("brule-basalt"),
        BRULE_SHELF => maps!("brule-shelf"),
        BRULE_FALLS => maps!("brule-falls"),
        _ => unreachable!(),
    }
}
fn image(bytes: &[u8], srgb: bool) -> Image {
    let pixels = image::load_from_memory(bytes)
        .expect("authored battlefield terrain PNG")
        .into_rgba8();
    let mut out = Image::new(
        Extent3d {
            width: pixels.width(),
            height: pixels.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.into_raw(),
        if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        },
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    out.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    // Real mipmaps prevent moving alias/shimmer on the oblique battle floor.
    if srgb {
        crate::texture_filtering::mipmap(&mut out, None);
    }
    out
}

// A distant patch of rough stone can have the same average normal as a
// mirror. Transfer the unresolved slope variation to its specular lobe
// before normalizing the direction for the next level.
fn relief_texel(normal: &[u8], finish: &[u8], offsets: [usize; 4]) -> ([u8; 4], [u8; 4]) {
    let mut mean = Vec3::ZERO;
    let mut alpha = 0_u16;
    let mut channels = [0_u16; 4];
    let mut width_squared = 0.0;
    for i in offsets {
        let rgb = Vec3::new(normal[i] as f32, normal[i + 1] as f32, normal[i + 2] as f32);
        mean += (rgb - Vec3::splat(127.5)).normalize_or_zero();
        alpha += u16::from(normal[i + 3]);
        for (sum, &value) in channels.iter_mut().zip(&finish[i..i + 4]) {
            *sum += u16::from(value);
        }
        // Bevy squares perceptual roughness to get the GGX width.
        let roughness = f32::from(finish[i + 1]) / 255.0;
        width_squared += roughness.powi(4);
    }
    mean *= 0.25;
    let variance = (1.0 - mean.length_squared()).max(0.0);
    let width = (0.25 * width_squared + 0.5 * variance).min(1.0).sqrt();
    let mut filtered = channels.map(|sum| ((sum + 2) / 4) as u8);
    filtered[1] = (255.0 * width.sqrt()).round() as u8;

    let direction = mean.try_normalize().unwrap_or(Vec3::Z);
    let [r, g, b] = ((direction + Vec3::ONE) * 127.5).round().to_array();
    ([r as u8, g as u8, b as u8, ((alpha + 2) / 4) as u8], filtered)
}

// The original normal and metallic-roughness images share the same UVs
// and texel grid. Keep both base levels byte-for-byte as authored.
fn relief_maps(normal: &[u8], roughness: &[u8]) -> (Image, Image) {
    let mut normals = image(normal, false);
    let mut finish = image(roughness, false);
    assert_eq!(
        normals.texture_descriptor.size, finish.texture_descriptor.size,
        "battlefield relief maps must share a texel grid"
    );
    let (mut w, mut h) = (normals.width() as usize, normals.height() as usize);
    let normal_data = normals.data.as_mut().expect("decoded battlefield normals");
    let finish_data = finish.data.as_mut().expect("decoded battlefield roughness");
    let extra = normal_data.len() / 3;
    normal_data.reserve_exact(extra);
    finish_data.reserve_exact(extra);
    let mut offset = 0;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let next = normal_data.len();
        for y in 0..nh {
            for x in 0..nw {
                let at = |dx: usize, dy: usize| {
                    offset + ((2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)) * 4
                };
                let offsets = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                let (n, f) = relief_texel(normal_data, finish_data, offsets);
                normal_data.extend_from_slice(&n);
                finish_data.extend_from_slice(&f);
            }
        }
        offset = next;
        w = nw;
        h = nh;
        normals.texture_descriptor.mip_level_count += 1;
        finish.texture_descriptor.mip_level_count += 1;
    }
    crate::texture_filtering::filter_mips(&mut normals);
    crate::texture_filtering::filter_mips(&mut finish);
    (normals, finish)
}
/// Porous ground darkens first. A thin reflective film appears only as
/// rainfall builds. Keep the authored variation in the roughness texture.
pub(super) struct Finish {
    albedo: f32,
    pub(super) roughness: f32,
    pub(super) reflectance: f32,
}

impl Finish {
    pub(super) fn new(slot: usize, powder: bool, rain: f32) -> Self {
        if powder {
            return Self { albedo: 1., roughness: 0.91, reflectance: 0.15 };
        }
        let (absorption, sheen) = match slot {
            WOODLAND => (0.20, 0.16),
            BEACH => (0.24, 0.22),
            BRULE_SHELF => (0.28, 0.29),
            _ => (0., 0.),
        };
        let t = ((rain - 0.02) / 0.88).clamp(0., 1.);
        let soaked = t * t * (3. - 2. * t);
        let film = sheen * soaked * soaked;
        let dry = if matches!(slot, ICE | BRULE_FALLS) { 0.34 } else { 0.15 };
        Self {
            albedo: 1. - absorption * soaked,
            roughness: 1. - film,
            reflectance: dry + 0.86 * film,
        }
    }

    pub(super) fn tint(&self, base: Color) -> Color {
        if self.albedo == 1. {
            return base;
        }
        let color = base.to_linear();
        Color::linear_rgb(
            color.red * self.albedo,
            color.green * self.albedo,
            color.blue * self.albedo,
        )
    }
}

pub(super) fn material(
    i: usize,
    images: &mut Assets<Image>,
    vertex_lighting: bool,
) -> StandardMaterial {
    let [albedo, normal, roughness] = encoded(i);
    let base = images.add(image(albedo, true));
    // Software's unlit, baked lighting retains actual albedo texture detail
    // without paying for unsupported normal-map BRDF. Hardware uses all three
    // authored maps in the conventional PBR pipeline.
    let (norm, rough) = if vertex_lighting {
        (None, None)
    } else {
        let (normals, finish) = relief_maps(normal, roughness);
        (Some(images.add(normals)), Some(images.add(finish)))
    };
    let dry = Finish::new(i, false, 0.);
    StandardMaterial {
        base_color_texture: Some(base),
        normal_map_texture: norm,
        metallic_roughness_texture: rough,
        perceptual_roughness: dry.roughness,
        reflectance: dry.reflectance,
        metallic: 0.,
        unlit: vertex_lighting,
        ..default()
    }
}

/// Reuse the woodland normal field under a layer of powder. Extract only
/// the fine value variation from the retained, mipmapped albedo so buried
/// leaf colors do not turn the snow pink or green. The ice map has cracks
/// and is reserved for genuinely frozen ground.
pub(super) fn snow(woodland: &StandardMaterial, images: &mut Assets<Image>) -> StandardMaterial {
    let mut material = woodland.clone();
    material.perceptual_roughness = Finish::new(WOODLAND, true, 0.).roughness;
    material.metallic_roughness_texture = None;
    material.base_color_texture = woodland.base_color_texture.as_ref().and_then(|handle| {
        let mut image = images.get(handle)?.clone();
        let bytes = image.data.as_mut()?;
        // Rgba8UnormSrgb, including the full chain of filtered levels.
        for pixel in bytes.chunks_exact_mut(4) {
            let value = (54 * u16::from(pixel[0])
                + 183 * u16::from(pixel[1])
                + 19 * u16::from(pixel[2]))
                >> 8;
            pixel[..3].fill(((value + 236) / 2) as u8);
        }
        Some(images.add(image))
    });
    material
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brule_shelf_is_dark_varied_bedrock_not_pale_paving() {
        let [albedo, _, roughness] = encoded(BRULE_SHELF);
        let pixels = image::load_from_memory(albedo).unwrap().into_rgb8();
        let rough = image::load_from_memory(roughness).unwrap().into_rgb8();
        let mut luminance: Vec<u16> = pixels.pixels().map(|p| {
            (54 * u16::from(p[0]) + 183 * u16::from(p[1]) + 19 * u16::from(p[2])) / 256
        }).collect();
        luminance.sort_unstable();
        let percentile = |q: usize| luminance[luminance.len() * q / 100];
        // Texture alone is naturally charcoal slate, not nearly-white
        // mortar/pavers. Existing stage lighting and native shore tint still
        // control wetness and the combat plane; darker cracks remain subtle.
        assert!((125..=180).contains(&percentile(50)));
        assert!(percentile(95) < 196);
        assert!(percentile(90) - percentile(10) >= 12);
        assert!(rough.pixels().all(|p| p[0] == 255 && p[2] == 0));
        let wet = rough.pixels().filter(|p| p[1] < 185).count();
        assert!(wet > 1000 && wet < (rough.width() * rough.height()) as usize / 2);
    }

    #[test]
    fn unresolved_slopes_broaden_the_highlight_without_changing_flat_ground() {
        let finish = [255, 84, 0, 255].repeat(4);
        let flat = [128, 128, 255, 255].repeat(4);
        let ridged = [204, 128, 230, 255, 51, 128, 230, 255].repeat(2);
        let offsets = [0, 4, 8, 12];
        let (normal, smooth) = relief_texel(&flat, &finish, offsets);
        assert_eq!(normal, [128, 128, 255, 255]);
        assert_eq!(smooth, [255, 84, 0, 255]);
        let (normal, rough) = relief_texel(&ridged, &finish, offsets);
        assert_eq!(normal, [128, 128, 255, 255]);
        assert!(rough[1] > smooth[1]);
        assert_eq!([rough[0], rough[2], rough[3]], [255, 0, 255]);
    }

    #[test]
    fn all_original_battle_surfaces_decode_and_keep_linear_material_channels() {
        for i in 0..COUNT {
            let [albedo, normal, rough] = encoded(i);
            let (normals, finish) = relief_maps(normal, rough);
            for (image, srgb) in [(image(albedo, true), true), (normals, false), (finish, false)] {
                assert_eq!(image.texture_descriptor.size.width, 512);
                assert_eq!(image.texture_descriptor.size.height, 512);
                assert!(image.texture_descriptor.mip_level_count > 1);
                assert_eq!(
                    image.texture_descriptor.format,
                    if srgb {
                        TextureFormat::Rgba8UnormSrgb
                    } else {
                        TextureFormat::Rgba8Unorm
                    }
                );
            }
        }
    }
}
