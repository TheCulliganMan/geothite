//! Keep the illustrated room in the same source texture stream as ordinary
//! metatiles. Door preloads, the LCD, battle wipes and 3D see the same tiles.

use std::collections::HashMap;
#[cfg(any(test, feature = "voxel-view"))]
use std::sync::Arc;

use anyhow::Result;
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_assets::timber_interiors::{self, Glyph, Interior};
#[cfg(any(test, feature = "voxel-view"))]
use crystal_render_api::VisualTileSource;

use super::{
    BattleTransitionTile, RenderedTilesetArt, ResolvedRenderSource, TilesetArt,
    normalize_palette_component, tileset_collision_tokens,
};

#[derive(Default)]
pub(super) struct Cache(HashMap<String, Option<Room>>);

struct Room {
    cells: Vec<Option<Cell>>,
    drawings: Vec<Drawing>,
    #[cfg(any(test, feature = "voxel-view"))]
    sheet: Option<Arc<str>>,
}

struct Cell {
    original: u16,
    drawings: [usize; 4],
    #[cfg(any(test, feature = "voxel-view"))]
    base: u16,
    #[cfg(any(test, feature = "voxel-view"))]
    fixture: Option<u16>,
}

pub(super) struct Drawing {
    pub(super) texture: Handle<Image>,
    pub(super) priority: Handle<Image>,
    pub(super) transition: BattleTransitionTile,
}

