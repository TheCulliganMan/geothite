//! Keep the illustrated room in the same source texture stream as ordinary
//! metatiles. Door preloads, the LCD and battle wipes see the same tiles.
//! Where supplied, 3D also gets an alternate fixture sheet.

#[path = "mankato_quarry_ink.rs"]
mod mankato_quarry_ink;
#[path = "minneapolis_mill_ink.rs"]
mod minneapolis_mill_ink;
#[cfg(any(test, feature = "voxel-view"))]
#[path = "residential_fixtures.rs"]
mod residential_fixtures;

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::Result;
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crystal_assets::timber_interiors::{self, Glyph, Interior};
#[cfg(any(test, feature = "voxel-view"))]
use crystal_render_api::VisualTileSource;
#[cfg(any(test, feature = "voxel-view"))]
use crystal_render_api::station_hall::depot;

use super::{
    BattleTransitionTile, RenderedTilesetArt, ResolvedRenderSource, TilesetArt,
    normalize_palette_component, tileset_collision_tokens,
};

#[derive(Clone, Default)]
pub(super) struct Cache(HashMap<String, Option<Arc<Room>>>);

struct Room {
    quarry: bool,
    clinic_tray: bool,
    switches: HashMap<(usize, u16), Cell>,
    cells: Vec<Option<Cell>>,
    drawings: Vec<Drawing>,
    #[cfg(any(test, feature = "voxel-view"))]
    sheet: Option<Arc<str>>,
    #[cfg(any(test, feature = "voxel-view"))]
    goods: Vec<[Option<u16>; 4]>,
    #[cfg(any(test, feature = "voxel-view"))]
    depot: [bool; depot::BLOCKS.len()],
}

struct Cell {
    original: u16,
    furniture: &'static str,
    drawings: Option<[usize; 4]>,
    classic: [usize; 4],
    overhang: Option<[usize; 2]>,
    #[cfg(any(test, feature = "voxel-view"))]
    base: u16,
    #[cfg(any(test, feature = "voxel-view"))]
    fixture: Option<u16>,
    #[cfg(any(test, feature = "voxel-view"))]
    authored_shape: bool,
}

pub(super) struct Drawing {
    pub(super) texture: Handle<Image>,
    pub(super) priority: Handle<Image>,
    pub(super) transition: BattleTransitionTile,
}

// A plain plank has seven bare rows and one joint in both bottom glyphs.
// Read the colours from the room drawing, including private finishes.
fn plain_plank(glyphs: &[Glyph; 4]) -> Option<Glyph> {
    let plain = glyphs[2..]
        .iter()
        .all(|glyph| glyph.indices[..56] == [1; 56] && glyph.indices[56..] == [2; 8]);
    (plain && glyphs[2].colors == glyphs[3].colors).then_some(glyphs[2])
}

// A run of bare floor at the foot of furniture or a rug can interrupt a
// board joint. Borrow the edge from the room's own plain plank. Require a
// whole 16px strip so the same ink inside a tabletop is never replaced.
fn plank_edge(glyphs: &[Glyph; 4], plank: &Glyph) -> Option<[u8; 3]> {
    let bare = glyphs[2..]
        .iter()
        .all(|glyph| glyph.indices[56..] == [1; 8] && glyph.colors[3..6] == plank.colors[3..6]);
    bare.then(|| {
        [plank.colors[6], plank.colors[7], plank.colors[8]].map(normalize_palette_component)
    })
}

