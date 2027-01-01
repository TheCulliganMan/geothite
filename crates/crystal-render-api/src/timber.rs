//! Relief on Minnesota's cabin drawings. A shape can cross metatiles, and
//! two copies of the same metatile can carry completely different furniture.
//! Identify each 16px section by its drawing rather than its collision ID.

mod drawings;
mod farm;
mod flooring;
pub mod mothlight;
mod panes;
pub mod residence;
pub mod storefront;
mod wings;

pub use drawings::{Drawing, Mount, drawing, open, outside, room_drawing, shop_wall, stock};
pub use farm::Farm;
pub use flooring::{Binding, Finish, Flooring, binding, flooring};
pub use panes::{Pane, pane, shop_window};
pub use wings::{bay, service_bay};

/// Live inputs to regional instruments, independent of outdoor lighting.
#[derive(bevy::prelude::Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct RoomInstruments {
    /// Minutes after midnight, or absent outside the regional client.
    pub minute: Option<u16>,
    /// The Grand Marais harbor circuit has power. Split Rock is mechanical.
    pub harbor_power: bool,
    /// The Leech Lake diarist has felt moisture on the end of the rope.
    pub damp_rope: bool,
    /// The Grand Rapids millwright's demonstration wheel has been repaired.
    pub mill_repaired: bool,
    /// The player has received the keeper's CUT disc.
    pub has_cut: bool,
}

/// Complete furnishings assembled from the timber sheet's illustrated sections.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fixture {
    /// Upholstered couch with two cushions and a timber frame.
    Sofa,
    /// Range and icebox.
    Kitchen,
    /// Counter and two woven stools.
    Bar,
    /// Stone fire surround. The firelight on the floor stays flat.
    Hearth,
    /// Five lamps on a suspended brass fitting.
    Chandelier,
    /// Panes above the patch of sunlight.
    Window,
    /// Wooded view over the built-in reading seat.
    ReadingWindow,
    /// Bench beneath the panes.
    WindowSeat,
}

// Above the native glyph range. Tags are visual metadata only. The renderer
// samples the original live image, including palette and time of day.
const BASE: u16 = 0x400;
const SECTIONS: &[(&str, Fixture, usize, usize)] = &[
    ("cushionsWestSE", Fixture::Sofa, 0, 0),
    ("cushionsEastSW", Fixture::Sofa, 1, 0),
    ("runnerWestNE", Fixture::Sofa, 0, 1),
    ("runnerEastNW", Fixture::Sofa, 1, 1),
    ("readingWestNE", Fixture::Sofa, 0, 1),
    ("readingEastNW", Fixture::Sofa, 1, 1),
    ("kitchenNW", Fixture::Kitchen, 0, 0),
    ("kitchenNE", Fixture::Kitchen, 1, 0),
    ("kitchenSW", Fixture::Kitchen, 0, 1),
    ("kitchenSE", Fixture::Kitchen, 1, 1),
    ("kitchenRackSW", Fixture::Kitchen, 0, 1),
    ("kitchenRackSE", Fixture::Kitchen, 1, 1),
    ("barNW", Fixture::Bar, 0, 0),
    ("barNE", Fixture::Bar, 1, 0),
    ("barSW", Fixture::Bar, 0, 1),
    ("barRackSW", Fixture::Bar, 0, 1),
    ("hearthNW", Fixture::Hearth, 0, 0),
    ("hearthNE", Fixture::Hearth, 1, 0),
    ("chandelierNW", Fixture::Chandelier, 0, 0),
    ("chandelierNE", Fixture::Chandelier, 1, 0),
    ("morningLightNW", Fixture::Window, 0, 0),
    ("morningLightNE", Fixture::Window, 1, 0),
    ("windowSeatNW", Fixture::ReadingWindow, 0, 0),
    ("windowSeatNE", Fixture::ReadingWindow, 1, 0),
    ("windowSeatSW", Fixture::WindowSeat, 0, 0),
    ("windowSeatSE", Fixture::WindowSeat, 1, 0),
];

/// Patchwork chosen by the bedspread ink in a residential drawing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quilt {
    /// Green log cabins.
    Pine,
    /// Red sawtooth star.
    Rose,
    /// Blue lake diamonds.
    Lake,
    /// Yellow half-square triangles.
    Wheat,
    /// Violet cross.
    Heather,
}

/// Quilt woven into a tagged bed foot. Other furniture and unmarked
/// squares have no bedspread, even on a reused bedroom block.
pub fn quilt(tile_index: u16) -> Option<Quilt> {
    let Drawing { name, mount: Mount::Single } = drawing(tile_index)? else {
        return None;
    };
    match name {
        "bedSpread2" => Some(Quilt::Pine),
        "bedSpread3" => Some(Quilt::Rose),
        "bedSpread4" => Some(Quilt::Lake),
        "bedSpread5" => Some(Quilt::Wheat),
        "bedSpread7" => Some(Quilt::Heather),
        _ => None,
    }
}

/// Returns a visual source index for all four glyphs in an illustrated
/// section, or `None` to retain the original glyph index.
pub fn furniture(tile_name: &str) -> Option<u16> {
    // The hall and gallery editions use different ink banks for the same forms.
    let tile_name = tile_name
        .strip_prefix("hall")
        .or_else(|| tile_name.strip_prefix("gallery"))
        .unwrap_or(tile_name);
    if let Some(i) = SECTIONS.iter().position(|s| s.0 == tile_name) {
        return BASE.checked_add(u16::try_from(i).ok()?);
    }
    if tile_name.contains("View") {
        return panes::index(tile_name);
    }
    drawings::index(tile_name)
}


/// Resolves a tagged glyph to its fixture and 16px section coordinates.
/// Both stools use the same drawing, so both report section (0, 1).
pub fn section(tile_index: u16) -> Option<(Fixture, usize, usize)> {
    let &(_, fixture, x, y) = SECTIONS.get(usize::from(tile_index.checked_sub(BASE)?))?;
    Some((fixture, x, y))
}
