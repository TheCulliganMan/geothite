//! Geometry provenance for Minnesota's extended and repacked tilesets.
//!
//! The same graphic can have a different glyph index, bank, palette or block
//! number in the new sheet. Compare the complete indexed drawing, then lend
//! the donor's shape identifiers to the mesher. Texture handles, animation,
//! foreground priority and gameplay always come from the live map.

use crystal_runtime::CrystalRuntime;

#[path = "mothlight.rs"]
mod mothlight;
#[path = "encounter_grass.rs"]
mod encounter_grass;
#[path="mixed_forest.rs"]
mod mixed_forest;
#[path="wave_water.rs"]
mod wave_water;
#[path="shiner_bridge.rs"]
mod shiner_bridge;
#[path="shiner_lake.rs"]
mod shiner_lake;
#[path="iron_mine_verge.rs"]
mod iron_mine_verge;
#[path="iron_mine_left_verge.rs"]
mod iron_mine_left_verge;
#[path = "rock_faces.rs"]
mod rock_faces;
#[path = "ridge_steps.rs"]
mod ridge_steps;
#[path = "seasonal_groves.rs"]
mod seasonal_groves;
#[path = "trail_edges.rs"]
mod trail_edges;
#[path = "prairie_farm.rs"]
mod prairie_farm;
#[path = "field_squares.rs"]
mod field_squares;

// The relocated Winona board keeps the original sign quadrant; its remaining
// twelve glyphs are the existing grass verge, not the old road donor.
const WINONA_VERGE_SIGN: [u8; 16] = [0x4e, 0x4f, 5, 5, 0x5e, 0x5f, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];

#[derive(Clone, Copy)]
pub(super) struct Drawing<'a> {
    pub tileset: &'a str,
    pub block: u16,
    pub glyphs: [u8; 16],
}

// Grand Marais closes its eastern edge with the left half of a native
// shoreline and the right half of the buoy course. Neither whole drawing
// describes both sides of the metatile.
fn marais_bank(block: u16) -> Option<u16> {
    match block {
        0x80 => Some(0x54),
        0x81 => Some(0x58),
        0x85 => Some(0x79),
        _ => None,
    }
}

impl<'a> Drawing<'a> {
    pub(super) fn cell(self, column: usize, row: usize) -> (&'a str, u16, u8) {
        let glyph = self.glyphs[row * 4 + column];
        if self.tileset == field_squares::MARKER {
            return field_squares::cell(self.block, column, row, &self.glyphs);
        }
        if self.tileset == prairie_farm::BANK && (0x9f..=0xa5).contains(&self.block) {
            return prairie_farm::cell(self.block, glyph);
        }
        if trail_edges::mixed(self.tileset, self.block) {
            return trail_edges::cell(self.tileset, self.block, &self.glyphs, column, row);
        }
        if let Some(plan) = ridge_steps::plan(self.tileset, self.block, &self.glyphs) {
            return plan.cell(self.block, column, row, glyph);
        }
        if let Some(source)=private_shore_cell(self.tileset,self.block,&self.glyphs,column,row) {return source;}
        if self.tileset==iron_mine_left_verge::MARKER {
            return iron_mine_left_verge::cell(self.block,&self.glyphs,column,row)
                .unwrap_or((iron_mine_left_verge::BANK,self.block,glyph));
        }
        if self.tileset==iron_mine_verge::MARKER {
            return iron_mine_verge::cell(self.block,&self.glyphs,column,row)
                .unwrap_or((iron_mine_verge::BANK,self.block,glyph));
        }
        if self.tileset == crystal_render_api::shiner_shore::DRY_RIM
            && let Some(cell) = shiner_lake::dry_rim_cell(self.block, &self.glyphs, column, row)
        {
            return cell;
        }
        if self.tileset=="mn_shiner_narrows"
            && let Some(cell)=shiner_lake::cell(self.block,&self.glyphs,column,row){return cell;}
        if self.tileset=="mn_shiner_narrows" && shiner_bridge::drawing(self.block)==Some(self.glyphs)
            && shiner_bridge::water_row(self.block,row){
            return ("johto",0x35,0x14);
        }
        if matches!((self.tileset, self.block), ("johto_glacier_rail", 0xc0) | ("mn_detroit_lakes_glacier_rail", 0xa4)) && self.glyphs == WINONA_VERGE_SIGN {
            // Native sign mesh for only the four actual sign glyphs; every
            // other subtile belongs to the surrounding lawn.
            return ("johto", if column < 2 && row < 2 { 0x45 } else { 2 }, glyph);
        }
        if encounter_grass::native_grass(self.tileset, self.block, &self.glyphs) {
            return encounter_grass::cell(glyph);
        }
        if self.tileset == "mn_marais_shore"
            && let Some(bank) = marais_bank(self.block)
        {
            return ("johto", if column < 2 { bank } else { 0x36 }, glyph);
        }
        if self.tileset == "mn_headwaters" && self.block == 0x90 {
            // Only half of the solid interaction square holds the staff.
            // Its two original glyphs identify the post on the west bank.
            let bank = match glyph {
                0x14 => 0x35,
                0x4d => 0x79,
                _ => 0x58,
            };
            return ("johto", bank, glyph);
        }
        (self.tileset, self.block, glyph)
    }
}

/// Restrict matching to the specific art families used to compose each sheet.
/// The first family wins when two donors use the same indexed pattern.
fn donors(tileset: &str) -> &'static [&'static str] {
    match tileset {
        "johto_glacier_rail"
        | "mn_boundary_safari"
        | "mn_detroit_lakes_glacier_rail"
        | "mn_headwaters"
        | "mn_headwaters_thaw"
        | "mn_iron_descent_thaw"
        | "mn_itasca_thaw"
        | "mn_marais_shore"
        | "mn_mothlight_exterior"
        | "mn_north_shore"
        | "mn_outdoor_headwaters_stairs"
        | "mn_outdoor_johto_stairs"
        | "mn_outdoor_winter_stairs"
        | "mn_prairie_headwaters"
        | "mn_r18_shore"
        | "mn_state_fair_native"
        | "mn_tamarack_thaw"
        | "mn_winter_bemidji_northwoods"
        | "mn_winter_headwaters"
        | "mn_winter_headwaters_stairs"
        | "mn_winter_iron_descent"
        | "mn_winter_iron_range"
        | "mn_winter_itasca_trail"
        | "mn_winter_north_shore"
        | "mn_winter_tamarack" => &["johto", "johto_modern", "forest"],
        "mn_duluth_expanded" | "mn_minneapolis_city" => &["johto_modern", "kanto", "johto"],
        "mn_outdoor_modern_stairs_glacier_rail"
        | "mn_winter_bemidji"
        | "mn_winter_grand_rapids" => &["johto_modern", "johto"],
        "kanto_glacier_rail" | "mn_prairie_kanto" | "mn_shiner_narrows" => &["kanto"],
        "mn_river_park" => &["park"],
        "mn_winter_border_pines"
        | "mn_winter_border_pines_south"
        | "mn_winter_gunflint"
        | "mn_winter_outdoor" => &["forest", "johto"],
        "mn_iron_core_rock"
        | "mn_iron_haulage_rock"
        | "mn_iron_sump_rock"
        | "mn_iron_vent_rock"
        | "mn_r05_rock_cut" => &["cave"],
        "mn_ice_headquarters" | "mn_verdigrim_intake" => &["facility"],
        "mn_echo_champion" => &["champions_room"],
        "mn_echo_depot" | "mn_echo_fossil" | "mn_echo_harbor" | "mn_echo_marais"
        | "mn_echo_ranger" | "mn_echo_survey" => &["lab"],
        "mn_echo_league" | "mn_echo_shelter" => &["gate"],
        "mn_echo_loft" => &["players_room"],
        "mn_echo_kitchen" => &["players_house"],
        "mn_capitol_library" | "mn_echo_farm" | "mn_mothlight" | "mn_mothlight_loft" => &["house"],
        "mn_ely_register" | "mn_mill_inn" => &["traditional_house"],
        "mn_northstar_holding" => &["underground"],
        "mn_shore_bakery" => &["game_corner"],
        "mn_gym_1" => &["facility", "elite_four_room"],
        "mn_gym_2" => &["champions_room", "tower", "cave", "johto"],
        "mn_gym_3" => &["facility", "game_corner", "tower"],
        "mn_gym_4" => &["underground", "tower", "lab", "facility"],
        "mn_gym_5" => &["lab", "tower", "facility"],
        "mn_gym_6" => &["johto"],
        "mn_gym_7" => &["johto", "kanto", "underground", "elite_four_room"],
        "mn_gym_8" => &["elite_four_room"],
        _ => &[],
    }
}

