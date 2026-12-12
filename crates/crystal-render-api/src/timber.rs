//! Relief on Minnesota's cabin drawings. A shape can cross metatiles, and
//! two copies of the same metatile can carry completely different furniture.
//! Identify each 16px section by its drawing rather than its collision ID.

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
    ("windowSeatNW", Fixture::Window, 0, 0),
    ("windowSeatNE", Fixture::Window, 1, 0),
    ("windowSeatSW", Fixture::WindowSeat, 0, 0),
    ("windowSeatSE", Fixture::WindowSeat, 1, 0),
];

/// A modeled accent placed on an existing piece of furniture. Each has a
/// corresponding illustration on its own 16px quadrant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Detail {
    /// Wall sconce.
    Lantern,
    /// Bookcase or stack of volumes.
    Books,
    /// Textile bobbins on the sewing cabinet.
    Spools,
    /// Two hinged pages.
    OpenBook,
    /// Ceramic mug.
    Cup,
    /// Glazed jar or bottle.
    Jar,
    /// Brush pot with a fan of brushes.
    Brushes,
    /// Desk lamp with a fabric shade.
    Lamp,
    /// Lidded kettle with a pouring spout.
    Kettle,
    /// Pillow at the head of a quilt.
    Pillow,
    /// Local flowers above a pot.
    Flowers,
}

const DETAILS: &[(&str, Detail)] = &[
    ("lantern", Detail::Lantern),
    ("books", Detail::Books),
    ("hymnals", Detail::Books),
    ("folders", Detail::Books),
    ("dispatch", Detail::Books),
    ("spools", Detail::Spools),
    ("pickles", Detail::Jar),
    ("lanternShelf", Detail::Lantern),
    ("mixedBooks", Detail::Books),
    ("stack", Detail::Books),
    ("book", Detail::OpenBook),
    ("cup", Detail::Cup),
    ("mug", Detail::Cup),
    ("jar", Detail::Jar),
    ("bottle", Detail::Jar),
    ("crock", Detail::Jar),
    ("brushes", Detail::Brushes),
    ("lamp", Detail::Lamp),
    ("kettle", Detail::Kettle),
    ("teapot", Detail::Kettle),
    ("pillow", Detail::Pillow),
    ("potrose", Detail::Flowers),
    ("potdaisy", Detail::Flowers),
    ("potiris", Detail::Flowers),
];

/// Returns a visual source index for all four glyphs in an illustrated
/// section, or `None` to retain the original glyph index.
pub fn furniture(tile_name: &str) -> Option<u16> {
    // The hall and gallery editions use different ink banks for the same forms.
    let tile_name = tile_name
        .strip_prefix("hall")
        .or_else(|| tile_name.strip_prefix("gallery"))
        .unwrap_or(tile_name);
    let i = if let Some(i) = SECTIONS.iter().position(|s| s.0 == tile_name) {
        i
    } else {
        let subject = [
            "leftBench",
            "rightBench",
            "leftApron",
            "rightApron",
            "display",
            "trough",
        ]
        .iter()
        .find_map(|prefix| tile_name.strip_prefix(*prefix))
        .unwrap_or(tile_name);
        SECTIONS.len() + DETAILS.iter().position(|s| s.0 == subject)?
    };
    BASE.checked_add(u16::try_from(i).ok()?)
}

/// Looks up an accessory by visual source index, ignoring ordinary glyphs.
pub fn detail(tile_index: u16) -> Option<Detail> {
    let index = usize::from(tile_index.checked_sub(BASE)?).checked_sub(SECTIONS.len())?;
    DETAILS.get(index).map(|s| s.1)
}

/// Resolves a tagged glyph to its fixture and 16px section coordinates.
/// Both stools use the same drawing, so both report section (0, 1).
pub fn section(tile_index: u16) -> Option<(Fixture, usize, usize)> {
    let &(_, fixture, x, y) = SECTIONS.get(usize::from(tile_index.checked_sub(BASE)?))?;
    Some((fixture, x, y))
}
