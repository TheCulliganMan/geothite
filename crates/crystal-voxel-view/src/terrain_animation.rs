//! Authenticated sparse texture phases and selected prop poses; terrain stays cached.
use super::*;
use bevy::asset::AssetId;
use crystal_render_api::{TileEdits, VisualTileAnimationFrame};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    None,
    Atlas,
    Geometry,
}

/// A terrain publication validates the whole batch before writing. The water
/// pass can also run on its own and accepts each available swatch independently.
#[derive(Clone, Copy)]
enum Scope<'a> {
    Terrain(&'a VisualTileAnimationFrame, &'a [[usize; 2]]),
    Water(&'a VisualTileAnimationFrame),
    // The terrain overlap proof already admitted this complete grid. Its
    // coordinates can be in the connected map's basis, unlike sparse edits.
    Window(&'a VisualWorldFrame),
}

struct Swatch {
    tile: usize,
    pixels: [u8; 256],
}

#[derive(Default)]
pub(super) struct AtlasUpdates {
    slots: Vec<(usize, usize)>,
    swatches: Vec<Swatch>,
    by_texture: HashMap<AssetId<Image>, Option<usize>>,
}

impl AtlasUpdates {
    /// Rebase an authenticated source window onto the retained atlas. Commit
    /// the revision only after every changed image and the atlas are valid.
    pub(super) fn rebase(
        &mut self,
        built: &mut VisualWorldFrame,
        live: &VisualWorldFrame,
        images: &mut Assets<Image>,
    ) -> Result<bool, ()> {
        let _trace = crate::loading_trace::span("region.rebase_atlas", || serde_json::json!({}));
        let change = self.refresh(built, Scope::Window(live), images, None)?;
        built.terrain_revision = live.terrain_revision;
        Ok(change == Change::Geometry)
    }

    pub(super) fn refresh_water(
        &mut self,
        built: &mut VisualWorldFrame,
        live: &VisualTileAnimationFrame,
        images: &mut Assets<Image>,
        edits: Option<&mut Messages<TileEdits>>,
    ) {
        // An absent/invalid atlas cannot be repaired by the optical pass.
        let _ = self.refresh(built, Scope::Water(live), images, edits);
    }

    fn refresh(
        &mut self,
        built: &mut VisualWorldFrame,
        scope: Scope<'_>,
        images: &mut Assets<Image>,
        edits: Option<&mut Messages<TileEdits>>,
    ) -> Result<Change, ()> {
        let (tiles, delta) = match scope {
            Scope::Window(live) => {
                let shift = built.connected_source_shift(live).unwrap_or(IVec2::ZERO);
                (&live.tiles, live.grid_origin - built.grid_origin - shift)
            }
            Scope::Terrain(live, _) | Scope::Water(live) => {
                if built.map_id != live.map_id {
                    return Ok(Change::None);
                }
                (&live.tiles, live.grid_origin - built.grid_origin)
            }
        };
        let width = built.grid_size.x as usize;
        let height = built.grid_size.y as usize;
        if !matches!(scope, Scope::Water(_))
            && width.checked_mul(height) != Some(built.tiles.len())
        {
            return Err(());
        }
        self.slots.clear();
        self.swatches.clear();
        self.by_texture.clear();
        let mut geometry_changed = false;
        let mut previous = None;
        for (tile_index, tile) in tiles.iter().enumerate() {
            let slot = IVec2::new(tile.column as i32, tile.row as i32) + delta;
            let [x, y] = [slot.x as usize, slot.y as usize];
            if x >= width || y >= height {
                continue;
            }
            let index = y * width + x;
            let Some(old) = built.tiles.get(index) else {
                continue;
            };
            // The water pass normally follows terrain animation. Confirm
            // matching handles before any source, family or shape lookup.
            if old.texture == tile.texture {
                continue;
            }
            if !matches!(scope, Scope::Window(_))
                && (old.source != tile.source || old.animation_frames != tile.animation_frames)
            {
                continue;
            }
            match scope {
                Scope::Window(live) => {
                    geometry_changed |= crate::flower::flower_shape(&tile.source).is_some()
                        || mesh::animated_pillar_source(&live.map_id, &tile.source);
                }
                Scope::Terrain(_, selected) => {
                    if !old
                        .animation_frames
                        .as_ref()
                        .is_some_and(|family| family.contains(&tile.texture))
                    {
                        continue;
                    }
                    geometry_changed |= !selected.is_empty()
                        && mesh::animated_pillar_source(&built.map_id, &tile.source)
                        && selected
                            .iter()
                            .any(|&[a, b]| x >= a && x - a < 4 && y >= b && y - b < 6);
                }
                Scope::Water(live) if cave_water::role_for_map(tile, &live.map_id) == [0, 0] => continue,
                Scope::Water(_) => {}
            }

            // Most adjacent water slots share a single handle. Snapshot once
            // per image before any atlas mutation, without retaining handles.
            let id = tile.texture.id();
            let sample = match previous {
                Some((last, sample)) if last == id => sample,
                _ => {
                    let sample = *self.by_texture.entry(id).or_insert_with(|| {
                        let source = images.get(id)?;
                        if source.width() != 8 || source.height() != 8 {
                            return None;
                        }
                        let pixels = source.data.as_deref()?.try_into().ok()?;
                        let sample = self.swatches.len();
                        self.swatches.push(Swatch {
                            tile: tile_index,
                            pixels,
                        });
                        Some(sample)
                    });
                    previous = Some((id, sample));
                    sample
                }
            };
            if let Some(sample) = sample {
                self.slots.push((index, sample));
            } else if !matches!(scope, Scope::Water(_)) {
                return Err(());
            }
        }
        if self.slots.is_empty() {
            return Ok(Change::None);
        }
        let mut atlas = images.get_mut(&built.map_texture).ok_or(())?;
        if atlas.width() != built.grid_size.x * 8
            || atlas.height() != built.grid_size.y * 8
            || atlas
                .data
                .as_ref()
                .is_none_or(|pixels| pixels.len() != width * height * 256)
        {
            return Err(());
        }
        let pixels = atlas.data.as_mut().expect("validated atlas pixels");
        let mut patch = edits.as_ref().map(|_| TileEdits::new(built.map_texture.id(), built.grid_size));
        for &(index, sample) in &self.slots {
            let swatch = &self.swatches[sample];
            if let Some(patch) = &mut patch {
                patch.include((index % width) as u32, (index / width) as u32);
            }
            let x = index % width * 8;
            let y = index / width * 8;
            for row in 0..8 {
                let start = ((y + row) * width * 8 + x) * 4;
                pixels[start..start + 32].copy_from_slice(&swatch.pixels[row * 32..row * 32 + 32]);
            }
            built.tiles[index]
                .texture
                .clone_from(&tiles[swatch.tile].texture);
        }
        if let (Some(edits), Some(patch)) = (edits, patch) {
            edits.write(patch);
        }
        Ok(if geometry_changed {
            Change::Geometry
        } else {
            Change::Atlas
        })
    }
}

#[cfg(test)]
fn refresh(
    built: &mut VisualWorldFrame,
    live: &VisualTileAnimationFrame,
    selected: &[[usize; 2]],
    images: &mut Assets<Image>,
) -> Result<Change, ()> {
    AtlasUpdates::default().refresh(built, Scope::Terrain(live, selected), images, None)
}
fn update_domain(meshes: &mut Assets<Mesh>, cached: &mut Option<Handle<Mesh>>, next: Mesh) {
    // Keep an empty domain empty without repeatedly uploading it. A domain
    // that was previously populated still receives its clearing revision.
    if next.count_vertices() == 0
        && !cached
            .as_ref()
            .and_then(|h| meshes.get(h))
            .is_some_and(|m| m.count_vertices() > 0)
    {
        return;
    }
    update_mesh_asset(meshes, cached, retain_animated_mesh_cpu(next));
}

pub(super) fn sync(
    frame: Res<VisualWorldFrame>,
    phases: Option<Res<VisualTileAnimationFrame>>,
    mut status: ResMut<VoxelViewStatus>,
    mut cache: ResMut<TerrainRevisionCache>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<VoxelMaterial>>,
    mut applied: Local<Option<(Option<TerrainCacheKey>, AssetId<Image>)>>,
    mut atlas_updates: Local<AtlasUpdates>,
    mut edits: Option<ResMut<Messages<TileEdits>>>,
) {
    // Keep the retained scene's atlas and door phases with its terrain.
    if status.scene_held {
        return;
    }
    if !status.active || !frame.active || status.progressive {
        *applied = None;
        return;
    }
    let train_open = cache
        .built_train_doors
        .then(|| mesh::station_train_door_openness(&frame));
    let train_changed = train_open.map(f32::to_bits) != cache.built_train_open;
    let Some(atlas) = cache
        .built_frame
        .as_ref()
        .map(|built| built.map_texture.id())
    else {
        return;
    };
    let next = (cache.key.clone(), atlas);
    let refresh_needed = applied.as_ref() != Some(&next)
        || phases.as_ref().is_some_and(|phases| phases.is_changed());
    if !refresh_needed && !train_changed {
        return;
    }
    let _trace = crate::loading_trace::span("region.animate_atlas", || serde_json::json!({}));
    let cache = &mut *cache;
    let selected = &cache.built_animated_pillars;
    let Some(built) = cache.built_frame.as_mut() else {
        return;
    };
    if built.map_id != frame.map_id {
        *applied = None;
        return;
    }
    let change = if let Some(phases) = phases
        .as_deref()
        .filter(|p| refresh_needed && p.map_id == frame.map_id && !p.tiles.is_empty())
    {
        match atlas_updates.refresh(
            built,
            Scope::Terrain(phases, selected),
            &mut images,
            edits.as_deref_mut(),
        ) {
            Ok(change) => change,
            Err(()) => {
                status.active = false;
                status.inactive_reason = Some("terrain animation: SourceTextureUnavailable".into());
                return;
            }
        }
    } else {
        Change::None
    };
    if change == Change::None && !train_changed {
        *applied = Some(next);
        return;
    }
    if change == Change::Geometry || train_changed {
        let (textured, solid) =
            match mesh::build_animated_scene(built, &images, selected, train_open) {
                Ok(meshes) => meshes,
                Err(error) => {
                    status.active = false;
                    status.inactive_reason = Some(format!("terrain animation: {error:?}"));
                    return;
                }
            };
        cache.built_animated_bounds = [textured.get_aabb(), solid.get_aabb()];
        update_domain(&mut meshes, &mut cache.animated_textured_mesh, textured);
        update_domain(&mut meshes, &mut cache.animated_solid_mesh, solid);
        cache.built_train_open = train_open.map(f32::to_bits);
    }
    *applied = Some(next);
    if change == Change::None {
        return;
    }
    // Standard atlas uploads replace their GPU texture. Streamed atlases keep
    // the existing view/bindings, so touching all cloned materials is wasted
    // extraction and bind-group preparation on every animation phase.
    let atlas = cache.built_frame.as_ref().unwrap().map_texture.clone();
    if images
        .get(&atlas)
        .is_some_and(crystal_render_api::is_streamed_image)
    {
        return;
    }
    let users: Vec<_> = materials
        .iter()
        .filter_map(|(id, m)| (m.base.base_color_texture.as_ref() == Some(&atlas)).then_some(id))
        .collect();
    for id in users {
        if let Some(material) = materials.get_mut(id) {
            // Bevy 0.20's AssetMut is lazy: obtaining it alone does not emit
            // Modified. Standard-image replacement really needs a rebind.
            let _ = material.into_inner();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        asset::RenderAssetUsages,
        mesh::VertexAttributeValues,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    use crystal_render_api::{VisualTile, VisualTileSource};
    fn image(width: u32, height: u32, color: [u8; 4]) -> Image {
        Image::new_fill(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &color,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    }
    fn fixture() -> (VisualWorldFrame, Assets<Image>) {
        let mut images = Assets::default();
        let handles: Vec<_> = (0..5)
            .map(|n| images.add(image(8, 8, [n * 30, 80, 100, 255])))
            .collect();
        let family: std::sync::Arc<[Handle<Image>]> =
            [0, 1, 2, 3, 4, 3, 2, 1].map(|i| handles[i].clone()).into();
        let drawing = [
            [0x2d, 0x2e, 0x2e, 0x2f],
            [0x3d, 0x3e, 0x3e, 0x3f],
            [0x3c, 0x3e, 1, 0x2c],
            [0x4d, 0x4e, 0x4e, 0x4f],
            [0x4d, 0x4e, 0x4e, 0x4f],
            [0x5d, 0x5e, 0x5e, 0x5f],
        ];
        let tiles = (0..24)
            .map(|i| {
                let x = i % 4;
                let y = i / 4;
                let tile = drawing[y][x];
                VisualTile {
                    column: x as u32,
                    row: y as u32,
                    priority: false,
                    texture: handles[2].clone(),
                    animation_frames: matches!(
                        tile,
                        0x2d | 0x2f | 0x3d | 0x3f | 0x3c | 0x2c | 0x4d | 0x4f | 0x5d | 0x5f
                    )
                    .then(|| family.clone()),
                    source: VisualTileSource {
                        tileset_id: "tower".into(),
                        metatile_id: match (x < 2, y < 4) {
                            (true, true) => 0x10,
                            (false, true) => 0x11,
                            (true, false) => 0x14,
                            (false, false) => 0x15,
                        },
                        subtile_column: ((x + 2) % 4) as u8,
                        subtile_row: (y % 4) as u8,
                        tile_index: tile,
                    },
                }
            })
            .collect();
        let frame = VisualWorldFrame {
            active: true,
            map_id: "SproutTower3F".into(),
            terrain_revision: 71,
            tile_size: Vec2::splat(8.),
            grid_size: UVec2::new(4, 6),
            viewport_size: Vec2::new(32., 48.),
            map_texture: images.add(image(32, 48, [50, 80, 100, 255])),
            tiles,
            ..Default::default()
        };
        (frame, images)
    }
    fn phases(frame: &VisualWorldFrame) -> VisualTileAnimationFrame {
        VisualTileAnimationFrame {
            map_id: frame.map_id.clone(),
            grid_origin: frame.grid_origin,
            tiles: frame
                .tiles
                .iter()
                .filter(|t| t.animation_frames.is_some())
                .cloned()
                .map(|mut t| {
                    t.texture = t.animation_frames.as_ref().unwrap()[4].clone();
                    t
                })
                .collect(),
        }
    }
    fn positions(mesh: &Mesh) -> Vec<[f32; 3]> {
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("position attribute")
        };
        p.clone()
    }
    #[test]
    fn window_rebase_samples_a_shared_texture_once_and_commits_atomically() {
        let (mut built, mut images) = fixture();
        let mut live = built.clone();
        live.terrain_revision += 1;
        let shared = images.add(image(8, 8, [7, 8, 9, 255]));
        for tile in &mut live.tiles {
            tile.texture = shared.clone();
        }
        let mut updates = AtlasUpdates::default();
        let old = images.get(&built.map_texture).unwrap().data.clone();
        live.tiles.last_mut().unwrap().texture = images.add(image(4, 8, [0; 4]));
        assert!(updates.rebase(&mut built, &live, &mut images).is_err());
        assert_ne!(built.terrain_revision, live.terrain_revision);
        assert_eq!(images.get(&built.map_texture).unwrap().data, old);
        assert!(built.tiles.iter().all(|tile| tile.texture != shared));

        live.tiles.last_mut().unwrap().texture = shared.clone();
        updates.rebase(&mut built, &live, &mut images).expect("complete window");
        assert_eq!(updates.swatches.len(), 1);
        assert_eq!(updates.slots.len(), live.tiles.len());
        assert_eq!(built.terrain_revision, live.terrain_revision);
        assert!(built.tiles.iter().all(|tile| tile.texture == shared));
    }

    #[test]
    fn flower_texture_phases_do_not_remove_blooms_or_rebuild_geometry() {
        let (mut frame, mut images) = fixture();
        frame.map_id = "Route35".into();
        for tile in &mut frame.tiles {
            tile.source.tileset_id = "johto".into();
            tile.source.tile_index = 3;
        }
        let live = phases(&frame);
        assert_eq!(
            refresh(&mut frame, &live, &[], &mut images),
            Ok(Change::Atlas)
        );
        assert!(
            frame
                .tiles
                .iter()
                .all(|tile| crate::flower::flower_shape(&tile.source).is_some())
        );
    }

    #[test]
    fn sparse_pillar_phase_moves_selected_mesh_with_stable_revision_handles_and_footing() {
        let (frame, mut images) = fixture();
        let live = phases(&frame);
        let original_atlas = images.get(&frame.map_texture).unwrap().data.clone();
        let original_handle = frame.map_texture.clone();
        let mut built = frame.clone();
        built.map_texture = images.add(images.get(&frame.map_texture).unwrap().clone());
        let (textured, solid) = mesh::build_animated_flowers(&built, &images, &[[0, 0]]).unwrap();
        let before = positions(&textured);
        let indices = textured.indices().unwrap().clone();
        let mut meshes = Assets::<Mesh>::default();
        let texture_handle = meshes.add(textured);
        let solid_handle = meshes.add(solid);
        let key = TerrainCacheKey::from_frame(&frame);
        let mut app = App::new();
        app.insert_resource(images)
            .insert_resource(meshes)
            .insert_resource(Assets::<VoxelMaterial>::default())
            .insert_resource(frame.clone())
            .insert_resource(live)
            .insert_resource(VoxelViewStatus {
                active: true,
                terrain_builds: 7,
                ..Default::default()
            })
            .insert_resource(TerrainRevisionCache {
                built_frame: Some(built),
                built_animated_pillars: vec![[0, 0]],
                animated_textured_mesh: Some(texture_handle.clone()),
                animated_solid_mesh: Some(solid_handle.clone()),
                built_footing_heights: vec![5.; 24],
                key: Some(key.clone()),
                ..Default::default()
            })
            .add_systems(Update, sync);
        app.update();
        let cache = app.world().resource::<TerrainRevisionCache>();
        assert_eq!(cache.key, Some(key));
        assert_eq!(cache.built_frame.as_ref().unwrap().terrain_revision, 71);
        assert_eq!(cache.built_footing_heights, vec![5.; 24]);
        assert_eq!(cache.animated_textured_mesh, Some(texture_handle.clone()));
        assert_eq!(cache.animated_solid_mesh, Some(solid_handle));
        assert_eq!(app.world().resource::<VoxelViewStatus>().terrain_builds, 7);
        assert!(app.world().resource::<VoxelViewStatus>().active);
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&original_handle)
                .unwrap()
                .data,
            original_atlas,
            "publisher atlas is immutable to retained animation"
        );
        let meshes = app.world().resource::<Assets<Mesh>>();
        let changed = meshes.get(&texture_handle).unwrap();
        let after = positions(changed);
        assert_eq!(changed.indices().unwrap(), &indices);
        assert_eq!(before.len(), after.len());
        assert!(before.iter().zip(&after).any(|(a, b)| a != b));
        for (a, b) in before.iter().zip(&after).filter(|(a, _)| a[1] == 0.) {
            assert_eq!(a, b, "foot stays planted");
        }
        let once = after;
        app.update();
        assert_eq!(
            positions(
                app.world()
                    .resource::<Assets<Mesh>>()
                    .get(&texture_handle)
                    .unwrap()
            ),
            once,
            "idle phase is retained"
        );
    }
    #[test]
    fn sparse_pillar_phases_reject_unselected_stale_forged_and_cross_map_art_and_align_retained_slots()
     {
        let (frame, mut images) = fixture();
        let good = phases(&frame);
        for mode in 0..5 {
            let mut built = frame.clone();
            let mut live = good.clone();
            let selected = if mode == 0 { vec![] } else { vec![[0, 0]] };
            match mode {
                1 => live.map_id = "SproutTower2F".into(),
                2 => {
                    for t in &mut live.tiles {
                        t.source.tile_index ^= 0x80
                    }
                }
                3 => {
                    for t in &mut live.tiles {
                        t.animation_frames = None
                    }
                }
                4 => {
                    let forged = images.add(image(8, 8, [1, 2, 3, 255]));
                    for t in &mut live.tiles {
                        t.texture = forged.clone();
                    }
                }
                _ => {}
            }
            assert_eq!(
                refresh(&mut built, &live, &selected, &mut images),
                Ok(if mode == 0 {
                    Change::Atlas
                } else {
                    Change::None
                })
            );
            if mode != 0 {
                assert_eq!(built.tiles, frame.tiles);
            }
        }
        let mut built = frame.clone();
        let mut tile = good
            .tiles
            .iter()
            .find(|t| t.column == 3 && t.row == 3)
            .unwrap()
            .clone();
        tile.column = 2;
        let handle = tile.texture.clone();
        let shifted = VisualTileAnimationFrame {
            grid_origin: IVec2::new(1, 0),
            tiles: vec![tile],
            ..good
        };
        assert_eq!(
            refresh(&mut built, &shifted, &[[0, 0]], &mut images),
            Ok(Change::Geometry)
        );
        assert_eq!(built.tiles[15].texture, handle);
        assert_eq!(built.tiles[14].texture, frame.tiles[14].texture);
        assert_eq!(built.terrain_revision, frame.terrain_revision);
    }
    #[test]
    fn sparse_pillar_invalid_authenticated_image_reports_failure_without_an_atlas_or_mesh_fallback()
    {
        let (mut built, mut images) = fixture();
        let bad = images.add(image(16, 8, [1, 2, 3, 255]));
        built.tiles[0].animation_frames =
            Some(vec![built.tiles[0].texture.clone(), bad.clone()].into());
        let original_texture = built.tiles[0].texture.clone();
        let before = images.get(&built.map_texture).unwrap().data.clone();
        let mut tile = built.tiles[0].clone();
        tile.texture = bad;
        let phases = VisualTileAnimationFrame {
            map_id: built.map_id.clone(),
            grid_origin: built.grid_origin,
            tiles: vec![tile],
        };
        let original_atlas = built.map_texture.clone();
        let mut app = App::new();
        app.insert_resource(images)
            .insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<VoxelMaterial>::default())
            .insert_resource(built.clone())
            .insert_resource(phases)
            .insert_resource(VoxelViewStatus {
                active: true,
                ..Default::default()
            })
            .insert_resource(TerrainRevisionCache {
                built_frame: Some(built),
                built_animated_pillars: vec![[0, 0]],
                built_footing_heights: vec![7.; 24],
                ..Default::default()
            })
            .add_systems(Update, sync);
        app.update();
        let status = app.world().resource::<VoxelViewStatus>();
        assert!(!status.active);
        assert!(
            status
                .inactive_reason
                .as_ref()
                .unwrap()
                .contains("SourceTextureUnavailable")
        );
        let cache = app.world().resource::<TerrainRevisionCache>();
        assert_eq!(
            cache.built_frame.as_ref().unwrap().tiles[0].texture,
            original_texture
        );
        assert_eq!(cache.built_footing_heights, vec![7.; 24]);
        assert!(cache.animated_textured_mesh.is_none());
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&original_atlas)
                .unwrap()
                .data,
            before
        );
    }
    #[test]
    fn sparse_pillar_and_water_lava_phases_keep_static_mesh_and_source_atlas_while_repainting_retained_slots()
     {
        for (map, tileset, tile_index) in [
            ("CeruleanGym", "port", 0x14),
            ("BlackthornGym1F", "cave", 0x5b),
        ] {
            let (mut frame, mut images) = fixture();
            frame.map_id = map.into();
            for tile in &mut frame.tiles {
                tile.source.tileset_id = tileset.into();
                tile.source.tile_index = tile_index;
            }
            let phase = phases(&frame);
            let source_handle = frame.map_texture.clone();
            let source_pixels = images.get(&source_handle).unwrap().data.clone();
            let mut built = frame.clone();
            built.map_texture = images.add(images.get(&source_handle).unwrap().clone());
            let retained = built.map_texture.clone();
            let key = TerrainCacheKey::from_frame(&frame);
            let mut meshes = Assets::<Mesh>::default();
            let geometry = Mesh::from(Cuboid::new(2., 3., 4.));
            let before = positions(&geometry);
            let static_handle = meshes.add(geometry);
            let mut materials = Assets::<VoxelMaterial>::default();
            let material = materials.add(textured_terrain_material(retained.clone()));
            let mut app = App::new();
            app.insert_resource(frame)
                .insert_resource(phase)
                .insert_resource(images)
                .insert_resource(meshes)
                .insert_resource(materials)
                .insert_resource(VoxelViewStatus {
                    active: true,
                    terrain_builds: 5,
                    ..Default::default()
                })
                .insert_resource(TerrainRevisionCache {
                    built_frame: Some(built),
                    key: Some(key.clone()),
                    built_footing_heights: vec![9.; 24],
                    textured_material: Some(material.clone()),
                    ..Default::default()
                })
                .add_systems(Update, sync);
            app.update();
            let cache = app.world().resource::<TerrainRevisionCache>();
            assert_eq!(cache.key, Some(key));
            assert_eq!(cache.built_footing_heights, vec![9.; 24]);
            assert!(cache.animated_textured_mesh.is_none() && cache.animated_solid_mesh.is_none());
            let images = app.world().resource::<Assets<Image>>();
            assert_eq!(images.get(&source_handle).unwrap().data, source_pixels);
            assert_eq!(
                &images.get(&retained).unwrap().data.as_ref().unwrap()[..4],
                &[120, 80, 100, 255]
            );
            assert_eq!(
                positions(
                    app.world()
                        .resource::<Assets<Mesh>>()
                        .get(&static_handle)
                        .unwrap()
                ),
                before
            );
            assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
            assert_eq!(
                app.world()
                    .resource::<Assets<VoxelMaterial>>()
                    .get(&material)
                    .unwrap()
                    .base
                    .base_color_texture,
                Some(retained)
            );
            assert_eq!(app.world().resource::<VoxelViewStatus>().terrain_builds, 5);
            assert!(app.world().resource::<VoxelViewStatus>().active);
        }
    }
    #[test]
    fn retained_phase_is_applied_to_a_replacement_atlas_without_new_input() {
        let (frame, images) = fixture();
        let phase = phases(&frame);
        let mut app = App::new();
        app.insert_resource(frame.clone())
            .insert_resource(images)
            .init_resource::<Assets<VoxelMaterial>>()
            .init_resource::<Assets<Mesh>>()
            .insert_resource(phase)
            .insert_resource(VoxelViewStatus {
                active: true,
                ..default()
            })
            .insert_resource(TerrainRevisionCache {
                built_frame: Some(frame.clone()),
                ..default()
            })
            .add_systems(Update, sync);
        app.update();
        app.update(); // A retained phase needs no repeated atlas scan.
        let changed = app
            .world()
            .get_resource_ref::<VisualTileAnimationFrame>()
            .unwrap()
            .last_changed();
        let next =
            app.world_mut()
                .resource_mut::<Assets<Image>>()
                .add(image(32, 48, [50, 80, 100, 255]));
        let mut rebuilt = frame;
        rebuilt.map_texture = next.clone();
        app.world_mut()
            .resource_mut::<TerrainRevisionCache>()
            .built_frame = Some(rebuilt);
        app.update();
        assert_eq!(
            app.world()
                .get_resource_ref::<VisualTileAnimationFrame>()
                .unwrap()
                .last_changed(),
            changed
        );
        assert_eq!(
            &app.world()
                .resource::<Assets<Image>>()
                .get(&next)
                .unwrap()
                .data
                .as_ref()
                .unwrap()[..4],
            &[120, 80, 100, 255],
            "new terrain must receive the retained authenticated phase"
        );
        // Source clocks keep running while 3D is inactive. Re-entry must
        // consume a phase published during that interval, even on an idle tick.
        app.world_mut().resource_mut::<VoxelViewStatus>().active = false;
        for tile in &mut app
            .world_mut()
            .resource_mut::<VisualTileAnimationFrame>()
            .tiles
        {
            tile.texture = tile.animation_frames.as_ref().unwrap()[1].clone();
        }
        app.update();
        app.world_mut().resource_mut::<VoxelViewStatus>().active = true;
        app.update();
        assert_eq!(
            &app.world()
                .resource::<Assets<Image>>()
                .get(&next)
                .unwrap()
                .data
                .as_ref()
                .unwrap()[..4],
            &[30, 80, 100, 255],
            "re-entering 3D must catch up with the source clock"
        );
    }

    #[test]
    fn sparse_water_writes_once_in_either_order_and_rebinds_a_replacement_mask() {
        let render = |terrain_first: bool| {
            let (mut frame, mut images) = fixture();
            frame.map_id = "MnMinneapolis".into();
            for tile in &mut frame.tiles {
                tile.source.tileset_id = "johto".into();
                tile.source.metatile_id = 0x35;
                tile.source.tile_index = if tile.animation_frames.is_some() {
                    0x14
                } else {
                    0x05
                };
            }
            let atlas = frame.map_texture.clone();
            crystal_render_api::stream_composed_image(&mut images.get_mut(&atlas).expect("atlas"));
            let initial = cave_water::mask(&frame).expect("authenticated water");
            let first = images.add(initial.clone());
            let replacement = images.add(initial);
            let mut material = textured_terrain_material(atlas.clone());
            material.extension.water_mask = Some(first.clone());
            material.extension.water_enabled = cave_water::registration(&frame);
            let mut materials = Assets::<VoxelMaterial>::default();
            let handle = materials.add(material);
            let mut app = App::new();
            app.insert_resource(frame.clone())
                .insert_resource(Time::<()>::default())
                .insert_resource(images)
                .insert_resource(materials)
                .init_resource::<Assets<Mesh>>()
                .init_resource::<Messages<TileEdits>>()
                .insert_resource(VoxelViewStatus {
                    active: true,
                    ..default()
                })
                .insert_resource(TerrainRevisionCache {
                    built_frame: Some(frame.clone()),
                    textured_material: Some(handle.clone()),
                    ..default()
                });
            if terrain_first {
                app.add_systems(Update, (sync, crate::sync_cave_water_phases).chain());
            } else {
                app.add_systems(Update, (crate::sync_cave_water_phases, sync).chain());
            }
            let mut live = phases(&frame);
            for (slot, count) in [(3, 2), (4, 2), (4, 0)] {
                for tile in &mut live.tiles {
                    tile.texture = tile.animation_frames.as_ref().expect("family")[slot].clone();
                }
                app.insert_resource(live.clone());
                app.update();
                let patches = app
                    .world_mut()
                    .resource_mut::<Messages<TileEdits>>()
                    .drain()
                    .count();
                assert_eq!(patches, count, "one hint per changed atlas/mask");
                let built = app
                    .world()
                    .resource::<TerrainRevisionCache>()
                    .built_frame
                    .as_ref()
                    .expect("retained frame");
                let images = app.world().resource::<Assets<Image>>();
                assert_eq!(
                    images.get(&first).expect("mask").data,
                    cave_water::mask(built).expect("rebuild").data
                );
                let pixels = images
                    .get(&atlas)
                    .expect("atlas")
                    .data
                    .as_deref()
                    .expect("pixels");
                for tile in &built.tiles {
                    let shade = if tile.animation_frames.is_some() {
                        slot as u8 * 30
                    } else {
                        50
                    };
                    for y in 0..8 {
                        for x in 0..8 {
                            let start =
                                (((tile.row * 8 + y) * 32 + tile.column * 8 + x) * 4) as usize;
                            assert_eq!(&pixels[start..start + 4], &[shade, 80, 100, 255]);
                        }
                    }
                }
            }
            app.world_mut()
                .resource_mut::<Assets<VoxelMaterial>>()
                .get_mut(&handle)
                .expect("material")
                .extension
                .water_mask = Some(replacement.clone());
            app.update();
            assert_eq!(
                app.world().resource::<Messages<TileEdits>>().len(),
                1,
                "new mask receives the current phase without a new atlas edit"
            );
            let images = app.world().resource::<Assets<Image>>();
            assert_eq!(
                images.get(&first).expect("first mask").data,
                images.get(&replacement).expect("replacement mask").data
            );
            let material = app
                .world()
                .resource::<Assets<VoxelMaterial>>()
                .get(&handle)
                .expect("water material");
            (
                material.extension.water_motion,
                material.extension.water_phase,
                material.extension.water_deep,
            )
        };
        assert_eq!(render(true), render(false));
    }

    #[test]
    fn streamed_water_phases_keep_material_bindings_while_standard_images_refresh_them() {
        for streamed in [false, true] {
            let (mut frame, mut images) = fixture();
            frame.map_id = "CeruleanGym".into();
            for tile in &mut frame.tiles {
                tile.source.tileset_id = "port".into();
                tile.source.tile_index = 0x14;
            }
            if streamed {
                crystal_render_api::stream_composed_image(
                    &mut images.get_mut(&frame.map_texture).unwrap(),
                );
            }
            let phase = phases(&frame);
            let atlas = frame.map_texture.clone();
            let mut materials = Assets::<VoxelMaterial>::default();
            let handle = materials.add(textured_terrain_material(atlas.clone()));
            let mut app = App::new();
            app.insert_resource(frame.clone())
                .insert_resource(images)
                .insert_resource(materials)
                .init_resource::<Assets<Mesh>>()
                .init_resource::<VisualTileAnimationFrame>()
                .insert_resource(VoxelViewStatus {
                    active: true,
                    ..default()
                })
                .insert_resource(TerrainRevisionCache {
                    built_frame: Some(frame),
                    ..default()
                })
                .add_systems(Update, sync);
            app.update();
            let before = app
                .world()
                .get_resource_ref::<Assets<VoxelMaterial>>()
                .unwrap()
                .last_changed();
            app.insert_resource(phase);
            app.update();
            let after = app
                .world()
                .get_resource_ref::<Assets<VoxelMaterial>>()
                .unwrap()
                .last_changed();
            assert_eq!(
                before == after,
                streamed,
                "retained GPU views must not trigger material extraction; standard replacements still must"
            );
            let images = app.world().resource::<Assets<Image>>();
            assert_eq!(
                &images.get(&atlas).unwrap().data.as_ref().unwrap()[..4],
                &[120, 80, 100, 255]
            );
            assert_eq!(
                app.world()
                    .resource::<Assets<VoxelMaterial>>()
                    .get(&handle)
                    .unwrap()
                    .base
                    .base_color_texture
                    .as_ref(),
                Some(&atlas)
            );
        }
    }
}
