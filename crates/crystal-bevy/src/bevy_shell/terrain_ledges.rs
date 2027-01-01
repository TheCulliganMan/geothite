//! Read-only direction evidence from the same authored collision catalog
//! used by production movement. No height or permission feeds back to gameplay.
use super::*;
use crystal_render_api::VisualJumpLedge;

// A live frame and its lookahead often share the entire elevation domain.
// Keep only the most recent domains within this pack's art cache.
#[cfg(feature = "voxel-view")]
#[derive(Default)]
pub(super) struct TerraceCache {
    pub(super) drawings: Arc<authored_visual_sources::DrawingCache>,
    edges: std::collections::VecDeque<(u64, Arc<[VisualJumpLedge]>)>,
    recent: std::collections::VecDeque<(u64, crystal_render_api::TerraceJob)>,
}

#[cfg(feature = "voxel-view")]
pub(super) fn placement_key(sources: &[ResolvedRenderSource<'_>], edges: &[VisualJumpLedge]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    // Ownership depends on ordered placements. Include saved block edits,
    // but leave animation phase and camera coordinates out of the key.
    for source in sources {
        source.map.map_name.hash(&mut hash);
        source.tileset.tileset_id.hash(&mut hash);
        source.map.attributes.border_block.hash(&mut hash);
        (
            source.origin_x,
            source.origin_y,
            source.width,
            source.height,
        )
            .hash(&mut hash);
        source.map.blocks.hash(&mut hash);
    }
    edges.hash(&mut hash);
    hash.finish()
}

#[cfg(feature = "voxel-view")]
impl TerraceCache {
    // The source order and block revisions determine the complete ledge
    // domain. Camera movement and water animation cannot change it.
    pub(super) fn edges(
        &mut self,
        sources: &[ResolvedRenderSource<'_>],
        runtime: &CrystalRuntime,
    ) -> anyhow::Result<Arc<[VisualJumpLedge]>> {
        let key = placement_key(sources, &[]);
        if let Some((_, edges)) = self.edges.iter().find(|(id, _)| *id == key) {
            return Ok(Arc::clone(edges));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let installed = runtime.terrain_record(&format!("ledges/{key:016x}"))?
            .map(super::installed_grade::decode_ledges)
            .transpose()?;
        #[cfg(target_arch = "wasm32")]
        let installed: Option<Arc<[VisualJumpLedge]>> = None;
        let edges = match installed {
            Some(edges) => {
                drop(crystal_voxel_view::loading_trace::span(
                    "region.installed_ledges", || serde_json::json!({"edges": edges.len()}),
                ));
                edges
            }
            None => collect(sources, runtime.data())?,
        };
        self.edges.push_front((key, Arc::clone(&edges)));
        self.edges.truncate(8);
        Ok(edges)
    }

    pub(super) fn resolve<'a>(
        &mut self,
        snapshot: &RuntimeShellSnapshot,
        sources: &[ResolvedRenderSource<'a>],
        runtime: &CrystalRuntime,
        edges: &Arc<[VisualJumpLedge]>,
        projection: Option<&mut authored_visual_sources::Projection<'a>>,
    ) -> anyhow::Result<crystal_render_api::TerraceJob> {
        let key = placement_key(sources, edges);
        if let Some((_, value)) = self.recent.iter().find(|(id, _)| *id == key) {
            return Ok(value.clone());
        }
        let value = crystal_render_api::TerraceJob::default();
        let name = sources
            .first()
            .map(|source| source.map.map_name.clone())
            .unwrap_or_default();
        // Only owned, immutable source evidence crosses the thread boundary.
        // Superseded jobs can populate their own cell, never the current map.
        if cfg!(not(any(test, target_arch = "wasm32")))
            && name.starts_with("Mn")
            && (projection.is_none() || sources.iter().map(|s| s.width * s.height).sum::<i32>() >= 4096)
            && let Some(pool) = bevy::tasks::AsyncComputeTaskPool::try_get()
        {
            // A grade is on the critical path to accepting a connected
            // placement. Keep its short reads out of the grove work queue.
            #[cfg(not(target_arch = "wasm32"))]
            let pool: &bevy::tasks::TaskPool = if pool.thread_num() >= 4 {
                static GRADES: std::sync::OnceLock<bevy::tasks::TaskPool> = std::sync::OnceLock::new();
                GRADES.get_or_init(|| bevy::tasks::TaskPoolBuilder::new()
                    .thread_name("Connected grades".to_owned())
                    .num_threads(1)
                    .stack_size(32 * 1024 * 1024)
                    .build())
            } else {
                pool
            };
            let output = Arc::clone(&value);
            let edges = Arc::clone(edges);
            let runtime = runtime.clone();
            let owned = connected_world_sources::JobSources::capture(snapshot, sources)?;
            let drawings = Arc::clone(&self.drawings);
            let queued = bevy::platform::time::Instant::now();
            pool.spawn(async move {
                let _trace = crystal_voxel_view::loading_trace::span(
                    "region.grade",
                    || serde_json::json!({ "map": &name, "queue_us": queued.elapsed().as_micros() }),
                );
                #[cfg(not(target_arch = "wasm32"))]
                match runtime.terrain_record(&format!("grade/{key:016x}")) {
                    Ok(Some(bytes)) => {
                        let _read = crystal_voxel_view::loading_trace::span(
                            "region.installed_grade", || serde_json::json!({"map": &name,"bytes":bytes.len()}),
                        );
                        match super::installed_grade::decode(bytes) {
                            Ok(field) => {
                                let _ = output.set(field);
                                return;
                            }
                            Err(error) => bevy::log::warn!("Invalid installed grade for {name}: {error:#}"),
                        }
                    }
                    Err(error) => bevy::log::warn!("Cannot read installed grade for {name}: {error:#}"),
                    Ok(None) => {}
                }
                let sources = owned.resolve();
                let mut projection =
                    authored_visual_sources::Projection::prepare(&runtime, &sources, &drawings);
                let result =
                    datum(&sources, &runtime, &edges, &mut projection).unwrap_or_else(|error| {
                        bevy::log::warn!("Failed to grade {name}, using local ledges: {error:#}");
                        None
                    });
                let _ = output.set(result);
            })
            .detach();
        } else {
            let mut local;
            let projection = match projection {
                Some(projection) => projection,
                None => {
                    local = authored_visual_sources::Projection::prepare(runtime, sources, &self.drawings);
                    &mut local
                }
            };
            let _ = value.set(datum(sources, runtime, edges, projection)?);
        }
        self.recent.push_front((key, value.clone()));
        // The live crop, two overlapping stream windows and a nearby
        // doorway can each span different neighbors during a crossing.
        self.recent.truncate(8);
        Ok(value)
    }
}

#[cfg(feature = "voxel-view")]
pub(super) fn datum<'a>(
    sources: &[ResolvedRenderSource<'a>],
    runtime: &CrystalRuntime,
    edges: &[VisualJumpLedge],
    projection: &mut authored_visual_sources::Projection<'a>,
) -> anyhow::Result<Option<std::sync::Arc<crystal_render_api::VisualTerraceDatum>>> {
    let Some(primary) = sources.first() else {
        return Ok(None);
    };
    let regions = source_regions(sources, runtime, projection)?;
    Ok(crystal_voxel_view::connected_source_terrace_datum(
        &primary.map.map_name,
        &regions,
        edges,
    ))
}

#[cfg(feature = "voxel-view")]
struct GradeSheet<'a> {
    layout: &'a [u8],
    collision: crystal_core::world::collision::TilesetCollision,
    blocks: Vec<Option<Box<GradeBlock>>>,
}

#[cfg(feature = "voxel-view")]
struct GradeBlock {
    glyphs: [u8; 16],
    shapes: [crystal_render_api::VisualTileSource; 16],
    land: [bool; 4],
}

#[cfg(feature = "voxel-view")]
impl<'a> GradeSheet<'a> {
    fn load(runtime: &'a CrystalRuntime, atlas: &str) -> Result<Self> {
        let collision = runtime.data().tileset_collision(atlas)?;
        let layout = runtime
            .runtime_file(&format!("data/tilesets/{atlas}_metatiles.bin"))
            .with_context(|| format!("missing terrace source layout {atlas}"))?;
        let mut blocks = Vec::new();
        blocks.resize_with(collision.metatiles.len(), || None);
        Ok(Self { layout, collision, blocks })
    }

    fn block<'s>(
        &mut self,
        atlas: &'s str,
        block: u16,
        projection: &mut authored_visual_sources::Projection<'s>,
    ) -> Result<&GradeBlock> {
        use crystal_core::world::collision::{Terrain, allows_ledge_direction, describe_collision};

        let id = usize::from(block);
        let slot = self.blocks.get_mut(id)
            .with_context(|| format!("missing terrace collision {atlas}/{block}"))?;
        if slot.is_none() {
            let glyphs: [u8; 16] = self.layout.get(id * 16..id * 16 + 16)
                .with_context(|| format!("missing terrace source metatile {atlas}/{block}"))?
                .try_into()?;
            let shapes = std::array::from_fn(|i| {
                projection.tile(atlas, block, i % 4, i / 4, glyphs[i])
            });
            let land = self.collision.metatiles[id].collision.map(|permission| {
                describe_collision(permission).terrain == Terrain::Land
                    || [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
                        .into_iter()
                        .any(|d| allows_ledge_direction(permission, d))
            });
            *slot = Some(Box::new(GradeBlock { glyphs, shapes, land }));
        }
        Ok(slot.as_deref().expect("initialized grade drawing"))
    }
}

#[cfg(feature = "voxel-view")]
fn source_regions<'a>(
    sources: &[ResolvedRenderSource<'a>],
    runtime: &CrystalRuntime,
    projection: &mut authored_visual_sources::Projection<'a>,
) -> anyhow::Result<Vec<crystal_voxel_view::TerraceSourceRegion>> {
    let Some(primary) = sources.first() else {
        return Ok(Vec::new());
    };
    let _trace = crystal_voxel_view::loading_trace::span("region.grade_evidence", || {
        serde_json::json!({"map": primary.map.map_name, "sources": sources.len()})
    });
    let mut sheets = HashMap::new();
    let mut regions = Vec::with_capacity(sources.len() + 1);
    // The active map wins; connected rectangles use the renderer's reverse
    // lookup order (nearest connections precede second-ring continuations).
    for source in sources.iter().take(1).chain(sources.iter().skip(1).rev()) {
        let mut cells = Vec::with_capacity((source.width * source.height) as usize);
        let atlas = &source.tileset.tileset_id;
        let sheet = match sheets.entry(atlas.as_str()) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(GradeSheet::load(runtime, atlas)?)
            }
        };
        // Preserve row-major ownership. Project each distinct 4x4 drawing
        // once, then apply location-dependent shoreline overrides per cell.
        for y in 0..source.height {
            let row = y as usize % 4;
            let offset = y as usize / 4 * usize::from(source.map.attributes.width);
            for left in (0..source.width).step_by(4) {
                let block = source.map.blocks[offset + left as usize / 4];
                let drawing = sheet.block(atlas, block, projection)?;
                for column in 0..(source.width - left).min(4) as usize {
                    let x = left + column as i32;
                    let index = row * 4 + column;
                    let mut shape = drawing.shapes[index].clone();
                    authored_visual_sources::shore_support(
                        &source.map.map_name, atlas, [x, y], block, drawing.glyphs[index], &mut shape,
                    );
                    cells.push((
                        IVec2::new(source.origin_x + x, source.origin_y + y),
                        shape,
                        drawing.land[row / 2 * 2 + column / 2],
                    ));
                }
            }
        }
        // The padding belongs to this map's live border drawing. A route
        // beside a lake can have a line of trees backed by open water.
        let border = u16::from(source.map.attributes.border_block);
        let forest_border = sheet.layout
            .get(usize::from(border) * 16..)
            .and_then(|bytes| bytes.get(..16))
            .is_some_and(|drawing| {
                drawing.iter().enumerate().all(|(k, &glyph)| {
                    let cell = projection.tile(atlas, border, k % 4, k / 4, glyph);
                    cell.metatile_id == 5
                        && matches!(
                            cell.tileset_id.as_ref(),
                            "johto" | "johto_modern" | "forest"
                        )
                })
            });
        regions.push(crystal_voxel_view::TerraceSourceRegion {
            map: source.map.map_name.to_string(),
            forest_border,
            cells,
            edges: from_map(
                source.map.attributes.width,
                &source.map.blocks,
                &sheet.collision,
                IVec2::new(source.origin_x, source.origin_y),
            )?
            .to_vec(),
        });
    }
    if crystal_voxel_view::outdoor_water_map(&primary.map.map_name) {
        // Include adjacent source border water at the complete perimeter so
        // a clipped camera cannot leave that water beneath a raised dry terrace.
        // Native maps always retain ownership, including connected-map overlaps.
        let mut perimeter = Vec::new();
        for source in sources {
            let left = source.origin_x - 1;
            let right = source.origin_x + source.width;
            let top = source.origin_y - 1;
            let bottom = source.origin_y + source.height;
            for x in left..=right {
                perimeter.push((top, x));
                perimeter.push((bottom, x));
            }
            for y in top + 1..bottom {
                perimeter.push((y, left));
                perimeter.push((y, right));
            }
        }
        perimeter.sort_unstable();
        perimeter.dedup();
        let mut border_water = Vec::new();
        for (y, x) in perimeter {
            // A distance of zero means a native rectangle already owns the
            // cell. Otherwise use the nearest border with the same name tie-break.
            let source = sources
                .iter()
                .min_by_key(|s| {
                    let dx = (s.origin_x - x).max(0) + (x - (s.origin_x + s.width - 1)).max(0);
                    let dy = (s.origin_y - y).max(0) + (y - (s.origin_y + s.height - 1)).max(0);
                    (dx + dy, s.map.map_name.as_str())
                })
                .expect("primary source exists");
            let (local_x, local_y) = (x - source.origin_x, y - source.origin_y);
            if (0..source.width).contains(&local_x) && (0..source.height).contains(&local_y) {
                continue;
            }
            let atlas = &source.tileset.tileset_id;
            let layout = sheets[atlas.as_str()].layout;
            let block = exterior_border_block(
                &source.map.map_name,
                &source.map.attributes.tileset_name,
                source.map.attributes.border_block,
                source.width,
                local_x,
                local_y,
            );
            let (column, row) = (
                local_x.rem_euclid(4) as usize,
                local_y.rem_euclid(4) as usize,
            );
            let tile = *layout
                .get(block as usize * 16 + row * 4 + column)
                .ok_or_else(|| anyhow::anyhow!("missing border terrace source metatile {block}"))?;
            let cell = projection.tile(atlas, block, column, row, tile);
            if crystal_voxel_view::shape_for_source(&cell) == crystal_voxel_view::CellShape::Water {
                border_water.push((IVec2::new(x, y), cell, false));
            }
        }
        if !border_water.is_empty() {
            regions.push(crystal_voxel_view::TerraceSourceRegion {
                map: primary.map.map_name.to_string(),
                forest_border: false,
                cells: border_water,
                edges: Vec::new(),
            });
        }
    }
    Ok(regions)
}

