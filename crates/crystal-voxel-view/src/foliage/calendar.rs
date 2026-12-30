//! One set of seasonal inks for field materials and static battle scenery.
//! Each species has its own time to turn, including a later amber tamarack.

use bevy::prelude::{Vec3, Vec4};
use crystal_render_api::CanopySeason;

use crate::mesh::SurfaceMeshData;
use crate::north_light::CROWN_UV;

/// Matches the paint bands carried on the crown mesh. Dormant trees
/// deliberately have no live leaf, including after the snow melts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Leaf {
    Birch,
    Maple,
    Oak,
    Aspen,
    Elm,
    Crabapple,
    Willow,
    Tamarack,
}

impl Leaf {
    pub(crate) const ALL: [Leaf; 8] = [
        Self::Birch, Self::Maple, Self::Oak, Self::Aspen,
        Self::Elm, Self::Crabapple, Self::Willow, Self::Tamarack,
    ];

    /// The same paint band applies to a sapling and its parent canopy.
    /// One step is one f32 ULP at CROWN_UV. Six steps per species describe
    /// motion from the stalk to the leaf tip in grass_vertex.wesl.
    pub(crate) fn tag(self, flex: f32) -> f32 {
        let band = 8 + self as u8 * 6;
        CROWN_UV + (f32::from(band) + (flex * 5.).round().clamp(0., 5.)) / 128.
    }
}

impl super::Tree {
    pub(crate) fn leaf(self) -> Option<Leaf> {
        match self {
            Self::Birch => Some(Leaf::Birch),
            Self::Maple | Self::AtlasMaple => Some(Leaf::Maple),
            Self::Oak | Self::AtlasOak => Some(Leaf::Oak),
            Self::AtlasAspen => Some(Leaf::Aspen),
            Self::AtlasElm => Some(Leaf::Elm),
            Self::Crabapple | Self::FruitingCrabapple => Some(Leaf::Crabapple),
            Self::Willow => Some(Leaf::Willow),
            Self::Tamarack => Some(Leaf::Tamarack),
            _ => None,
        }
    }
}

pub(crate) type Paint = [Vec4; 8];

pub(crate) fn paint(season: CanopySeason) -> Paint {
    if season.spring > 0 {
        let flush = f32::from(season.spring) * 0.01;
        return [
            Vec3::new(0.59, 0.84, 0.24), // paper birch
            Vec3::new(0.61, 0.74, 0.18), // sugar maple
            Vec3::new(0.51, 0.57, 0.17), // bur oak
            Vec3::new(0.45, 0.79, 0.32), // aspen
            Vec3::new(0.38, 0.72, 0.26), // elm
            Vec3::new(0.62, 0.66, 0.19), // crabapple
            Vec3::new(0.69, 0.79, 0.22), // willow
            Vec3::new(0.42, 0.85, 0.20), // tamarack
        ]
        .map(|ink| ink.extend(-flush));
    }
    if season.autumn == 0 {
        return [Vec4::ZERO; 8];
    }
    let day = f32::from(season.autumn) * 0.01;
    let late = ((day - 0.76) / 0.24).clamp(0., 1.);
    [
        (Vec3::new(0.97, 0.63, 0.056), 0.09),
        (Vec3::new(0.99, 0.109, 0.040), 0.02),
        (Vec3::new(0.94, 0.31, 0.064), 0.26),
        (Vec3::new(0.99, 0.78, 0.114), 0.06),
        (Vec3::new(0.88, 0.50, 0.086), 0.17),
        (Vec3::new(0.96, 0.27, 0.062), 0.12),
        (Vec3::new(0.84, 0.62, 0.097), 0.30),
        (Vec3::new(1.00, 0.45, 0.028), 0.38),
    ]
    .map(|(ink, delay)| {
        let strength = ((day - delay) * 2.28).clamp(0., 1.);
        ink.lerp(Vec3::new(0.47, 0.183, 0.056), late * 0.76)
            .extend(strength)
    })
}

/// Battle arenas use an ordinary vertex-color mesh. Apply the same equation
/// as the field vertex shader once when building that day's stage.
pub(crate) fn color_stage(mesh: &mut SurfaceMeshData, season: CanopySeason) {
    if season.autumn == 0 && season.spring == 0 {
        return;
    }
    let palette = paint(season);
    for (&[u, _], color) in mesh.uvs.iter().zip(&mut mesh.colors) {
        let tag = ((u - CROWN_UV) * 128.).round() as usize;
        if !(8..56).contains(&tag) {
            continue;
        }
        let band = (tag - 8) / 6;
        let ink = palette[band];
        if ink.w == 0. {
            continue;
        }
        let rgb = Vec3::new(color[0], color[1], color[2]);
        *color = tint(rgb, ink).extend(color[3]).to_array();
    }
}

/// Tint a folded leaf or a painted crown without shifting the wood below.
pub(crate) fn tint(rgb: Vec3, ink: Vec4) -> Vec3 {
    let light = (rgb.dot(Vec3::new(0.08, 0.87, 0.05)) * 1.63).clamp(0.03, 1.);
    let spring = ink.w < 0.;
    let warmth = if spring { 1. } else { 0.42 + 0.84 * light };
    let mut hue = ink.truncate() * Vec3::new(1., warmth, 0.8 + 0.2 * light);
    if !spring {
        // A red leaf's exposed shoulder turns honey-gold. Keep the cooler
        // veins and folded undersides in the red and copper range.
        let red = (ink.x - ink.y).clamp(0., 1.);
        let rim = ((light - 0.46) / 0.54).clamp(0., 1.);
        hue += Vec3::new(0.12, 0.37, 0.026) * red * rim * rim;
    }
    let target = hue * (0.078 + light * 0.922)
        + Vec3::new(0.012, 0.003, 0.016) * (1. - light);
    let t = ((ink.w.abs() - (1. - light) * 0.31) / 0.68).clamp(0., 1.);
    let mix = t * t * (3. - 2. * t) * if spring { 0.50 } else { 0.97 };
    rgb.lerp(target.min(Vec3::ONE), mix)
}