impl Drawing {
    fn new(
        glyph: Glyph,
        edge: Option<[u8; 3]>,
        art: &TilesetArt,
        slot: usize,
        images: &mut Assets<Image>,
    ) -> Self {
        let palette: [[u8; 3]; 4] = std::array::from_fn(|i| {
            std::array::from_fn(|j| normalize_palette_component(glyph.colors[i * 3 + j]))
        });
        // Rebuilt timber sheets already have these exact images. Keep those
        // handles on both views, including unchanged art on an older sheet.
        if edge.is_none()
            && let Some(native) = art.transition_tiles.get(slot)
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
            for (pixel, index) in glyph.indices.into_iter().enumerate() {
                let color = palette[usize::from(index)];
                rgba.extend(if pixel >= 56 {
                    edge.unwrap_or(color)
                } else {
                    color
                });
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

/// Decode a shelf once in the tileset cache. The shop's own aisle and room
/// drawings can override it below. A reused glyph alone proves nothing.
#[cfg(any(test, feature = "voxel-view"))]
fn service_bays(source: &ResolvedRenderSource<'_>, interior: &Interior) -> Vec<Option<u16>> {
    let map = source.map;
    let bank = &map.attributes.tileset_name;
    let width = usize::from(map.attributes.width);
    let desk = crystal_render_api::station_hall::Station::named(&map.map_name)
        .filter(|stop| bank == "train_station" && stop.size() == [source.width, source.height])
        .and_then(|stop| stop.call_desk());
    let start = if bank.starts_with("mn_shop_") {
        6
    } else if bank.starts_with("mn_clinic_") {
        5
    } else if desk.is_some() {
        0
    } else {
        return Vec::new();
    };
    if width <= start || (desk.is_none() && map.attributes.height != 4) {
        return Vec::new();
    }
    let mut tags = vec![None; map.blocks.len()];
    for (i, &block) in map.blocks.iter().enumerate() {
        if let Some([x, y]) = desk {
            if i != y * width + x || block != 0x0f {
                continue;
            }
        } else if block != 0 || i % width < start || !matches!(i / width, 0 | 2) {
            continue;
        }
        let first = i / width * width * 4 + i % width * 2;
        let part = |offset: usize| {
            let cell = interior.cells.get(first + offset)?.as_ref()?;
            (cell.block == block && cell.classic_only()).then_some(cell.name)
        };
        let [Some(a), Some(b), Some(c), Some(d)] =
            [0, 1, width * 2, width * 2 + 1].map(part)
        else {
            continue;
        };
        tags[i] = crystal_render_api::timber::service_bay([a, b, c, d]);
    }
    tags
}

#[cfg(any(test, feature = "voxel-view"))]
fn depot_pieces(source: &ResolvedRenderSource<'_>, art: &TilesetArt) -> [bool; depot::BLOCKS.len()] {
    if source.map.map_name != "MnStPaulUnionDepot" || source.map.attributes.tileset_name != "train_station"
        || [source.width, source.height] != [64, 48]
    {
        return [false; depot::BLOCKS.len()];
    }
    depot::BLOCKS.map(|block| {
        let needed = match block {
            0x73 => ["WALL", "WALL", "LADDER", "FLOOR"],
            0x78 => ["WALL", "WALL", "WALL", "FLOOR"],
            0x76 | 0x77 => ["UP_WALL", "UP_WALL", "FLOOR", "FLOOR"],
            _ => ["WALL", "WALL", "FLOOR", "FLOOR"],
        };
        tileset_collision_tokens(source.tileset, block)
            .is_some_and(|roles| roles.iter().map(String::as_str).eq(needed))
            && crystal_assets::depot_drawing(block, &art.metatile_layout, |id| {
                Some(&art.transition_tiles.get(usize::from(id))?.indices)
            })
    })
}

#[cfg(any(test, feature = "voxel-view"))]
fn shelves(source: &ResolvedRenderSource<'_>, art: &TilesetArt) -> Vec<[Option<u16>; 4]> {
    if !source.map.attributes.tileset_name.starts_with("mn_shop_") {
        return Vec::new();
    }
    art.metatile_layout.chunks_exact(16).enumerate().map(|(id, block)| {
        let quadrants = u16::try_from(id).ok()
            .and_then(|raw| tileset_collision_tokens(source.tileset, raw));
        std::array::from_fn(|q| {
            let role = quadrants?.get(q)?.as_str();
            if !matches!(role, "MART_SHELF" | "WALL") {
                return None;
            }
            let start = q / 2 * 8 + q % 2 * 2;
            let indices = |offset: usize| {
                let index = usize::from(block[start + offset]);
                Some(&art.transition_tiles.get(index)?.indices)
            };
            let name = crystal_assets::northstar_scenery::service_drawing([
                indices(0)?, indices(1)?, indices(4)?, indices(5)?,
            ])?;
            if role == "WALL" {
                let palette = source.tileset.palette_map.get(usize::from(block[start]))? & 7;
                crystal_render_api::timber::shop_wall(name, palette)
            } else {
                crystal_render_api::timber::stock(name)
            }
        })
    }).collect()
}

#[cfg(any(test, feature = "voxel-view"))]
fn shop_windows(map: &str, stride: usize, cells: &mut [Option<Cell>]) {
    use crystal_render_api::timber::{Fixture, section, shop_window};

    for row in cells.chunks_exact_mut(stride) {
        for x in 0..row.len() {
            let jamb = |dx: usize| {
                let cell = row.get(x + dx)?.as_ref()?;
                section(cell.fixture?)
            };
            if jamb(0) != Some((Fixture::ReadingWindow, 0, 0)) {
                continue;
            }
            let width = if jamb(1) == Some((Fixture::Window, 1, 0)) {
                2
            } else if jamb(1) == Some((Fixture::ReadingWindow, 1, 0))
                && jamb(2) == Some((Fixture::Window, 0, 0))
                && jamb(3) == Some((Fixture::Window, 1, 0))
            {
                4
            } else {
                continue;
            };
            for (column, cell) in row[x..x + width].iter_mut().enumerate() {
                if let Some(cell) = cell && let Some(tag) = shop_window(map, width, column) {
                    cell.fixture = Some(tag);
                }
            }
        }
    }
}

impl Room {
    fn gym(
        source: &ResolvedRenderSource<'_>,
        art: &TilesetArt,
        images: &mut Assets<Image>,
    ) -> Option<Self> {
        let map = source.map;
        let width = usize::from(map.attributes.width);
        let height = usize::from(map.attributes.height);
        let quarry = map.map_name == mankato_quarry_ink::MAP
            && map.attributes.tileset_name == mankato_quarry_ink::BANK
            && mankato_quarry_ink::matches(width, height, &map.blocks);
        let mill = map.map_name == "MnMinneapolisGym"
            && map.attributes.tileset_name == "mn_gym_3_spotlight"
            && minneapolis_mill_ink::matches(width, height, &map.blocks);
        if !quarry && !mill {
            return None;
        }
        let mut drawings = Vec::new();
        let mut ids = HashMap::new();
        let mut switches = HashMap::new();
        let mut draw = |x: usize, y: usize, original: u16| {
            let glyphs = if mill {
                minneapolis_mill_ink::cell(x, y, original)?
            } else {
                mankato_quarry_ink::cell(x, y)?
            };
            let start = usize::from(original) * 16 + y % 2 * 8 + x % 2 * 2;
            let mut slots = [0; 4];
            for (slot, offset) in slots.iter_mut().zip([0, 1, 4, 5]) {
                *slot = usize::from(*art.metatile_layout.get(start + offset)?);
                if quarry && art.animated_tiles.contains_key(slot) {
                    return None;
                }
            }
            let mapped = std::array::from_fn(|q| {
                let (colors, indices) = glyphs[q];
                let glyph = Glyph { colors, indices };
                *ids.entry(glyph).or_insert_with(|| {
                    drawings.push(Drawing::new(glyph, None, art, slots[q], images));
                    drawings.len() - 1
                })
            });
            Some(Cell {
                original,
                furniture: "",
                drawings: Some(mapped),
                classic: mapped,
                overhang: None,
                #[cfg(any(test, feature = "voxel-view"))]
                base: original,
                #[cfg(any(test, feature = "voxel-view"))]
                fixture: None,
                #[cfg(any(test, feature = "voxel-view"))]
                authored_shape: true,
            })
        };
        let cells = (0..width * height * 4)
            .map(|index| {
                let (x, y) = (index % (width * 2), index / (width * 2));
                let original = map.blocks[y / 2 * width + x / 2];
                if mill
                    && let Some(other) = minneapolis_mill_ink::alternate(original)
                    && let Some(cell) = draw(x, y, other)
                {
                    switches.insert((index, other), cell);
                }
                draw(x, y, original)
            })
            .collect();
        Some(Self {
            quarry,
            clinic_tray: false,
            switches,
            cells,
            drawings,
            #[cfg(any(test, feature = "voxel-view"))]
            sheet: None,
            #[cfg(any(test, feature = "voxel-view"))]
            goods: Vec::new(),
            #[cfg(any(test, feature = "voxel-view"))]
            depot: [false; depot::BLOCKS.len()],
        })
    }

    fn load(
        interior: Interior,
        source: &ResolvedRenderSource<'_>,
        art: &TilesetArt,
        images: &mut Assets<Image>,
    ) -> Self {
        let width = usize::from(source.map.attributes.width);
        #[cfg(any(test, feature = "voxel-view"))]
        let residence = residential_fixtures::Plan::for_room(
            &source.map.map_name,
            &source.map.attributes.tileset_name,
            [width * 2, usize::from(source.map.attributes.height) * 2],
            &interior,
        );
        #[cfg(not(any(test, feature = "voxel-view")))]
        let residence: Option<()> = None;
        // A Classic::Only illustration historically served the 2D view
        // while older 3D fixtures used their stock bank. Our explicitly
        // mapped native relief consumes the complete painted wall/floor art
        // instead, but must not substitute the old modeled shape identity.
        #[cfg(feature = "voxel-view")]
        let modeled_native_art = crystal_voxel_view::native_room_relief_map(&source.map.map_name);
        #[cfg(not(feature = "voxel-view"))]
        let modeled_native_art = false;
        let clinic_tray = matches!(
            interior.cells.first(),
            Some(Some(cell)) if cell.name == "clinicMachineNW"
        );
        let mut drawings = Vec::new();
        let mut ids = HashMap::new();
        let plank = interior
            .cells
            .iter()
            .flatten()
            .filter(|cell| !cell.classic_only())
            .find_map(|cell| plain_plank(&cell.glyphs()));
        let classic_plank = interior
            .cells
            .iter()
            .flatten()
            .find_map(|cell| plain_plank(&cell.classic().glyphs()));
        #[cfg(any(test, feature = "voxel-view"))]
        let private_room = interior.sheet.as_deref().is_some_and(|sheet| sheet.starts_with("mn_home_"))
            || source.map.attributes.tileset_name.starts_with("mn_shop_");
        #[cfg(any(test, feature = "voxel-view"))]
        let bays = service_bays(source, &interior);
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
                let mut cache = |q: usize, glyph: Glyph, edge: Option<[u8; 3]>| {
                    let edge = if q >= 2 { edge } else { None };
                    *ids.entry((glyph, edge)).or_insert_with(|| {
                        drawings.push(Drawing::new(glyph, edge, art, slots[q], images));
                        drawings.len() - 1
                    })
                };
                let mut draw = |glyphs: [Glyph; 4], plank: &Option<Glyph>| {
                    let edge = plank.as_ref().and_then(|wood| plank_edge(&glyphs, wood));
                    (std::array::from_fn(|q| cache(q, glyphs[q], edge)), edge)
                };
                let classic = cell.classic();
                // Some homes expanded into their old cutaway walls. On an
                // open square the trim belongs at the perimeter of the floor,
                // outside the feet. Never flatten a wall, door or furnishing.
                let collision = tileset_collision_tokens(source.tileset, original)
                    .and_then(|tokens| tokens.get((y % 2) * 2 + x % 2))
                    .map(String::as_str);
                let border = collision
                    .filter(|&kind| kind == "FLOOR")
                    .and_then(|_| classic.walkable_border());
                let (flat, edge) = draw(border.unwrap_or_else(|| classic.glyphs()), &classic_plank);
                #[cfg(any(test, feature = "voxel-view"))]
                let bay = bays.get(y / 2 * width + x / 2).copied().flatten();
                #[cfg(not(any(test, feature = "voxel-view")))]
                let bay: Option<u16> = None;
                let base = if residence.is_some() {
                    Some(flat)
                } else if cell.classic_only() {
                    (modeled_native_art || bay.is_some()).then_some(flat)
                } else if cell.has_finish() || border.is_some() || plank != classic_plank {
                    Some(draw(cell.glyphs(), &plank).0)
                } else {
                    Some(flat)
                };
                Some(Cell {
                    original,
                    furniture: classic.name,
                    drawings: base,
                    classic: flat,
                    overhang: classic
                        .overhang()
                        .map(|[left, right]| [cache(2, left, edge), cache(3, right, edge)]),
                    #[cfg(any(test, feature = "voxel-view"))]
                    base: cell.block,
                    #[cfg(any(test, feature = "voxel-view"))]
                    fixture: if bay.is_some() {
                        bay
                    } else if let Some(plan) = residence {
                        plan.fixture([x, y], cell, collision)
                    } else if private_room {
                        crystal_render_api::timber::room_drawing(cell.name, collision)
                    } else {
                        crystal_render_api::timber::furniture(cell.name)
                    },
                    #[cfg(any(test, feature = "voxel-view"))]
                    authored_shape: residence.is_some() || !cell.classic_only() || bay.is_some(),
                })
            })
            .collect::<Vec<_>>();
        #[cfg(any(test, feature = "voxel-view"))]
        let cells = {
            let mut cells = cells;
            if width > 0 && source.map.attributes.tileset_name.starts_with("mn_shop_") {
                shop_windows(&source.map.map_name, width * 2, &mut cells);
            }
            cells
        };
        Self {
            quarry: false,
            clinic_tray,
            switches: HashMap::new(),
            cells,
            drawings,
            #[cfg(any(test, feature = "voxel-view"))]
            sheet: interior.sheet.map(Arc::from).or_else(|| {
                residence.map(|_| Arc::from("mn_home_house_studio_timber"))
            }),
            #[cfg(any(test, feature = "voxel-view"))]
            goods: shelves(source, art),
            #[cfg(any(test, feature = "voxel-view"))]
            depot: depot_pieces(source, art),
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
    // Parse the shared room drawings while the player is outside. Resolution
    // still uses the same LazyLock if the player arrives before the worker.
    #[cfg(all(
        feature = "standalone",
        not(feature = "voxel-view"),
        not(target_arch = "wasm32")
    ))]
    {
        static PRELOAD: std::sync::Once = std::sync::Once::new();
        if !PRELOAD.is_completed()
            && sources.iter().any(|source| {
                let map = source.map;
                map.map_name.starts_with("Mn")
                    && !map.events.warps.is_empty()
                    && map.attributes.environment.as_deref().is_some_and(|env| {
                        env.eq_ignore_ascii_case("town") || env.eq_ignore_ascii_case("route")
                    })
            })
            && let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get()
        {
            PRELOAD.call_once(|| {
                pool.spawn(async { timber_interiors::preload_drawings() })
                    .detach();
            });
        }
    }
    for source in sources {
        let map = source.map;
        if (!map.map_name.starts_with("Mn")
            && !crystal_assets::link_club::is_link_club_map(&map.map_name))
            || source.art_key.time_of_day == "dark"
            || !(matches!(
                map.attributes.environment.as_deref(),
                Some("INDOOR" | "GATE")
            ) || map.map_name == "MnLeagueLobby"
                || (map.attributes.environment.as_deref() == Some("DUNGEON")
                    && (timber_interiors::headquarters(&map.map_name)
                        || timber_interiors::has_landmark_plan(&map.map_name)
                        || matches!(
                            map.map_name.as_str(),
                            "MnMinneapolisFoundryMuseum" | "MnMinneapolisBattleClub"
                        ))))
        {
            continue;
        }
        let Some(art) = cache.cache.get_mut(&source.art_key) else {
            continue;
        };
        if art.rooms.0.contains_key(&map.map_name) {
            continue;
        }
        // A projection worker may be reading the previous sheet. Only a
        // newly encountered room needs a private copy of its lookup table.
        let art = Arc::make_mut(art);
        if let Some(room) = Room::gym(source, art, images) {
            art.rooms.0.insert(map.map_name.clone(), Some(Arc::new(room)));
            continue;
        }
        let room = timber_interiors::resolve(
            &map.map_name,
            &map.attributes.tileset_name,
            usize::from(map.attributes.width),
            &map.blocks,
            &art.metatile_layout,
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
        art.rooms.0.insert(map.map_name.clone(), room.map(Arc::new));
    }
    Ok(())
}

// Jo's native relief is keyed to the actually installed blocked metatile.
// The prior visual projection may already have remapped a split block to
// a donor (e.g. live 0x40 -> timber 0x08). Authenticate against the map's
// live bank and block independently, then republish the raw identity for
// this exact relief plot. Retain the projected artwork and glyph texture.
#[cfg(any(test, feature = "voxel-view"))]
fn restore_jo_original_relief_identity(
    map: &str, bank: &str, width: usize, height: usize, blocks: &[u16],
    x: i32, y: i32, tile: &mut VisualTileSource,
) -> bool {
    restore_jo_original_identity(map,bank,width,height,blocks,x,y,tile,false)
}

#[cfg(any(test, feature = "voxel-view"))]
fn restore_jo_original_identity(
    map: &str, bank: &str, width: usize, height: usize, blocks: &[u16],
    x: i32, y: i32, tile: &mut VisualTileSource, floor: bool,
) -> bool {
    if map != "MnMinneapolisDispatcherHouse" || x<0 || y<0 || (width,height)!=(7,4) {
        return false;
    }
    static PLAN: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../../crystal-voxel-view/src/mesh/northstar_room_relief/jo_home.json"))
            .expect("installed Jo relief source")
    });
    let (cx,cy)=(x as usize/2,y as usize/2);
    if cx>=width*2||cy>=height*2||PLAN["bank"].as_str()!=Some(bank) {
        return false;
    }
    let Some(row)=PLAN["rows"].get(cy).and_then(|v|v.as_str()) else {return false};
    let Some(cell)=row.as_bytes().get(cx*3..cx*3+3) else {return false};
    if (cell[2]==b'.') != floor {return false;}
    let Ok(id)=u16::from_str_radix(std::str::from_utf8(&cell[..2]).expect("authored hex"),16) else {return false};
    if blocks.get(cy/2*width+cx/2)!=Some(&id) ||
        usize::from(tile.subtile_column)!=x as usize%4 ||
        usize::from(tile.subtile_row)!=y as usize%4 {
        return false;
    }
    tile.tileset_id=Arc::from(bank);
    tile.metatile_id=id;
    true
}