pub(super) fn collect(
    sources: &[ResolvedRenderSource<'_>],
    data: &crystal_assets::GameDataSet,
) -> anyhow::Result<std::sync::Arc<[VisualJumpLedge]>> {
    let mut edges = Vec::new();
    let mut collisions = HashMap::new();
    for source in sources {
        let name = source.tileset.tileset_id.as_str();
        let collision = match collisions.entry(name) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(data.tileset_collision(name)?)
            }
        };
        append_map(
            &mut edges,
            source.map.attributes.width,
            &source.map.blocks,
            collision,
            IVec2::new(source.origin_x, source.origin_y),
        )?;
    }
    Ok(merge(edges).into())
}

pub(super) fn from_map(
    width: u16,
    blocks: &[u16],
    collision: &crystal_core::world::collision::TilesetCollision,
    origin: IVec2,
) -> anyhow::Result<std::sync::Arc<[VisualJumpLedge]>> {
    let mut edges = Vec::new();
    append_map(&mut edges, width, blocks, collision, origin)?;
    Ok(merge(edges).into())
}

fn append_map(
    edges: &mut Vec<VisualJumpLedge>,
    width: u16,
    blocks: &[u16],
    collision: &crystal_core::world::collision::TilesetCollision,
    origin: IVec2,
) -> anyhow::Result<()> {
    anyhow::ensure!(width > 0, "ledge source map width must be positive");
    for (i, &block) in blocks.iter().enumerate() {
        let art = collision
            .metatiles
            .get(usize::from(block))
            .ok_or_else(|| anyhow::anyhow!("missing ledge source collision for block {block}"))?;
        let block_origin = origin
            + IVec2::new(
                (i % usize::from(width)) as i32 * 4,
                (i / usize::from(width)) as i32 * 4,
            );
        append_block(edges, block_origin, art.collision);
    }
    Ok(())
}

