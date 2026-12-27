//! Local drawings without a complete source-kit equivalent. Match only the
//! authored quadrants occupied by the object so adjacent floor, stairs, exits
//! and trainer positions keep their native elevation.

use crystal_render_api::VisualTileSource;

use crate::profile::{CellShape, SolidKind};

#[path = "ely_lodge.rs"]
mod ely_lodge;

const NW: u8 = 0;
const NE: u8 = 1;
const SW: u8 = 2;
const SE: u8 = 3;

pub(crate) fn shape(source: &VisualTileSource) -> Option<CellShape> {
    if source.subtile_column >= 4 || source.subtile_row >= 4 {
        return None;
    }
    if let Some(shape) = ely_lodge::shape(source) {
        return Some(shape);
    }
    let quadrant = source.subtile_row / 2 * 2 + source.subtile_column / 2;
    let height = match (source.tileset_id.as_ref(), source.metatile_id, quadrant) {
        // The other three quadrants are open snow. Require each original
        // glyph as well as the bank so a partial redraw stays on its tiles.
        ("mn_winter_grand_rapids", id @ (0x91 | 0x92), NW) => {
            let glyph = if id == 0x91 { 0xeb } else { 0xef };
            let offset = u16::from(2 * source.subtile_row + source.subtile_column);
            if source.tile_index != glyph + offset {
                return None;
            }
            if id == 0x91 { 16. } else { 11. }
        }
        // Window courses, maps and the two stair landings.
        ("mn_echo_loft" | "mn_echo_kitchen", 0x40, NW | NE)
        | ("mn_echo_loft" | "mn_echo_kitchen", 0x41, NW)
        | ("mn_echo_farm", 0x41..=0x46, NW | NE)
        | ("mn_echo_ranger", 0x40..=0x43, NW | NE)
        | ("mn_echo_shelter", 0x0c..=0x0f, NW | NE)
        | ("mn_echo_survey" | "mn_echo_fossil" | "mn_echo_marais", 0x40..=0x42, NW | NE)
        | ("mn_echo_survey", 0x43, NW | NE)
        | ("mn_echo_survey", 0x5d | 0x5e, NW | NE)
        | ("mn_echo_harbor", 0x41..=0x43, NW | NE)
        | ("mn_echo_depot", 0x40..=0x44 | 0x47, NW | NE)
        | ("mn_echo_league", 0x40..=0x42, NW | NE) => 12.,
        // The breakfast tables are split across four different metatiles.
        ("mn_echo_kitchen", 0x44, SE)
        | ("mn_echo_kitchen", 0x45, SW)
        | ("mn_echo_kitchen", 0x48, NE)
        | ("mn_echo_kitchen", 0x49, NW)
        | ("mn_echo_farm", 0x4c, SE)
        | ("mn_echo_farm", 0x4d, SW)
        | ("mn_echo_farm", 0x4e, NE)
        | ("mn_echo_farm", 0x4f, NW)
        | ("mn_echo_harbor", 0x45, SE)
        | ("mn_echo_harbor", 0x46, SW)
        | ("mn_echo_harbor", 0x4b, NE | SE)
        | ("mn_echo_harbor", 0x4c, NW | SW)
        | ("mn_echo_harbor", 0x51, NE)
        | ("mn_echo_harbor", 0x52, NW) => 6.,
        // Writing desks, specimen benches and the League reception desk.
        ("mn_echo_loft", 0x47, NW | NE)
        | ("mn_echo_kitchen", 0x43 | 0x5e, NE | SE)
        | ("mn_echo_survey", 0x46..=0x48 | 0x5f | 0x60, SW | SE)
        | ("mn_echo_survey", 0x59..=0x5c, _)
        | ("mn_echo_survey", 0x5d | 0x5e, SW | SE)
        | ("mn_echo_ranger", 0x48 | 0x49, SW | SE)
        | ("mn_echo_shelter", 0x14 | 0x15, SW | SE)
        | ("mn_echo_marais" | "mn_echo_fossil", 0x43 | 0x44, SW | SE)
        | ("mn_echo_depot", 0x45 | 0x46, _)
        | ("mn_echo_harbor", 0x50, _)
        | ("mn_echo_league", 0x40, SW)
        | ("mn_echo_league", 0x42, SE)
        | ("mn_echo_league", 0x43, NW | SW | SE)
        | ("mn_echo_league", 0x44, SW | SE)
        | ("mn_echo_league", 0x45, NE | SW | SE)
        | ("mn_echo_league", 0x46, NW | NE | SW)
        | ("mn_echo_league", 0x47, NW | NE)
        | ("mn_echo_league", 0x48, NW | NE | SE) => 7.5,
        // Paired pillars in the champion's room and the mine instrument wall.
        ("mn_echo_champion", 0x41..=0x44, _)
        | ("mn_echo_champion", 0x45 | 0x47, NW | SW)
        | ("mn_echo_champion", 0x46 | 0x48, NE | SE)
        | ("mn_iron_core_rock", 0x51..=0x54, _)
        | ("mn_iron_haulage_rock", 0x63, _) => 14.,
        ("mn_iron_core_rock", 0x50, NW | NE)
        | ("mn_iron_haulage_rock", 0x61, NW | NE)
        | ("mn_gym_1", 0x19, NW)
        | ("mn_gym_1", 0x1a, NE)
        | ("mn_gym_2", 0x13, NW | SW | SE) => 8.,
        // Brainerd's deeper swimming pockets sit below its broad walkable
        // shoal. Keep all the commissioned water and sand pixels on the caps.
        // The two beacon states keep the same three deep quadrants as
        // their base blocks, 1a on the west shore and 1d on the east.
        ("mn_gym_6", 0x13 | 0x16, SE)
        | ("mn_gym_6", 0x14 | 0x26, SW)
        | ("mn_gym_6", 0x17, SW | SE)
        | ("mn_gym_6", 0x1a | 0x38 | 0x39, NE | SW | SE)
        | ("mn_gym_6", 0x1d | 0x3a | 0x3b, NW | NE | SW)
        | ("mn_gym_6", 0x22 | 0x25, NW)
        | ("mn_gym_6", 0x2c, NE | SE)
        | ("mn_gym_6", 0x2d, NW | SW)
        | ("mn_gym_6", 0x31, NE)
        // The flood gate adds a pair of deep northern quadrants to the
        // channel. Its south half remains the original walkable shoal.
        | ("mn_gym_6", 0x42 | 0x43, NW | NE)
        | ("mn_iron_haulage_rock", 0x48 | 0x49, NE | SE)
        | ("mn_iron_haulage_rock", 0x4c, NW | NE)
        | ("mn_iron_sump_rock", 0x44, NW | NE) => return Some(CellShape::Water),
        ("mn_gym_6", 0x10..=0x12 | 0x36 | 0x37, _)
        | ("mn_gym_6", 0x16 | 0x1f, NE)
        | ("mn_gym_6", 0x21 | 0x28, NW)
        | ("mn_gym_6", 0x27, SE)
        | ("mn_gym_6", 0x33 | 0x35, SW | SE) => 10.,
        _ => return None,
    };
    Some(CellShape::RaisedTop {
        height,
        solid: SolidKind::Prop,
    })
}