// As with Jo's split original blocks, the community-kitchen timber
// drawings intentionally borrow familiar furniture and window donors.
// The native 3D relief must resolve the *installed* W/D room-plan
// identities, not donor base IDs which can lift the wrong pixel label
// as a giant cabinet. Authenticate exact live bank, size, raw block,
// position and phase; leave the 2D drawing and texture intact.
#[cfg(any(test, feature = "voxel-view"))]
fn restore_duluth_kitchen_relief_identity(
    map:&str,bank:&str,dims:(u16,u16),x:i32,y:i32,
    raw_block:u16,raw_glyph:u8,tile:&mut VisualTileSource,
)->bool{
    if map!="MnDuluthCommunityKitchen"
        ||bank!="mn_home_players_house_duluthcommunitykitchen"
        ||dims!=(13,6)||!(0..52).contains(&x)||!(0..24).contains(&y)
        ||usize::from(tile.subtile_column)!=x as usize%4
        ||usize::from(tile.subtile_row)!=y as usize%4
    {return false;}
    static PLAN:std::sync::LazyLock<serde_json::Value>=std::sync::LazyLock::new(||
        serde_json::from_str(include_str!("../../../crystal-voxel-view/src/mesh/northstar_room_relief/duluth_kitchen.json"))
            .expect("exact installed Duluth Community Kitchen relief source"));
    if PLAN["map"].as_str()!=Some(map)||PLAN["bank"].as_str()!=Some(bank)
        ||PLAN["width"].as_u64()!=Some(u64::from(dims.0)*2)
        ||PLAN["height"].as_u64()!=Some(u64::from(dims.1)*2)
    {return false;}
    let(cx,cz)=(x as usize/2,y as usize/2);
    let Some(row)=PLAN["rows"].get(cz).and_then(|v|v.as_str())else{return false;};
    let Some(cell)=row.as_bytes().get(cx*3..cx*3+3)else{return false;};
    if !matches!(cell[2],b'W'|b'D'){return false;}
    let Ok(id)=u16::from_str_radix(std::str::from_utf8(&cell[..2]).expect("native plan hex"),16)else{return false;};
    if id!=raw_block{return false;}
    tile.tileset_id=Arc::from(bank);
    tile.metatile_id=id;
    tile.tile_index=u16::from(raw_glyph);
    true
}
// The grand Champion sheet is a room-specific presentation of the actual
// blocked $00 and FLOOR $10 blocks. Donor resolution before the voxel
// publication can hide these exact identities; only restore the reviewed
// coordinates, not the live gate, doors, or an edited/foreign map.
#[cfg(any(test, feature = "voxel-view"))]
fn restore_champion_gallery_identity(
    map:&str,bank:&str,dims:(u16,u16),x:i32,y:i32,
    raw_block:u16,raw_glyph:u8,tile:&mut VisualTileSource,
)->bool {
    if map!="MnLeagueChampion"||bank!="mn_echo_champion"||dims!=(13,12)
        ||x<0||y<0||x>=52||y>=48 {return false;}
    let (cx,cz)=(x as usize/2,y as usize/2);
    // A full native 26x24 authored room has its rear pane row and six
    // blocked wall alcoves, original W shell returns, plus central inlay.
    // Bare corridor, dynamic north gate and south entrance keep donors.
    let gallery=raw_block==0 && (
        cz<=2 && (cx<12 || cx>=14)
        || (3..22).contains(&cz) && (cx<2 || cx>=24)
        || cz>=22 && (cx<12 || cx>=14)
        || [4,10,16].iter().any(|r|(*r..*r+2).contains(&cz))
            && ((2..4).contains(&cx)||(22..24).contains(&cx))
    );
    let compass=raw_block==0x10 && (10..16).contains(&cx)&&(7..15).contains(&cz);
    if !gallery&&!compass{return false;}
    tile.tileset_id=Arc::from(bank);tile.metatile_id=raw_block;
    tile.subtile_column=x.rem_euclid(4) as u8;
    tile.subtile_row=y.rem_euclid(4) as u8;
    tile.tile_index=raw_glyph.into();
    true
}
#[cfg(feature = "voxel-view")]
fn restore_north_bell_bridge_floor(
    map:&str,bank:&str,dims:(u16,u16),x:i32,y:i32,raw_block:u16,raw_glyph:u8,tile:&mut VisualTileSource,
)->bool{
    if map!="MnDuluthOreBridge"||bank!="house"||dims!=(6,5)||
        !(0..24).contains(&x)||!(0..20).contains(&y){return false;}
    static PLANS: std::sync::LazyLock<serde_json::Value>=std::sync::LazyLock::new(||
        serde_json::from_str(include_str!("../../../crystal-voxel-view/src/mesh/northstar_room_relief/north_bell.json"))
        .expect("exact source ore bridge plans"));
    let plan=PLANS.as_array().and_then(|a|a.iter().find(|p|p["map"].as_str()==Some(map))).expect("ore bridge plan");
    let (cx,cz)=(x as usize/2,y as usize/2);
    let Some(row)=plan["rows"].get(cz).and_then(|r|r.as_str()) else{return false};
    let Some(cell)=row.as_bytes().get(cx*3..cx*3+3) else{return false};
    if cell[2]!=b'.'{return false;}
    let id=u16::from_str_radix(std::str::from_utf8(&cell[..2]).expect("native bridge hex"),16).expect("native bridge block");
    if id!=raw_block{return false;}
    tile.tileset_id=Arc::from(bank);tile.metatile_id=id;tile.subtile_column=x.rem_euclid(4) as u8;
    tile.subtile_row=y.rem_euclid(4) as u8;tile.tile_index=raw_glyph.into();true
}

