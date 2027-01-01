//! Bake connected elevation domains from the same source selection used at play.
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use bevy::prelude::{IVec2, UVec2};
use crystal_render_api::{VisualJumpLedge, VisualOpenWaterDatum, VisualTerraceDatum};
use crystal_runtime::{CrystalRuntime, RuntimeMapCatalogSnapshot, RuntimeTilesetCatalogSnapshot};

use super::{
    authored_visual_sources, destination_preload, terrain_ledges, visual_world_map_window,
};

/// Compile the static outdoor grade for each native Minnesota placement.
/// Returns source projection, elevation or section writer errors.
pub fn compile_grades(
    runtime: &CrystalRuntime,
    maps: &[Arc<RuntimeMapCatalogSnapshot>],
    tilesets: &[RuntimeTilesetCatalogSnapshot],
    write: &mut dyn FnMut(String, &[u8]) -> Result<()>,
) -> Result<()> {
    let outdoor: Vec<_> = maps
        .iter()
        .filter(|map| {
            map.map_name.starts_with("Mn")
                && visual_world_map_window(true, IVec2::ZERO, map).size == UVec2::splat(80)
        })
        .collect();
    let width = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(6);
    let drawings = &authored_visual_sources::DrawingCache::default();
    for group in outdoor.chunks(width) {
        std::thread::scope(|scope| -> Result<()> {
            let jobs: Vec<_> = group
                .iter()
                .map(|map| {
                    scope.spawn(move || -> Result<_> {
                        let window = visual_world_map_window(true, IVec2::ZERO, map);
                        let sources = destination_preload::catalog_sources(
                            maps, tilesets, map, window, "day",
                        )?;
                        let edges = terrain_ledges::collect(&sources, runtime.data())?;
                        let key = terrain_ledges::placement_key(&sources, &edges);
                        let mut projection =
                            authored_visual_sources::Projection::prepare(runtime, &sources, drawings);
                        let field =
                            terrain_ledges::datum(&sources, runtime, &edges, &mut projection)?;
                        let bytes = encode(field.as_deref());
                        ensure!(
                            decode(&bytes)? == field,
                            "grade roundtrip failed for {}",
                            map.map_name
                        );
                        let placement = terrain_ledges::placement_key(&sources, &[]);
                        let mut ledges = Vec::with_capacity(edges.len() * 24);
                        for edge in edges.iter() {
                            for point in [edge.start, edge.end, edge.descent] {
                                ledges.extend_from_slice(&point.x.to_le_bytes());
                                ledges.extend_from_slice(&point.y.to_le_bytes());
                            }
                        }
                        ensure!(decode_ledges(&ledges)? == edges, "ledge roundtrip failed");
                        Ok((format!("grade/{key:016x}"), bytes, placement, ledges))
                    })
                })
                .collect();
            for job in jobs {
                let (name, bytes, placement, ledges) = job
                    .join()
                    .map_err(|_| anyhow::anyhow!("grade worker failed"))??;
                write(name, &bytes)?;
                write(format!("ledges/{placement:016x}"), &ledges)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

pub(super) fn decode_ledges(bytes: &[u8]) -> Result<Arc<[VisualJumpLedge]>> {
    let (records, tail) = bytes.as_chunks::<24>();
    ensure!(tail.is_empty(), "truncated ledge record");
    Ok(records.iter().map(|record| {
        let (words, _) = record.as_chunks::<4>();
        let point = |i: usize| IVec2::new(
            i32::from_le_bytes(words[i]),
            i32::from_le_bytes(words[i + 1]),
        );
        VisualJumpLedge { start: point(0), end: point(2), descent: point(4) }
    }).collect())
}

fn encode(field: Option<&VisualTerraceDatum>) -> Vec<u8> {
    fn points(out: &mut Vec<u8>, values: &[IVec2]) {
        out.extend_from_slice(&(values.len() as u32).to_le_bytes());
        for point in values {
            out.extend(point.to_array().map(i32::to_le_bytes).into_iter().flatten());
        }
    }
    let Some(field) = field else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    bytes.extend(
        field
            .origin
            .to_array()
            .map(i32::to_le_bytes)
            .into_iter()
            .flatten(),
    );
    bytes.extend(
        field
            .size
            .to_array()
            .map(u32::to_le_bytes)
            .into_iter()
            .flatten(),
    );
    for corner in field.levels.iter().flatten() {
        bytes.extend_from_slice(&corner.to_le_bytes());
    }
    points(&mut bytes, &field.water_barriers);
    points(&mut bytes, &field.walkable_mineral);
    if let Some(water) = &field.open_water {
        bytes.extend_from_slice(&water.level.to_le_bytes());
        points(&mut bytes, &water.cells);
    }
    lz4_flex::compress_prepend_size(&bytes)
}

pub(super) fn decode(bytes: &[u8]) -> Result<Option<Arc<VisualTerraceDatum>>> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let raw = lz4_flex::decompress_size_prepended(bytes)?;
    let mut input = raw.as_slice();
    fn word(input: &mut &[u8]) -> Result<u32> {
        let (head, rest) = input.split_first_chunk::<4>().context("truncated grade")?;
        *input = rest;
        Ok(u32::from_le_bytes(*head))
    }
    fn point(input: &mut &[u8]) -> Result<IVec2> {
        Ok(IVec2::new(word(input)? as i32, word(input)? as i32))
    }
    fn points(input: &mut &[u8]) -> Result<Arc<[IVec2]>> {
        let count = word(input)? as usize;
        ensure!(count <= input.len() / 8, "invalid point count");
        (0..count).map(|_| point(input)).collect()
    }
    let origin = point(&mut input)?;
    let size = point(&mut input)?.as_uvec2();
    let count = size.x as usize * size.y as usize;
    ensure!(count <= input.len() / 16, "invalid grade dimensions");
    let mut levels = Vec::with_capacity(count);
    for _ in 0..count {
        let mut corners = [0.; 4];
        for height in &mut corners {
            *height = f32::from_bits(word(&mut input)?);
        }
        levels.push(corners);
    }
    let water_barriers = points(&mut input)?;
    let walkable_mineral = points(&mut input)?;
    let open_water = if input.is_empty() {
        None
    } else {
        Some(VisualOpenWaterDatum {
            level: f32::from_bits(word(&mut input)?),
            cells: points(&mut input)?,
        })
    };
    ensure!(input.is_empty(), "trailing grade data");
    Ok(Some(Arc::new(VisualTerraceDatum {
        origin,
        size,
        levels: levels.into(),
        water_barriers,
        walkable_mineral,
        open_water,
    })))
}
