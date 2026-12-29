//! Keep the finish and trim of an open 16-pixel drawing. The same floor
//! continues into the negative space between the legs of the furniture.

/// Material of a plain walking square.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Finish {
    /// Knotty light boards.
    Pine,
    /// Straight-grained boards.
    Ash,
    /// Wider boards and extended return aisles.
    #[default]
    Oak,
    /// Alternating perpendicular slats.
    Herringbone,
    /// Staggered stone flags.
    Pavers,
}

/// One of the room's own floor drawings. Bands are on the inside of the tile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Flooring {
    /// Material to use between strips.
    pub finish: Finish,
    /// Inlaid west margin.
    pub west: bool,
    /// Inlaid east margin.
    pub east: bool,
    /// Inlaid south margin.
    pub south: bool,
    /// Graded contact below the back cabinetry.
    pub shade: bool,
    /// Patch of light below the window.
    pub light: bool,
}

const WOOD: u16 = 0x1400;
const FABRIC: u16 = 0x1500;
const FINISHES: &[(&str, Finish)] = &[
    ("pine", Finish::Pine),
    ("ash", Finish::Ash),
    ("herringbone", Finish::Herringbone),
    ("pavers", Finish::Pavers),
    ("oak", Finish::Oak),
    ("joists", Finish::Oak),
    ("capitalBoards", Finish::Oak),
    ("storeOak", Finish::Oak),
];

/// The binding of a native woven panel. True for each outside edge.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Binding {
    /// Side seam lies halfway across the panel, beside bare boards.
    pub inset: bool,
    /// West seam.
    pub west: bool,
    /// East seam.
    pub east: bool,
    /// North seam.
    pub north: bool,
    /// South seam.
    pub south: bool,
}

fn textile(name: &str) -> Option<Binding> {
    if matches!(name, "runnerWestSW" | "runnerWestSE" | "runnerEastSE"
        | "sillNW" | "sillNE" | "joistsNE")
    {
        let west = matches!(name, "runnerWestSW" | "sillNW");
        let east = matches!(name, "runnerEastSE" | "joistsNE");
        let north = name.starts_with("runner");
        return Some(Binding { west, east, north, south: !north, inset: west || east });
    }
    if matches!(name, "cranberryRunner" | "flaxRunner" | "indigoRunner") {
        return Some(Binding { west: true, east: true, ..Binding::default() });
    }
    if name == "apron" {
        return Some(Binding { north: true, south: true, ..Binding::default() });
    }
    if name.starts_with("woven") || name.starts_with("selvedge") {
        let &q = name.as_bytes().last()?;
        if !matches!(q, b'A'..=b'D') {
            return None;
        }
        if name.starts_with("selvedge") {
            return Some(Binding { west: true, east: true, north: q == b'A', south: q == b'B', inset: false });
        }
        return Some(Binding {
            inset: false,
            west: matches!(q, b'A' | b'C'),
            east: matches!(q, b'B' | b'D'),
            north: matches!(q, b'A' | b'B'),
            south: matches!(q, b'C' | b'D'),
        });
    }
    let left = name.ends_with("ExitL") || name == "matWestSE";
    let right = name.ends_with("ExitR") || name == "matEastSW";
    (left || right).then_some(Binding { west: left, east: right, north: true, south: true, inset: false })
}

pub(super) fn index(name: &str) -> Option<u16> {
    if let Some(binding) = textile(name) {
        return Some(FABRIC | u16::from(binding.west) | (u16::from(binding.east) << 1)
            | (u16::from(binding.north) << 2) | (u16::from(binding.south) << 3)
            | (u16::from(binding.inset) << 4));
    }
    let name = match name {
        "cushionsWestNW" | "cushionsWestSW" | "runnerWestNW" => "oakWest",
        "sillSW" => "oakWestSouth",
        "postSE" => "oakEastSouth",
        "sillSE" | "matWestSW" | "matEastSE" => "oakSouth",
        "postNE" | "afternoonNE" | "afternoonSE" => "oakEastLight",
        "morningLightSW" | "morningLightSE" | "hearthSW" | "hearthSE" | "firelightNW"
        | "firelightNE" | "firelightSW" | "firelightSE" | "afternoonNW" | "afternoonSW" => "oakLight",
        "cushionsEastNW" | "cushionsEastNE" | "cushionsEastSE" | "cushionsWestNE"
        | "loungeNW" | "loungeNE" | "loungeSW" | "loungeSE" | "planksNW" | "planksNE"
        | "planksSW" | "planksSE" | "planksEastNW" | "planksEastNE" | "planksEastSW"
        | "planksEastSE" | "chandelierSW" | "chandelierSE" | "runnerEastNE"
        | "matWestNW" | "matWestNE" | "matEastNW" | "postNW" => "oak",
        _ => name,
    };
    let (slot, (prefix, _)) = FINISHES.iter().enumerate()
        .find(|(_, (prefix, _))| name.starts_with(*prefix))?;
    let cut = name.strip_prefix(*prefix)?;
    let (shade, light) = (cut.contains("Shade"), cut.contains("Light"));
    let west = cut.contains("West");
    let east = cut.contains("East");
    let south = cut.contains("South") || cut.ends_with("Corner") || matches!(cut, "SW" | "SE");
    let slot = u16::try_from(slot).ok()?;
    Some(WOOD | slot | (u16::from(west) << 3) | (u16::from(east) << 4)
        | (u16::from(south) << 5) | (u16::from(shade) << 6) | (u16::from(light) << 7))
}

/// Returns the surface of a private room's plain aisle. A rug or other
/// illustrated walking square has no substitute floor.
pub fn flooring(tile_index: u16) -> Option<Flooring> {
    if !(WOOD..FABRIC).contains(&tile_index) {
        return None;
    }
    Some(Flooring {
        finish: FINISHES.get(usize::from(tile_index & 7))?.1,
        west: tile_index & 8 != 0,
        east: tile_index & 16 != 0,
        south: tile_index & 32 != 0,
        shade: tile_index & 64 != 0,
        light: tile_index & 128 != 0,
    })
}

/// Returns which edges carry the binding on this original carpet panel.
pub fn binding(tile_index: u16) -> Option<Binding> {
    (tile_index & !31 == FABRIC).then_some(Binding {
        inset: tile_index & 16 != 0,
        west: tile_index & 1 != 0,
        east: tile_index & 2 != 0,
        north: tile_index & 4 != 0,
        south: tile_index & 8 != 0,
    })
}
