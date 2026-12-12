//! Geometry provenance for Minnesota's extended and repacked tilesets.
//!
//! The same graphic can have a different glyph index, bank, palette or block
//! number in the new sheet. Compare the complete indexed drawing, then lend
//! the donor's shape identifiers to the mesher. Texture handles, animation,
//! foreground priority and gameplay always come from the live map.

use crystal_runtime::CrystalRuntime;

#[path = "mothlight.rs"]
mod mothlight;

#[derive(Clone, Copy)]
pub(super) struct Drawing<'a> {
    pub tileset: &'a str,
    pub block: u16,
    pub glyphs: [u8; 16],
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
}

/// Called once per distinct source sheet on a terrain rebuild. The hot tile
/// loop only reads the block table. No game data is retained by the renderer.
pub(super) fn resolve<'a>(
    runtime: &CrystalRuntime,
    name: &'a str,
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
    if families.is_empty() && repaint.is_none() && bindings.is_none() {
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
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::{Sheet, painted_variant};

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
