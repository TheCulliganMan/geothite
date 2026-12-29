//! The private banks split and re-use metatiles. Keep the place and the
//! illustration together through the visual grid without changing the atlas.

/// Where a single 16px drawing sits. A table has four named quadrants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mount {
    /// An unprefixed named picture.
    Single,
    /// One square of a decorated tabletop, with (column, row).
    Bench(u8, u8),
    /// Upright display.
    Shelf,
    /// Original stock on a local general store's shelves.
    Stock,
    /// A backlit sconce, a stretched canvas or a section of hanging cloth.
    Frieze,
    /// Potted planting in a low trough.
    Trough,
    /// One quadrant of a single museum exhibit, with (column, row).
    Case(u8, u8),
    /// One of four horizontally adjacent sign panels.
    Marquee(u8),
}

/// Issued only for illustrations with a known subject and mount.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Drawing {
    /// Position within the furniture.
    pub mount: Mount,
    /// Canonical subject used by the room drawing.
    pub name: &'static str,
}

// Reserve two separate indices for a walking square and for the unused
// space behind the walls. These never select a piece of furniture.
const OPEN: u16 = 0x800;
const OUTSIDE: u16 = 0x801;
const FIRST: u16 = 0x810;
const CASE: u16 = 0x1300;
const SIGN: u16 = 0x1340;
const STOCK: u16 = 0x1600;
const FRIEZE: u16 = 0x1640;
const WALL: &[&str] = &[
    "OilLamp", "Scallop2", "Scallop3", "Scallop4", "Scallop5", "Scallop6",
    "PictureLeft", "PictureMiddle", "PictureRight", "Picture",
];

/// Recognizes a wall subject only after all four glyphs agree. The original
/// pigment distinguishes the five otherwise identical bolts of fabric.
pub fn shop_wall(name: &str, palette: u8) -> Option<u16> {
    let index = match name {
        "lamp" => 0,
        "valance" | "awning" if (2..=6).contains(&palette) => u16::from(palette) - 1,
        "lift" | "wheel" | "pines" | "sunset" | "towers" => 9,
        _ => {
            let (scene, part) = name.split_at_checked(name.len().checked_sub(1)?)?;
            if !matches!(scene,
                "pineShore" | "timberWheel" | "lakesRail" | "liftSpan" | "quietPines" | "schooner"
                | "paperFalls" | "riverIce" | "prairieSteps" | "redRiver" | "gardenCity"
                | "graniteCrossing" | "bluffPass" | "depotExpress" | "stoneArch"
            ) {
                return None;
            }
            match part {
                "0" => 6,
                "1" => 7,
                "2" => 8,
                _ => return None,
            }
        }
    };
    Some(FRIEZE + index)
}

const GOODS: &[&str] = &[
    "jars", "pansies", "baskets", "linen", "cheese", "packages", "cord", "bread", "post", "soda",
    "books", "tea", "boots", "vials", "fieldBottles", "tins", "mittens", "pack", "toast",
    "firewood", "toolbox", "butter", "stitches", "sparkling", "berries", "spools", "discs",
    "magnets", "float", "waterproof", "kettle", "rolledMap", "nest", "breadRoll", "beacon",
    "firstAid", "paintbox", "bowls", "medicine",
];

/// Stocking code for the complete original shelf illustration.
pub fn stock(name: &str) -> Option<u16> {
    let index = GOODS.iter().position(|&item| item == name)?;
    STOCK.checked_add(u16::try_from(index).ok()?)
}
const EXHIBITS: &[&str] = &["pine", "owletch", "cup", "bowl", "gear", "rock", "boat", "train"];
const MARQUEES: &[&str] = &["MUSIC", "FAIR", "ARENA", "CORNER"];
const MOUNTS: &[(&str, Mount)] = &[
    ("leftBench", Mount::Bench(0, 0)),
    ("rightBench", Mount::Bench(1, 0)),
    ("leftApron", Mount::Bench(0, 1)),
    ("rightApron", Mount::Bench(1, 1)),
    ("display", Mount::Shelf),
    ("trough", Mount::Trough),
    ("", Mount::Single),
];

