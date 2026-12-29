//! The panel letter identifies one column of a continuous view. Repeated
//! native blocks may show different parts of different window drawings.

/// A named backdrop in a residential sash, in 16px movement squares.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pane {
    /// Shared artwork for the entire opening.
    pub view: &'static str,
    /// Total width of the complete drawing.
    pub width: u8,
    /// Column from the west edge.
    pub column: u8,
}

const FIRST: u16 = 0x1000;
const STRIDE: usize = 5;
const VIEWS: &[(&str, u8)] = &[
    ("cityView2x0", 2), ("cityView2x1", 2), ("cityView3x1", 3),
    ("cityView4x0", 4), ("cityView4x1", 4), ("cityView4x2", 4),
    ("cityView5x1", 5), ("domeView4x0", 4), ("domeView4x1", 4),
    ("domeView4x2", 4), ("fieldView3x0", 3), ("fieldView4x0", 4),
    ("fieldView4x1", 4), ("fieldView4x2", 4), ("fieldView5x1", 5),
    ("iceView3x0", 3), ("lakeView2x0", 2), ("lakeView2x1", 2),
    ("lakeView3x0", 3), ("lakeView3x1", 3), ("lakeView4x0", 4),
    ("lakeView4x1", 4), ("lakeView5x1", 5), ("liftView1x0", 1),
    ("liftView2x0", 2), ("liftView2x2", 2), ("liftView3x0", 3),
    ("liftView3x1", 3), ("liftView4x0", 4), ("liftView4x1", 4),
    ("liftView5x1", 5), ("riverView3x0", 3), ("riverView3x1", 3),
    ("riverView4x0", 4), ("riverView4x1", 4), ("riverView4x2", 4),
    ("riverView5x1", 5), ("stageView4x0", 4), ("stageView4x1", 4),
    ("stageView4x2", 4), ("woodView1x0", 1), ("woodView2x0", 2),
    ("woodView2x1", 2), ("woodView3x0", 3), ("woodView4x0", 4),
    ("woodView4x1", 4),
];

pub(super) fn index(name: &str) -> Option<u16> {
    let (key, column) = match *name.as_bytes().last()? {
        letter @ b'A'..=b'E' => (&name[..name.len() - 1], letter - b'A'),
        _ => (name, 0),
    };
    let slot = VIEWS.iter().position(|&(key_name, width)| {
        key_name == key && column < width && (name == key) == (width == 1)
    })?;
    FIRST.checked_add(u16::try_from(slot * STRIDE + usize::from(column)).ok()?)
}

/// Encodes a validated shop opening. The compact version is a complete
/// pair of outer jambs. The longer mural spans both full sashes.
pub fn shop_window(map: &str, width: usize, column: usize) -> Option<u16> {
    let view = match (width, map) {
        (4, "MnMoorheadMart") => "fieldView4x2",
        (4, "MnBrainerdMart" | "MnGrandRapidsMart") => "riverView4x0",
        (4, "MnWinonaMart" | "MnStPaulRiversideSupplies") => "riverView4x1",
        (4, "MnInternationalFallsMart") => "riverView4x2",
        (4, "MnElyMart") => "woodView4x1",
        (4, "MnBemidjiMart" | "MnDetroitLakesMart") => "lakeView4x0",
        (4, "MnGrandMaraisMart") => "lakeView4x1",
        (4, "MnDuluthMaritimeCoop1F") => "liftView4x1",
        (2, "MnDuluthDockSupplies" | "MnDuluthLakeOutfitter") => "liftView2x0",
        (2, "MnDuluthHillSupplies") => "woodView2x1",
        (2, "MnStPaulLowertownCafe" | "MnStPaulLowertownCrafts") => "cityView2x0",
        (2, "MnStPaulWestSeventhBakery") => "cityView2x1",
        _ => return None,
    };
    let slot = VIEWS.iter().position(|&(key, w)| {
        key == view && width == usize::from(w) && column < width
    })?;
    FIRST.checked_add(u16::try_from(slot * STRIDE + column).ok()?)
}

/// Resolves a view only for an actual authored column.
pub fn pane(tile_index: u16) -> Option<Pane> {
    let i = usize::from(tile_index.checked_sub(FIRST)?);
    let &(view, width) = VIEWS.get(i / STRIDE)?;
    let column = (i % STRIDE) as u8;
    (column < width).then_some(Pane { view, width, column })
}