/// Winter and prairie variants deliberately redraw the blades and crowns.
/// Their shape is still the same four-row object. Limit these exceptions to
/// the exact authored variants, including the second bank on the thaw line.
fn painted_variant(name: &str, block: u16) -> Option<(&'static str, u16)> {
    if super::super::inland_winter_render::is_icy_grass(name, Some(block)) {
        return Some(("johto", 3));
    }
    match (name, block) {
        // Quiet rock beyond a cliff shares the look of the walkable dust
        // floor. Keep its distinct void identity rather than taking cave 09.
        ("mn_r05_rock_cut", 0x62)
        | ("mn_iron_haulage_rock", 0x51)
        | ("mn_iron_sump_rock" | "mn_iron_vent_rock", 0x4c)
        | ("mn_iron_core_rock", 0x48) => Some(("cave", 0x50)),
        ("mn_winter_bemidji" | "mn_winter_grand_rapids", 2 | 5) => Some(("johto_modern", block)),
        // The western Fen junction pairs the dark, light and snow pines
        // in three complete wall plots. The fourth drawing continues the
        // walkable path. Keep all four on the same surfaces as the trail.
        ("mn_winter_bemidji_northwoods", 0x80..=0x82) => Some(("johto", 5)),
        ("mn_winter_bemidji_northwoods", 0x83) => Some(("johto", 1)),
        // A pebble in the last corner of the long shore's lawn changes
        // the drawing, but uses the same continuous turf as block 83.
        ("mn_winter_north_shore", 0x8c) => Some(("johto", 2)),
        (
            "mn_winter_bemidji_northwoods"
            | "mn_winter_headwaters"
            | "mn_winter_headwaters_stairs"
            | "mn_winter_iron_range"
            | "mn_winter_itasca_trail"
            | "mn_winter_tamarack",
            2 | 5,
        ) => Some(("johto", block)),
        // Cold and thawing lawn use the same footprint. The source map's
        // snow line controls the gradual change in ground colour.
        (
            "mn_headwaters_thaw" | "mn_iron_descent_thaw" | "mn_itasca_thaw" | "mn_tamarack_thaw",
            0x87,
        )
        | ("mn_headwaters_thaw", 0x9e)
        | ("mn_iron_descent_thaw", 0xab)
        | ("mn_itasca_thaw" | "mn_tamarack_thaw", 0xb0) => Some(("johto", 2)),
        (
            "mn_headwaters_thaw" | "mn_iron_descent_thaw" | "mn_itasca_thaw" | "mn_tamarack_thaw",
            0x8a,
        )
        | ("mn_headwaters_thaw", 0xa1)
        | ("mn_iron_descent_thaw", 0xae)
        | ("mn_tamarack_thaw" | "mn_itasca_thaw", 0xb3)
        | ("johto_glacier_rail", 0x89)
        | ("mn_outdoor_johto_stairs", 0x8e) => Some(("johto", 5)),
        ("mn_winter_north_shore" | "mn_outdoor_winter_stairs", 0x8b)
        | ("mn_winter_gunflint", 0x49)
        | ("mn_winter_border_pines", 5 | 0x3f)
        | ("mn_winter_border_pines_south", 5) => Some(("forest", 5)),
        // The sign and the seven partial tree plots retain their exact
        // quadrants, with snow filling the unoccupied cells.
        ("mn_winter_outdoor" | "mn_winter_gunflint" | "mn_winter_border_pines", 0x41..=0x48) => {
            let plots = [0x47, 0x62, 0x64, 0x65, 0x66, 0x3c, 0x3d, 0x3e];
            Some(("johto", plots[usize::from(block - 0x41)]))
        }
        ("mn_outdoor_winter_stairs", 0x83 | 0x84) => {
            Some(("johto", if block == 0x83 { 2 } else { 3 }))
        }
        ("mn_prairie_headwaters", 0x83 | 0x84) => {
            Some(("johto", if block == 0x83 { 2 } else { 3 }))
        }
        ("mn_prairie_kanto", 0x81) => Some(("kanto", 0x0b)),
        _ => None,
    }
}