fn merge(edges: Vec<VisualJumpLedge>) -> Vec<VisualJumpLedge> {
    // Adjacent collision quadrants form one visual edge. Merge before
    // presentation so a four-cell course cannot count as two elevation drops.
    let mut runs = std::collections::BTreeMap::<(i32, i32, i32), Vec<(i32, i32)>>::new();
    for edge in edges {
        let vertical = edge.descent.x != 0;
        let plane = if vertical { edge.start.x } else { edge.start.y };
        let span = if vertical {
            (edge.start.y, edge.end.y)
        } else {
            (edge.start.x, edge.end.x)
        };
        runs.entry((edge.descent.x, edge.descent.y, plane))
            .or_default()
            .push(span);
    }
    let mut result = Vec::new();
    for ((dx, dy, plane), mut spans) in runs {
        spans.sort_unstable();
        let mut merged = Vec::<(i32, i32)>::new();
        for (a, b) in spans {
            if let Some(last) = merged.last_mut().filter(|last| a <= last.1) {
                last.1 = last.1.max(b);
            } else {
                merged.push((a, b));
            }
        }
        for (a, b) in merged {
            result.push(VisualJumpLedge {
                start: if dx != 0 {
                    IVec2::new(plane, a)
                } else {
                    IVec2::new(a, plane)
                },
                end: if dx != 0 {
                    IVec2::new(plane, b)
                } else {
                    IVec2::new(b, plane)
                },
                descent: IVec2::new(dx, dy),
            });
        }
    }
    result
}

