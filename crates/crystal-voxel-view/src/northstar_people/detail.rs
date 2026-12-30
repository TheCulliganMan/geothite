//! Material coordinates for the Minnesota cast. Preserve the artist's vertex
//! colors and use actual construction ranges for facial articulation. UVs
//! already travel with the prepared mesh through the appearance worker.

use std::ops::Range;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layer {
    Cloth,
    Skin,
    Hair,
    Leather,
    Frames,
    Eye,
    Lash,
    Brow,
    Lip,
    Iris,
    Pack,
    TiedHair,
}

use Layer::{Brow, Cloth, Eye, Frames, Hair, Iris, Lash, Leather, Lip, Pack, Skin, TiedHair};

// Roughness and metal coverage are linear data. The row also identifies
// which contours belong to each facial control, even for a custom outfit.
const CHART: [(Layer, u8, u8); 12] = [
    (Cloth, 234, 0),
    (Skin, 171, 0),
    (Hair, 136, 0),
    (Leather, 154, 0),
    (Frames, 86, 130),
    (Eye, 70, 0),
    (Lash, 213, 0),
    (Brow, 189, 0),
    (Lip, 148, 0),
    // Same finish as the white. Only the iris and its glints follow gaze.
    (Iris, 70, 0),
    // The canvas shell, pocket and embroidery travel together.
    (Pack, 209, 0),
    (TiedHair, 136, 0),
];

impl Layer {
    fn uv(self) -> [f32; 2] {
        // The chart is one texel high. Its spare axis carries the light
        // response for field_figure without another texture or skin stream.
        // Keep each primitive wholly inside one band, including at the lips.
        let response = match self {
            Cloth | Pack => 0,
            Skin | Lip => 1,
            Hair | TiedHair => 2,
            Lash | Brow => 3,
            Frames | Eye | Iris => 4,
            Leather => 5,
        };
        [
            (self as usize as f32 + 0.5) / CHART.len() as f32,
            (response as f32 + 0.5) / 8.0,
        ]
    }

    pub(crate) fn at(uv: [f32; 2]) -> Option<Self> {
        let &(layer, _, _) = CHART.get((uv[0] * CHART.len() as f32) as usize)?;
        (uv == layer.uv()).then_some(layer)
    }
}

pub(super) fn coordinates(
    count: usize,
    finishes: Vec<(Range<usize>, Layer)>,
) -> Vec<[f32; 2]> {
    let mut result = vec![Cloth.uv(); count];
    for (range, layer) in finishes {
        result[range].fill(layer.uv());
    }
    result
}

pub(crate) fn chart() -> Image {
    let pixels = CHART.into_iter().flat_map(|(_, rough, metal)| [255, rough, metal, 255]);
    let mut image = Image::new(
        Extent3d {
            width: CHART.len() as u32,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels.collect(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