/// These are complete authored crown drawings in the current regional
/// landscape sheets. Unlike donor pixel equality, their geometry survives
/// the deliberate new canopy artist. The caller also verifies all four
/// native quadrants are wall and never promotes props/mixed plots.
// Revalidated against the mounted d4 native inventory: 80 complete two-tree
// drawings, 11,251 installed blocks across 51 maps. These nine authored banks
// include appended repainted source art. Compare the complete 16-glyph
// signature, not a high-ID range that would also swallow logs/signs.
// All four native WALL quadrants remain required by resolve().
#[rustfmt::skip]
const PRIVATE_CROWNS:&[(&str,u16,[u8;16])]=&[
    ("mn_prairie_headwaters",0xd5,[0xfe,0xfd,0xfc,0xfb,0xfa,0xf9,0xf8,0xf7,0xf6,0xf5,0xf4,0xf3,0xf2,0xf1,0xf0,0xef]),
    ("mn_prairie_headwaters",0xd7,[0xfe,0xfd,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf6,0xf5,0xf6,0xf5,0xf2,0xf1,0xf2,0xf1]),
    ("mn_prairie_headwaters",0xe9,[0xf2,0xf1,0xfe,0xfd,0xfe,0xfd,0xfa,0xf9,0xf6,0xf5,0xf6,0xf5,0xf2,0xf1,0xf2,0xf1]),
    ("mn_prairie_headwaters",0xea,[0xf2,0xf1,0xf0,0xef,0xfe,0xfd,0xfc,0xfb,0xf6,0xf5,0xf4,0xf3,0xf2,0xf1,0xf0,0xef]),
    ("mn_prairie_headwaters",0xeb,[0xfe,0xfd,0xf0,0xef,0xfa,0xf9,0xfc,0xfb,0xf6,0xf5,0xf4,0xf3,0xf2,0xf1,0xf0,0xef]),
    ("mn_prairie_headwaters",0xec,[0xf2,0xf1,0xf2,0xf1,0xfe,0xfd,0xfe,0xfd,0xf6,0xf5,0xf6,0xf5,0xf2,0xf1,0xf2,0xf1]),
    ("mn_prairie_headwaters",0xed,[0xf2,0xf1,0xfc,0xfb,0xfe,0xfd,0xf8,0xf7,0xf6,0xf5,0xf4,0xf3,0xf2,0xf1,0xf0,0xef]),
    ("mn_prairie_headwaters",0xee,[0xfe,0xfd,0xf2,0xf1,0xfa,0xf9,0xfe,0xfd,0xf6,0xf5,0xf6,0xf5,0xf2,0xf1,0xf2,0xf1]),
    ("mn_north_shore",0x94,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0x95,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0x96,[0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdc,[0xf1,0xf0,0xf1,0xf0,0xf7,0xf6,0xf7,0xf6,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdd,[0xf1,0xf0,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xde,[0xf7,0xf6,0xf1,0xf0,0xf5,0xf4,0xf7,0xf6,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdf,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe0,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe1,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe2,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe3,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe4,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xb3,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xb4,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xb5,[0xf7,0xf6,0xfe,0xfd,0xf5,0xf4,0xfb,0xfa,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    ("mn_r18_shore",0xc5,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xc8,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xc9,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xca,[0xf7,0xf6,0xf9,0xf8,0xf5,0xf4,0xfe,0xfd,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    ("mn_r18_shore",0xcb,[0xf1,0xf0,0xfe,0xfd,0xf7,0xf6,0xfb,0xfa,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    ("mn_r18_shore",0xcc,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xcd,[0xf1,0xf0,0xf9,0xf8,0xf7,0xf6,0xfe,0xfd,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf9,0xf8]),
    ("mn_r18_shore",0xce,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_r18_shore",0xcf,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_prairie_kanto",0x85,[0xfe,0xfd,0xfe,0xfd,0xfc,0xfb,0xfc,0xfb,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    ("mn_prairie_kanto",0x86,[0xfe,0xfd,0xf6,0xf5,0xfc,0xfb,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    ("mn_prairie_kanto",0x92,[0xf8,0xf7,0xf8,0xf7,0xfe,0xfd,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    ("mn_prairie_kanto",0x93,[0xfe,0xfd,0xf8,0xf7,0xfc,0xfb,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    ("mn_prairie_kanto",0x94,[0xf8,0xf7,0xfe,0xfd,0xfe,0xfd,0xfc,0xfb,0xfa,0xf9,0xfa,0xf9,0xf8,0xf7,0xf8,0xf7]),
    ("mn_prairie_kanto",0x95,[0xf8,0xf7,0xf0,0xef,0xfe,0xfd,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    ("mn_prairie_kanto",0x96,[0xf8,0xf7,0xf6,0xf5,0xfe,0xfd,0xf4,0xf3,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    ("mn_prairie_kanto",0x98,[0xfe,0xfd,0xf0,0xef,0xfc,0xfb,0xf6,0xf5,0xfa,0xf9,0xf2,0xf1,0xf8,0xf7,0xf0,0xef]),
    // Exact source-reviewed northern forest crowns only; exclude mixed safari logs/reeds.
    ("mn_boundary_safari",0x90,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0x91,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd4,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd5,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd6,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd7,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd8,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_boundary_safari",0xd9,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    // Exact original Route11 North Shore full native crown recipes.
    ("mn_north_shore",0x94,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0x95,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0x96,[0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdc,[0xf1,0xf0,0xf1,0xf0,0xf7,0xf6,0xf7,0xf6,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdd,[0xf1,0xf0,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xde,[0xf7,0xf6,0xf1,0xf0,0xf5,0xf4,0xf7,0xf6,0xf3,0xf2,0xf3,0xf2,0xf1,0xf0,0xf1,0xf0]),
    ("mn_north_shore",0xdf,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe0,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe1,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe2,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe3,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("mn_north_shore",0xe4,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    // West Itasca Trail, exact classic late-thaw full crown source recipes.
    ("mn_itasca_thaw",0x8a,[0xe6,0xe7,0xe6,0xe7,0xe8,0xe9,0xe8,0xe9,0xe8,0xe9,0xe8,0xe9,0xea,0xeb,0xea,0xeb]),
    ("mn_itasca_thaw",0xb3,[0x79,0x7a,0x79,0x7a,0x7b,0x7c,0x7b,0x7c,0x7b,0x7c,0x7b,0x7c,0x7d,0x7e,0x7d,0x7e]),
    ("mn_itasca_thaw",0xd8,[0xdf,0xde,0xdf,0xdd,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xd9,[0xdf,0xdd,0xdf,0xde,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xda,[0xd8,0xd7,0xd0,0xcf,0xd6,0xd5,0xce,0xcd,0xd4,0xd3,0xcc,0xcb,0xd2,0xd1,0xca,0xc9]),
    ("mn_itasca_thaw",0xdb,[0xd8,0xd7,0xd8,0xd7,0xd6,0xd5,0xd6,0xd5,0xd4,0xd3,0xd4,0xd3,0xd2,0xd1,0xd2,0xd1]),
    ("mn_itasca_thaw",0xeb,[0xd8,0xd7,0xd2,0xd1,0xd6,0xd5,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3,0xd2,0xd1,0xd2,0xd1]),
    ("mn_itasca_thaw",0xee,[0xdf,0xdd,0xda,0xd9,0xdc,0xdb,0xdf,0xde,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xef,[0xdf,0xde,0xda,0xd9,0xdc,0xdb,0xdf,0xdd,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xf1,[0xda,0xd9,0xda,0xd9,0xdf,0xde,0xdf,0xdd,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xf2,[0xd2,0xd1,0xd8,0xd7,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd4,0xd3,0xd2,0xd1,0xd2,0xd1]),
    ("mn_itasca_thaw",0xf4,[0xda,0xd9,0xdf,0xde,0xdf,0xdd,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xf5,[0xda,0xd9,0xdf,0xdd,0xdf,0xde,0xdc,0xdb,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xf7,[0xd2,0xd1,0xd2,0xd1,0xd8,0xd7,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3,0xd2,0xd1,0xd2,0xd1]),
    ("mn_itasca_thaw",0xf8,[0xda,0xd9,0xda,0xd9,0xdf,0xdd,0xdf,0xde,0xdc,0xdb,0xdc,0xdb,0xda,0xd9,0xda,0xd9]),
    ("mn_itasca_thaw",0xf9,[0xd2,0xd1,0xd0,0xcf,0xd8,0xd7,0xce,0xcd,0xd4,0xd3,0xcc,0xcb,0xd2,0xd1,0xca,0xc9]),
    ("mn_itasca_thaw",0xfa,[0xd2,0xd1,0xca,0xc9,0xd8,0xd7,0xd0,0xcf,0xd4,0xd3,0xcc,0xcb,0xd2,0xd1,0xca,0xc9]),
    ("mn_itasca_thaw",0xff,[0xd8,0xd7,0xca,0xc9,0xd6,0xd5,0xd0,0xcf,0xd4,0xd3,0xcc,0xcb,0xd2,0xd1,0xca,0xc9]),
    // Iron Descent thaw bank: exact six full original crown recipes.
    // The first two had painted alias donors already; four packed variants
    // lacked a complete object owner despite the classic tree classification.
    ("mn_iron_descent_thaw",0x8a,[0xe6,0xe7,0xe6,0xe7,0xe8,0xe9,0xe8,0xe9,0xe8,0xe9,0xe8,0xe9,0xea,0xeb,0xea,0xeb]),
    ("mn_iron_descent_thaw",0xae,[0x69,0x6a,0x69,0x6a,0x6b,0x6c,0x6b,0x6c,0x6b,0x6c,0x6b,0x6c,0x6d,0x6e,0x6d,0x6e]),
    ("mn_iron_descent_thaw",0xee,[0xdb,0xda,0xdb,0xda,0xd9,0xd8,0xd9,0xd8,0xd7,0xd6,0xd7,0xd6,0xd5,0xd4,0xd5,0xd4]),
    ("mn_iron_descent_thaw",0xf0,[0xdb,0xda,0xd3,0xd2,0xd9,0xd8,0xd1,0xd0,0xd7,0xd6,0xcf,0xce,0xd5,0xd4,0xcd,0xcc]),
    ("mn_iron_descent_thaw",0xfb,[0xd5,0xd4,0xdb,0xda,0xdb,0xda,0xd9,0xd8,0xd7,0xd6,0xd7,0xd6,0xd5,0xd4,0xd5,0xd4]),
    ("mn_iron_descent_thaw",0xfe,[0xd5,0xd4,0xcd,0xcc,0xdb,0xda,0xd3,0xd2,0xd7,0xd6,0xcf,0xce,0xd5,0xd4,0xcd,0xcc]),
    ("mn_winter_iron_range",0x91,[0xde,0xdd,0xdc,0xdb,0xda,0xd9,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1,0xd0,0xcf]),
    ("mn_winter_iron_range",0x92,[0xde,0xdd,0xde,0xdd,0xda,0xd9,0xda,0xd9,0xd6,0xd5,0xd6,0xd5,0xd2,0xd1,0xd2,0xd1]),
    ("mn_winter_iron_range",0xa5,[0xd2,0xd1,0xde,0xdd,0xde,0xdd,0xda,0xd9,0xd6,0xd5,0xd6,0xd5,0xd2,0xd1,0xd2,0xd1]),
    ("mn_winter_iron_range",0xa6,[0xd2,0xd1,0xd2,0xd1,0xde,0xdd,0xde,0xdd,0xd6,0xd5,0xd6,0xd5,0xd2,0xd1,0xd2,0xd1]),
    ("mn_winter_iron_range",0xa7,[0xde,0xdd,0xd2,0xd1,0xda,0xd9,0xde,0xdd,0xd6,0xd5,0xd6,0xd5,0xd2,0xd1,0xd2,0xd1]),
    ("mn_winter_iron_range",0xa8,[0xde,0xdd,0xd0,0xcf,0xda,0xd9,0xdc,0xdb,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1,0xd0,0xcf]),
    ("mn_winter_iron_range",0xa9,[0xd2,0xd1,0xdc,0xdb,0xde,0xdd,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1,0xd0,0xcf]),
    ("mn_winter_iron_range",0xaa,[0xd2,0xd1,0xd0,0xcf,0xde,0xdd,0xdc,0xdb,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1,0xd0,0xcf]),
    ("mn_winter_outdoor",0x49,[0xfe,0xdf,0xde,0xdd,0xdc,0xdb,0xda,0xd9,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1]),
    ("mn_winter_outdoor",0x4a,[0xfe,0xdf,0xfe,0xdf,0xdc,0xdb,0xdc,0xdb,0xd8,0xd7,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3]),
    ("mn_winter_outdoor",0x56,[0xd4,0xd3,0xfe,0xdf,0xfe,0xdf,0xdc,0xdb,0xd8,0xd7,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3]),
    ("mn_winter_outdoor",0x57,[0xfe,0xdf,0xd4,0xd3,0xdc,0xdb,0xfe,0xdf,0xd8,0xd7,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3]),
    ("mn_winter_outdoor",0x58,[0xd4,0xd3,0xd2,0xd1,0xfe,0xdf,0xde,0xdd,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1]),
    ("mn_winter_outdoor",0x59,[0xd4,0xd3,0xd4,0xd3,0xfe,0xdf,0xfe,0xdf,0xd8,0xd7,0xd8,0xd7,0xd4,0xd3,0xd4,0xd3]),
    ("mn_winter_outdoor",0x5b,[0xfe,0xdf,0xd2,0xd1,0xdc,0xdb,0xde,0xdd,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1]),
    ("mn_winter_outdoor",0x5c,[0xd4,0xd3,0xde,0xdd,0xfe,0xdf,0xda,0xd9,0xd8,0xd7,0xd6,0xd5,0xd4,0xd3,0xd2,0xd1]),
    ("mn_winter_itasca_trail",0x8c,[0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4]),
    ("mn_winter_itasca_trail",0x8d,[0xfb,0xfa,0xf3,0xf2,0xf9,0xf8,0xf1,0xf0,0xf7,0xf6,0xdf,0xde,0xf5,0xf4,0xdd,0xdc]),
    ("mn_winter_itasca_trail",0x96,[0xf5,0xf4,0xf5,0xf4,0xfb,0xfa,0xfb,0xfa,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4]),
    ("mn_winter_itasca_trail",0x98,[0xf5,0xf4,0xdd,0xdc,0xfb,0xfa,0xf3,0xf2,0xf7,0xf6,0xdf,0xde,0xf5,0xf4,0xdd,0xdc]),
    ("mn_winter_itasca_trail",0x99,[0xf5,0xf4,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4]),
    ("mn_winter_itasca_trail",0x9a,[0xf5,0xf4,0xf3,0xf2,0xfb,0xfa,0xf1,0xf0,0xf7,0xf6,0xdf,0xde,0xf5,0xf4,0xdd,0xdc]),
    ("mn_winter_itasca_trail",0x9f,[0xfb,0xfa,0xf5,0xf4,0xf9,0xf8,0xfb,0xfa,0xf7,0xf6,0xf7,0xf6,0xf5,0xf4,0xf5,0xf4]),
    ("mn_winter_itasca_trail",0xa2,[0xfb,0xfa,0xdd,0xdc,0xf9,0xf8,0xf3,0xf2,0xf7,0xf6,0xdf,0xde,0xf5,0xf4,0xdd,0xdc]),
    // Actual d4 mounted all-bank inventory: 6,034 full crown plots.
    // Do not claim E6..F3: they visibly mix foreground bushes and rocks.
    ("johto",0xe4,[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xe5,[0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf4,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf5,[0xfe,0xfc,0xf9,0xf8,0xfb,0xfa,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf6,[0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf7,[0xf9,0xf8,0xfe,0xfd,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf8,[0xfe,0xfd,0xf9,0xf8,0xfb,0xfa,0xfe,0xfc,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
    ("johto",0xf9,[0xf9,0xf8,0xf9,0xf8,0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf9,0xf8]),
];
fn private_crown(name:&str,block:u16,glyphs:&[u8;16])->bool {
    PRIVATE_CROWNS.iter().any(|(bank,id,art)|*bank==name&&*id==block&&art==glyphs)
}

fn route_canopy(name: &str, block: u16, glyphs: &[u8; 16]) -> bool {
    match name {
        "mn_shiner_narrows"=>crystal_core::northstar::tree_seasons::shiner::exact_recipe(name,block,glyphs),
        "mn_outdoor_johto_stairs" => crystal_core::northstar::tree_seasons::route19::exact_recipe(block,glyphs),
        "mn_outdoor_headwaters_stairs" if crystal_core::northstar::tree_seasons::route3_north::known_recipe(block)=>
            crystal_core::northstar::tree_seasons::route3_north::exact_recipe(block,glyphs),
        // The last pair of glyphs includes a tuft by the tree trunk.
        // It belongs to the same solid crown as the other fourteen glyphs.
        "mn_river_park" if matches!(block, 0x4d..=0x4f | 0x51 | 0x52 | 0x5a) => {
            let tuft = if matches!(block, 0x4f | 0x52 | 0x5a) { 12 } else { 14 };
            glyphs[tuft..tuft + 2] == [0xe3, 0xe2]
                && glyphs.iter().enumerate().all(|(i, &glyph)| {
                    (tuft..tuft + 2).contains(&i) || (0xf0..=0xfe).contains(&glyph)
                })
        }
        "mn_winter_border_pines" if matches!(block, 0 | 0x40) => {
            glyphs.iter().enumerate().all(|(i, &g)| g == 0xe6 + i as u8)
        }
        "mn_outdoor_headwaters_stairs" | "mn_headwaters" | "mn_river_park" =>
            glyphs.iter().all(|g| matches!(g, 0xf0..=0xfe)),
        "mn_winter_headwaters_stairs" =>
            matches!(block, 0x8e | 0x8f | 0x90 | 0x93..=0x95 | 0x9b..=0x9d | 0xa0 | 0xa4 | 0xa6),
        "mn_winter_headwaters" =>
            matches!(block, 0x86..=0x88 | 0x8a | 0x8c..=0x8f | 0x92 | 0x94 | 0x95),
        "mn_headwaters_thaw" =>
            matches!(block, 0x8a | 0xa1 | 0xba | 0xbb | 0xbf..=0xc1 | 0xc6 | 0xc8 | 0xcc | 0xd0 | 0xd5 | 0xd6 | 0xd8 | 0xdb..=0xdd | 0xe4),
        // Exact late-route crown recipes, audited against the native atlas.
        // Mixed flower beds, logs, signs, clearings and snow banks are not crowns.
        "mn_outdoor_winter_stairs" => matches!(block, 0x8f | 0x90 | 0x9b..=0xa0)
            && glyphs.iter().all(|g| matches!(g, 0xd0..=0xdf)),
        "mn_winter_north_shore" => matches!(block, 0x8f | 0x90 | 0x91 | 0x92 | 0xa2..=0xa7 | 0xaf | 0xb1 | 0xb3 | 0xb6 | 0xba | 0xbb)
            && glyphs.iter().all(|g| matches!(g, 0xc8..=0xd7)),
        "mn_winter_gunflint" => matches!(block, 0x5a | 0x5b | 0x6d..=0x72)
            && glyphs.iter().all(|g| matches!(g, 0xca..=0xd9)),
        "mn_winter_border_pines" => (matches!(block, 0x4c | 0x4d | 0x63..=0x68)
            && glyphs.iter().all(|g| matches!(g, 0xcc..=0xdb)))
            || (matches!(block, 0x5d | 0x5e | 0x6b..=0x71)
            && glyphs.iter().all(|g| matches!(g, 0x9c..=0xa9))),
        "mn_winter_border_pines_south" => matches!(block, 0x3c..=0x3e | 0x46..=0x48 | 0x4b..=0x4f | 0x51)
            && glyphs.iter().all(|g| matches!(g, 0xd4..=0xfe)),
        "mn_winter_tamarack" => matches!(block, 0x90 | 0x91 | 0x9e..=0xa3)
            && glyphs.iter().all(|g| matches!(g, 0xd4..=0xf7)),
        "mn_tamarack_thaw" => matches!(block, 0xd8..=0xda | 0xdc..=0xdd | 0xee..=0xf0 | 0xf2..=0xf3 | 0xf8..=0xfa | 0xfc | 0xff)
            && glyphs.iter().all(|g| matches!(g, 0xc1..=0xdf)),
        _ => private_crown(name,block,glyphs),
    }
}

// Source-reviewed rocky shore panels whose repainted 32px composite has no
// single donor. These are actual WATER/BUOY banks and the walkable R18 rock
// lips (the native floor support is zero). Only byte-authentic inherited
// stone and animated-water phases can acquire the standard shore geometry.
// No trees, mixed sand transitions, pier, rail or decorative grass.
#[rustfmt::skip]
const PRIVATE_SHORE:&[(&str,u16,[u8;16],[&str;4],u16,u16)]=&[
    ("mn_outdoor_headwaters_stairs",0x89,[0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14],["BUOY","WATER","BUOY","WATER"],0x1111,0xeeee),
    ("mn_outdoor_headwaters_stairs",0x8a,[0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b],["WATER","BUOY","WATER","BUOY"],0x8888,0x7777),
    ("mn_outdoor_headwaters_stairs",0x8b,[0x4c,0x4c,0x4c,0x4c,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14],["BUOY","BUOY","WATER","WATER"],0x000f,0xfff0),
    ("mn_outdoor_headwaters_stairs",0x8c,[0x5c,0x4c,0x4c,0x4c,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14],["BUOY","BUOY","BUOY","WATER"],0x111f,0xeee0),
    ("mn_outdoor_headwaters_stairs",0x8d,[0x4c,0x4c,0x4c,0x5d,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b],["BUOY","BUOY","WATER","BUOY"],0x8887,0x7770),
    ("mn_outdoor_headwaters_stairs",0x8e,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x4c,0x4c,0x4c,0x4c],["WATER","WATER","BUOY","BUOY"],0xf000,0x0fff),
    ("mn_outdoor_headwaters_stairs",0x8f,[0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x4c,0x4c,0x4c,0x4c],["BUOY","WATER","BUOY","BUOY"],0xf111,0x0eee),
    ("mn_outdoor_headwaters_stairs",0xa5,[0x14,0x14,0x58,0x3b,0x14,0x14,0x58,0x3b,0x14,0x14,0x58,0x3b,0x14,0x14,0x58,0x3b],["WATER","BUOY","WATER","BUOY"],0x8888,0x3333),
    ("mn_outdoor_headwaters_stairs",0xa6,[0x3d,0x58,0x58,0x58,0x3d,0x58,0x58,0x58,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14],["BUOY","BUOY","WATER","WATER"],0x0011,0xee00),
    ("mn_r18_shore",0x8a,[0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14],["BUOY","WATER","BUOY","WATER"],0x1111,0xeeee),
    ("mn_r18_shore",0x9d,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x2b,0x2c,0x14,0x14,0x3b,0x05],["WATER","WATER","WATER","FLOOR"],0x4c00,0x33ff),
    ("mn_r18_shore",0x9e,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x2c,0x2c,0x2c,0x2c,0x05,0x05,0x05,0x05],["WATER","WATER","FLOOR","FLOOR"],0x0f00,0x00ff),
    ("mn_r18_shore",0x9f,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x2c,0x2c,0x2c,0x2d,0x05,0x05,0x05,0x3d],["WATER","WATER","FLOOR","FLOOR"],0x8f00,0x00ff),
    ("mn_r18_shore",0xae,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x2c,0x2d,0x14,0x14,0x05,0x3d,0x14,0x14],["WATER","WATER","FLOOR","WATER"],0x2300,0xccff),
    ("mn_r18_shore",0xaf,[0x05,0x3d,0x14,0x14,0x05,0x3d,0x14,0x14,0x05,0x3d,0x14,0x14,0x05,0x3d,0x14,0x14],["FLOOR","WATER","FLOOR","WATER"],0x2222,0xcccc),
    ("mn_r18_shore",0xb1,[0x05,0x3d,0x14,0x14,0x05,0x3d,0x14,0x14,0x05,0x3d,0x14,0x14,0x4c,0x4d,0x14,0x14],["FLOOR","WATER","FLOOR","WATER"],0x3222,0xcccc),
    ("mn_r18_shore",0xb2,[0x05,0x05,0x05,0x3d,0x05,0x5c,0x4c,0x4d,0x05,0x3d,0x14,0x14,0x4c,0x4d,0x14,0x14],["FLOOR","FLOOR","FLOOR","WATER"],0x32e8,0xcc00),
    ("mn_winter_tamarack",0x89,[0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b],["WATER","BUOY","WATER","BUOY"],0x8888,0x7777),
    ("mn_winter_tamarack",0x8a,[0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x14,0x4c,0x4c,0x4c,0x4c],["WATER","WATER","BUOY","BUOY"],0xf000,0x0fff),
    ("mn_winter_tamarack",0x8b,[0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x4c,0x4c,0x4c,0x4c],["BUOY","WATER","BUOY","BUOY"],0xf111,0x0eee),
    ("mn_winter_tamarack",0x8c,[0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x14,0x14,0x14,0x3b,0x4c,0x4c,0x4c,0x4c],["WATER","BUOY","BUOY","BUOY"],0xf888,0x0777),
    ("mn_prairie_headwaters",0xc9,[0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14,0x3d,0x14,0x14,0x14],["BUOY","WATER","BUOY","WATER"],0x1111,0xeeee),
];
fn private_shore(name:&str,block:u16,art:&[u8;16],roles:&[String])->bool {
    PRIVATE_SHORE.iter().any(|(bank,id,drawing,expected,_,_)|
        *bank==name&&*id==block&&drawing==art&&roles.iter().map(String::as_str).eq(expected.iter().copied()))
}
fn private_shore_cell(name:&str,block:u16,art:&[u8;16],col:usize,row:usize)->Option<(&'static str,u16,u8)> {
    let (_,_,_,_,rock,water)=PRIVATE_SHORE.iter().find(|(bank,id,drawing,_,_,_)|
        *bank==name&&*id==block&&drawing==art)?;
    let i=row*4+col;
    let glyph=art[i];
    if rock&(1<<i)!=0 {Some(("johto",0x58,glyph))}
    else if water&(1<<i)!=0 {Some(("johto",0x35,0x14))}
    else {None}
}

/// Routes 3 and 5 have different bridge overlays on the same set of
/// raw lawn glyphs. Keep the native span identities for the 3D stone
/// and iron courses instead of replacing them with a plain lawn donor.
fn valley_bridge_source(name:&str,block:u16,art:&[u8;16],collision:&[String])->bool {
    if !matches!(name,"mn_outdoor_headwaters_stairs" | "mn_headwaters"){return false;}
    let expected=match block {
        0x83=>["BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK"],
        0x84=>["BRIDGE_EW_DECK";4],
        0x85=>["BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL"],
        _=>return false,
    };
    if collision!=expected {return false;}
    art.iter().enumerate().all(|(i,&g)|g==if (block==0x83&&i%4==0)||(block==0x85&&i%4==3){0x4a}else{6})
}

// Effective d4 native source imports Kanto $77 capped boundary stakes
// into eight other regional sheets. They are separate narrow posts, not
// trees, a terrain wall or one continuous rail. Their native upper half
// is walkable dotted path and lower half is WALL. Verify full glyph
// composition, native roles and the original indexed pixels before using
// the already-modeled Kanto geometry.
fn boundary_posts_source(name:&str,index:u16,glyphs:&[u8;16])->bool {
    match (name,index) {
        ("mn_headwaters"|"mn_outdoor_headwaters_stairs"|"mn_prairie_headwaters"|
         "mn_winter_iron_range"|"mn_winter_tamarack",0x81) |
        ("mn_itasca_thaw"|"mn_tamarack_thaw",0xd6) =>
            glyphs==&[6,6,6,6,6,6,6,6,32,32,32,32,48,48,48,48],
        ("mn_headwaters_thaw",0x9b) =>
            glyphs==&[236,236,236,236,236,236,236,236,253,253,253,253,254,254,254,254],
        _=>false
    }
}

struct Sheet<'a> {
    layout: &'a [[u8; 16]],
    pixels: &'a [[u8; 16]],
    palettes: &'a [u8],
}

impl<'a> Sheet<'a> {
    fn from_runtime(runtime: &'a CrystalRuntime, name: &str) -> Option<Self> {
        let layout = runtime.runtime_file(&format!("data/tilesets/{name}_metatiles.bin"))?;
        let pixels = runtime.runtime_file(&format!("gfx/tilesets/{name}.2bpp"))?;
        let palettes = &runtime.data().tilesets.get(name)?.palette_map;
        Some(Self {
            layout: layout.as_chunks().0,
            pixels: pixels.as_chunks().0,
            palettes,
        })
    }

    fn glyph(&self, id: u8) -> Option<&[u8; 16]> {
        let index = usize::from(id);
        let slot = if self.palettes.get(index)? & 8 == 0 {
            index
        } else {
            (index & 127) + self.pixels.len() / 2
        };
        self.pixels.get(slot)
    }

    fn same_art(&self, a: &[u8; 16], other: &Self, b: &[u8; 16]) -> bool {
        a.iter().zip(b).all(|(&x, &y)| {
            self.glyph(x)
                .zip(other.glyph(y))
                .is_some_and(|(x, y)| x == y)
        })
    }

    fn boundary_posts(&self, name:&str,index:u16,donor:&Self,collision:&[String])->Option<Drawing<'static>> {
        let art=self.layout.get(usize::from(index))?;
        let native=donor.layout.get(0x77)?;
        if collision != ["FLOOR","FLOOR","WALL","WALL"]
            || native!=&[0x39,0x39,0x39,0x39,0x39,0x39,0x39,0x39,0x0e,0x0e,0x0e,0x0e,0x55,0x55,0x55,0x55]
            || !boundary_posts_source(name,index,art)
            || !self.same_art(art,donor,native) {return None;}
        Some(Drawing {tileset:"kanto",block:0x77,glyphs:*native})
    }

    fn marais_reef(
        &self,
        donor: &Self,
        index: u16,
        collision: &[String],
    ) -> Option<Drawing<'static>> {
        let west = donor.layout.get(usize::from(marais_bank(index)?))?;
        let east = donor.layout.get(0x36)?;
        let art = self.layout.get(usize::from(index))?;
        let glyphs = std::array::from_fn(|i| if i % 4 < 2 { west[i] } else { east[i] });
        if collision != ["WATER", "BUOY", "WATER", "BUOY"]
            || art != &glyphs
            || !self.same_art(art, donor, &glyphs)
        {
            return None;
        }
        Some(Drawing {
            tileset: "mn_marais_shore",
            block: index,
            glyphs,
        })
    }

    fn itasca_gauge(&self, donor: &Self, collision: &[String]) -> Option<Drawing<'static>> {
        let mut glyphs = *donor.layout.get(0x58)?;
        glyphs[15] = 0x4d;
        if collision != ["WATER", "WATER", "WALL", "WATER"]
            || !self.same_art(&glyphs, donor, &glyphs)
            || self.glyph(0xe0)? == self.glyph(0xe1)?
        {
            return None;
        }
        glyphs[8] = 0xe0;
        glyphs[12] = 0xe1;
        (self.layout.get(0x90)? == &glyphs).then_some(Drawing {
            tileset: "mn_headwaters",
            block: 0x90,
            glyphs,
        })
    }

    // The picnic cove combines walkable path, meadow, rock and lake in
    // one drawing. Its final panel also happens to match a whole Johto
    // ledge. Keep the mixed identity until projection selects each cell.
    fn picnic_cove(&self, donor: &Self, index: usize, art: &[u8; 16]) -> bool {
        (0x96..=0x9f).contains(&index)
            && art.iter().all(|id| {
                matches!(
                    *id,
                    3 | 5 | 6 | 0x14 | 0x2c | 0x2d | 0x3d | 0x4c | 0x4d | 0x5c
                )
            })
            && self.same_art(art, donor, art)
    }
}

/// Called once per distinct source sheet on a terrain rebuild. The hot tile
/// loop only reads the block table. No game data is retained by the renderer.
pub(super) fn resolve<'a>(
    runtime: &CrystalRuntime,
    name: &'a str,
    marais_only: bool,
) -> Option<Vec<Option<Drawing<'a>>>> {
    let bindings = mothlight::bindings(runtime, name);
    if bindings.is_none() && name.starts_with("mn_clinic_") {
        return mothlight::clinic(runtime, name);
    }
    let families = donors(name);
    let repaint = if bindings.is_none() {
        mothlight::parents(runtime, name)
    } else {
        None
    };
    if families.is_empty() && repaint.is_none() && bindings.is_none() && name != "johto" {
        return None;
    }
    let source = Sheet::from_runtime(runtime, name)?;
    let sheets: Vec<_> = families
        .iter()
        .filter_map(|&family| Some((family, Sheet::from_runtime(runtime, family)?)))
        .collect();
    let mut result = Vec::with_capacity(source.layout.len());
    for (index, art) in source.layout.iter().enumerate() {
        // Early intake editions use identical indexed pixels for the live
        // and stopped consoles. Keep the actual machine and channel IDs.
        // Only the stair, deck and perimeter use standard facility shapes.
        if name == "mn_verdigrim_intake" && !matches!(index, 0x04 | 0x07 | 0x17) {
            result.push(None);
            continue;
        }
        // The avenue shares a mountain cap drawing. Keep the Fair's own
        // identity for both that level walk and the district paving.
        if name == "mn_state_fair_native" && matches!(index, 0x71 | 0x8e..=0x9d) {
            result.push(None);
            continue;
        }
        let variant = painted_variant(name, index as u16);
        let drawing = sheets.iter().find_map(|&(tileset, ref sheet)| {
            if tileset == "johto"
                && let Some(bank) = runtime.data().tilesets.get(name)
                && let Some(roles) = bank.collision.get(&format!("{index:02x}"))
                && let Some(block) = seasonal_groves::donor(name, index, art, roles, sheet)
                && runtime.data().tilesets.get(tileset)?.collision.get(&format!("{block:02x}"))
                    == Some(roles)
            {
                return Some(Drawing {
                    tileset,
                    block,
                    glyphs: *sheet.layout.get(usize::from(block))?,
                });
            }
            if name == "mn_headwaters" && index == 0x90 && tileset == "johto" {
                let data = runtime.data();
                let map = data.maps.get("MnLakeItasca")?;
                if map.attributes.tileset_name != name
                    || (map.attributes.width, map.attributes.height) != (24, 24)
                    || map.blocks.get(10 * 24 + 11) != Some(&0x90)
                    || !map.events.bg_events.iter().any(|e| {
                        (e.x, e.y) == (22, 21)
                            && e.event_type == "BGEVENT_READ"
                            && e.script == "MN_ITASCA_MARKER"
                    })
                    || data.maps.values().any(|other| {
                        other.attributes.tileset_name == name
                            && other.id != map.id
                            && other.blocks.contains(&0x90)
                    })
                {
                    return None;
                }
                return source.itasca_gauge(sheet, data.tilesets.get(name)?.collision.get("90")?);
            }
            if name == "mn_marais_shore"
                && marais_only
                && tileset == "johto"
                && marais_bank(index as u16).is_some()
            {
                let collision = runtime
                    .data()
                    .tilesets
                    .get(name)?
                    .collision
                    .get(&format!("{index:02x}"))?;
                return source.marais_reef(sheet, index as u16, collision);
            }
            if name == "mn_headwaters"
                && tileset == "johto"
                && source.picnic_cove(sheet, index, art)
            {
                return Some(Drawing {
                    tileset: name,
                    block: index as u16,
                    glyphs: *art,
                });
            }
            let block = if let Some((family, block)) = variant {
                if family != tileset {
                    return None;
                }
                usize::from(block)
            } else if index < 128
                && sheet
                    .layout
                    .get(index)
                    .is_some_and(|original| source.same_art(art, sheet, original))
            {
                index
            } else {
                // Repacked sheets can move drawings between slots. Exclude
                // appended custom blocks from the native donor vocabulary.
                sheet
                    .layout
                    .iter()
                    .take(128)
                    .position(|original| source.same_art(art, sheet, original))?
            };
            Some(Drawing {
                tileset,
                block: block as u16,
                glyphs: *sheet.layout.get(block)?,
            })
        });
        result.push(drawing);
    }
    if let Some((donor, blocks)) = bindings {
        mothlight::project(runtime, name, source.layout, &mut result, &donor, blocks);
    } else if let Some((first, parents)) = repaint {
        mothlight::restore(runtime, name, source.layout, &mut result, first, parents);
    }
    if name == "johto_glacier_rail"
        && source.layout.get(0xc0) == Some(&WINONA_VERGE_SIGN)
        && runtime.data().maps.get("MnWinona").is_some_and(|map| {
            map.attributes.tileset_name == name
                && (map.attributes.width, map.attributes.height) == (16, 14)
                && map.blocks.get(8 * 16 + 6) == Some(&0xc0)
                && map.blocks.get(8 * 16 + 7) == Some(&0xb1)
                && map.events.bg_events.iter().any(|event| (event.x, event.y) == (12, 16)
                    && event.event_type == "BGEVENT_READ" && event.script == "MnWTownSign")
        })
        && runtime.data().tilesets.get(name).and_then(|bank| bank.collision.get("c0"))
            .is_some_and(|roles| roles == &["WALL", "FLOOR", "FLOOR", "FLOOR"])
    {
        // The old archived c0 donor was a path-backed sign. Do not use its
        // path coverage now that the exact native drawing is grass-backed.
        result[0xc0] = Some(Drawing { tileset: name, block: 0xc0, glyphs: WINONA_VERGE_SIGN });
    }
    if name == "mn_detroit_lakes_glacier_rail"
        && source.layout.get(0xa4) == Some(&WINONA_VERGE_SIGN)
        && runtime.data().maps.get("MnDetroitLakes").is_some_and(|map| {
            map.attributes.tileset_name == name && (map.attributes.width, map.attributes.height) == (24, 18)
                && [(18u16, 20u16, 22u16, 20u16, "MN_DETROIT_BEACH_SIGN"), (26, 4, 28, 4, "MN_DETROIT_NORTH_SIGN")]
                    .into_iter().all(|(ox, oy, x, y, label)| {
                        map.blocks.get(usize::from(oy / 2) * 24 + usize::from(ox / 2)) == Some(&1)
                            && map.blocks.get(usize::from(y / 2) * 24 + usize::from(x / 2)) == Some(&0xa4)
                            && map.events.bg_events.iter().any(|e| (e.x, e.y) == (x, y) && e.event_type == "BGEVENT_READ" && e.script == label)
                    })
        })
        && runtime.data().tilesets.get(name).and_then(|bank| bank.collision.get("a4"))
            .is_some_and(|roles| roles == &["WALL", "FLOOR", "FLOOR", "FLOOR"])
    {
        result[0xa4] = Some(Drawing { tileset: name, block: 0xa4, glyphs: WINONA_VERGE_SIGN });
    }
    // The seven mixed compact Iron Descent conifer/path recipes were
    // redrawn in private glyphs; their physical owner is not a flat card.
    if name=="mn_iron_descent_thaw" {
        for (i,draw) in result.iter_mut().enumerate() {
            if let Some(exact)=iron_mine_verge::drawing(runtime,name,&source,i as u16,&source.layout[i]) {
                *draw=Some(exact);
            } else if let Some(exact)=iron_mine_left_verge::drawing(runtime,name,&source,i as u16,&source.layout[i]) {
                *draw=Some(exact);
            }
        }
    }
    // Keep newly drawn full crowns volumetric. Do this after Mothlight's
    // existing archive restoration, which covers only the old donor blocks.
    if let (Some(sheet), Some(crown)) = (
        runtime.data().tilesets.get(name),
        runtime.runtime_file("data/tilesets/johto_metatiles.bin")
            .and_then(|bytes| bytes.as_chunks::<16>().0.get(5)),
    ) {
        for (i, drawing) in result.iter_mut().enumerate() {
            // Project just the water around Loobit or Rillbow. Restoring
            // every glyph to the parent water block erases the drawing.
            if source.layout.get(i).zip(sheet.collision.get(&format!("{i:02x}"))).is_some_and(|(art, roles)| {
                valley_bridge_source(name, i as u16, art, roles)
                    || (crystal_render_api::north_shore_water::matches_panel(name, i as u16, art)
                        && wave_water::roles(roles))
            }) {
                *drawing=None;
                continue;
            }
            // Preserve existing whole donors. Only a specifically reviewed
            // composite with no donor gains individual stone/water identities.
            if drawing.is_none() && source.layout.get(i).zip(sheet.collision.get(&format!("{i:02x}"))).is_some_and(|(art,roles)|
                private_shore(name,i as u16,art,roles)) {
                *drawing=Some(Drawing {tileset:name,block:i as u16,glyphs:source.layout[i]});
                continue;
            }
            // A known Route19 packed crown with corrupted source art or
            // non-WALL roles must not survive as a previously matched stock donor.
            if name=="mn_outdoor_johto_stairs" && crystal_core::northstar::tree_seasons::route19::known_recipe(i as u16)
                && !source.layout.get(i).zip(sheet.collision.get(&format!("{i:02x}"))).is_some_and(|(art,roles)|
                    crystal_core::northstar::tree_seasons::route19::exact_recipe(i as u16,art)
                        && roles.len()==4 && roles.iter().all(|role|role=="WALL")) {
                *drawing=None;
                continue;
            }
            if source.layout.get(i).is_some_and(|art| route_canopy(name, i as u16, art))
                && sheet.collision.get(&format!("{i:02x}")).is_some_and(|v|
                    v.len() == 4 && v.iter().all(|token| token == "WALL"))
            {
                if !drawing.as_ref().is_some_and(|d| matches!(d.tileset, "forest" | "johto") && d.block == 5) {
                    *drawing = Some(Drawing { tileset: "johto", block: 5, glyphs: *crown });
                }
            }
        }
    }
    // Sparse encounter compositions use a mix of blade and open-ground
    // phases. Restore only exact audited source drawings with four encounter
    // roles; a neighboring floor or ornamental duplicate never becomes grass.
    if let Some(sheet) = runtime.data().tilesets.get(name) {
        for (i, drawing) in result.iter_mut().enumerate() {
            if source.layout.get(i).is_some_and(|art| encounter_grass::native_grass(name, i as u16, art))
                && sheet.collision.get(&format!("{i:02x}")).is_some_and(|roles| encounter_grass::grass_roles(roles))
            {
                *drawing = Some(Drawing { tileset: name, block: i as u16, glyphs: source.layout[i] });
            }
        }
    }
    if name == prairie_farm::BANK
        && let Some(sheet) = runtime.data().tilesets.get(name)
        && let Some((_, native)) = sheets.iter().find(|(id, _)| *id == "kanto")
    {
        for (i, (drawing, art)) in result.iter_mut().zip(source.layout).enumerate() {
            if let Some(roles) = sheet.collision.get(&format!("{i:02x}"))
                && let Some(farm) = prairie_farm::drawing(i as u16, art, roles, native)
            {
                *drawing = Some(farm);
            }
        }
    }
    // The two relocated Rose Walk boards share one exact NE sign graft.
    // Preserve the live verge address for the complete sign and its own
    // native grass backing, rather than borrowing the old sandy park block.
    if name == "mn_river_park"
        && let Some(art) = source.layout.get(0x73)
        && *art == [2, 2, 0x45, 0x46, 2, 2, 0x55, 0x56, 2, 2, 2, 2, 2, 2, 2, 2]
        && runtime.data().tilesets.get(name).and_then(|s| s.collision.get("73"))
            .is_some_and(|r| r.iter().map(String::as_str).eq(["FLOOR", "WALL", "FLOOR", "FLOOR"]))
        && let Some(slot) = result.get_mut(0x73)
    {
        *slot = Some(Drawing { tileset: name, block: 0x73, glyphs: *art });
    }
    // Do not broaden the general donor list to Kanto: unrelated terrain
    // would acquire the wrong geometry. These exact complete post signatures
    // alone borrow the existing capped-post model and per-tile backing.
    if source.layout.iter().enumerate().any(|(i,art)|boundary_posts_source(name,i as u16,art))
        && let (Some(sheet),Some(donor))=(runtime.data().tilesets.get(name),Sheet::from_runtime(runtime,"kanto")) {
        for (i,drawing) in result.iter_mut().enumerate() {
            if !source.layout.get(i).is_some_and(|art|boundary_posts_source(name,i as u16,art)) {continue;}
            if let Some(matched)=sheet.collision.get(&format!("{i:02x}"))
                .and_then(|roles|source.boundary_posts(name,i as u16,&donor,roles)) {
                *drawing=Some(matched);
            }
        }
    }
    // Mixed authored forest plots have genuine ground decorations, not
    // missing branches. Preserve their exact individual species/art layout
    // even when a previous broad crown match would have flattened it.
    if source.layout.iter().enumerate().any(|(i,art)|mixed_forest::donor(name,i as u16,art).is_some())
        && let (Some(sheet),Some(donor))=(runtime.data().tilesets.get(name),Sheet::from_runtime(runtime,"johto")) {
        for (i,drawing) in result.iter_mut().enumerate() {
            let Some(art)=source.layout.get(i) else{continue;};
            let Some(block)=mixed_forest::donor(name,i as u16,art) else{continue;};
            let Some(native)=donor.layout.get(usize::from(block)) else{continue;};
            if sheet.collision.get(&format!("{i:02x}")).is_some_and(|roles|roles.len()==4&&roles.iter().all(|v|v=="WALL"))
                && source.same_art(art,&donor,native) {
                *drawing=Some(Drawing{tileset:"johto",block,glyphs:*native});
            }
        }
    }
    // Decorative surface crests are part of the same continuous WATER
    // body, never little zero-height land plates. Keep native texture and
    // animation handles; only the geometry identity is borrowed. Require
    // the exact full authored wave tile, every native WATER quadrant, and
    // the true source indexed marks. Other shore, fish and waterfall art
    // remains untouched.
    if source.layout.iter().enumerate().any(|(i,art)|wave_water::donor(name,i as u16,art).is_some())
        && let (Some(sheet),Some(waves),Some(water))=(runtime.data().tilesets.get(name),
            Sheet::from_runtime(runtime,"mn_north_shore"),Sheet::from_runtime(runtime,"johto")) {
        if wave_water::MARKS.iter().all(|(glyph,bytes)|waves.glyph(*glyph)==Some(bytes))
            && water.layout.get(0x35)==Some(&[0x14;16]) {
            for (i,drawing) in result.iter_mut().enumerate() {
                let Some(art)=source.layout.get(i) else{continue;};
                let Some(block)=wave_water::donor(name,i as u16,art) else{continue;};
                let Some(native)=waves.layout.get(usize::from(block)) else{continue;};
                if sheet.collision.get(&format!("{i:02x}")).is_some_and(|roles|wave_water::roles(roles))
                    && source.same_art(art,&waves,native) {
                    *drawing=Some(Drawing{tileset:"johto",block:0x35,glyphs:[0x14;16]});
                }
            }
        }
    }
    // The native bridge's top/bottom visible water strip includes painted
    // support-leg ink. It is still WATER, not wood deck or blocked rail.
    // Preserve raw source identities on every true deck and rail phase so
    // the dedicated mesh can authenticate their entire footprint.
    if name=="mn_shiner_narrows" && let Some(sheet)=runtime.data().tilesets.get(name){
        let donor=Sheet::from_runtime(runtime,"kanto");
        for (i,drawing) in result.iter_mut().enumerate(){
            let Some(art)=source.layout.get(i) else{continue;};
            if let Some(exact) = donor.as_ref().and_then(|donor| {
                sheet.collision.get(&format!("{i:02x}")).and_then(|roles| {
                    shiner_lake::dry_rim(runtime, name, &source, donor, i as u16, art, roles)
                })
            }) {
                *drawing = Some(exact);
                continue;
            }
            if sheet.collision.get(&format!("{i:02x}")).is_some_and(|roles|
                (shiner_bridge::drawing(i as u16)==Some(*art) && shiner_bridge::native_roles(i as u16,roles))
                || (shiner_lake::drawing(i as u16)==Some(*art) && shiner_lake::native_roles(i as u16,roles)
                    && donor.as_ref().is_some_and(|donor|shiner_lake::native_ink(art,source.palettes,|g|
                        source.glyph(g).zip(donor.glyph(g)).is_some_and(|(a,b)|a==b))))
                || (crystal_core::northstar::shiner::dock(i as u16) == Some(*art)
                    && roles.len() == 4 && roles.iter().all(|role| role == "FLOOR"))){
                *drawing=Some(Drawing{tileset:name,block:i as u16,glyphs:*art});
            }
        }
    }
    if let Some((_, native)) = sheets.iter().find(|(id, _)| *id == "johto")
        && let Some(sheet) = runtime.data().tilesets.get(name)
    {
        for (i, (drawing, art)) in result.iter_mut().zip(source.layout).enumerate() {
            let block = i as u16;
            let Some(roles) = sheet.collision.get(&format!("{i:02x}")) else { continue };
            if let Some(grove) = trail_edges::island_grove(name, block, art, roles, native) {
                *drawing = Some(grove);
                continue;
            }
            if trail_edges::accepts(name, block, art, roles) {
                *drawing = Some(Drawing { tileset: name, block, glyphs: *art });
                continue;
            }
            if let Some(geometry) = rock_faces::lake_margin(name, block, art, roles)
                .or_else(|| rock_faces::surface(name, block, art)?.drawing(roles, native))
            {
                *drawing = Some(geometry);
            } else if ridge_steps::plan(name, block, art).is_some_and(|plan| plan.allows(roles)) {
                *drawing = Some(Drawing { tileset: name, block: i as u16, glyphs: *art });
            }
        }
    }
    // The trail builder can place an arbitrary combination of movement
    // squares in the next available slot. Keep dedicated whole-object
    // bindings first, then resolve these composites once per loaded sheet.
    if let Some(sheet) = runtime.data().tilesets.get(name)
        && let Some(paint) = field_squares::Paint::for_sheet(name)
    {
        for (i, (drawing, art)) in result.iter_mut().zip(source.layout).enumerate() {
            if drawing.is_none()
                && let Some(roles) = sheet.collision.get(&format!("{i:02x}"))
            {
                *drawing = paint.drawing(i as u16, art, roles);
            }
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::{Sheet, painted_variant, route_canopy};

    #[test]
    fn private_shore_uses_native_stone_and_water_only_and_preserves_other_phases() {
        for (bank,id,art,roles,rock,water) in super::PRIVATE_SHORE {
            assert!(super::private_shore(bank,*id,art,&roles.map(String::from)));
            let mut changed=*art;changed[2]^=1;
            assert!(!super::private_shore(bank,*id,&changed,&roles.map(String::from)));
            let mut wrong=roles.map(String::from);wrong[0]="VOID".into();
            assert!(!super::private_shore(bank,*id,art,&wrong));
            let drawing=super::Drawing{tileset:bank,block:*id,glyphs:*art};
            for (i,glyph) in art.iter().copied().enumerate() {
                let got=drawing.cell(i%4,i/4);
                let q=i/8*2+i%4/2;
                if rock&(1<<i)!=0 {
                    assert!(matches!(roles[q],"FLOOR"|"BUOY"));
                    assert_eq!(got,("johto",0x58,glyph));
                } else if water&(1<<i)!=0 {
                    assert!(matches!(roles[q],"WATER"|"BUOY"));
                    assert_eq!(got,("johto",0x35,0x14));
                } else {assert_eq!(got,(*bank,*id,glyph));}
            }
        }
    }

    #[test]
    fn valley_explicit_crossing_cannot_be_projected_as_plain_lawn() {
        for block in 0x83..=0x85 {
            let art=std::array::from_fn(|i|if (block==0x83&&i%4==0)||(block==0x85&&i%4==3){0x4a}else{6});
            let roles=match block {
                0x83=>["BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK"],
                0x84=>["BRIDGE_EW_DECK";4],
                _=>["BRIDGE_EW_DECK","BRIDGE_EW_RAIL","BRIDGE_EW_DECK","BRIDGE_EW_RAIL"],
            }.map(String::from);
            assert!(super::valley_bridge_source("mn_outdoor_headwaters_stairs",block,&art,&roles));
            let mut swapped=roles.clone();swapped[2]="FLOOR".into();
            assert!(!super::valley_bridge_source("mn_outdoor_headwaters_stairs",block,&art,&swapped));
            let mut changed=art;changed[5]=5;
            assert!(!super::valley_bridge_source("mn_outdoor_headwaters_stairs",block,&changed,&roles));
        }
    }
    #[test]
    fn private_canopy_signatures_retain_every_tree_and_reject_mixed_or_altered_art() {
        use super::PRIVATE_CROWNS;
        assert_eq!(PRIVATE_CROWNS.len(),116);
        for (bank,id,art) in PRIVATE_CROWNS {
            assert!(route_canopy(bank,*id,art));
            let mut wrong=*art;wrong[13]^=1;
            assert!(!route_canopy(bank,*id,&wrong));
            assert!(!route_canopy("mn_unreviewed_private_bank",*id,art));
        }
        let mixed=[0xfe,0xfd,0xfe,0xfd,0xfa,0xf9,0xfa,0xf9,0xee,0xed,0xf6,0xf5,0xec,0xeb,0xf2,0xf1];
        assert!(!route_canopy("mn_prairie_headwaters",0xd6,&mixed));
        // A safari crown with a reed/log insert must retain original mixed artwork.
        let safari_mixed=[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xef,0xee,0xfb,0xfa,0xed,0xec,0xf9,0xf8];
        assert!(!route_canopy("mn_boundary_safari",0x94,&safari_mixed));
        assert!(!route_canopy("mn_winter_iron_range",0x83,&[0x35;16]));
        let mixed_johto=[0xfe,0xfc,0xfe,0xfd,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xfb,0xfa,0xf9,0xf8,0xf3,0xf2];
        assert!(!route_canopy("johto",0xe6,&mixed_johto));
    }
    #[test]
    fn imported_boundary_posts_copy_only_exact_kanto_source_art_and_native_roles() {
        use super::boundary_posts_source;
        let mut layout=vec![[0;16];0x82];
        layout[0x81]=[6,6,6,6,6,6,6,6,32,32,32,32,48,48,48,48];
        let mut classic=vec![[0;16];0x78];
        classic[0x77]=[0x39,0x39,0x39,0x39,0x39,0x39,0x39,0x39,0x0e,0x0e,0x0e,0x0e,0x55,0x55,0x55,0x55];
        let mut pixels=vec![[0;16];0x80];
        let mut donor_pixels=vec![[0;16];0x80];
        for (source,target,ink) in [(6,0x39,1),(32,0x0e,2),(48,0x55,3)] {
            pixels[source]=[ink;16]; donor_pixels[target]=[ink;16];
        }
        let palette=vec![0;0x80];
        let donor=Sheet{layout:&classic,pixels:&donor_pixels,palettes:&palette};
        let source=Sheet{layout:&layout,pixels:&pixels,palettes:&palette};
        let mut roles=["FLOOR","FLOOR","WALL","WALL"].map(String::from);
        let drawing=source.boundary_posts("mn_headwaters",0x81,&donor,&roles).unwrap();
        assert_eq!((drawing.tileset,drawing.block,drawing.glyphs),("kanto",0x77,classic[0x77]));
        assert_eq!(drawing.cell(3,0),("kanto",0x77,0x39));
        assert_eq!(drawing.cell(3,2),("kanto",0x77,0x0e));
        assert_eq!(drawing.cell(3,3),("kanto",0x77,0x55));
        roles[2]="FLOOR".into();
        assert!(source.boundary_posts("mn_headwaters",0x81,&donor,&roles).is_none());
        roles[2]="WALL".into();
        assert!(source.boundary_posts("mn_headwaters",0x80,&donor,&roles).is_none());
        assert!(!boundary_posts_source("mn_headwaters",0x81,&[6;16]));
        pixels[32][0]=9;
        let altered=Sheet{layout:&layout,pixels:&pixels,palettes:&palette};
        assert!(altered.boundary_posts("mn_headwaters",0x81,&donor,&roles).is_none());
    }

    #[test]
    fn late_route_crowns_require_both_native_id_and_full_crown_glyphs() {
        assert!(route_canopy("mn_winter_north_shore", 0xa2, &[0xc8; 16]));
        assert!(!route_canopy("mn_winter_north_shore", 0xa2, &[0xc4; 16]));
        assert!(!route_canopy("mn_winter_north_shore", 0x94, &[0xc8; 16]));
        assert!(route_canopy("mn_outdoor_winter_stairs", 0x9b, &[0xd0; 16]));
        assert!(!route_canopy("mn_outdoor_winter_stairs", 0x93, &[0xd0; 16]));
    }

    #[test]
    fn itasca_gauge_keeps_the_readable_post_and_flows_beside_it() {
        let mut layout = [[0; 16]; 0x91];
        layout[0x58] = std::array::from_fn(|i| if i % 4 == 0 { 0x3d } else { 0x14 });
        layout[0x90] = layout[0x58];
        layout[0x90][8] = 0xe0;
        layout[0x90][12] = 0xe1;
        layout[0x90][15] = 0x4d;
        let mut pixels = [[1; 16]; 256];
        pixels[0xe1][0] = 2;
        let native = Sheet {
            layout: &layout,
            pixels: &pixels,
            palettes: &[0; 256],
        };
        let roles = ["WATER", "WATER", "WALL", "WATER"].map(String::from);
        let staff = native.itasca_gauge(&native, &roles).expect("Itasca staff");
        for row in 2..=3 {
            assert_eq!(staff.cell(0, row), ("johto", 0x58, layout[0x90][4 * row]));
            assert_eq!(staff.cell(1, row), ("johto", 0x35, 0x14));
        }
        assert_eq!(staff.cell(3, 3), ("johto", 0x79, 0x4d));
        assert!(native.itasca_gauge(&native, &roles[..3]).is_none());
        let mut altered = layout;
        altered[0x90][9] = 0x3d;
        let changed = Sheet {
            layout: &altered,
            ..native
        };
        assert!(changed.itasca_gauge(&native, &roles).is_none());
    }

    #[test]
    fn marais_reef_projects_both_native_halves_only_on_the_verified_course() {
        let mut layout = [[0; 16]; 0x86];
        layout[0x36] = std::array::from_fn(|i| if i % 4 < 2 { 0x14 } else { 0x58 });
        for (block, bank, rim) in [(0x80, 0x54, 0x5c), (0x81, 0x58, 0x3d), (0x85, 0x79, 0x4d)] {
            layout[bank] = [0x14; 16];
            layout[bank][0] = rim;
            layout[block] = std::array::from_fn(|i| layout[if i % 4 < 2 { bank } else { 0x36 }][i]);
        }
        let native = Sheet {
            layout: &layout,
            pixels: &[[1; 16]; 96],
            palettes: &[0; 96],
        };
        let collision = ["WATER", "BUOY", "WATER", "BUOY"].map(String::from);
        for (block, bank) in [(0x80, 0x54), (0x81, 0x58), (0x85, 0x79)] {
            let drawing = native
                .marais_reef(&native, block, &collision)
                .expect("complete reef");
            for i in 0..16 {
                let (sheet, id, glyph) = drawing.cell(i % 4, i / 4);
                assert_eq!(sheet, "johto");
                assert_eq!(id, if i % 4 < 2 { bank } else { 0x36 });
                assert_eq!(glyph, layout[usize::from(id)][i]);
            }
        }
        let mut altered = layout;
        altered[0x81][10] = 0x14;
        let shifted = Sheet {
            layout: &altered,
            ..native
        };
        assert!(shifted.marais_reef(&native, 0x81, &collision).is_none());
        let mut changed = collision.clone();
        changed[1] = "WATER".into();
        assert!(native.marais_reef(&native, 0x81, &changed).is_none());
        let mut pixels = [[1; 16]; 96];
        pixels[0x58][5] = 2;
        let repainted = Sheet {
            pixels: &pixels,
            ..native
        };
        assert!(repainted.marais_reef(&native, 0x81, &collision).is_none());
    }

    #[test]
    fn picnic_cove_requires_native_pixels_for_the_entire_drawing() {
        let donor = Sheet {
            layout: &[],
            pixels: &[[1; 16]; 96],
            palettes: &[0; 96],
        };
        let mut pixels = [[1; 16]; 96];
        let mut art = [6; 16];
        art[15] = 0x5c;
        assert!(donor.picnic_cove(&donor, 0x96, &art));
        assert!(!donor.picnic_cove(&donor, 0x95, &art));
        assert!(!donor.picnic_cove(&donor, 0xa0, &art));
        pixels[0x5c][8] = 2;
        let altered = Sheet {
            layout: &[],
            pixels: &pixels,
            palettes: &[0; 96],
        };
        assert!(!altered.picnic_cove(&donor, 0x96, &art));
        art[15] = 0x04;
        assert!(!donor.picnic_cove(&donor, 0x96, &art));
    }

    #[test]
    fn minnesota_winter_crowns_leave_the_ice_sheet_intact() {
        assert_eq!(
            painted_variant("mn_winter_outdoor", 0x41),
            Some(("johto", 0x47))
        );
        assert_eq!(
            painted_variant("mn_winter_border_pines", 0x48),
            Some(("johto", 0x3e))
        );
        assert_eq!(painted_variant("mn_winter_gunflint", 0x40), None);
        for (sheet, block) in [
            ("mn_winter_gunflint", 0x49),
            ("mn_winter_border_pines", 5),
            ("mn_winter_border_pines", 0x3f),
            ("mn_winter_north_shore", 0x8b),
        ] {
            assert_eq!(painted_variant(sheet, block), Some(("forest", 5)));
            assert_eq!(painted_variant(sheet, 0x3e), None);
        }
    }

    #[test]
    fn minnesota_drawings_compare_every_pixel_across_banks() {
        let source = Sheet {
            layout: &[],
            pixels: &[[1; 16], [2; 16], [3; 16], [4; 16]],
            palettes: &[8, 8],
        };
        let donor = Sheet {
            layout: &[],
            pixels: &[[3; 16], [4; 16]],
            palettes: &[0, 0],
        };
        let mut layout = [0; 16];
        assert!(source.same_art(&layout, &donor, &layout));
        layout[15] = 1;
        assert!(!source.same_art(&layout, &donor, &[0; 16]));
        layout[15] = 2;
        assert!(!source.same_art(&layout, &donor, &layout));
    }
}

#[cfg(test)]
mod winona_roadside_tests {
    use super::*;

    #[test]
    fn winona_verge_board_projects_only_actual_sign_and_lawn_quadrants() {
        let drawing = Drawing { tileset: "johto_glacier_rail", block: 0xc0, glyphs: WINONA_VERGE_SIGN };
        for y in 0..4 {
            for x in 0..4 {
                let expected = if x < 2 && y < 2 { 0x45 } else { 2 };
                assert_eq!(drawing.cell(x, y), ("johto", expected, WINONA_VERGE_SIGN[y * 4 + x]));
            }
        }
        let mut other = drawing;
        other.glyphs[15] = 6;
        assert_ne!(other.cell(3, 3), ("johto", 2, 6));
    }
    #[test]
    fn detroit_two_verge_boards_keep_native_sign_and_lawn_phases() {
        let drawing = Drawing { tileset: "mn_detroit_lakes_glacier_rail", block: 0xa4, glyphs: WINONA_VERGE_SIGN };
        for y in 0..4 {for x in 0..4 {
            let expected = if x < 2 && y < 2 { 0x45 } else { 2 };
            assert_eq!(drawing.cell(x,y), ("johto", expected, WINONA_VERGE_SIGN[y*4+x]));
        }}
        let mut unrelated=drawing; unrelated.glyphs[15]=6;
        assert_ne!(unrelated.cell(3,3), ("johto",2,6));
    }
}