#[cfg(feature = "voxel-view")]
fn restore_mn_hall_of_fame_identity(
    map:&str,bank:&str,dims:(u16,u16),x:i32,y:i32,raw_block:u16,raw_glyph:u8,tile:&mut VisualTileSource,
)->bool {
    if map!="MnLeagueHallOfFame"||bank!="mn_ely_register"||dims!=(11,7)||
        !(0..44).contains(&x)||!(0..28).contains(&y){return false;}
    let rows=[[0;11],[0,0,0,4,0,0,0,4,0,0,0],[0,0,0,4,4,4,4,4,0,0,0],
        [0,0,0,4,4,4,4,4,0,0,0],[0,0,0,4,4,4,4,4,0,0,0],
        [0,0,0,4,4,4,4,4,0,0,0],[0,0,0,0,0,0x5e,0,0,0,0,0]];
    if rows[y as usize/4][x as usize/4]!=raw_block{return false;}
    let phase=y as usize%4*4+x as usize%4;
    let expected=match raw_block {
        0=>5,4=>[68,69,69,70,84,85,85,86,69,70,68,69,85,86,84,85][phase],
        0x5e=>[144,145,146,147,148,149,150,151,208,209,210,211,212,213,214,215][phase],
        _=>return false,
    };
    if raw_glyph!=expected{return false;}
    tile.tileset_id=Arc::from(bank);tile.metatile_id=raw_block;
    tile.subtile_column=x.rem_euclid(4) as u8;tile.subtile_row=y.rem_euclid(4) as u8;
    tile.tile_index=raw_glyph.into();true
}

