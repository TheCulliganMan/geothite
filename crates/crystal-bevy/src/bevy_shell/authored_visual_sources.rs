//! Preserve exact native building provenance in an appended authored art bank.
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use crystal_assets::AssetRoot;
use crystal_render_api::VisualTileSource;
use crystal_runtime::CrystalRuntime;

#[path = "authored_visual_sources/regional_drawings.rs"]
mod regional_drawings;
#[path = "authored_visual_sources/wetland_mosaic.rs"]
mod wetland_mosaic;

/// The northern towns reuse native streets. Keep the repainted ski track
/// and thaw boundary in their own banks so the 3D floor can match their
/// exact glyphs. Their donor blocks describe different terrain.
pub(super) fn tileset_for_block(tileset: &str, block: u16) -> &str {
    match (tileset, block) {
        ("mn_international_falls", 0x07) | ("mn_ely_snow", 0x84) => tileset,
        ("mn_international_falls", 0..=127) => "johto_modern",
        ("mn_ely_snow", _) => "kanto",
        _ => tileset,
    }
}

/// Winter encounter blades and their snow backing share the native grass
/// geometry. Their colored atlas pixels remain owned by the original tileset.
fn winter_grass_source(tileset: &str, block: u16) -> Option<(&'static str, u16, u8)> {
    let snow = match tileset {
        "mn_winter_border_pines_south" | "mn_winter_border_pines" if block == 1 => 1,
        "mn_winter_outdoor" | "mn_winter_gunflint" | "mn_winter_border_pines" => 0x3c,
        "mn_winter_north_shore" => 0x83,
        _ => return None,
    };
    if block == snow {
        Some(("johto", 1, 5))
    } else if block == snow + 1 {
        Some(("johto", 3, 4))
    } else {
        None
    }
}

/// Exact painted soil/stubble cells from the native Route 2 field
/// recipe. The old Kanto donor is a path/rock shape; retain the real
/// identity so the 3D landscape can draw continuous cultivated furrows.
fn prairie_field_cell(tileset: &str, block: u16, column: usize, row: usize, glyph: u8) -> bool {
    if tileset != "mn_prairie_kanto" || row >= 4 || column >= 4
        || !matches!(glyph, 0x11 | 0x80 | 0x81)
    {
        return false;
    }
    let mask = match block {
        0x28 => 0xcccc, 0x2c | 0x80 => 0xffff, 0x9b => 0xf900,
        0x9c => 0x006f, 0x9d => 0x3311, 0x9e => 0x8c8c,
        0x9f => 0x33ff, 0xa0 => 0xff33, 0xa2 => 0xcc33,
        0xa3 | 0xa4 => 0x3300, 0xa5 => 0x0033,
        _ => 0,
    };
    mask & (1 << (row * 4 + column)) != 0
}

#[derive(Default)]
pub(super) struct Projection<'a> {
    names: HashMap<&'a str, Arc<str>>,
    sheets: HashMap<&'a str, Vec<Option<regional_drawings::Drawing<'a>>>>,
    channels: HashMap<&'a str, Vec<[bool; 4]>>,
    duluth_homes: Vec<(crystal_render_api::duluth_homes::Home, Arc<str>)>,
    forest: Option<[u8; 16]>,
    kanto_bridge_posts: Option<[bool; 2]>,
}

