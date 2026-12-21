//! A native 160 by 96 lake above the existing two-line message box.
//! The sky stays still as the sparks gather. No full-screen palette flashes.

use super::{BUILD, CRY, REVEAL, SUCCESS, Scene};
use crate::bevy_shell::{
    Assets, Commands, Extent3d, FieldCommandMarker, Handle, Image, ImageSampler, RenderAssetUsages,
    Sprite, TextureDimension, TextureFormat, Transform, Vec2,
};

pub(in crate::bevy_shell) struct Stage {
    lake: Vec<u8>,
    handle: Handle<Image>,
}

fn dot(pixels: &mut [u8], x: i32, y: i32, rgb: [u8; 3]) {
    if (0..160).contains(&x) && (0..96).contains(&y) {
        let i = (y * 160 + x) as usize * 4;
        pixels[i..i + 3].copy_from_slice(&rgb);
    }
}

fn star(pixels: &mut [u8], x: i32, y: i32, size: i32, ink: [u8; 3]) {
    for n in -size..=size {
        dot(pixels, x, y + n, ink);
        if n.abs() < size {
            dot(pixels, x + n, y, ink);
        }
    }
}

fn lake() -> Vec<u8> {
    let mut pixels = vec![255; 160 * 96 * 4];
    let sky = [
        [18, 23, 53],
        [27, 35, 74],
        [35, 54, 93],
        [40, 80, 116],
        [57, 113, 139],
        [94, 158, 165],
        [148, 201, 187],
        [198, 234, 204],
    ];
    for x in 0_i32..160 {
        let edge = (x - 80).abs();
        let ridge = 69 - edge / 6 + (x / 7 % 5 - 2).abs();
        for y in 0_i32..96 {
            let distance = (((x - 80).pow(2) + (y - 48).pow(2)) as f32).sqrt() as i32;
            let grain = (x + y) % 2 * 2;
            let glow = (60 - distance + grain).max(0) / 8;
            let color = if y >= 71 {
                let glint = ((x / 4 + 7 * y) * 11 + y / 3) % 13;
                if edge < 34 - (y - 71) / 2 && glint < 8 {
                    sky[if glint < 3 { 5 } else { 4 }]
                } else if glint < 3 {
                    sky[3]
                } else {
                    sky[if y < 81 { 2 } else { 1 }]
                }
            } else if y >= ridge && edge > 29 {
                sky[2]
            } else {
                sky[(glow + y / 22).min(7) as usize]
            };
            dot(&mut pixels, x, y, color);
        }
    }
    for x in 0_i32..160 {
        let edge = (x - 80).abs();
        if edge < 34 {
            continue;
        }
        let height = 2 + (edge - 34) / 6 + (x * 17 % 5);
        for y in 0..height {
            let half = (height - y) / 4;
            for dx in -half..=half {
                dot(&mut pixels, x + dx, 70 - y, sky[1]);
            }
        }
    }
    for (x, h) in [
        (1, 27),
        (9, 22),
        (18, 14),
        (24, 9),
        (134, 10),
        (143, 18),
        (156, 30),
    ] {
        for y in 0..h {
            let half = (y / 3 - y % 5 / 2).max(0);
            for dx in -half..=half {
                dot(&mut pixels, x + dx, 71 - h + y, sky[0]);
            }
        }
    }
    for i in 0..38 {
        let x = (i * 47 + 3) % 160;
        let y = (i * i * 7 + 11 * i + 3) % 49;
        if (x - 80_i32).abs() > 35 || y < 11 {
            star(&mut pixels, x, y, if i % 9 == 0 { 2 } else { 0 }, sky[6]);
        }
    }
    star(&mut pixels, 80, 8, 4, [255, 239, 165]);
    pixels
}

fn sparks(pixels: &mut [u8], frame: u16) {
    let t = f32::from(frame.saturating_sub(BUILD)) / f32::from(REVEAL - BUILD);
    for i in 0..16 {
        let phase = i as f32 * std::f32::consts::TAU / 16.;
        let (angle, radius) = if frame < REVEAL {
            let inward = (t * 1.5 + i as f32 / 4.).fract();
            (phase + 4. * t * t, 68. - 39. * inward)
        } else {
            let out = f32::from(frame - REVEAL) / f32::from(SUCCESS - REVEAL);
            (
                phase + 4.,
                30. + (96. + (i % 3) as f32 * 6.) * out * (2. - out),
            )
        };
        let x = 80 + (radius * angle.cos()).round() as i32;
        let y = 48 + (radius * angle.sin()).round() as i32;
        let size = if frame >= REVEAL && frame < CRY {
            3
        } else {
            (i + i32::from(frame / 8)) % 3
        };
        let ink = if i % 3 == 0 {
            [255, 221, 134]
        } else {
            [234, 255, 244]
        };
        star(pixels, x, y, size, ink);
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    scene: &Scene,
    cache: &mut Option<Stage>,
    images: &mut Assets<Image>,
) {
    let stage = cache.get_or_insert_with(|| {
        let lake = lake();
        let mut image = Image::new(
            Extent3d {
                width: 160,
                height: 96,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            lake.clone(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        Stage {
            lake,
            handle: images.add(image),
        }
    });
    if let Some(mut image) = images.get_mut(&stage.handle)
        && let Some(pixels) = image.data.as_mut()
    {
        pixels.copy_from_slice(&stage.lake);
        if !scene.reduced_motion && (BUILD..SUCCESS).contains(&scene.frame) {
            sparks(pixels, scene.visual_phase());
        }
    }
    commands.spawn((
        Sprite {
            image: stage.handle.clone(),
            custom_size: Some(Vec2::new(640., 384.)),
            ..Default::default()
        },
        Transform::from_xyz(0., 96., 7.0),
        FieldCommandMarker,
    ));
}