impl Drawing {
    fn new(glyph: Glyph, art: &TilesetArt, slot: usize, images: &mut Assets<Image>) -> Self {
        let palette: [[u8; 3]; 4] = std::array::from_fn(|i| {
            std::array::from_fn(|j| normalize_palette_component(glyph.colors[i * 3 + j]))
        });
        // Rebuilt timber sheets already have these exact images. Keep those
        // handles on both views, including unchanged art on an older sheet.
        if let Some(native) = art.transition_tiles.get(slot)
            && native.indices == glyph.indices
            && native.palette == palette
        {
            return Self {
                texture: art.tile_handles[slot].clone(),
                priority: art.priority_tile_handles[slot].clone(),
                transition: native.clone(),
            };
        }
        let mut upload = |mask: bool| {
            let mut rgba = Vec::with_capacity(256);
            for index in glyph.indices {
                rgba.extend(palette[usize::from(index)]);
                rgba.push(if mask && index == 0 { 0 } else { 255 });
            }
            let mut image = Image::new(
                Extent3d {
                    width: 8,
                    height: 8,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                rgba,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            );
            image.sampler = ImageSampler::nearest();
            images.add(image)
        };
        let texture = upload(false);
        let priority = if glyph.indices.contains(&0) {
            upload(true)
        } else {
            texture.clone()
        };
        Self {
            texture,
            priority,
            transition: BattleTransitionTile {
                indices: glyph.indices,
                palette,
                priority_from_row: None,
            },
        }
    }
}

impl Room {
    fn load(
        interior: Interior,
        source: &ResolvedRenderSource<'_>,
        art: &TilesetArt,
        images: &mut Assets<Image>,
    ) -> Self {
        let width = usize::from(source.map.attributes.width);
        let mut drawings = Vec::new();
        let mut ids = HashMap::new();
        let cells = interior
            .cells
            .into_iter()
            .enumerate()
            .map(|(index, cell)| {
                let cell = cell?;
                let x = index % (width * 2);
                let y = index / (width * 2);
                let original = source.map.blocks[y / 2 * width + x / 2];
                let start = usize::from(original) * 16 + y % 2 * 8 + x % 2 * 2;
                // The service room machines still belong to their animation.
                let mut slots = [0; 4];
                for (slot, offset) in slots.iter_mut().zip([0, 1, 4, 5]) {
                    *slot = usize::from(*art.metatile_layout.get(start + offset)?);
                    if art.animated_tiles.contains_key(slot) {
                        return None;
                    }
                }
                let glyphs = cell.glyphs();
                let drawings = std::array::from_fn(|q| {
                    let glyph = glyphs[q];
                    *ids.entry(glyph).or_insert_with(|| {
                        drawings.push(Drawing::new(glyph, art, slots[q], images));
                        drawings.len() - 1
                    })
                });
                Some(Cell {
                    original,
                    drawings,
                    #[cfg(any(test, feature = "voxel-view"))]
                    base: cell.block,
                    #[cfg(any(test, feature = "voxel-view"))]
                    fixture: crystal_render_api::timber::furniture(cell.name),
                })
            })
            .collect();
        Self {
            cells,
            drawings,
            #[cfg(any(test, feature = "voxel-view"))]
            sheet: interior.sheet.map(Arc::from),
        }
    }
}

/// Shared outdoor sheets never allocate home textures. Each illustrated
/// interior is loaded at most once in its existing tileset/time cache.
pub(super) fn prepare(
    sources: &[ResolvedRenderSource<'_>],
    cache: &mut RenderedTilesetArt,
    images: &mut Assets<Image>,
) -> Result<()> {
    for source in sources {
        let map = source.map;
        if !map.map_name.starts_with("Mn")
            || source.art_key.time_of_day == "dark"
            || map.attributes.environment.as_deref() != Some("INDOOR")
        {
            continue;
        }
        let Some(art) = cache.cache.get_mut(&source.art_key) else {
            continue;
        };
        if art.rooms.0.contains_key(&map.map_name) {
            continue;
        }
        let room = timber_interiors::resolve(
            &map.map_name,
            &map.attributes.tileset_name,
            usize::from(map.attributes.width),
            &map.blocks,
        )?
        .filter(|room| {
            let width = usize::from(map.attributes.width);
            room.cells.iter().enumerate().all(|(i, cell)| {
                let Some(cell) = cell else { return true };
                let block = map.blocks[i / (width * 4) * width + i % (width * 2) / 2];
                block == cell.block
                    || tileset_collision_tokens(source.tileset, block).is_some_and(|live| {
                        Some(live) == tileset_collision_tokens(source.tileset, cell.block)
                    })
            })
        })
        .map(|room| Room::load(room, source, art, images));
        art.rooms.0.insert(map.map_name.clone(), room);
    }
    Ok(())
}

impl Cache {
    fn cell(&self, source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> Option<(&Room, &Cell)> {
        if self.0.is_empty() || x < 0 || y < 0 || x >= source.width || y >= source.height {
            return None;
        }
        let room = self.0.get(&source.map.map_name)?.as_ref()?;
        let width = usize::from(source.map.attributes.width);
        let (x, y) = (x as usize / 2, y as usize / 2);
        let cell = room.cells.get(y * width * 2 + x)?.as_ref()?;
        // A scripted block replacement always wins over the room drawing.
        let live = source.map.blocks.get(y / 2 * width + x / 2)?;
        (*live == cell.original).then_some((room, cell))
    }

    pub(super) fn drawing(
        &self,
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
    ) -> Option<&Drawing> {
        let (room, cell) = self.cell(source, x, y)?;
        room.drawings
            .get(cell.drawings[y as usize % 2 * 2 + x as usize % 2])
    }

    #[cfg(any(test, feature = "voxel-view"))]
    pub(super) fn shape(
        &self,
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
        tile: &mut VisualTileSource,
    ) {
        if let Some((room, cell)) = self.cell(source, x, y)
            && let Some(sheet) = &room.sheet
        {
            tile.tileset_id = Arc::clone(sheet);
            tile.metatile_id = cell.base;
            if let Some(fixture) = cell.fixture {
                tile.tile_index = fixture;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Assets, Drawing, Glyph, Image, TilesetArt};

    #[test]
    fn room_ink_matches_the_wipe_and_reuses_already_painted_tiles() {
        let mut images = Assets::<Image>::default();
        let mut art = TilesetArt {
            rooms: Default::default(),
            metatile_layout: Vec::new(),
            transition_tiles: Vec::new(),
            tile_handles: Vec::new(),
            priority_tile_handles: Vec::new(),
            animated_tiles: Default::default(),
            render_flags: Default::default(),
        };
        let glyph = Glyph {
            indices: std::array::from_fn(|i| (i % 4) as u8),
            colors: [30, 21, 12, 23, 13, 7, 15, 7, 4, 6, 3, 3],
        };
        let tile = Drawing::new(glyph, &art, 0, &mut images);
        let data = images
            .get(&tile.texture)
            .and_then(|i| i.data.as_ref())
            .expect("room pixels");
        let mask = images
            .get(&tile.priority)
            .and_then(|i| i.data.as_ref())
            .expect("priority pixels");
        for (p, &index) in tile.transition.indices.iter().enumerate() {
            assert_eq!(index, glyph.indices[p]);
            assert_eq!(
                data[p * 4..p * 4 + 3],
                tile.transition.palette[usize::from(index)]
            );
            assert_eq!(data[p * 4 + 3], 255);
            assert_eq!(mask[p * 4 + 3], if index == 0 { 0 } else { 255 });
        }
        art.tile_handles.push(tile.texture);
        art.priority_tile_handles.push(tile.priority);
        art.transition_tiles.push(tile.transition);
        let cached = Drawing::new(glyph, &art, 0, &mut images);
        assert_eq!(cached.texture, art.tile_handles[0]);
        assert_eq!(cached.priority, art.priority_tile_handles[0]);
    }
}