impl<'a> Projection<'a> {
    pub(super) fn prepare(
        runtime: &CrystalRuntime,
        sources: &[super::ResolvedRenderSource<'a>],
    ) -> Self {
        let mut projection = Self::default();
        // Projection caches by sheet. A shared sheet must keep its generic
        // appearance regardless of which connected map supplies it first.
        let marais_only = sources.iter().all(|s| {
            s.tileset.tileset_id != "mn_marais_shore" || s.map.map_name == "MnGrandMarais"
        });
        if let Some(city) = sources.iter().find(|s| {
            s.map.map_name == "MnDuluth" && s.tileset.tileset_id == "mn_duluth_expanded"
        }) {
            projection.duluth_homes = super::building_pixels::duluth_homes(city.map, city.tileset)
                .into_iter()
                .map(|home| (home, Arc::from(home.destination)))
                .collect();
        }
        for source in sources {
            let name = source.tileset.tileset_id.as_str();
            if let Entry::Vacant(entry) = projection.sheets.entry(name)
                && let Some(drawings) = regional_drawings::resolve(runtime, name, marais_only)
            {
                if name.starts_with("mn_")
                    && let Some(sheet) = runtime.data().tilesets.get(name)
                {
                    let mut water = vec![[false; 4]; drawings.len()];
                    for (key, cells) in &sheet.collision {
                        if let Ok(index) = usize::from_str_radix(key, 16)
                            && let Some(mask) = water.get_mut(index)
                        {
                            *mask =
                                std::array::from_fn(|i| cells.get(i).is_some_and(|v| v == "WATER"));
                        }
                    }
                    projection.channels.insert(name, water);
                }
                entry.insert(drawings);
            }
        }
        projection
    }

    /// Preserve the physical block and glyph, and keep the address as
    /// its projection family. Adjacent houses never share a roof mask.
    pub(super) fn duluth_home(
        &self,
        map: &str,
        [x, y]: [i32; 2],
        block: u16,
        glyph: u8,
        source: &mut VisualTileSource,
    ) {
        if map != "MnDuluth" {
            return;
        }
        for (home, identity) in &self.duluth_homes {
            let [left, top, width, height] = home.bounds();
            if (left..left + width).contains(&x) && (top..top + height).contains(&y) {
                source.tileset_id = Arc::clone(identity);
                source.metatile_id = block;
                source.tile_index = glyph.into();
                return;
            }
        }
    }

    pub(super) fn tile(
        &mut self,
        tileset: &'a str,
        block: u16,
        column: usize,
        row: usize,
        glyph: u8,
    ) -> VisualTileSource {
        if prairie_field_cell(tileset, block, column, row, glyph) {
            return VisualTileSource {
                tileset_id: Arc::clone(self.names.entry(tileset).or_insert_with(|| Arc::from(tileset))),
                metatile_id: block,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: u16::from(glyph),
            };
        }
        let drawing = self
            .sheets
            .get(tileset)
            .and_then(|blocks| blocks.get(usize::from(block)))
            .copied()
            .flatten();
        // Verified Headwaters cove panels have no single native donor.
        // Water still requires the same live channel check as other banks.
        let cove = drawing.is_some_and(|d| {
            d.tileset == "mn_headwaters" && (0x96..=0x9f).contains(&block) && d.block == block
        });
        let (name, block, glyph) = match drawing.filter(|_| !cove) {
            Some(drawing) => drawing.cell(column, row),
            // A narrow channel can combine both banks, surfable water,
            // a corner marker and half a bridge in one 32px drawing.
            // Recover only a proven water cell. Keep the deck and supports.
            // Shiner Narrows has its own still and three animated ripple
            // slots. Only the geometry borrows the standard water surface.
            None if (glyph == 0x14
                || tileset == "mn_shiner_narrows" && (0x90..=0x93).contains(&glyph))
                && self
                    .channels
                    .get(tileset)
                    .and_then(|blocks| blocks.get(usize::from(block)))
                    .is_some_and(|mask| mask[row / 2 * 2 + column / 2]) =>
            {
                ("johto", 0x35, 0x14)
            }
            None if cove && drawing.is_some_and(|d| d.glyphs[row * 4 + column] == glyph) => {
                match glyph {
                    0x03 => ("johto", 4, glyph),
                    0x05 => ("johto", 2, glyph),
                    0x06 => ("johto", 1, glyph),
                    0x3d => ("johto", 0x58, glyph),
                    0x4c | 0x2c => ("johto", 0x76, glyph),
                    0x4d | 0x2d => ("johto", 0x79, glyph),
                    0x5c => ("johto", 0x54, glyph),
                    _ => (tileset, block, glyph),
                }
            }
            None if tileset == "mn_headwaters" && (0x90..=0x95).contains(&block) => match glyph {
                0x3d => ("johto", 0x58, glyph),
                0x3b => ("johto", 0x59, glyph),
                0x4c => ("johto", 0x76, glyph),
                0x4d => ("johto", 0x79, glyph),
                0x4b => ("johto", 0x7a, glyph),
                _ => (tileset, block, glyph),
            },
            None => (tileset, block, glyph),
        };
        let name = self.names.entry(name).or_insert_with(|| Arc::from(name));
        VisualTileSource {
            tileset_id: Arc::clone(name),
            metatile_id: block,
            subtile_column: column as u8,
            subtile_row: row as u8,
            tile_index: u16::from(glyph),
        }
    }

    /// Retain exact ownership of authentic regional buildings and landmarks.
    /// The Route 2 orchard plots remain original tree sources; only the
    /// genuine farm sales house requests its original structural provenance.
    pub(super) fn farm_plot_source(map: &str, tileset: &str, x: i32, y: i32,
        block: u16, column: usize, row: usize, glyph: u8, source: &mut VisualTileSource) {
        if let Some(donor)=crystal_core::northstar::tree_seasons::metro_south::paul_rim_donor(map,tileset,x,y,block,column,row,glyph.into()){
            *source=VisualTileSource{tileset_id:Arc::from("kanto"),metatile_id:0x0f,
                subtile_column:column as u8,subtile_row:row as u8,tile_index:donor};return;
        }
        if shore_support(map, tileset, [x, y], block, glyph, source) {
            return;
        }
        // Preserve the mill courses and the two display bays on their own
        // lots. The individual blocks also occur on unrelated Kanto shops.
        let mill = map == "MnMinneapolis" && tileset == "mn_minneapolis_city"
            && crystal_core::northstar::workshops::WORKSHOPS.iter().any(|shop| {
                if shop.city != map {
                    return false;
                }
                let col = x.div_euclid(4) - i32::from(shop.corner.0 / 2);
                let line = y.div_euclid(4) - i32::from(shop.corner.1 / 2);
                (0..shop.columns as i32).contains(&col) && line >= 0
                    && shop.front.get(line as usize * shop.columns + col as usize) == Some(&block)
            });
        let chime = map == "MnRochester" && tileset == "johto_modern"
            && (20..24).contains(&x) && (48..52).contains(&y) && block == 0x1a;
        // Keep the small tent doorway on its native sheet so it cannot
        // be matched as the front wall of a full-size timber house.
        let tent = tileset == "mn_boundary_safari"
            && block == crystal_core::northstar::boundary_tents::BOUNDARY_TENT_DOOR
            && crystal_core::northstar::boundary_tents::campsite(map).is_some_and(|site| {
                site.origin.map(|value| i32::from(value) / 2) == [x.div_euclid(4), y.div_euclid(4)]
            });
        if mill || chime || tent {
            *source = VisualTileSource {
                tileset_id: Arc::from(tileset),
                metatile_id: block,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: glyph.into(),
            };
            return;
        }
        // Both forest gates share the Johto lintel and the inset entry.
        // The winter sheet changes the paint without moving a single bay.
        let gate = match (map, tileset) {
            ("MnBemidjiNorthwoods", "mn_winter_bemidji_northwoods") => Some((24, 16)),
            ("MnTallTaleTrail", "johto") => Some((4, 60)),
            _ => None,
        };
        if let Some((left, top)) = gate
            && (left..left + 8).contains(&x)
            && (top..top + 8).contains(&y)
            && block == [0x08, 0x09, 0x1a, 0x11][((y - top) / 4 * 2 + (x - left) / 4) as usize]
        {
            *source = VisualTileSource {
                tileset_id: Arc::from("johto"),
                metatile_id: block,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: u16::from(glyph),
            };
            return;
        }
        // The Reading Hall and west bluff stairs pass over one more
        // walkable rock block before returning to the rear sidewalk.
        if map == "MnDuluth"
            && tileset == "mn_duluth_expanded"
            && matches!(x, 28..=29 | 92..=93)
            && (28..=31).contains(&y)
            && block == 0x71
            && glyph == 0x3c
            && column == x.rem_euclid(4) as usize
            && row == y.rem_euclid(4) as usize
        {
            *source = VisualTileSource {
                tileset_id: Arc::from(crystal_render_api::RIDGE_TREAD),
                metatile_id: block,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: glyph.into(),
            };
            return;
        }
        // Lowertown includes four repeated window courses. Keep the native
        // painting intact so the whole six-course Exchange can be recognized
        // before the shorter department store drawing claims its facade.
        // The Capitol shares several painted window and lintel tiles with
        // the town clinic. Keep both full courses with their actual door.
        let capitol = map == "MnStPaul"
            && tileset == "kanto_glacier_rail"
            && (76..92).contains(&x)
            && (16..24).contains(&y)
            && block == (0xa5 + (x - 76) / 4 + 7 * ((y - 16) / 4)) as u16;
        let exchange = map == "MnStPaul"
            && tileset == "kanto_glacier_rail"
            && matches!(
                (x, y, block),
                (60..=67, 56..=59, 0x8c | 0x8d)
                    | (60..=79, 60..=75, 0x93..=0x95)
                    | (60..=79, 76..=79, 0xcc..=0xcf)
            );
        if capitol || exchange || crystal_render_api::shore_lights::Light::at(map)
            .is_some_and(|light| light.matches(tileset, x, y, block, glyph.into()))
            || crystal_render_api::northern_districts::native_cell(map, tileset, x, y, block, glyph.into())
            || crystal_core::northstar::tall_tale_rock::capture(map,tileset,x,y,block,column,row,glyph.into())
        {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        // A generic mineral donor would lose the switch, plaque or closed
        // shortcut. Keep its native pixels for full-block fitting in 3D.
        if crystal_core::northstar::ore_cave_source::matches(map,tileset,x,y,block,glyph.into())
            || (tileset == "cave"
                && crystal_render_api::minnesota_places::lower_passage::mapped(map)
                && crystal_render_api::minnesota_places::lower_passage::dust(block)
                    .is_some_and(|drawing| drawing.get(row * 4 + column) == Some(&u16::from(glyph))))
            || (matches!(tileset, "cave" | "ice_path")
                && crystal_render_api::minnesota_places::survey(
                    map, x.div_euclid(4), y.div_euclid(4), block,
                ).is_some())
        {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winter_scenery::causeway_native_source(map,tileset,x,y,block,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winter_scenery::cedar_shore_gate_source(map,tileset,x,y,block,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winter_scenery::causeway_panel(map,tileset,x,y,block,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        // The complete native Glacier homes otherwise lose the lower-left
        // 1a doorway to a byte-identical Johto donor; Mart a1/a2 similarly
        // alias to e2/e3. Retain only exact authored parcel phases.
        if crystal_core::northstar::winona_lots::capture(map,tileset,x,y,block,column,row,glyph.into()) || crystal_core::northstar::winona_lots::sugarloaf_capture(map,tileset,x,y,block,column,row,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        // The Winona timber promenade has its own exact source chart; do not
        // turn its native floor glyphs into horizontal borrowed stone paving.
        if crystal_core::northstar::marais_boardwalk::site(map,tileset,x,y,block,column,row,glyph.into()) || crystal_core::northstar::marais_boardwalk::cobble(map,tileset,x,y,block,column,row,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        // Original all-floor sand around this oak board must keep the same
        // canonical block/phase as the complete notice, not borrowed masonry.
        if crystal_core::northstar::winona_plaza::garden_notice_floor(map,tileset,x,y,block,column,row,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winona_boardwalk::site(map,tileset,x,y,block,column,row,glyph.into()) || crystal_core::northstar::winona_plaza::site(map,tileset,x,y,block,column,row,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winter_scenery::outdoor_landmark(map,tileset,x,y,block,row,column,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        // Winona's clinic lots have one complete tree and one band of
        // limestone per drawing. Keep their ownership separate.
        use crystal_core::northstar::winona_retaining_sites::{CanalEdge, canal_edge};
        if let Some(edge) = canal_edge(map, tileset, [x, y], block, [column, row], glyph.into()) {
            let (sheet, id) = match edge {
                CanalEdge::Tree => ("johto", 5),
                CanalEdge::Stone => (tileset, block),
            };
            *source = VisualTileSource {
                tileset_id: Arc::from(sheet),
                metatile_id: id,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: glyph.into(),
            };
            return;
        }
        // Whole native southern limestone terraces include the old excluded
        // cap phases, but no unrelated cliff, shoreline, or tree drawing.
        if crystal_core::northstar::leech_erratic::capture(map,tileset,x,y,block,column,row,glyph.into())
            || crystal_core::northstar::leech_erratic::trail(map,tileset,[x,y],block,glyph.into()).is_some()
        {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if crystal_core::northstar::winona_retaining_sites::capture(map,tileset,x,y,block,column,row,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if map=="MnWinona" && tileset=="johto_glacier_rail" && crystal_core::northstar::winter_scenery::winona_retaining(block,row,column,glyph.into()) {
            *source=VisualTileSource{tileset_id:Arc::from(tileset),metatile_id:block,subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};return;
        }
        if map == "MnDuluth"
            && tileset == "mn_duluth_expanded"
            && crystal_core::northstar::harbor_props::landing_glyph(
                x, y, block, column, row, glyph.into(),
            )
        {
            *source = VisualTileSource {
                tileset_id: Arc::from(tileset),
                metatile_id: block,
                subtile_column: column as u8,
                subtile_row: row as u8,
                tile_index: glyph.into(),
            };
        }
    }

    /// The complete original plot must still be all-WALL and own the
    /// exact private art. Retain only the foreground glyphs of its real
    /// horizontal cedar; the rear of the tall source plot stays forest.
    pub(super) fn fallen_cedar_source(map:&crate::RuntimeMapCatalogSnapshot,tileset:&crate::RuntimeTilesetCatalogSnapshot,
        layout:&[u8],x:i32,y:i32,block:u16,column:usize,row:usize,glyph:u8,source:&mut VisualTileSource) {
        use crystal_core::northstar::fallen_cedar as cedar;
        if !cedar::capture(&map.map_name,&tileset.tileset_id,x,y,block,column,row,glyph.into()){return;}
        let Some(site)=cedar::SITES.iter().find(|s|s.map==map.map_name)else{return;};
        let width=usize::from(map.attributes.width);
        let complete=site.blocks.iter().enumerate().all(|(i,&b)|{
            let bx=site.origin[0]as usize/4+i%(site.span[0]/4);
            let by=site.origin[1]as usize/4+i/(site.span[0]/4);
            bx<width&&by<usize::from(map.attributes.height)
                &&map.blocks.get(by*width+bx)==Some(&b)
                &&tileset.collision.get(&format!("{b:02x}")).is_some_and(|r|r.iter().map(String::as_str).eq(["WALL";4]))
                &&cedar::recipe(b).is_some_and(|r|layout.get(usize::from(b)*16..usize::from(b)*16+16)==Some(r.as_slice())
                    &&r.into_iter().all(|g|tileset.palette_map.get(usize::from(g))==Some(&8)))
        });
        if complete {
            *source=VisualTileSource{tileset_id:Arc::from(tileset.tileset_id.as_str()),metatile_id:block,
                subtile_column:column as u8,subtile_row:row as u8,tile_index:glyph.into()};
        }
    }

    /// Keep the real colored texture while identifying its original geometry.
    /// Native snow canopy is a color remap of the exact forest05 drawing.
    /// Read that donor's glyph identities from the supplied runtime pack once
    /// per terrain rebuild; no copied pixel or glyph catalog is embedded here.
    pub(super) fn source(
        &mut self,
        root: &AssetRoot,
        tileset: &'a str,
        block: u16,
        column: usize,
        row: usize,
        glyph: u8,
    ) -> Result<VisualTileSource> {
        ensure!(
            column < 4 && row < 4,
            "authored source must address one native metatile"
        );
        let block = if tileset == "kanto" && matches!(block, 0x80 | 0x82) {
            if self.kanto_bridge_posts.is_none() {
                let bytes = crate::read_runtime_asset(
                    root.runtime_assets()
                        .join("data/tilesets/kanto_metatiles.bin"),
                )?;
                self.kanto_bridge_posts = Some([
                    same_drawing(&bytes, 0x80, 0x1b),
                    same_drawing(&bytes, 0x82, 0x5f),
                ]);
            }
            let index = usize::from(block == 0x82);
            if self
                .kanto_bridge_posts
                .context("loaded Kanto bridge drawings")?[index]
            {
                [0x1b, 0x5f][index]
            } else {
                block
            }
        } else {
            block
        };
        let canopy = matches!(
            (tileset, block),
            ("mn_international_falls", 0x81)
                | ("mn_winter_outdoor" | "mn_winter_gunflint", 0x3f)
                | ("mn_ely_snow", 0x83)
        );
        let (name, block, glyph) = if let Some(source) = winter_grass_source(tileset, block) {
            source
        } else if canopy {
            if self.forest.is_none() {
                let bytes = crate::read_runtime_asset(
                    root.runtime_assets()
                        .join("data/tilesets/forest_metatiles.bin"),
                )?;
                self.forest = Some(
                    bytes
                        .get(5 * 16..6 * 16)
                        .context("native forest05 donor")?
                        .try_into()?,
                );
            }
            let donor = self.forest.as_ref().context("loaded forest05 donor")?;
            ("forest", 5, donor[row * 4 + column])
        } else {
            // Appended street panels have their own entry in the projection.
            // Keep the sheet name until its original building has been resolved.
            let sheet =
                if tileset == "mn_ely_snow" && block >= 0x85 && self.sheets.contains_key(tileset) {
                    tileset
                } else {
                    tileset_for_block(tileset, block)
                };
            (sheet, block, glyph)
        };
        Ok(self.tile(name, block, column, row, glyph))
    }
}

/// Use the same deck and water sources for the visible mesh and its
/// continuous floor. A span can include a plain trail drawing that the
/// atlas projection would otherwise replace with a generic path.
pub(super) fn shore_support(
    map: &str,
    tileset: &str,
    [x, y]: [i32; 2],
    block: u16,
    glyph: u8,
    source: &mut VisualTileSource,
) -> bool {
    use crystal_core::northstar::harbor_props::lakewalk_glyph;
    use crystal_core::northstar::trestles;
    use crystal_core::northstar::winter_scenery::{NorthTimber, north_timber_source};
    use crystal_render_api::shore_walk::Course;

    // The east drainage run shares three drawings with the walk and
    // the pair of stones at its foot. Resolve each half against the
    // corresponding *native* cave bank so the mineral backing opens and
    // all of the wet cells retain the original animated water texture.
    if map == "MnIronHaulage" && tileset == "mn_iron_haulage_rock"
        && (84..88).contains(&x) && (20..32).contains(&y)
    {
        let (col, row) = ((x % 4) as u8, (y % 4) as u8);
        let (native, column, expected) = match (block, y / 4, col, row) {
            (0x48, 5, 2, 0) => (0x3e, 0, 0x0a),
            (0x48, 5, 3, 0) => (0x3e, 1, 0x26),
            (0x48, 5, 2..=3, _) => (0x3e, col - 2, if col == 2 { 0x17 } else { 0x14 }),
            (0x49, 6, 2..=3, _) => (0x26, col - 2, if col == 2 { 0x17 } else { 0x14 }),
            (0x4c, 7, _, 0..=1) => (0x25, col, if col == 3 { 0x15 } else { 0x14 }),
            (0x4c, 7, _, 2..=3) => (0x21, col, 0x0c + col % 2 + (row - 2) * 16),
            _ => return false,
        };
        if glyph == expected {
            *source = VisualTileSource {
                tileset_id: Arc::from("cave"),
                metatile_id: native,
                subtile_column: column,
                subtile_row: row,
                tile_index: glyph.into(),
            };
            return true;
        }
    }
    // The lower six cells of the Staples windbreak are a rail. Preserve
    // their native drawing before the upper trees borrow Johto's canopy.
    if map == "MnStaplesRailJunction" && tileset == "johto_modern" && block == 0xa0
        && (16..=18).contains(&x) && (14..=15).contains(&y)
        && i32::from(glyph) == 0xc1 - (y - 14) * 3 - (x - 16)
    {
        *source = VisualTileSource {
            tileset_id: Arc::from(tileset),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }
    // St. Paul's south bank shares a block with the walking surface.
    // Only its river half takes the same moving water as the deep channel.
    if map == "MnStPaul"
        && tileset == "kanto_glacier_rail"
        && glyph == 0x14
        && matches!(
            (block, x, y),
            (0x86, 22..=23, 108..=109)
                | (0x85, 24..=47 | 60..=71 | 84..=107 | 120..=147, 108..=109)
                | (0x85, 72..=83, 116..=117)
        )
    {
        *source = VisualTileSource {
            tileset_id: Arc::from("kanto"),
            metatile_id: 0x43,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }

    // The two woven entrance strips at Mothlight are outside the gate's
    // blocked core. Preserve these native phases for the shared runner.
    if map == "MnMaraisCedarApproach"
        && tileset == "mn_mothlight_exterior"
        && (28..32).contains(&y)
        && matches!((x, block, glyph), (38..=39, 0x0e, 0x12) | (48..=49, 0x0b, 0x12))
    {
        *source = VisualTileSource {
            tileset_id: Arc::from(tileset),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }
    // The western two lanes still use ladder permission. The adjoining
    // four lanes are the east extension of the same Capitol stair, drawn
    // over walkable pavers. Do not extend the flight into a planted block.
    if map == "MnStPaul"
        && tileset == "kanto_glacier_rail"
        && (28..32).contains(&y)
        && matches!(
            (x, block, glyph),
            (72..=75, 0x05, 0x4b) | (76..=83, 0x55, 0x5b) | (76..=83, 1, 0x23 | 0x39)
        )
    {
        *source = VisualTileSource {
            tileset_id: Arc::from(crystal_render_api::RIDGE_TREAD),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }
    // All four clearings share the woodland mosaic. The south bank at
    // Willow Inlet uses the same 87–89 drawings as the two fen pools.
    let trail = tileset == "johto"
        && matches!(
            map,
            "MnTallTaleTrail" | "MnBlueClayHollow" | "MnCedarHollow" | "MnRootHollow"
                | "MnWillowInlet"
        );
    // These three snow shelves carry physical clues in the same places
    // as the native drawing. Keep ordinary winter rock faces untouched.
    let shelf = map == "MnStillrootGrove"
        && tileset == "mn_winter_headwaters_stairs"
        && block == 0x0a
        && crystal_render_api::minnesota_places::stillroot::stone(x, y).is_some()
        && matches!(glyph, 0x2b..=0x2d | 0x3b..=0x3d | 0x4b..=0x4d);
    if shelf || trail && wetland_mosaic::trail_landmark(block, glyph) {
        *source = VisualTileSource {
            tileset_id: Arc::from(crystal_render_api::WOODLAND_CLUE),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }
    let fen = map == "MnLayeredFen" && tileset == "johto";
    if (trail && (0x81..=0x89).contains(&block)
        || fen && matches!(block, 0xa8..=0xd5 | 0xfa..=0xfd))
        && let Some(cell) = wetland_mosaic::cell(block, [x, y], glyph)
    {
        *source = cell;
        return true;
    }
    if map == "MnFieldMargin"
        && tileset == "mn_prairie_headwaters"
        && matches!(
            (block, glyph),
            (0x68, 0x3b | 0x3c) | (0xfa..=0xfc, 0x60 | 0x3c)
        )
    {
        // These are the exposed earth faces at the ends of two tracks.
        // Only the adjacent pair of 0x0a drawings are stones.
        *source = VisualTileSource {
            tileset_id: Arc::from(crystal_render_api::FIELD_EARTH),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(glyph),
        };
        return true;
    }
    if map == "MnFormerShores"
        && tileset == "mn_prairie_headwaters"
        && matches!(block, 0x70 | 0x85..=0xbd | 0xc3 | 0xce | 0xd0..=0xd4)
    {
        // Shoreline edits can put half a shell, a grass tuft and a dry
        // opening in the same drawing. Resolve each phase at its original
        // cell in both the mesh and the continuous ground under the player.
        let (sheet, drawing, tile) = match glyph {
            0x03 => ("johto", 0x04, glyph),
            0x04 => ("johto", 0x03, glyph),
            0x05 => ("johto", 0x02, glyph),
            0x1e | 0x1f | 0x2e | 0x2f | 0x3e | 0x3f => ("johto", 0x05, glyph),
            0x2b..=0x2d | 0x3c | 0x3d | 0x4b..=0x4d | 0xc0..=0xcc => {
                (crystal_render_api::SHELL_RIDGE, block, glyph)
            }
            // The enclosed swale is separate from the dry ridges.
            0xcd..=0xd1 => ("johto", 0x58, 0x4c),
            0xd2 => ("johto", 0x35, 0x14),
            _ => return false,
        };
        *source = VisualTileSource {
            tileset_id: Arc::from(sheet),
            metatile_id: drawing,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: u16::from(tile),
        };
        return true;
    }
    // The west shelf returns around a single blocked northeast quadrant.
    // There is no whole-block donor for this inside corner. Project its
    // three walking squares and one rock face with the same vertical datum.
    if map == "MnR10C00R00"
        && tileset == "mn_iron_descent_thaw"
        && block == 0xa9
        && (56..60).contains(&x)
        && (52..56).contains(&y)
    {
        let face = x >= 58 && y < 54;
        if glyph == if face { 0xf2 } else { 0xf1 } {
            *source = VisualTileSource {
                tileset_id: Arc::from("johto"),
                metatile_id: if face { 0x69 } else { 0x71 },
                subtile_column: (x % 4) as u8,
                subtile_row: (y % 4) as u8,
                tile_index: if face { 0x3d } else { 0x3c },
            };
            return true;
        }
    }
    if crystal_core::northstar::trail_clues::Site::at(
        map, tileset, [x, y], block, glyph.into(),
    ).is_some() {
        *source = VisualTileSource {
            tileset_id: Arc::from(tileset),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: glyph.into(),
        };
        return true;
    }
    // Each bank below the farm bridge needs a whole Kanto drawing.
    // Mixing one row of Johto water into it breaks the bank's 4x4
    // footprint and exposes the yellow checker pattern on both slopes.
    if map == "MnR02C00R00" && tileset == "mn_prairie_kanto" && (56..60).contains(&y) {
        let outlet = match (x, block) {
            (60..=63, 0x8f) => Some(0x65), // the straight west bank
            (64..=67, 0x1f) => Some(0x2d), // only the northeast corner is dry
            _ => None,
        };
        if let Some(bank) = outlet {
            let channel = trestles::channel(map, tileset, [x, y], block, glyph);
            let col = x.rem_euclid(4) as u8;
            let row = y.rem_euclid(4) as u8;
            let ripple = block == 0x8f && farm_ripple(col, row, glyph);
            let tile = if x == 60 || (x == 67 && y == 56) { 0x33 } else { 0x14 };
            if !channel && !ripple && glyph != tile {
                return false;
            }
            *source = VisualTileSource {
                tileset_id: Arc::from("kanto"),
                metatile_id: bank,
                subtile_column: col,
                subtile_row: row,
                tile_index: u16::from(tile),
            };
            return true;
        }
    }
    if trestles::channel(map, tileset, [x, y], block, glyph) {
        *source = VisualTileSource {
            tileset_id: Arc::from("johto"),
            metatile_id: 0x35,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: 0x14,
        };
        return true;
    }
    if Course::at(map, tileset, x, y, block, glyph.into()).is_some()
        || trestles::deck_at(map, tileset, x, y, block, glyph.into()).is_some()
        || (map == "MnDuluth" && tileset == "mn_duluth_expanded"
            && lakewalk_glyph(
                x, y, block, x.rem_euclid(4) as usize, y.rem_euclid(4) as usize, glyph.into(),
            ))
        || north_timber_source(map, tileset, x, y, block, glyph.into()) == Some(NorthTimber::Pier)
    {
        *source = VisualTileSource {
            tileset_id: Arc::from(tileset),
            metatile_id: block,
            subtile_column: x.rem_euclid(4) as u8,
            subtile_row: y.rem_euclid(4) as u8,
            tile_index: glyph.into(),
        };
        return true;
    }
    // The thin line at Pine Country and its adjacent point touches
    // a bank already modeled in 3D. Keep water under the fascia.
    if map != "MnR06C00R00"
        || tileset != "mn_outdoor_headwaters_stairs"
        || !matches!(
            (block, x, y),
            (0xfa, 56..=59, 84..=87) | (0xfc, 64..=67, 76..=79)
        )
        || i32::from(source.subtile_column) != x % 4
        || i32::from(source.subtile_row) != y % 4
        || source.tileset_id.as_ref() != "johto"
        || source.metatile_id != 0x59
        || source.tile_index != u16::from(glyph)
    {
        return false;
    }
    source.metatile_id = 0x35;
    source.tile_index = 0x14;
    true
}

// One painted ripple occupies the central four cells of the west
// outlet. They share the same live water plane as the rest of the ditch.
fn farm_ripple(col: u8, row: u8, glyph: u8) -> bool {
    matches!(
        (col, row, glyph),
        (1, 1, 0xd4) | (2, 1, 0xd3) | (1, 2, 0xd2) | (2, 2, 0xd1)
    )
}

/// The lake paintings are static on the LCD. In 3D the water material needs
/// both the original water shape and a real frame from the local ripple cycle.
/// Preserve the bank and deck art even where it shares a painted water block.
pub(super) fn boundary_water(
    sheet: &str,
    art: &super::TilesetArt,
    shape: &VisualTileSource,
    glyph: u8,
    frame: u64,
) -> Option<(u8, bevy::prelude::Handle<bevy::prelude::Image>)> {
    // Shiner's base sheet leaves $90 still between three moving ripples.
    // Use the local ripple cycle for that phase too. Otherwise the mooring
    // footprint and the angler's float both fail the live water check.
    if sheet == "mn_shiner_narrows"
        && matches!(glyph, 0x90 | 0x94..=0x9f | 0xb7..=0xbe)
        && shape.tileset_id.as_ref()=="johto" && shape.metatile_id==0x35 && shape.tile_index==0x14
    {
        const RIPPLE:[u8;16]=[0x90,0x91,0x90,0x92,0x90,0x90,0x93,0x90,0x92,0x90,0x90,0x91,0x90,0x93,0x90,0x90];
        if art.metatile_layout.get(0x97*16..0x98*16)!=Some(RIPPLE.as_slice()) {return None;}
        let offset = (usize::from(shape.subtile_column) + 2 * usize::from(shape.subtile_row)) % 3;
        for step in 0..3 {
            let i = [1, 3, 6][(offset + step) % 3];
            let donor = RIPPLE[i];
            if art.animated_tiles.get(&usize::from(donor)).is_some_and(|a| a.frames.len() >= 2) {
                return Some((donor, art.tile_handle_at_frame(0x97, i % 4, i / 4, frame, false)?));
            }
        }
        return None;
    }
    let fascia = shape.metatile_id == 0x35 && matches!(
        (sheet, glyph),
        ("mn_outdoor_headwaters_stairs", 0x3b | 0x3c)
            | ("mn_winter_iron_range" | "mn_winter_tamarack", 0x3c | 0x4c)
            | ("mn_itasca_thaw" | "mn_tamarack_thaw", 0x4c)
    );
    let outlet = match shape.metatile_id {
        0x65 => glyph == 0x33 || farm_ripple(shape.subtile_column, shape.subtile_row, glyph),
        0x2d => glyph == 0x33,
        _ => false,
    };
    let water = if sheet == "mn_prairie_kanto" && shape.tileset_id.as_ref() == "kanto" && outlet
    {
        0x43
    } else if (fascia || sheet == "mn_boundary_safari")
        && shape.tileset_id.as_ref() == "johto"
        && matches!(shape.metatile_id, 0x35 | 0x54 | 0x55 | 0x58 | 0x59)
    {
        0x35
    } else {
        return None;
    };
    if glyph == 0x14
        || shape.tile_index != 0x14
        || art.metatile_layout.get(water * 16) != Some(&0x14)
        || art.animated_tiles.get(&0x14)?.frames.len() < 2
    {
        return None;
    }
    Some((0x14, art.tile_handle_at_frame(water as u16, 0, 0, frame, false)?))
}

fn same_drawing(bytes: &[u8], authored: usize, native: usize) -> bool {
    bytes
        .get(authored * 16..(authored + 1) * 16)
        .zip(bytes.get(native * 16..(native + 1) * 16))
        .is_some_and(|(authored, native)| authored == native)
}

#[cfg(all(test, feature = "voxel-view"))]
mod tests {
    use std::path::PathBuf;

    use bevy::prelude::Handle;
    use crystal_assets::{AssetRoot, read_verified_compiled_game_pack};
    use crystal_render_api::VisualTile;
    use crystal_voxel_view::{CellCoverageKind, audit_cell_coverage_on_map};

    use super::{Projection, same_drawing, tileset_for_block, winter_grass_source};

    #[test]
    fn picnic_cove_uses_native_ground_and_bank_donors_but_checks_water_permissions() {
        use super::regional_drawings::Drawing;
        let name = "mn_headwaters";
        let cove: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../planning/minnesota/revisions/shore-watch-v01/picnic-cove.json"
        ))
        .expect("published Mille Lacs shore");
        let mut projection = Projection::default();
        let mut sheet = vec![None; 0xa0];
        let mut masks = vec![[false; 4]; 0xa0];
        let recipes = cove["recipes"].as_array().expect("picnic panels");
        for (i, recipe) in recipes.iter().enumerate() {
            let index = 0x96 + i;
            let glyphs = serde_json::from_value(recipe["tiles"].clone()).expect("4x4 drawing");
            sheet[index] = Some(Drawing {
                tileset: name,
                block: index as u16,
                glyphs,
            });
            masks[index] = std::array::from_fn(|q| recipe["collision"][q] == "WATER");
        }
        projection.sheets.insert(name, sheet);
        projection.channels.insert(name, masks);
        for block in 0x96..=0x9f {
            let art = projection.sheets[name][usize::from(block)].expect("projected cove");
            for (i, glyph) in art.glyphs.into_iter().enumerate() {
                let source = projection.tile(name, block, i % 4, i / 4, glyph);
                let expected = match glyph {
                    3 => 4,
                    5 => 2,
                    6 => 1,
                    0x14 => 0x35,
                    0x3d => 0x58,
                    0x2c | 0x4c => 0x76,
                    0x2d | 0x4d => 0x79,
                    0x5c => 0x54,
                    _ => panic!("unexpected cove glyph"),
                };
                assert_eq!(
                    (
                        source.tileset_id.as_ref(),
                        source.metatile_id,
                        source.tile_index
                    ),
                    ("johto", expected, u16::from(glyph))
                );
            }
        }
        projection.channels.clear();
        assert_eq!(
            projection.tile(name, 0x97, 2, 2, 0x14).tileset_id.as_ref(),
            name
        );
        assert_eq!(
            projection.tile(name, 0x97, 0, 0, 0x06).tileset_id.as_ref(),
            name
        );
        assert_eq!(
            projection
                .tile("mn_other", 0x97, 0, 0, 0x05)
                .tileset_id
                .as_ref(),
            "mn_other"
        );
    }

    #[test]
    fn boundary_painted_water_follows_native_phases_and_skips_the_bank() {
        use super::super::{TilesetArt, sequential_tileset_animation};
        use super::boundary_water;

        let sheet = "mn_boundary_safari";
        let frames = [1, 2].map(|id| {
            Handle::Uuid(
                bevy::asset::uuid::Uuid::from_u128(id),
                std::marker::PhantomData,
            )
        });
        let mut art = TilesetArt {
            rooms: Default::default(),
            metatile_layout: vec![0x14; 0x36 * 16],
            transition_tiles: Vec::new(),
            tile_handles: Vec::new(),
            priority_tile_handles: Vec::new(),
            animated_tiles: [(0x14, sequential_tileset_animation(frames.to_vec(), 22, 0))].into(),
            render_flags: Default::default(),
        };
        let mut projection = Projection::default();
        for block in [0x35, 0x54, 0x55, 0x58, 0x59] {
            let water = projection.tile("johto", block, 1, 1, 0x14);
            for (tick, phase) in [(0, 0), (22, 1), (44, 0)] {
                assert_eq!(
                    boundary_water(sheet, &art, &water, 0x90, tick),
                    Some((0x14, frames[phase].clone()))
                );
            }
            assert!(boundary_water(sheet, &art, &water, 0x14, 0).is_none());
            assert!(boundary_water("mn_headwaters", &art, &water, 0x90, 0).is_none());
        }
        let shore = projection.tile("johto", 0x58, 0, 1, 0x3d);
        assert!(boundary_water(sheet, &art, &shore, 0x90, 0).is_none());
        let water = projection.tile("johto", 0x35, 0, 0, 0x14);
        art.animated_tiles.clear();
        assert!(boundary_water(sheet, &art, &water, 0x90, 0).is_none());
    }

    #[test]
    fn minnesota_channels_keep_both_banks_and_a_level_crossing() {
        let mut projection = Projection::default();
        let mut masks = vec![[false; 4]; 0x94];
        masks[0x91] = [true, true, false, false];
        masks[0x93] = [true; 4];
        let name = "mn_headwaters";
        projection.channels.insert(name, masks);
        for (x, glyph, metatile) in [
            (0, 0x3d, 0x58),
            (1, 0x14, 0x35),
            (2, 0x14, 0x35),
            (3, 0x3b, 0x59),
        ] {
            let source = projection.tile(name, 0x93, x, 2, glyph);
            assert_eq!(
                (source.tileset_id.as_ref(), source.metatile_id),
                ("johto", metatile)
            );
        }
        assert_eq!(projection.tile(name, 0x91, 2, 0, 0x14).metatile_id, 0x35);
        for glyph in [0x9f, 0x9d, 0x14] {
            assert_eq!(
                projection.tile(name, 0x91, 2, 2, glyph).tileset_id.as_ref(),
                name
            );
        }
        let narrows = "mn_shiner_narrows";
        projection
            .channels
            .insert(narrows, vec![[true, false, false, false]]);
        for glyph in 0x90..=0x93 {
            assert_eq!(projection.tile(narrows, 0, 0, 1, glyph).tile_index, 0x14);
            assert_eq!(
                projection.tile(narrows, 0, 2, 1, glyph).tileset_id.as_ref(),
                narrows
            );
        }
        assert_eq!(projection.tile(narrows, 0, 0, 0, 0x9f).tile_index, 0x9f);
    }

    #[test]
    #[ignore = "requires CRYSTAL_INTERIOR_PACK containing the Minnesota Grandstand maps"]
    fn minnesota_pack_geometry_uses_live_drawings() {
        use bevy::prelude::{UVec2, Vec2};
        use crystal_assets::read_loaded_verified_compiled_game_pack;
        use crystal_render_api::VisualWorldFrame;
        use crystal_runtime::CrystalRuntime;
        use crystal_voxel_view::{native_clinic_healing_supported, outdoor_water_map};

        let path =
            PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Minnesota pack"));
        let root = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path).expect("verified Minnesota pack"),
        )
        .expect("runtime");
        let mut clinics = 0;
        for map in runtime
            .data()
            .maps
            .values()
            .filter(|m| m.id.starts_with("Mn"))
        {
            let id = map.id.as_str();
            let sheet = map.attributes.tileset_name.as_str();
            let clinic = sheet == "pokecenter" || sheet.starts_with("mn_clinic_");
            assert_eq!(
                outdoor_water_map(id),
                matches!(
                    map.attributes.environment.as_deref(),
                    Some("TOWN" | "ROUTE")
                ),
                "{id}"
            );
            if !matches!(
                id,
                "MnWinona" | "MnWinonaHome2F" | "MnWinonaHome1F" | "MnBrainerdGym"
            ) && !clinic
            {
                continue;
            }
            let mut projection = Projection::default();
            if let Some(drawings) =
                super::regional_drawings::resolve(&runtime, sheet, id == "MnGrandMarais")
            {
                projection.sheets.insert(sheet, drawings);
            }
            let layout = runtime
                .runtime_file(&format!("data/tilesets/{sheet}_metatiles.bin"))
                .expect("metatiles");
            let width = usize::from(map.attributes.width) * 4;
            let height = usize::from(map.attributes.height) * 4;
            let mut tiles = Vec::with_capacity(width * height);
            for row in 0..height {
                for column in 0..width {
                    let block = map.blocks[(row / 4) * (width / 4) + column / 4];
                    let glyph = layout[usize::from(block) * 16 + row % 4 * 4 + column % 4];
                    tiles.push(VisualTile {
                        column: column as u32,
                        row: row as u32,
                        source: projection.tile(sheet, block, column % 4, row % 4, glyph),
                        texture: Handle::default(),
                        animation_frames: None,
                        priority: false,
                    });
                }
            }
            if clinic {
                let frame = VisualWorldFrame {
                    map_id: id.into(),
                    grid_size: UVec2::new(width as u32, height as u32),
                    tile_size: Vec2::splat(8.),
                    tiles,
                    ..Default::default()
                };
                assert!(native_clinic_healing_supported(&frame), "{id}");
                clinics += 1;
                continue;
            }
            let coverage =
                audit_cell_coverage_on_map(id, &tiles, width, height).expect("complete map");
            match id {
                "MnWinona" => {
                    for block in [0x8a, 0x8c, 0x92] {
                        let start = tiles
                            .iter()
                            .position(|t| t.source.metatile_id == block)
                            .expect("station, home and lab");
                        let cols = if block == 0x92 { 12 } else { 8 };
                        assert!(
                            (0..8)
                                .all(|y| (0..cols).all(|x| coverage[start + y * width + x]
                                    == CellCoverageKind::Building)),
                            "{block:x}"
                        );
                    }
                }
                "MnBrainerdGym" => assert!(coverage.contains(&CellCoverageKind::Tree)),
                _ => assert!(coverage.contains(&CellCoverageKind::Ramp), "{id}"),
            }
        }
        assert_eq!(clinics, 19);
    }

    #[test]
    fn winter_grass_and_snow_use_the_native_grounded_grass_pair() {
        for (tileset, snow) in [
            ("mn_winter_outdoor", 0x3c),
            ("mn_winter_border_pines", 0x3c),
            ("mn_winter_gunflint", 0x3c),
            ("mn_winter_north_shore", 0x83),
        ] {
            assert_eq!(winter_grass_source(tileset, snow), Some(("johto", 1, 5)));
            assert_eq!(
                winter_grass_source(tileset, snow + 1),
                Some(("johto", 3, 4))
            );
            let root = AssetRoot::new(std::env::temp_dir());
            let mut projection = Projection::default();
            let mut tiles = Vec::new();
            for row in 0..4 {
                for column in 0..8 {
                    let block = if column < 4 { snow } else { snow + 1 };
                    tiles.push(VisualTile {
                        column: column as u32,
                        row: row as u32,
                        source: projection
                            .source(&root, tileset, block, column % 4, row, 224)
                            .expect("winter source projection"),
                        texture: Handle::default(),
                        animation_frames: None,
                        priority: false,
                    });
                }
            }
            let coverage = audit_cell_coverage_on_map("MN_R12", &tiles, 8, 4)
                .expect("grounded winter grass coverage");
            for row in 0..4 {
                assert!(
                    coverage[row * 8..row * 8 + 4]
                        .iter()
                        .all(|kind| *kind == CellCoverageKind::Flat)
                );
                assert!(
                    coverage[row * 8 + 4..row * 8 + 8]
                        .iter()
                        .all(|kind| *kind == CellCoverageKind::Cutout)
                );
            }
            assert_eq!(winter_grass_source(tileset, snow + 2), None);
            assert_eq!(winter_grass_source(tileset, 3), None);
        }
        assert_eq!(winter_grass_source("johto", 0x3d), None);
        for sheet in ["mn_winter_border_pines", "mn_winter_border_pines_south"] {
            assert_eq!(winter_grass_source(sheet, 1), Some(("johto", 1, 5)));
            assert_eq!(winter_grass_source(sheet, 2), None);
        }
    }

    #[test]
    fn custom_bridge_art_must_match_the_complete_native_drawing() {
        let mut bytes = vec![0; 0x83 * 16];
        assert!(same_drawing(&bytes, 0x80, 0x1b));
        bytes[0x80 * 16 + 15] = 1;
        assert!(!same_drawing(&bytes, 0x80, 0x1b));
        assert!(!same_drawing(&bytes[..0x80 * 16 + 15], 0x80, 0x1b));
    }

    #[test]
    #[ignore = "requires CRYSTAL_INTERIOR_PACK containing International Falls"]
    fn speculative_falls_scene_keeps_native_profiles_without_advancing_gameplay() {
        use super::super::{
            BevyShellConfig, BevyShellStart, RenderedTilesetArt, TilePosition, destination_preload,
            initialize_bevy_runtime_shell,
        };
        use bevy::prelude::{Assets, Image};
        use crystal_assets::read_loaded_verified_compiled_game_pack;
        use crystal_runtime::CrystalRuntime;

        let path = PathBuf::from(std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Falls pack"));
        let root = AssetRoot::new(path.parent().expect("pack directory"));
        let runtime = CrystalRuntime::from_loaded_compiled_pack(
            &root,
            read_loaded_verified_compiled_game_pack(&path).expect("verified pack"),
        )
        .expect("runtime");
        let shell = initialize_bevy_runtime_shell(
            root,
            runtime.clone(),
            BevyShellStart::NewGameAtRuntimeTile {
                spawn_identifier: runtime
                    .title_new_game_spawn_identifier()
                    .expect("HOME preserved"),
                map_name: "MnInternationalFalls".into(),
                tile_x: 9,
                tile_y: 8,
            },
            BevyShellConfig {
                smoke_player_name: Some("CHRIS".into()),
                render_test_hour: Some(12),
                ..Default::default()
            },
        )
        .expect("source fixture");
        let snapshot = shell.shell.snapshot().expect("authoritative source");
        let before = snapshot.state_checksum.clone();
        let map = snapshot
            .maps
            .iter()
            .find(|m| m.map_name == "MnInternationalFalls")
            .expect("town");
        let frame = destination_preload::source_frame(
            &snapshot,
            &shell,
            map,
            TilePosition::new(9, 8),
            "day",
            &mut RenderedTilesetArt::default(),
            &mut Assets::<Image>::default(),
        )
        .expect("production preloaded scene");
        frame.validate().expect("complete native scene");
        assert!(frame.tiles.iter().any(
            |t| t.source.tileset_id.as_ref() == "johto_modern" && t.source.metatile_id == 0x18
        ));
        assert!(
            frame
                .tiles
                .iter()
                .any(|t| t.source.tileset_id.as_ref() == "forest" && t.source.metatile_id == 5)
        );
        assert!(
            !frame
                .tiles
                .iter()
                .any(|t| t.source.tileset_id.as_ref() == "mn_international_falls"
                    && t.source.metatile_id == 0x81),
            "streamed terrain must not replace modeled canopy with a flat fallback"
        );
        let city = snapshot
            .maps
            .iter()
            .find(|map| map.map_name == "MnStPaul")
            .expect("city metadata");
        assert!(
            destination_preload::source_frame(
                &snapshot,
                &shell,
                city,
                TilePosition::new(26, 52),
                "day",
                &mut RenderedTilesetArt::default(),
                &mut Assets::<Image>::default(),
            )
            .is_err(),
            "bridges must retain their live three-layer source preparation"
        );
        let kanto = crate::read_runtime_asset(
            shell
                .asset_root
                .runtime_assets()
                .join("data/tilesets/kanto_metatiles.bin"),
        )
        .expect("real native bridge art");
        let mut projection = Projection::default();
        for (authored, native) in [(0x80, 0x1b), (0x82, 0x5f)] {
            assert!(same_drawing(&kanto, authored, native));
            for row in 0..4 {
                for column in 0..4 {
                    let glyph = kanto[authored * 16 + row * 4 + column];
                    let projected = projection
                        .source(
                            &shell.asset_root,
                            "kanto",
                            authored as u16,
                            column,
                            row,
                            glyph,
                        )
                        .expect("live bridge post provenance");
                    assert_eq!(projected.metatile_id, native as u16);
                    assert_eq!(projected.tile_index, u16::from(glyph));
                }
            }
        }
        assert_eq!(
            shell
                .shell
                .snapshot()
                .expect("after presentation prep")
                .state_checksum,
            before
        );
    }

    #[test]
    #[ignore = "requires CRYSTAL_INTERIOR_PACK containing International Falls"]
    fn appended_winter_bank_keeps_both_complete_native_buildings_modeled() {
        let pack = read_verified_compiled_game_pack(PathBuf::from(
            std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("Falls pack"),
        ))
        .expect("verified native pack");
        let map = &pack.data().maps["MnInternationalFalls"];
        let files = pack.runtime_files();
        let native = &files["data/tilesets/johto_modern_metatiles.bin"];
        let alias = &files["data/tilesets/mn_international_falls_metatiles.bin"];
        assert_eq!(native.len(), 128 * 16);
        assert_eq!(
            &alias[..native.len()],
            native,
            "the original building bank must remain exact"
        );
        let original = &pack.data().tilesets["johto_modern"].palette_map;
        let expanded = &pack.data().tilesets["mn_international_falls"].palette_map;
        let original_pixels = &files["gfx/tilesets/johto_modern.2bpp"];
        let expanded_pixels = &files["gfx/tilesets/mn_international_falls.2bpp"];
        for glyph in native
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
        {
            let palette = original[usize::from(glyph)];
            assert_eq!(
                palette,
                expanded[usize::from(glyph)],
                "referenced native palette must stay exact"
            );
            let slot = |count: usize| {
                if palette & 8 == 0 {
                    usize::from(glyph)
                } else {
                    usize::from(glyph & 127) + count / 2
                }
            };
            let a = slot(original_pixels.len() / 16) * 16;
            let b = slot(expanded_pixels.len() / 16) * 16;
            assert_eq!(
                &original_pixels[a..a + 16],
                &expanded_pixels[b..b + 16],
                "referenced native indexed pixels must stay exact"
            );
        }
        let (width, height) = (
            usize::from(map.attributes.width) * 4,
            usize::from(map.attributes.height) * 4,
        );
        let forest = &files["data/tilesets/forest_metatiles.bin"][5 * 16..6 * 16];
        assert_eq!(
            forest,
            &files["data/tilesets/mn_border_pines_metatiles.bin"][5 * 16..6 * 16],
            "snow donor retains native forest05 geometry"
        );
        let mut projection = Projection {
            forest: Some(forest.try_into().expect("native donor")),
            ..Default::default()
        };
        let root = AssetRoot::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let mut tiles = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let block = map.blocks[y / 4 * usize::from(map.attributes.width) + x / 4];
                let glyph = alias[usize::from(block) * 16 + y % 4 * 4 + x % 4];
                tiles.push(VisualTile {
                    column: x as u32,
                    row: y as u32,
                    source: projection
                        .source(
                            &root,
                            &map.attributes.tileset_name,
                            block,
                            x % 4,
                            y % 4,
                            glyph,
                        )
                        .expect("authenticated visual source"),
                    texture: Handle::default(),
                    animation_frames: None,
                    priority: false,
                });
            }
        }
        let coverage = audit_cell_coverage_on_map(&map.id, &tiles, width, height)
            .expect("native modeled coverage");
        for (x, y) in [(4 * 4, 2 * 4), (11 * 4, 3 * 4)] {
            assert!(
                (y..y + 8).all(|row| (x..x + 8)
                    .all(|column| coverage[row * width + column] == CellCoverageKind::Building)),
                "the complete clinic and Mart must be modeled, including roof and facade"
            );
        }
        assert_eq!(
            tileset_for_block("mn_international_falls", 128),
            "mn_international_falls"
        );
        let canopy = &tiles[0];
        assert_eq!(
            (canopy.source.tileset_id.as_ref(), canopy.source.metatile_id),
            ("forest", 5)
        );
        assert_eq!(
            coverage[0],
            CellCoverageKind::Tree,
            "snow canopy must stand as a native tree, not lie on the floor"
        );
        // The previous alias-only identities made both complete source drawings
        // invisible to the native building catalog. Retain that failing control.
        for tile in &mut tiles {
            tile.source.tileset_id = "mn_international_falls".into();
        }
        let rejected = audit_cell_coverage_on_map(&map.id, &tiles, width, height)
            .expect("unrecognized-bank control");
        assert!((8..16).all(|row| {
            (16..24).all(|column| rejected[row * width + column] != CellCoverageKind::Building)
        }));
    }
}

#[cfg(test)]
mod farm_plot_projection_tests {
    use super::*;
    #[test]
    fn st_paul_actual_dry_rim_tree_overdraw_does_not_convert_rail_or_waterside_rocks(){
        // Native actual kanto_glacier_rail $13 positions:
        // (0,2) movement square is a dry city-tree rim;
        // (78,2) is under the rail curve and (78,50) faces native WATER.
        for (px,py,expected_tree) in [(0,4,true),(156,4,false),(156,100,false)] {
            for dy in 0..2 {for dx in 0..2{
                let (x,y)=(px+dx,py+dy);
                let glyph=[0x2a,0x3a][dy as usize]+dx as u8;
                let mut source=VisualTileSource{tileset_id:"kanto".into(),metatile_id:0x13,
                    subtile_column:(x%4)as u8,subtile_row:(y%4)as u8,tile_index:u16::from(glyph)};
                Projection::farm_plot_source("MnStPaul","kanto_glacier_rail",x,y,0x13,
                    (x%4)as usize,(y%4)as usize,glyph,&mut source);
                assert_eq!(source.tileset_id.as_ref(),"kanto");
                assert_eq!(source.metatile_id,if expected_tree {0x0f}else{0x13});
                assert_eq!(source.tile_index,if expected_tree {[0x40,0x50][dy as usize]+dx as u16}else{glyph.into()});
            }}
        }
    }

    #[test]
    fn winona_mixed_donor_aliases_restore_exact_native_lots_before_voxel_admission() {
        use crystal_core::northstar::winona_lots as lots;
        type Recipe=fn(usize,usize)->Option<(u16,u16)>;
        for (origin,recipe) in lots::HOUSE_ORIGINS.into_iter().map(|o|(o,lots::house as Recipe)).chain([(lots::MART_ORIGIN,lots::mart as Recipe)]) {
            for y in 0..8 {for x in 0..8 {
                let (block,glyph)=recipe(x,y).unwrap();
                // Exact observed production aliases: the three blank house
                // courses become johto00, door johto1a, Mart a1/e2 and a2/e3.
                let (alias,donor)=match block {8|9|0x11=>(0,0),0x1a=>(0x1a,glyph),0xa1=>(0xe2,229),0xa2=>(0xe3,229),_=>(block,glyph)};
                let mut source=VisualTileSource{tileset_id:"johto".into(),metatile_id:alias,subtile_column:(x%4)as u8,subtile_row:(y%4)as u8,tile_index:donor};
                let prior=source.clone();let(px,py)=(origin[0]+x as i32,origin[1]+y as i32);
                Projection::farm_plot_source("MnWinona",lots::BANK,px,py,block,x%4,y%4,glyph as u8,&mut source);
                assert_eq!(source.tileset_id.as_ref(),lots::BANK);assert_eq!(source.metatile_id,block);assert_eq!(source.tile_index,glyph);
                let mut outside=prior.clone();Projection::farm_plot_source("MnWinona",lots::BANK,px+128,py,block,x%4,y%4,glyph as u8,&mut outside);assert_eq!(outside,prior);
            }}
        }
    }

    #[test]
    fn grand_marais_preserves_only_56_native_horizontal_timber_phases() {
        use crystal_core::northstar::marais_boardwalk as wharf;
        let mut hits=0;
        for y in 0..76 { for x in 0..80 { for b in [0xad,0xb3,0xb7,0xb8] {
            let (c,r)=((x%4) as usize,(y%4) as usize);
            if !wharf::site("MnGrandMarais",wharf::BANK,x,y,b,c,r,67) {continue;}
            let donor=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:1,
                subtile_row:r as u8,subtile_column:c as u8,tile_index:6};
            let mut native=donor.clone();
            Projection::farm_plot_source("MnGrandMarais",wharf::BANK,x,y,b,c,r,67,&mut native);
            assert_eq!(native.tileset_id.as_ref(),wharf::BANK);
            assert_eq!((native.metatile_id,native.tile_index),(b,67));
            hits+=1;
        }}}
        assert_eq!(hits,56);
    }

    #[test]
    fn grand_marais_cobble_source_is_preserved_without_grass_or_timber_donors() {
        use crystal_core::northstar::marais_boardwalk as shore;
        let mut hits=0;
        for y in 0..76 {for x in 0..80 {for b in [0x8a,0x8b,0x8c,0x8d,0xb3,0xb7,0xad] {for glyph in [6,216,217,218,219] {
            let(c,r)=((x%4)as usize,(y%4)as usize);
            if !shore::cobble("MnGrandMarais",shore::BANK,x,y,b,c,r,glyph){continue;}
            let before=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:1,subtile_row:r as u8,subtile_column:c as u8,tile_index:6};
            let mut after=before.clone();Projection::farm_plot_source("MnGrandMarais",shore::BANK,x,y,b,c,r,glyph as u8,&mut after);
            assert_eq!(after.tileset_id.as_ref(),shore::BANK);assert_eq!((after.metatile_id,after.tile_index),(b,glyph));hits+=1;
        }}}}
        assert_eq!(hits,232);
    }

    #[test]
    fn winona_promendade_restores_all_native_floor_phases_only() {
        use crystal_core::northstar::winona_boardwalk as wharf;
        let mut hits=0;
        for y in 0..56 {for x in 0..64 {for b in [0xad,0xbc,0xbd]{for g in 81..=85{
            let (c,r)=((x%4)as usize,(y%4)as usize);
            if !wharf::site("MnWinona",wharf::BANK,x,y,b,c,r,g){continue;}
            let donor=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:1,subtile_row:r as u8,subtile_column:c as u8,tile_index:5};
            let mut native=donor.clone();Projection::farm_plot_source("MnWinona",wharf::BANK,x,y,b,c,r,g as u8,&mut native);
            assert_eq!(native.tileset_id.as_ref(),wharf::BANK);assert_eq!((native.metatile_id,native.tile_index),(b,g));
            let mut outside=donor.clone();Projection::farm_plot_source("MnWinona",wharf::BANK,x+64,y,b,c,r,g as u8,&mut outside);assert_eq!(outside,donor);hits+=1;
        }}}}assert_eq!(hits,160);
    }
    #[test]
    fn native_farm_sales_house_keeps_provenance_and_restored_woods_use_tree_projection() {
        // Both former machinery yards are ordinary, fully blocked source
        // orchard blocks again. The per-map override must not overwrite
        // a real regional crown's projected Johto tree identity.
        for (ox,oy,w,h,blocks) in [
            (108,44,12,12,&[0x95u16,0x86,0x93,0x96,0x98,0x95,0x93,0x96,0x93][..]),
            (24,0,16,8,&[0x95u16,0x98,0x95,0x95,0x98,0x95,0x94,0x93][..]),
        ] {
            for y in 0..h {for x in 0..w {
                let block=blocks[(y/4*(w/4)+x/4) as usize];
                let source=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:0x05,
                    subtile_column:(x%4)as u8,subtile_row:(y%4)as u8,tile_index:0x44};
                let mut after=source.clone();
                Projection::farm_plot_source("MnR02C00R00","mn_prairie_kanto",ox+x,oy+y,block,
                    (x%4) as usize,(y%4) as usize,0xf8,&mut after);
                assert_eq!(after,source,"restored crown {x},{y} changed ownership");
            }}
        }
        for (x,y,b,g) in [(100,60,0x20,0x4c),(104,64,0x3a,0x32)] {
            let mut source=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:5,subtile_column:0,subtile_row:0,tile_index:0x44};
            Projection::farm_plot_source("MnR02C00R00","mn_prairie_kanto",x,y,b,0,0,g,&mut source);
            assert_eq!(source.tileset_id.as_ref(),"mn_prairie_kanto");assert_eq!(source.metatile_id,b);assert_eq!(source.tile_index,u16::from(g));
            let prior=source.clone();
            Projection::farm_plot_source("MnR02C00R00","mn_prairie_kanto",x+120,y,b,0,0,g,&mut source);
            assert_eq!(source,prior);
        }
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires verified CRYSTAL_INTERIOR_PACK"]
fn actual_causeway_source_does_not_become_disconnected_donor_stakes() {
    let pack=crystal_assets::read_verified_compiled_game_pack(std::path::PathBuf::from(
        std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("native pack"))).expect("verified pack");
    for (name,expected) in [("MnR20C00R00", 192), ("MnR14C00R00", 192), ("MnStCloud", 96)] {
        let map=&pack.data().maps[name];let bank=&map.attributes.tileset_name;
        let art=&pack.runtime_files()[&format!("data/tilesets/{bank}_metatiles.bin")];
        let (w,h)=(usize::from(map.attributes.width),usize::from(map.attributes.height));
        let mut actual=0;
        for y in 0..h*4 {for x in 0..w*4 {
            let b=map.blocks[y/4*w+x/4];let glyph=art[usize::from(b)*16+(y%4)*4+x%4];
            let mut source=VisualTileSource{tileset_id:Arc::from("kanto"),metatile_id:0x77,subtile_column:(x%4) as u8,subtile_row:(y%4) as u8,tile_index:14};
            Projection::farm_plot_source(name,bank,x as i32,y as i32,b,x%4,y%4,glyph,&mut source);
            if crystal_core::northstar::winter_scenery::causeway_native_source(name,bank,x as i32,y as i32,b,glyph.into()) {
                assert_eq!(source.tileset_id.as_ref(),bank.as_str());assert_eq!(source.metatile_id,b);assert_eq!(source.tile_index,u16::from(glyph));actual+=1;
            }
        }}
        assert_eq!(actual,expected);
    }
}



#[cfg(test)]
#[test]
#[ignore = "requires verified CRYSTAL_INTERIOR_PACK"]
fn authentic_five_fallen_cedar_foregrounds_retain_only_the_full_native_guarded_plot(){
    use crystal_core::northstar::fallen_cedar as cedar;
    let pack=crystal_assets::read_verified_compiled_game_pack(std::path::PathBuf::from(
        std::env::var_os("CRYSTAL_INTERIOR_PACK").expect("native pack"))).expect("verified pack");
    let raw=&pack.data().tilesets["mn_boundary_safari"];
    let tileset=crate::RuntimeTilesetCatalogSnapshot{tileset_id:"mn_boundary_safari".into(),
        collision:raw.collision.clone(),palette_map:raw.palette_map.clone()};
    let layout=&pack.runtime_files()["data/tilesets/mn_boundary_safari_metatiles.bin"];
    let mut count=0;
    for s in cedar::SITES {
        let raw=&pack.data().maps[s.map];
        let mut map=crate::RuntimeMapCatalogSnapshot{map_name:s.map.into(),id:raw.id.clone(),
            attributes:raw.attributes.clone(),metadata:None,scenes:Default::default(),
            events:raw.events.clone(),objects:Vec::new(),blocks:raw.blocks.clone()};
        let w=usize::from(map.attributes.width);
        let donor=VisualTileSource{tileset_id:Arc::from("johto"),metatile_id:5,subtile_column:0,subtile_row:0,tile_index:0x1e};
        for y in s.origin[1]..s.origin[1]+s.span[1]as i32{for x in s.origin[0]..s.origin[0]+s.span[0]as i32{
            let b=map.blocks[y as usize/4*w+x as usize/4];
            let col=x.rem_euclid(4)as usize;let row=y.rem_euclid(4)as usize;
            let g=layout[usize::from(b)*16+row*4+col];
            assert_eq!(s.expected(x,y),Some((b,g.into())));
            assert!(tileset.collision[&format!("{b:02x}")].iter().map(String::as_str).eq(["WALL";4]));
            let mut source=donor.clone();
            Projection::fallen_cedar_source(&map,&tileset,layout,x,y,b,col,row,g,&mut source);
            if y>=s.foreground()[1] {
                assert_eq!((source.tileset_id.as_ref(),source.metatile_id,source.tile_index),("mn_boundary_safari",b,g.into()));count+=1;
            }else{assert_eq!(source,donor);}
        }}
        // A changed rear block invalidates the whole authentic native plot,
        // not just the individual glyph being drawn at the foreground.
        let first=s.origin[1]as usize/4*w+s.origin[0]as usize/4;
        map.blocks[first]=2;
        let [x,y]=s.foreground();let (b,g)=s.expected(x,y).unwrap();
        let mut source=donor.clone();
        Projection::fallen_cedar_source(&map,&tileset,layout,x,y,b,0,0,g as u8,&mut source);
        assert_eq!(source,donor);
    }
    assert_eq!(count,256);
}
