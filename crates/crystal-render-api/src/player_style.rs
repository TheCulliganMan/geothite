//! Local player's resolved colors and silhouette, shared by both 3D scenes.

use bevy::prelude::Resource;

/// The selected haircut, independent of the underlying character rig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerHair {
    Sweep,
    Curls,
    Bob,
    Crop,
    Ponytail,
    Braids,
    /// A bare scalp, including the temples and nape.
    Bald,
    /// A single dyed ponytail tied at the crown of a shaved head.
    HighPony,
}

/// Headwear worn over the selected hair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerHeadwear {
    None,
    Cap,
    Beanie,
    Band,
}

/// Shape of the eyes at rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerEyes {
    Open,
    Soft,
    Bold,
    Wink,
    Happy,
}

/// Cheek detail independent of skin tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerMarks {
    None,
    Specks,
    Blush,
    Stripe,
    Star,
}

/// Eyewear fitted to the same head as the selected hair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerGlasses {
    None,
    Round,
    Square,
    Shades,
    Visor,
}

/// Mouth and brow expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerExpression {
    Smile,
    Grin,
    Calm,
    Focus,
    Wow,
}

/// Body proportions. Movement and collision remain independent of build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerBuild {
    Medium,
    Slim,
    Broad,
}

/// Upper garment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerJacket {
    Parka,
    Hoodie,
    Vest,
    Fleece,
    Cape,
    Shell,
}

/// Lower garment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerBottoms {
    Pants,
    Shorts,
    Skirt,
    Cargo,
}

/// Visible field bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerBag {
    Pack,
    Sling,
    Pouch,
    None,
}

/// Decoration on the player's outfit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerEmblem {
    Star,
    Heart,
    Pine,
    Moon,
    Bolt,
    None,
}

/// Appearance of the local player. All color samples are sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerStyle {
    pub skin: [u8; 3],
    pub hair: [u8; 3],
    pub coat: [u8; 3],
    pub trim: [u8; 3],
    pub haircut: PlayerHair,
    pub headwear: PlayerHeadwear,
    pub eyes: PlayerEyes,
    pub iris: [u8; 3],
    pub marks: PlayerMarks,
    pub glasses: PlayerGlasses,
    pub expression: PlayerExpression,
    pub build: PlayerBuild,
    pub jacket: PlayerJacket,
    pub bottoms: PlayerBottoms,
    pub pants: [u8; 3],
    pub boots: [u8; 3],
    pub bag: PlayerBag,
    pub emblem: PlayerEmblem,
}

/// A missing design uses the original trainer artwork in the field and battle.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VisualPlayerAppearance(pub Option<PlayerStyle>);
