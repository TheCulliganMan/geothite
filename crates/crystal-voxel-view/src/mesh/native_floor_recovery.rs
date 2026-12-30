//! Late restoration of verified private outdoor floor faces.
//!
//! A terrace can leave a source-textured walking top after the earlier ground
//! painter has declined a nonzero datum or donor. Replace only an intact quad
//! at the final support, with its own exact source UV and unclaimed native
//! plain-floor signature. Never infer identity from color, shape or map name.
use super::*;
use std::collections::HashSet;

#[derive(Clone, Copy)]
struct Floor {
    offset: usize,
    cell: usize,
    base: f32,
    material: GroundMaterial,
}

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

fn candidate(
    offset: usize,
    mesh: &TerrainMeshData,
    frame: &crystal_render_api::VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> Option<Floor> {
    let atlas = &mesh.textured;
    let ids = atlas.indices.get(offset..offset + 6)?;
    let [a, b, c, d] = [ids[0], ids[1], ids[2], ids[5]].map(|v| v as usize);
    // Native plane quad, not a pair of neighboring or unrelated triangles.
    if ids != [a as u32, b as u32, c as u32, a as u32, c as u32, d as u32]
        || a == b
        || a == c
        || a == d
        || b == c
        || b == d
        || c == d
        || [a, b, c, d].into_iter().any(|i| {
            i >= atlas.positions.len()
                || i >= atlas.uvs.len()
                || i >= atlas.normals.len()
                || atlas.cutaway_ranges.iter().any(|range| range.contains(&i))
        })
    {
        return None;
    }
    let points = [a, b, c, d].map(|i| atlas.positions[i]);
    let uvs = [a, b, c, d].map(|i| atlas.uvs[i]);
    let base = points[0][1];
    let i = sampled_cell(&uvs, g)?;
    let tile = cells.get(i)?;
    let owner=frame.scenery_map_at(tile.column,tile.row);
    let park_masonry=crate::mesh::minnesota_route_art::surviving_masonry(frame,tile);
    let material=if owner=="MnR04C00R00"&&crate::mesh::minnesota_route_art::formal_lawn_source(&tile.source){GroundMaterial::Lawn}else if park_masonry{GroundMaterial::Pavers}else{northstar_native_ground::material(&tile.source)?};
    if !crate::minnesota::outdoors(owner)
        || tile.priority
        || tile.animation_frames.is_some()
        || mesh.authored_cells.get(i)? != &None
        || !matches!(
            shape_for_source(&tile.source),
            CellShape::Flat | CellShape::PlaneAt { height: 0.0 }
        )
        || !base.is_finite()
        || !same(base, *mesh.footing_heights.get(i)?)
        || [a, b, c, d].into_iter().any(|j| {
            !same(atlas.normals[j][1], 1.)
                || !same(atlas.normals[j][0], 0.)
                || !same(atlas.normals[j][2], 0.)
        })
    {
        return None;
    }
    let (w, e, n, s) = g.bounds(i % g.width, i / g.width);
    let actual = [[w, base, n], [w, base, s], [e, base, s], [e, base, n]];
    if !points
        .iter()
        .flatten()
        .zip(actual.iter().flatten())
        .all(|(&a, &b)| same(a, b))
    {
        return None;
    }
    let (u0, u1, v0, v1) = g.uv(i % g.width, i / g.width);
    let actual_uv = [[u0, v0], [u0, v1], [u1, v1], [u1, v0]];
    // Exact full-cell atlas ownership: a borrowed, inset, clipped or relaid
    // fragment is intentionally not recognized by this recovery pass.
    if !uvs
        .iter()
        .flatten()
        .zip(actual_uv.iter().flatten())
        .all(|(&a, &b)| (a - b).abs() < 0.000001)
    {
        return None;
    }
    Some(Floor {
        offset,
        cell: i,
        base,
        material,
    })
}

pub(in crate::mesh) fn recover_native_floor(
    mesh: &mut TerrainMeshData,
    frame: &crystal_render_api::VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
) -> usize {
    if !crate::minnesota::outdoors(&frame.map_id)
        || g.width == 0
        || g.height == 0
        || cells.len() != g.width * g.height
        || mesh.textured.indices.len() < 6
    {
        return 0;
    }
    let mut candidates = Vec::new();
    let mut offset = 0;
    while offset + 6 <= mesh.textured.indices.len() {
        if let Some(f) = candidate(offset, mesh, frame, cells, g) {
            candidates.push(f);
            offset += 6;
        } else {
            offset += 3;
        }
    }
    if candidates.is_empty() {
        return 0;
    }
    // Do not layer a new floor onto any existing modeled top at the same
    // final datum. Treat even a partially covered cell conservatively.
    let wanted: HashSet<_> = candidates.iter().map(|f| f.cell).collect();
    let mut covered = HashSet::new();
    for tri in mesh.solid.indices.chunks_exact(3) {
        let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if ids.into_iter().any(|i| {
            i >= mesh.solid.positions.len()
                || i >= mesh.solid.normals.len()
                || mesh.solid.normals[i][1] < 0.999
        }) {
            continue;
        }
        let xyz = ids.map(|i| Vec3::from_array(mesh.solid.positions[i]));
        // Long stone or concrete slabs can span several cells with their
        // center outside the one being recovered. Test their occupied AABB;
        // conservative false-positive protection is preferable to z-fighting.
        let min = xyz[0].min(xyz[1]).min(xyz[2]);
        let max = xyz[0].max(xyz[1]).max(xyz[2]);
        if !same(min.y, max.y) {
            continue;
        }
        let lo_x = ((min.x - g.origin_x) / g.tile_width).floor().max(0.) as usize;
        let hi_x = ((max.x - g.origin_x - 0.001) / g.tile_width)
            .floor()
            .max(0.) as usize;
        let lo_z = ((min.z - g.origin_z) / g.tile_height).floor().max(0.) as usize;
        let hi_z = ((max.z - g.origin_z - 0.001) / g.tile_height)
            .floor()
            .max(0.) as usize;
        for z in lo_z..=hi_z.min(g.height - 1) {
            for x in lo_x..=hi_x.min(g.width - 1) {
                let i = z * g.width + x;
                if wanted.contains(&i) && same(min.y, mesh.footing_heights[i]) {
                    covered.insert(i);
                }
            }
        }
    }
    candidates.retain(|f| !covered.contains(&f.cell));
    if candidates.is_empty() {
        return 0;
    }
    let mut finish = GroundFinish::new_with_sources(
        &frame.map_id,
        cells,
        g,
        frame.grid_origin.to_array(),
        Some(frame),
        &mesh.authored_cells,
    );
    let mut replaced = HashSet::new();
    let mut removed = HashSet::new();
    for f in candidates {
        removed.insert(f.offset);
        // An old renderer can have duplicate source quads. Keep a single
        // modeled walking top, not overlapping polygons or duplicate turf.
        if !replaced.insert(f.cell) {
            continue;
        }
        let tile = cells[f.cell];
        let map = frame.scenery_map_at(tile.column, tile.row);
        let origin = frame
            .scenery_grid_origin_at(tile.column, tile.row)
            .to_array();
        finish.select_source_style(map, origin, false, false, frame.snow_ground);
        let (w, e, n, s) = g.bounds(f.cell % g.width, f.cell / g.width);
        let first = mesh.solid.positions.len();
        if crate::mesh::minnesota_route_art::surviving_masonry(frame,tile) {
            let p=bevy::prelude::IVec2::new(origin[0]+tile.column as i32,origin[1]+tile.row as i32);
            let winter=crate::minnesota::frame_snow_cover(frame,map,[p.x as f32,p.y as f32])>=0.5;
            crate::mesh::minnesota_route_art::park_ashlar(&mut mesh.solid,[w,e,n,s],p,winter);
            for (xyz,uv) in mesh.solid.positions[first..].iter().zip(&mut mesh.solid.uvs[first..]){
                *uv=[66000.+p.x as f32+(xyz[0]-w)/g.tile_width,-80000.+p.y as f32+(xyz[2]-n)/g.tile_height];
            }
        }else{
            finish.append_surface(&mut mesh.solid,f.material,[[w,0.,n],[w,0.,s],[e,0.,s],[e,0.,n]]);
        }
        // The datum already belongs to the native terrain. Rendering the
        // material from a level local plane and restoring it makes raised
        // streets use the same stone course and lawn as their lower faces.
        for p in &mut mesh.solid.positions[first..] {
            p[1] += f.base;
        }
    }
    let indices = std::mem::take(&mut mesh.textured.indices);
    mesh.textured
        .indices
        .reserve(indices.len() - removed.len() * 6);
    let mut offset = 0;
    while offset < indices.len() {
        if removed.contains(&offset) {
            offset += 6;
        } else {
            let next = (offset + 3).min(indices.len());
            mesh.textured
                .indices
                .extend_from_slice(&indices[offset..next]);
            offset = next;
        }
    }
    replaced.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::{frame, source_with_tile};

    #[test]
    fn native_floor_recovery_replaces_only_its_unclaimed_source_quad_at_real_datum() {
        let exact = |x: u8| {
            let mut t = source_with_tile(0x14, x, 0, 1);
            t.tileset_id = "mn_river_park".into();
            t
        };
        let mut unknown = exact(2);
        unknown.tile_index = 3;
        let mut f = frame(
            7,
            1,
            vec![
                exact(2),
                exact(3),
                exact(2),
                exact(3),
                unknown,
                exact(2),
                exact(3),
            ],
        );
        f.map_id = "MnR04C00R00".into();
        f.snow_ground = Some(false);
        f.tiles[1].priority = true;
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 7,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -40.,
        };
        let mut m = TerrainMeshData {
            footing_heights: vec![12.; 7],
            authored_cells: vec![None; 7],
            ..Default::default()
        };
        m.authored_cells[2] = Some("authored/curb");
        for i in 0..7 {
            let sample = if i == 3 { 2 } else { i };
            let height = if i == 5 { 9. } else { 12. };
            append_top(
                &mut m.textured,
                g.bounds(i, 0).into(),
                height,
                g.uv(sample, 0),
            );
        }
        // A concurrent modeled facade or partial top may already be present.
        append_top(&mut m.solid, g.bounds(6, 0).into(), 12., (0., 1., 0., 1.));
        let old = m.clone();
        let original = f.clone();
        assert_eq!(recover_native_floor(&mut m, &f, &cells, &g), 1);
        assert_eq!(m.textured.indices, &old.textured.indices[6..]);
        assert_eq!(m.textured.positions, old.textured.positions);
        assert_eq!(m.footing_heights, old.footing_heights);
        assert_eq!(m.authored_cells, old.authored_cells);
        assert_eq!(f, original);
        assert!(m.solid.positions[4..].iter().all(|p| p[0] >= -32.
            && p[0] <= -24.
            && p[1] >= 12.
            && p[1] < 14.
            && p[2] >= -40.
            && p[2] <= -32.));
        assert!(m.solid.positions[4..].iter().any(|p| p[1] > 12.5));
        assert_eq!(recover_native_floor(&mut m, &f, &cells, &g), 0);
    }

    #[test]
    fn native_floor_recovery_deduplicates_full_snow_top_but_rejects_partial_sloped_and_animating_art()
     {
        let source = || {
            let mut t = source_with_tile(0x14, 2, 0, 1);
            t.tileset_id = "mn_river_park".into();
            t
        };
        let mut f = frame(4, 1, (0..4).map(|_| source()).collect());
        f.map_id = "MnR04C00R00".into();
        f.snow_ground = Some(true);
        f.tiles[3].animation_frames = Some(vec![f.tiles[3].texture.clone()].into());
        let cells = f.tiles.iter().collect::<Vec<_>>();
        let g = GridGeometry {
            width: 4,
            height: 1,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut m = TerrainMeshData {
            footing_heights: vec![6.; 4],
            authored_cells: vec![None; 4],
            ..Default::default()
        };
        for i in [0, 0, 1, 2, 3] {
            let index_start = m.textured.indices.len();
            let vertex_start = m.textured.positions.len();
            append_top(&mut m.textured, g.bounds(i, 0).into(), 6., g.uv(i, 0));
            if i == 1 {
                m.textured.indices.truncate(index_start + 3);
            }
            if i == 2 {
                m.textured.positions[vertex_start + 2][1] += 1.;
            }
        }
        let old = m.clone();
        assert_eq!(recover_native_floor(&mut m, &f, &cells, &g), 1);
        assert_eq!(m.textured.indices, &old.textured.indices[12..]);
        assert_eq!(m.textured.positions, old.textured.positions);
        assert!(m.solid.positions.iter().all(|p| same(p[1], 6.)
            && p[0] >= 0.
            && p[0] <= 8.
            && p[2] >= 0.
            && p[2] <= 8.));
        assert!(m.solid.colors.iter().all(|c| c[2] > 0.5));
        assert_eq!(m.footing_heights, old.footing_heights);
        assert_eq!(m.authored_cells, old.authored_cells);
    }
}
