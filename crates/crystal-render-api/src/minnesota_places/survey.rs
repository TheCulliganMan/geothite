//! Shared marks on the five lower cave maps, in full 32-pixel blocks.

/// An installed survey fixture. The map scripts own the flags and changeblocks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Survey {
    /// Brass token on the west plinth.
    Token,
    /// The engraved numeral on the northwest stone.
    Six,
    /// Hoist handwheel.
    Signal,
    /// Drain ring beside the aquifer.
    Sluice,
    /// Control opposite the granite marker.
    Latch,
    /// Closed passage, oriented across either a row or a column.
    Gate,
    /// Registry of an inspectable cache, including after collection.
    Cache,
}

/// Look up a mark by its original position and the *current* metatile.
/// Both open shortcuts and drained spillways have plain floor identities.
pub fn survey(map: &str, x: i32, y: i32, block: u16) -> Option<Survey> {
    Some(match (map, x, y, block) {
        ("MnR10CaveB1F", 3, 4, 0x61) => Survey::Token,
        ("MnR17CaveB1F", 4, 2, 0x61) => Survey::Six,
        ("MnR10CaveB1F", 12, 10, 0x60) => Survey::Signal,
        ("MnR13CaveB1F", 10, 8, 0x60) => Survey::Sluice,
        ("MnR17CaveB1F", 16, 10, 0x60) => Survey::Latch,
        ("MnR10CaveB1F", 10, 6, 0x34)
        | ("MnR10CaveB1F", 13, 9, 0x34)
        | ("MnR13CaveB1F" | "MnR17CaveB1F", 11, 6, 0x34) => Survey::Gate,
        ("MnR10CaveB1F", 16, 1, 0x50)
        | ("MnR13CaveB1F", 15, 3, 0x50)
        | ("MnR17CaveB1F", 16, 4, 0x50)
        | ("MnR17CaveB2F", 14, 2, 0x48)
        | ("MnR20CaveB1F", 17, 2, 0x48) => Survey::Cache,
        _ => return None,
    })
}
