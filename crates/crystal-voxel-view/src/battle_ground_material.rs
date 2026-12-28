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
pub(super) const BRULE_BASALT: usize = 4;
pub(super) const BRULE_SHELF: usize = 5;
pub(super) const BRULE_FALLS: usize = 6;
pub(super) fn slot(env: Env) -> Option<usize> {
    Some(match env {
        Env::Meadow | Env::Forest => 0,
        Env::Water => 1,
        Env::Ice => 2,
        Env::Cave => 3,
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
        0 => maps!("woodland"),
        1 => maps!("shore"),
        2 => maps!("ice"),
        3 => maps!("slate"),
        BRULE_BASALT => maps!("brule-basalt"),
        BRULE_SHELF => maps!("brule-shelf"),
        BRULE_FALLS => maps!("brule-falls"),
        _ => unreachable!(),
    }
}
fn image(bytes: &[u8], srgb: bool, normal: bool) -> Image {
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
    } else {
        linear_mipmap(&mut out, normal);
    }
    out
}
// Hardware material channels are linear data, not SRGB colors. Average
// their exact RGBA levels; normal maps additionally renormalize each vector.
fn linear_mipmap(image: &mut Image, normal_map: bool) {
    let (mut w, mut h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let mut offset = 0;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh * 4);
        for y in 0..nh {
            for x in 0..nw {
                let mut v = Vec3::ZERO;
                let mut a = 0.;
                for dy in 0..2 {
                    for dx in 0..2 {
                        let i =
                            offset + ((2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)) * 4;
                        v += Vec3::new(data[i] as f32, data[i + 1] as f32, data[i + 2] as f32);
                        a += data[i + 3] as f32;
                    }
                }
                v /= 4.;
                if normal_map {
                    v = ((v / 127.5 - Vec3::ONE).normalize_or_zero() + Vec3::ONE) * 127.5;
                }
                next.extend([
                    v.x.round() as u8,
                    v.y.round() as u8,
                    v.z.round() as u8,
                    (a / 4.).round() as u8,
                ]);
            }
        }
        offset = data.len();
        data.extend(next);
        w = nw;
        h = nh;
        image.texture_descriptor.mip_level_count += 1;
    }
}
pub(super) fn material(
    i: usize,
    images: &mut Assets<Image>,
    vertex_lighting: bool,
) -> StandardMaterial {
    let [albedo, normal, roughness] = encoded(i);
    let base = images.add(image(albedo, true, false));
    // Software's unlit, baked lighting retains actual albedo texture detail
    // without paying for unsupported normal-map BRDF. Hardware uses all three
    // authored maps in the conventional PBR pipeline.
    let (norm, rough) = if vertex_lighting {
        (None, None)
    } else {
        (
            Some(images.add(image(normal, false, true))),
            Some(images.add(image(roughness, false, false))),
        )
    };
    StandardMaterial {
        base_color_texture: Some(base),
        normal_map_texture: norm,
        metallic_roughness_texture: rough,
        perceptual_roughness: 1.,
        reflectance: if i == 2 || i == BRULE_FALLS { 0.34 } else { 0.15 },
        metallic: 0.,
        unlit: vertex_lighting,
        ..default()
    }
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
    fn all_original_battle_surfaces_decode_and_keep_linear_material_channels() {
        for i in 0..COUNT {
            let [albedo, normal, rough] = encoded(i);
            for (bytes, srgb, norm) in [
                (albedo, true, false),
                (normal, false, true),
                (rough, false, false),
            ] {
                let image = image(bytes, srgb, norm);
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