const SUBJECTS: &[&str] = &[
    "bait", "bell", "boat", "book", "boots", "bottle", "bowl", "box", "bread", "brushes",
    "camera", "canvas", "clock", "cloth", "crock", "cup", "daisy", "float", "fruit", "gear",
    "glass", "house", "jar", "kettle", "lamp", "layer", "leaf", "letters", "log", "loobit",
    "loom", "mallet", "map", "mitten", "mug", "note", "owletch", "paddle", "paint", "permit",
    "pie", "pine", "prize", "question", "quill", "reel", "rillbow", "rock", "rose",
    "sheet", "snow", "spade", "sprouts", "stack", "stamp", "sun", "teapot", "tent",
    "thread", "ticket", "train", "waffle", "wheat", "wind",
    "books", "hymnals", "folders", "dispatch", "spools", "pickles", "lantern", "lanternShelf",
    "mixedBooks", "pillow", "potrose", "potdaisy", "potiris", "potagave", "potleaf", "flowers",
    "bedSpread2", "bedSpread3", "bedSpread4", "bedSpread5", "bedSpread7",
    "pitcher", "flame", "bricks", "counter", "sideboard", "walnutDrawers", "travelChest",
    "receiver", "screen", "ledger", "folio", "paper", "chart", "portrait", "orchidShelf", "cardFile",
    "nets", "oars", "flourBin", "stove", "farmSheaf", "farmPail", "farmApples", "farmCups", "calendar",
    "deskBell", "deskBoxes", "deskEnd", "deskFront", "deskLeft", "deskPlanter",
    "deskRegister", "deskTray", "deskVolumes",
    "toolsTable", "grille", "hay", "keyboard", "rail", "souvenirShelf",
    "keys", "press", "benchL", "benchR",
    "slotFace0", "slotFace1", "slotFace2", "cardFace0", "cardFace1", "cardFace2",
    "storeLedger", "storeTill", "storeCounter", "storeBell", "storeFern", "storeHarvest",
    "storeFlasks", "storePreserves", "storeBread", "storeLantern", "storeFlowers",
    "storeRolls", "storePack", "storeChest", "storeLetters", "storeEnd", "storeWriting",
    "storeClear", "storeRegister", "storeChime", "storeSprig",
];

pub(super) fn index(name: &str) -> Option<u16> {
    for (prefix, items, base) in [("case", EXHIBITS, CASE), ("marquee", MARQUEES, SIGN)] {
        if let Some(stem) = name.strip_prefix(prefix)
            && let Some((item, letter)) = stem.split_at_checked(stem.len().checked_sub(1)?)
            && let Some(index) = items.iter().position(|s| *s == item)
        {
            let q = ["A", "B", "C", "D"].iter().position(|s| *s == letter)?;
            return base.checked_add(u16::try_from(index * 4 + q).ok()?);
        }
    }
    for (slot, &(prefix, _)) in MOUNTS.iter().enumerate() {
        if let Some(item) = name.strip_prefix(prefix)
            && let Some(i) = SUBJECTS.iter().position(|s| *s == item)
        {
            return FIRST.checked_add(u16::try_from(slot * SUBJECTS.len() + i).ok()?);
        }
    }
    None
}

/// Retains the actual room surface at expanded aisles and shadow borders.
/// Windows, interaction points and already assembled fixtures keep their tags.
pub fn room_drawing(name: &str, collision: Option<&str>) -> Option<u16> {
    let tag = super::furniture(name);
    if tag.and_then(super::section).is_some() {
        return tag;
    }
    match collision {
        Some("FLOOR" | "WARP_CARPET_DOWN" | "WARP_CARPET_UP") => {
            Some(super::flooring::index(name).unwrap_or(OPEN))
        }
        Some("DOOR" | "LADDER" | "STAIRCASE") => Some(OPEN),
        Some("HOP_DOWN") if name == "apron" => super::flooring::index(name),
        Some("WALL") if name == "shadow" => Some(OUTSIDE),
        _ => tag,
    }
}

/// Whether this quadrant is a known aisle or doorway.
pub fn open(tile_index: u16) -> bool {
    tile_index == OPEN || super::flooring(tile_index).is_some() || super::binding(tile_index).is_some()
}

/// Whether this quadrant is a solid, unillustrated perimeter square.
pub fn outside(tile_index: u16) -> bool {
    tile_index == OUTSIDE
}

/// Returns the named drawing for a shelf, tabletop or single illustration.
pub fn drawing(tile_index: u16) -> Option<Drawing> {
    if let Some(index) = tile_index.checked_sub(FRIEZE) {
        let name = *WALL.get(usize::from(index))?;
        return Some(Drawing { name, mount: Mount::Frieze });
    }
    if let Some(index) = tile_index.checked_sub(STOCK) {
        let name = *GOODS.get(usize::from(index))?;
        return Some(Drawing { name, mount: Mount::Stock });
    }
    if tile_index >= CASE {
        let (base, items) = if tile_index >= SIGN { (SIGN, MARQUEES) } else { (CASE, EXHIBITS) };
        let i = usize::from(tile_index - base);
        let name = *items.get(i / 4)?;
        let q = (i % 4) as u8;
        let mount = if base == SIGN { Mount::Marquee(q) } else { Mount::Case(q % 2, q / 2) };
        return Some(Drawing { name, mount });
    }
    let i = usize::from(tile_index.checked_sub(FIRST)?);
    let mount = MOUNTS.get(i / SUBJECTS.len())?.1;
    Some(Drawing { mount, name: SUBJECTS[i % SUBJECTS.len()] })
}