fn append_block(edges: &mut Vec<VisualJumpLedge>, origin: IVec2, collision: [u8; 4]) {
    use crystal_core::world::collision::allows_ledge_direction;
    for (q, permission) in collision.into_iter().enumerate() {
        let corner = [
            Direction::Down,
            Direction::Up,
            Direction::Right,
            Direction::Left,
        ]
        .into_iter()
        .filter(|&d| allows_ledge_direction(permission, d))
        .count()
            > 1;
        for (direction, descent) in [
            (Direction::Down, IVec2::Y),
            (Direction::Up, IVec2::NEG_Y),
            (Direction::Right, IVec2::X),
            (Direction::Left, IVec2::NEG_X),
        ] {
            if !allows_ledge_direction(permission, direction) {
                continue;
            }
            let (a, b) = if descent.y != 0 {
                let y = if descent.y > 0 { 4 } else { 0 };
                let x = if corner { 0 } else { (q % 2) as i32 * 2 };
                (
                    IVec2::new(x, y),
                    IVec2::new(x + if corner { 4 } else { 2 }, y),
                )
            } else {
                let x = if descent.x > 0 { 4 } else { 0 };
                let y = if corner { 0 } else { (q / 2) as i32 * 2 };
                (
                    IVec2::new(x, y),
                    IVec2::new(x, y + if corner { 4 } else { 2 }),
                )
            };
            edges.push(VisualJumpLedge {
                start: origin + a,
                end: origin + b,
                descent,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crystal_core::world::collision::permissions::*;
    #[test]
    fn permission_directions_point_from_jumpable_high_side_to_blocked_low_side() {
        for (permission, descent) in [
            (HOP_DOWN, IVec2::Y),
            (HOP_UP, IVec2::NEG_Y),
            (HOP_LEFT, IVec2::NEG_X),
            (HOP_RIGHT, IVec2::X),
        ] {
            let mut edges = Vec::new();
            append_block(
                &mut edges,
                IVec2::new(20, 40),
                [permission, WALL, WALL, WALL],
            );
            assert_eq!(edges.len(), 1);
            assert_eq!(edges[0].descent, descent);
        }
        let mut edges = Vec::new();
        append_block(&mut edges, IVec2::ZERO, [FLOOR, WALL, WALL, WALL]);
        assert!(
            edges.is_empty(),
            "a wall or ordinary floor is not a jump direction"
        );
        append_block(&mut edges, IVec2::ZERO, [HOP_DOWN_LEFT, WALL, WALL, WALL]);
        assert_eq!(edges.len(), 2);
        assert!(edges.iter().any(|e| e.descent == IVec2::Y));
        assert!(edges.iter().any(|e| e.descent == IVec2::NEG_X));
    }
}