#[cfg(feature = "voxel-view")]
fn restore_winona_lab_identity(
    map: &str, bank: &str, dims: (u16,u16), x: i32, y: i32,
    raw_block: u16, raw_glyph: u8, tile: &mut VisualTileSource,
) -> bool {
    if map != "MnWinonaFieldStation" || bank != "mn_echo_survey"
        || !matches!(dims, (5,6)|(9,6))
        || x < 0 || y < 0 || x >= i32::from(dims.0)*4 || y >= i32::from(dims.1)*4
    { return false; }
    let raw = VisualTileSource {
        tileset_id: Arc::from(bank),
        metatile_id: raw_block,
        subtile_column: x.rem_euclid(4) as u8,
        subtile_row: y.rem_euclid(4) as u8,
        tile_index: raw_glyph.into(),
    };
    if !crystal_voxel_view::winona_lab_source(map, [x as usize, y as usize], &raw) {
        return false;
    }
    *tile = raw;
    true
}

impl Cache {
    pub(super) fn has_clinic_tray(&self, map: &str) -> bool {
        matches!(self.0.get(map), Some(Some(room)) if room.clinic_tray)
    }

    fn cell(&self, source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> Option<(&Room, &Cell)> {
        if self.0.is_empty() || x < 0 || y < 0 || x >= source.width || y >= source.height {
            return None;
        }
        let room = self.0.get(&source.map.map_name)?.as_ref()?;
        let width = usize::from(source.map.attributes.width);
        let (x, y) = (x as usize / 2, y as usize / 2);
        let index = y * width * 2 + x;
        let live = source.map.blocks.get(y / 2 * width + x / 2)?;
        if let Some(cell) = room.cells.get(index)?.as_ref()
            && (*live == cell.original
                || (room.quarry && mankato_quarry_ink::valid_variant(x / 2, y / 2, *live)))
        {
            return Some((room, cell));
        }
        // Unknown scripted replacements still fall back to the pack.
        Some((room, room.switches.get(&(index, *live))?))
    }

    pub(super) fn furnishing(&self, source: &ResolvedRenderSource<'_>, x: i32, y: i32) -> Option<&'static str> {
        self.cell(source, x, y).map(|(_, cell)| cell.furniture)
    }

    pub(super) fn drawing(
        &self,
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
    ) -> Option<&Drawing> {
        let (room, cell) = self.cell(source, x, y)?;
        room.drawings
            .get(cell.drawings?[y as usize % 2 * 2 + x as usize % 2])
    }

    pub(super) fn classic_drawing(
        &self,
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
    ) -> Option<(&Drawing, bool)> {
        let (room, cell) = self.cell(source, x, y)?;
        let q = y as usize % 2 * 2 + x as usize % 2;
        if q >= 2
            && let Some(overhang) = cell.overhang
        {
            return Some((&room.drawings[overhang[q - 2]], true));
        }
        Some((&room.drawings[cell.classic[q]], false))
    }

    #[cfg(any(test, feature = "voxel-view"))]
    pub(super) fn shape(
        &self,
        source: &ResolvedRenderSource<'_>,
        x: i32,
        y: i32,
        tile: &mut VisualTileSource,
        raw_block: u16,
        raw_glyph: u8,
    ) {
        // The workbenches use the original block address, even if the donor
        // kept its block number. Never re-tag them as the boathouse inventory.
        let map = &source.map;
        // Use the same four-frame visual source as Minnesota's open water.
        // This path is shared by new frames, destination preloads and scrolling.
        #[cfg(feature = "voxel-view")]
        if crystal_voxel_view::league_pool_source(
            &map.map_name,
            &map.attributes.tileset_name,
            [usize::from(map.attributes.width), usize::from(map.attributes.height)],
            [x, y],
            raw_block,
        ) {
            *tile = VisualTileSource {
                tileset_id: Arc::from("mn_live_water"),
                metatile_id: raw_block,
                subtile_column: x.rem_euclid(4) as u8,
                subtile_row: y.rem_euclid(4) as u8,
                tile_index: u16::from(raw_glyph),
            };
            return;
        }
        // Preserve the native shelf positions beneath the painted stock.
        // A walkable replacement or a script-swapped block keeps its live art.
        if x >= 0 && y >= 0 && map.attributes.tileset_name.starts_with("mn_shop_")
            && let Some(tag) = crystal_render_api::timber::storefront::tag(
                &map.map_name,
                &map.attributes.tileset_name,
                [usize::from(map.attributes.width), usize::from(map.attributes.height)],
                raw_block,
                [x as usize / 2, y as usize / 2],
            )
            && let Some(collision) = tileset_collision_tokens(source.tileset, raw_block)
            && collision.get((y as usize / 2 % 2) * 2 + x as usize / 2 % 2)
                .is_some_and(|role| matches!(role.as_str(), "WALL" | "MART_SHELF" | "COUNTER"))
        {
            *tile = VisualTileSource {
                tileset_id: Arc::from(map.attributes.tileset_name.as_str()),
                metatile_id: raw_block,
                subtile_column: x.rem_euclid(4) as u8,
                subtile_row: y.rem_euclid(4) as u8,
                tile_index: tag,
            };
            return;
        }
        // Keep the original plot address on the five Rochester plans. The
        // sheet's projected planter or writing desk would mask the model.
        let fitted_home = map.map_name.starts_with("MnRochester")
            && crystal_render_api::rochester_homes::HOMES.iter().any(|home| {
                map.map_name == home.map
                    && map.attributes.tileset_name == home.bank
                    && source.width == 2 * home.rows[0].len() as i32
                    && source.height == 2 * home.rows.len() as i32
                    && map.blocks.as_slice() == home.blocks
                    && x >= 0 && y >= 0
                    && home.relief(x as usize / 2, y as usize / 2).is_some()
            });
        // The hostel's pantry, check-in desk and stair share the same
        // source band. Keep all four phases of each fitted plot together.
        #[cfg(feature = "voxel-view")]
        let hostel = map.map_name == "MnDuluthHillsideHostel1F"
            && crystal_voxel_view::native_room_fixture(
                &map.map_name,
                &map.attributes.tileset_name,
                [usize::from(map.attributes.width), usize::from(map.attributes.height)],
                [x, y],
                raw_block,
            );
        #[cfg(not(feature = "voxel-view"))]
        let hostel = false;
        if fitted_home || hostel || crystal_core::northstar::workshops::matches_room(
            &map.map_name,
            &map.attributes.tileset_name,
            usize::from(map.attributes.width),
            &map.blocks,
        ) {
            *tile = VisualTileSource {
                tileset_id: Arc::from(map.attributes.tileset_name.as_str()),
                metatile_id: raw_block,
                subtile_column: x.rem_euclid(4) as u8,
                subtile_row: y.rem_euclid(4) as u8,
                tile_index: u16::from(raw_glyph),
            };
            return;
        }
        if source.map.map_name == "MnStPaulUnionDepot"
            && let Some(tag) = depot::Part::tag(raw_block, [x, y])
            && let Some(slot) = depot::BLOCKS.iter().position(|&id| id == raw_block)
            && let Some(Some(room)) = self.0.get(&source.map.map_name)
            && room.depot[slot]
        {
            *tile = VisualTileSource {
                tileset_id: Arc::from("train_station"),
                metatile_id: raw_block,
                subtile_column: (x % 4) as u8,
                subtile_row: (y % 4) as u8,
                tile_index: tag,
            };
            return;
        }
        // Restore the native paintings where the shared donor would
        // discard the canopy's supports or the station's floor finish.
        // Furniture keeps its exact door, seat or planter classification.
        if x >= 0 && y >= 0 && source.map.attributes.tileset_name == "train_station"
            && let Some(stop) = crystal_render_api::station_hall::Station::named(&source.map.map_name)
            && stop.size() == [source.width, source.height]
            && x < source.width && y < source.height
            && ((y < 4
                && crystal_render_api::station_hall::rear(stop).get(x as usize / 4) == Some(&raw_block)
                && crystal_render_api::station_hall::rear_glyph(raw_block, (x % 4) as u8, y as u8)
                    == Some(u16::from(raw_glyph)))
                || (raw_block >= 0x4c
                    && crystal_render_api::station_hall::floor_allowed_at(stop, [x, y])
                    && crystal_render_api::station_hall::floor(
                        stop, raw_block, (x % 4) as u8, (y % 4) as u8, Some(raw_glyph.into()),
                    ).is_some()))
        {
            *tile = VisualTileSource {
                tileset_id: Arc::from("train_station"),
                metatile_id: raw_block,
                subtile_column: (x % 4) as u8,
                subtile_row: (y % 4) as u8,
                tile_index: u16::from(raw_glyph),
            };
            return;
        }
        if let Some(farm) = crystal_render_api::timber::Farm::kitchen(&source.map.map_name) {
            let map = &source.map.attributes;
            if (map.width, map.height) == farm.size()
                && farm.owns(&map.tileset_name, x, y, raw_block)
            {
                *tile = VisualTileSource {
                    tileset_id: Arc::from(map.tileset_name.as_str()),
                    metatile_id: raw_block,
                    subtile_column: x.rem_euclid(4) as u8,
                    subtile_row: y.rem_euclid(4) as u8,
                    tile_index: raw_glyph.into(),
                };
                return;
            }
        }
        #[cfg(feature = "voxel-view")]
        if restore_north_bell_bridge_floor(
            &source.map.map_name,&source.map.attributes.tileset_name,
            (source.map.attributes.width,source.map.attributes.height),x,y,raw_block,raw_glyph,tile
        ){return;}
        #[cfg(feature = "voxel-view")]
        if restore_mn_hall_of_fame_identity(
            &source.map.map_name,&source.map.attributes.tileset_name,
            (source.map.attributes.width,source.map.attributes.height),x,y,raw_block,raw_glyph,tile
        ){return;}
        #[cfg(feature = "voxel-view")]
        if restore_winona_lab_identity(
            &source.map.map_name, &source.map.attributes.tileset_name,
            (source.map.attributes.width,source.map.attributes.height),
            x,y,raw_block,raw_glyph,tile
        ) {return;}
        if restore_champion_gallery_identity(
            &source.map.map_name,&source.map.attributes.tileset_name,
            (source.map.attributes.width,source.map.attributes.height),
            x,y,raw_block,raw_glyph,tile
        ) {return;}
        if restore_duluth_kitchen_relief_identity(
            &source.map.map_name,&source.map.attributes.tileset_name,
            (source.map.attributes.width,source.map.attributes.height),
            x,y,raw_block,raw_glyph,tile
        ){return;}
        if restore_jo_original_relief_identity(
            &source.map.map_name,&source.map.attributes.tileset_name,
            usize::from(source.map.attributes.width),usize::from(source.map.attributes.height),
            &source.map.blocks,x,y,tile
        ) {return;}
        // Jo's new material charts consume only exact native walking
        // plots, never the generic remapped timber donor identities.
        if restore_jo_original_identity(
            &source.map.map_name,&source.map.attributes.tileset_name,
            usize::from(source.map.attributes.width),usize::from(source.map.attributes.height),
            &source.map.blocks,x,y,tile,true
        ) {return;}
        // A painted bookshelf may borrow an unrelated shape, even a planter.
        // Fitted rooms address their original block and all four local phases.
        #[cfg(feature = "voxel-view")]
        // Gate counters can still be on their original block here. Protect
        // their complete four-square runs before the generic sheet remap below.
        if (matches!(source.map.attributes.tileset_name.as_str(), "gate" | "mn_shore_bakery")
            // Keep the live coordinates for paired shelves, lab equipment
            // and windows, even when a painted donor has the same ID.
            || matches!(source.map.map_name.as_str(),
                "MnMinneapolisCommunityLibrary" | "MnDuluthReadingHall1F"
                | "MnDuluthReadingHall2F" | "MnStCloudCampusLibrary" | "MnStPaulCapitolLibrary"
                | "MnRochesterFossilLab" | "MnMankatoPrairieLab" | "MnLeagueLobby")
            || tile.metatile_id != raw_block
            || tile.tileset_id.as_ref() != source.map.attributes.tileset_name)
            && crystal_voxel_view::native_room_fixture(
                &source.map.map_name,
                &source.map.attributes.tileset_name,
                [usize::from(source.map.attributes.width), usize::from(source.map.attributes.height)],
                [x, y],
                raw_block,
            )
        {
            *tile = VisualTileSource {
                tileset_id: Arc::from(source.map.attributes.tileset_name.as_str()),
                metatile_id: raw_block,
                subtile_column: x.rem_euclid(4) as u8,
                subtile_row: y.rem_euclid(4) as u8,
                tile_index: u16::from(raw_glyph),
            };
            if !tile.tileset_id.starts_with("mn_shop_") {
                return;
            }
        }
        if tile.tileset_id.starts_with("mn_shop_")
            && tile.tileset_id.as_ref() == source.map.attributes.tileset_name
            && let Some(Some(room)) = self.0.get(&source.map.map_name)
            && let Some(goods) = room.goods.get(usize::from(raw_block))
            && let Some(item) = goods[usize::from(tile.subtile_row / 2 * 2 + tile.subtile_column / 2)]
        {
            tile.tile_index = item;
        }
        if let Some((room, cell)) = self.cell(source, x, y)
            && cell.drawings.is_some()
            && cell.authored_shape
        {
            if raw_block == cell.original
                && let Some(tag) = cell.fixture
                && crystal_render_api::timber::bay(tag).is_some()
            {
                tile.tileset_id = Arc::from(source.map.attributes.tileset_name.as_str());
                tile.metatile_id = raw_block;
                tile.subtile_column = x.rem_euclid(4) as u8;
                tile.subtile_row = y.rem_euclid(4) as u8;
                tile.tile_index = tag;
                return;
            }
            if let Some(sheet) = &room.sheet {
                tile.tileset_id = Arc::clone(sheet);
                tile.metatile_id = cell.base;
            } else if !tile.tileset_id.starts_with("mn_shop_")
                || tile.tileset_id.as_ref() != source.map.attributes.tileset_name
                || raw_block != cell.original
            {
                // A local shop can project the stock onto the old mart's
                // collision-equivalent shape. Check the actual block here
                // and retain that shape for untagged parts of the shelf.
                return;
            }
            if let Some(fixture) = cell.fixture {
                tile.tile_index = fixture;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Assets, Drawing, Glyph, Image, TilesetArt, plain_plank, plank_edge};
    #[test]
    fn kitchen_restores_exact_split_fixture_and_wall_identity_not_floor_or_warp() {
        use super::restore_duluth_kitchen_relief_identity;
        use crystal_render_api::VisualTileSource;
        let map="MnDuluthCommunityKitchen";
        let bank="mn_home_players_house_duluthcommunitykitchen";
        let dims=(13,6);
        let plan:serde_json::Value=serde_json::from_str(include_str!(
            "../../../crystal-voxel-view/src/mesh/northstar_room_relief/duluth_kitchen.json"
        )).unwrap();
        let donor=|x:i32,y:i32|VisualTileSource{tileset_id:"mn_home_players_house_duluthcommunitykitchen".into(),metatile_id:0x05,subtile_column:(x%4)as u8,subtile_row:(y%4)as u8,tile_index:0x44};
        let mut restored=0;
        for z in 0..12i32{for x in 0..26i32{
            let row=plan["rows"][z as usize].as_str().unwrap();
            let cell=&row[x as usize*3..x as usize*3+3];
            let raw=u16::from_str_radix(&cell[..2],16).unwrap();
            for dy in 0..2{for dx in 0..2{
                let(a,b)=(x*2+dx,z*2+dy);
                let mut tile=donor(a,b);let original=tile.clone();
                let ok=restore_duluth_kitchen_relief_identity(map,bank,dims,a,b,raw,0x7a,&mut tile);
                if matches!(cell.as_bytes()[2],b'W'|b'D'){
                    assert!(ok,"exact source {x},{z} glyph {dx},{dy}");
                    assert_eq!(tile.tileset_id.as_ref(),bank);
                    assert_eq!(tile.metatile_id,raw);assert_eq!(tile.tile_index,0x7a);
                    restored+=1;
                }else{
                    assert!(!ok,"must not own unplanned floor, entrance or changed art");
                    assert_eq!(tile,original);
                }
            }}
        }}
        assert_eq!(restored,480);
        let mut tile=donor(24,12);let unchanged=tile.clone();
        assert!(!restore_duluth_kitchen_relief_identity(map,bank,dims,24,12,0x48,0x44,&mut tile));
        assert_eq!(tile,unchanged);
        assert!(!restore_duluth_kitchen_relief_identity("MnDuluthHillsideHostel1F",bank,dims,24,12,0x49,0x44,&mut tile));
        assert!(!restore_duluth_kitchen_relief_identity(map,"house",dims,24,12,0x49,0x44,&mut tile));
        assert!(!restore_duluth_kitchen_relief_identity(map,bank,(12,6),24,12,0x49,0x44,&mut tile));
        assert!(!restore_duluth_kitchen_relief_identity(map,bank,dims,25,12,0x49,0x44,&mut tile));
        assert!(restore_duluth_kitchen_relief_identity(map,bank,dims,24,12,0x49,0x44,&mut tile));
    }
    #[test]
    fn champion_gallery_restores_only_reviewed_native_wall_and_floor_roles() {
        use super::restore_champion_gallery_identity;
        use crystal_render_api::VisualTileSource;
        let donor=VisualTileSource{tileset_id:"house".into(),metatile_id:0x29,
            subtile_column:0,subtile_row:0,tile_index:9};
        for (x,y,raw) in [(8,4,0),(44,20,0),(24,22,0x10),(0,16,0),(50,30,0),(46,44,0)]{
            let mut restored=donor.clone();
            assert!(restore_champion_gallery_identity("MnLeagueChampion","mn_echo_champion",(13,12),x,y,raw,88,&mut restored));
            assert_eq!(restored.tileset_id.as_ref(),"mn_echo_champion");
            assert_eq!((restored.metatile_id,restored.tile_index),(raw,88));
            assert_eq!((restored.subtile_column,restored.subtile_row),((x%4) as u8,(y%4) as u8));
        }
        for (x,y,raw) in [(24,0,0x0a),(24,0,0x0b),(24,44,0x08),(24,44,0),(4,16,0),(24,22,0),(8,4,0x10),(8,30,0)]{
            let mut unchanged=donor.clone();
            assert!(!restore_champion_gallery_identity("MnLeagueChampion","mn_echo_champion",(13,12),x,y,raw,88,&mut unchanged));
            assert_eq!(unchanged,donor);
        }
    }
    #[cfg(feature = "voxel-view")]
    #[test]
    fn winona_floor_repaint_donor_is_restored_before_live_and_preload_meshes() {
        use super::restore_winona_lab_identity;
        use crystal_render_api::VisualTileSource;
        // Exact hosted repaint binding: raw block 0x53 projects to old
        // donor 0x45. Preserve the actual blue floor glyph 214 instead.
        let donor=VisualTileSource {
            tileset_id:"mn_echo_survey".into(),metatile_id:0x45,
            subtile_column:0,subtile_row:0,tile_index:16,
        };
        let map="MnWinonaFieldStation";
        let bank="mn_echo_survey";
        let mut tile=donor.clone();
        assert!(restore_winona_lab_identity(map,bank,(9,6),16,16,0x53,214,&mut tile));
        assert_eq!((tile.metatile_id,tile.tile_index),(0x53,214));
        assert!(restore_winona_lab_identity(map,bank,(9,6),20,12,1,16,&mut tile));
        assert_eq!((tile.metatile_id,tile.tile_index),(1,16));
        // Authentic instrument, window and runner drawings also survive repaint.
        for (x,y,id,glyph) in [(12,12,0x5b,175), (8,0,0x4e,238), (16,8,0x62,105)] {
            assert!(restore_winona_lab_identity(map,bank,(9,6),x,y,id,glyph,&mut tile));
            assert_eq!((tile.metatile_id,tile.tile_index),(id,u16::from(glyph)));
        }
        let restored=tile.clone();
        assert!(!restore_winona_lab_identity(map,bank,(9,6),8,12,0x5b,175,&mut tile));
        assert!(!restore_winona_lab_identity(map,bank,(9,6),12,12,0x5b,174,&mut tile));
        assert!(!restore_winona_lab_identity(map,bank,(9,6),16,16,0x53,213,&mut tile));
        assert!(!restore_winona_lab_identity(map,bank,(9,6),36,12,1,16,&mut tile));
        assert!(!restore_winona_lab_identity("Other",bank,(9,6),20,12,1,16,&mut tile));
        assert_eq!(tile,restored);
    }
    #[cfg(feature="voxel-view")]
    #[test]
    fn winona_annex_fixture_raw_wall_identity_preserves_only_exact_installed_lots() {
        use super::restore_winona_lab_identity;
        use crystal_render_api::VisualTileSource;
        let donor=VisualTileSource{tileset_id:"house".into(),metatile_id:0x41,subtile_column:0,subtile_row:0,tile_index:16};
        for (x,y) in [(20,0),(23,3),(24,0),(28,0),(32,0),(24,8),(27,11)] {
            let mut t=donor.clone();
            assert!(restore_winona_lab_identity("MnWinonaFieldStation","mn_echo_survey",(9,6),x,y,0,0,&mut t));
            assert_eq!((t.metatile_id,t.tile_index),(0,0));
            assert_eq!((t.subtile_column,t.subtile_row),((x%4)as u8,(y%4)as u8));
        }
        for (x,y,b,g) in [(20,4,0,0),(20,20,0,0),(24,8,0,1),(24,8,2,0),(19,0,0,0)] {
            let mut t=donor.clone();
            assert!(!restore_winona_lab_identity("MnWinonaFieldStation","mn_echo_survey",(9,6),x,y,b,g,&mut t));
            assert_eq!(t,donor);
        }
    }
    #[test]
    fn jo_shape_restores_exact_installed_blocked_identity_not_floor_or_changed_source() {
        use super::restore_jo_original_relief_identity;
        use crystal_render_api::VisualTileSource;
        let map="MnMinneapolisDispatcherHouse";
        let bank="mn_home_traditional_house_minneapolisdispatcherhouse";
        // Actual failure receipt: visual donor 08, live split 40, at (6,0).
        let mut source=VisualTileSource {
            tileset_id:"mn_home_traditional_house_minneapolisdispatcherhouse_timber".into(),
            metatile_id:0x08,subtile_column:0,subtile_row:0,tile_index:98,
        };
        let mut blocks=[0u16;28];blocks[3]=0x40;
        assert!(restore_jo_original_relief_identity(map,bank,7,4,&blocks,12,0,&mut source));
        assert_eq!(source.tileset_id.as_ref(),bank);
        assert_eq!(source.metatile_id,0x40);
        assert_eq!(source.tile_index,98,"keep the actual donor artwork");
        assert!(!restore_jo_original_relief_identity("MnMinneapolisDispatchOffice",bank,7,4,&blocks,12,0,&mut source));
        assert!(!restore_jo_original_relief_identity(map,"traditional_house",7,4,&blocks,12,0,&mut source));
        blocks[3]=0x08;
        assert!(!restore_jo_original_relief_identity(map,bank,7,4,&blocks,12,0,&mut source));
        blocks[3]=0x40;source.subtile_column=1;
        assert!(!restore_jo_original_relief_identity(map,bank,7,4,&blocks,12,0,&mut source));
        source.subtile_column=0;blocks[7]=0x1b;
        assert!(!restore_jo_original_relief_identity(map,bank,7,4,&blocks,0,4,&mut source));
        assert!(super::restore_jo_original_identity(map,bank,7,4,&blocks,0,4,&mut source,true));
        assert_eq!(source.metatile_id,0x1b);
        assert!(!super::restore_jo_original_identity(map,bank,7,4,&blocks,0,4,&mut source,false));
        blocks[7]=0x20;
        assert!(!super::restore_jo_original_identity(map,bank,7,4,&blocks,0,4,&mut source,true));
    }


    #[test]
    fn plank_joint_only_crosses_exposed_matching_floor() {
        let mut tile = Glyph {
            indices: [1; 64],
            colors: [31, 27, 21, 31, 26, 20, 29, 24, 18, 26, 19, 14],
        };
        tile.indices[56..].fill(2);
        let plank = plain_plank(&[tile; 4]).expect("plain floorboard");
        tile.colors[6..9].copy_from_slice(&[23, 14, 10]);
        tile.indices[56..].fill(1);
        tile.indices[19..25].fill(3);
        let mut legs = [tile; 4];
        assert!(plain_plank(&legs).is_none());
        assert_eq!(plank_edge(&legs, &plank), Some([239, 198, 148]));
        legs[3].indices[58] = 3;
        assert!(plank_edge(&legs, &plank).is_none());
        legs[3].indices[58] = 1;
        legs[2].colors[4] -= 1;
        assert!(plank_edge(&legs, &plank).is_none());
    }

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
        let tile = Drawing::new(glyph, None, &art, 0, &mut images);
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
        let cached = Drawing::new(glyph, None, &art, 0, &mut images);
        assert_eq!(cached.texture, art.tile_handles[0]);
        assert_eq!(cached.priority, art.priority_tile_handles[0]);
    }
}
