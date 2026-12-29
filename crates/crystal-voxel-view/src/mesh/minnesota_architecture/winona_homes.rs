//! Materialized opening-town houses reuse 08/09/1a/11 in the Glacier Rail
//! bank; ordinary Johto recognition never admitted these three buildings.
//! Claim only the complete authenticated source lot at its true address.
use super::*;
#[path = "winona_homes_art.rs"]
mod art;
use art::Kind;
use crate::mesh::housewares;

pub(super) fn locate(
    cells: &[&VisualTile],
    g: &GridGeometry,
    t: &VisualTile,
    owner: &str,
) -> Option<Facade> {
    if owner != "MnWinona" || t.source.tileset_id.as_ref() != art::BANK || t.source.metatile_id != 8
    {
        return None;
    }
    let left = t.column as usize;
    let top = t.row as usize;
    if left + 8 > g.width || top + 8 > g.height {
        return None;
    }
    for y in 0..8 {
        for x in 0..8 {
            let s = &cells[(top + y) * g.width + left + x].source;
            let (b, g) = art::source(x, y);
            if s.tileset_id.as_ref() != art::BANK
                || s.metatile_id != b
                || s.tile_index != g
                || s.subtile_column as usize != x % 4
                || s.subtile_row as usize != y % 4
            {
                return None;
            }
        }
    }
    Some(Facade {
        left,
        top,
        width: 8,
        height: 8,
        roof_rows: 4,
        door: 2,
        double: false,
        west_sign: false,
        style: Timber,
    })
}
/// Resolve the complete source lot at its actual owner-local coordinates;
/// reserve it before generic live objects or blank atlas walls can claim it.
fn lot(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    origin: [i32; 2],
) -> Option<Facade> {
    let t = cells.iter().find(|t| {
        let o = frame.scenery_grid_origin_at(t.column, t.row);
        frame.scenery_map_at(t.column, t.row) == "MnWinona"
            && [o.x + t.column as i32, o.y + t.row as i32] == origin
    })?;
    let site = locate(cells, g, t, "MnWinona")?;
    if !applies("MnWinona", [origin[0] / 2 + 1, origin[1] / 2 + 3], site) {
        return None;
    }
    (0..site.height)
        .all(|y| {
            (0..site.width).all(|x| {
                let t = cells[(site.top + y) * g.width + site.left + x];
                let o = frame.scenery_grid_origin_at(t.column, t.row);
                frame.scenery_map_at(t.column, t.row) == "MnWinona"
                    && [o.x + t.column as i32, o.y + t.row as i32]
                        == [origin[0] + x as i32, origin[1] + y as i32]
            })
        })
        .then_some(site)
}
pub(super) fn reserve(
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    reserved: &mut [bool],
) {
    for origin in crystal_core::northstar::winona_lots::HOUSE_ORIGINS {
        let Some(s) = lot(frame, cells, g, origin) else {
            continue;
        };
        if (0..s.height).any(|y| (0..s.width).any(|x| reserved[(s.top + y) * g.width + s.left + x]))
        {
            continue;
        }
        for y in s.top..s.top + s.height {
            reserved[y * g.width + s.left..y * g.width + s.left + s.width].fill(true);
        }
    }
}
pub(super) fn append_landmarks(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    g: &GridGeometry,
    claimed: &mut [bool],
) {
    for origin in crystal_core::northstar::winona_lots::HOUSE_ORIGINS {
        let Some(s) = lot(frame, cells, g, origin) else {
            continue;
        };
        if (0..s.height).any(|y| {
            (0..s.width).any(|x| {
                let i = (s.top + y) * g.width + s.left + x;
                claimed[i] || mesh.authored_cells.get(i).is_some_and(Option::is_some)
            })
        }) {
            continue;
        }
        let door = [origin[0] / 2 + 1, origin[1] / 2 + 3];
        let snow =
            crate::minnesota::frame_snow_cover(frame, "MnWinona", door.map(|v| v as f32 * 2.))
                >= 0.5;
        // A continuous opaque foundation remains at the old plane under the
        // cutaway only within the original lot. No neighboring street tile,
        // garden or approach is claimed, and no movement data changes.
        for y in s.top..s.top + s.height {
            for x in s.left..s.left + s.width {
                claimed[y * g.width + x] = true;
                let (w, e, n, z) = g.bounds(x, y);
                super::super::append_solid_quad(
                    &mut mesh.solid,
                    [[w, 0., n], [w, 0., z], [e, 0., z], [e, 0., n]],
                    [0., 1., 0.],
                    if snow {
                        [0.83, 0.89, 0.93, 1.]
                    } else {
                        [0.40, 0.38, 0.32, 1.]
                    },
                );
            }
        }
        let mut p = northstar::Paintings::default();
        append(mesh, g, s, &mut p, door, snow);
        p.finish(mesh);
    }
}
pub(super) fn applies(owner: &str, door: [i32; 2], s: Facade) -> bool {
    owner == "MnWinona"
        && art::home(door).is_some_and(Kind::ready)
        && s.style == Timber
        && s.width == 8
        && s.height == 8
        && s.roof_rows == 4
        && s.door == 2
        && !s.double
        && !s.west_sign
}
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    g: &GridGeometry,
    s: Facade,
    paintings: &mut northstar::Paintings,
    door: [i32; 2],
    snow: bool,
) {
    let Some(kind) = art::home(door) else {
        return;
    };
    let (west, _, _, _) = g.bounds(s.left, s.top);
    let (x, _, z, south) = g.bounds(s.left + s.door + 1, s.top + s.height - 1);
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let anchor = Vec3::new(west, 0., south);
    kind.install(mesh, anchor, housewares::unit(g), Vec2::new(x, z), snow);
    // Real source actors near these houses are allowed the same exterior
    // building reveal as original authored cottages. Do not force fading;
    // actual live triangle intersection remains the only trigger.
    mesh.coverage_fade_ranges
        .push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    super::super::mark_authored_rect(
        mesh,
        g,
        [s.left, s.top, s.width, s.height],
        "northstar/street-front",
    );
}

#[cfg(test)]
mod tests {
    use super::super::tests::render;
    use super::*;
    use crate::mesh::tests as fixture;

    #[test]
    fn native_house_reveal_registers_exact_geometry_and_only_real_ray_hits() {
        let g = GridGeometry {
            width: 8,
            height: 8,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let site = Facade {
            left: 0,
            top: 0,
            width: 8,
            height: 8,
            roof_rows: 4,
            door: 2,
            double: false,
            west_sign: false,
            style: Timber,
        };
        for door in [[19, 13], [7, 15], [21, 7]] {
            for snow in [false, true] {
                let mut mesh = TerrainMeshData::default();
                let mut paintings = northstar::Paintings::default();
                append(&mut mesh, &g, site, &mut paintings, door, snow);
                assert_eq!(mesh.coverage_fade_ranges, mesh.solid.cutaway_ranges);
                assert_eq!(mesh.coverage_fade_ranges, mesh.depth_coverage_solid_ranges);
                let range = mesh.coverage_fade_ranges[0].clone();
                let (_, mut groups) = crate::occluder_fade::prepare(mesh.solid);
                assert_eq!(groups.len(), 1);
                crate::occluder_fade::use_source_depth_coverage_fade(&mut groups, &[range.clone()]);
                crate::occluder_fade::use_building_reveal(&mut groups, &[range]);
                assert_eq!(
                    crate::occluder_fade::prepared_reveal_policies(&groups),
                    vec![(false, true, 0.18_f32.to_bits())]
                );
                let group = &groups[0];
                // Genuine nearby actor behind the solid side needs a reveal;
                // the same camera/actor line on the unobstructed west path does not.
                assert!(crate::occluder_fade::prepared_source_blocks(
                    group,
                    Vec3::new(28., 80., 128.),
                    Vec3::new(28., 16., -16.)
                ));
                assert!(!crate::occluder_fade::prepared_source_blocks(
                    group,
                    Vec3::new(-16., 80., 128.),
                    Vec3::new(-16., 16., -16.)
                ));
            }
        }
    }
    #[test]
    fn complete_native_glacier_lots_render_once_and_reject_corrupted_source() {
        let (width, height) = (64usize, 56usize);
        let count = width * height;
        let mut blank = fixture::source_with_tile(1, 0, 0, 6);
        blank.tileset_id = art::BANK.into();
        let mut sources = vec![blank; count];
        let doors = [[19usize, 13usize], [7, 15], [21, 7]];
        for [x, y] in doors {
            let (l, t) = (2 * x - 2, 2 * y - 6);
            for cy in 0..8 {
                for cx in 0..8 {
                    let (b, g) = art::source(cx, cy);
                    let mut s = fixture::source_with_tile(b, (cx % 4) as u8, (cy % 4) as u8, g);
                    s.tileset_id = art::BANK.into();
                    sources[(t + cy) * width + l + cx] = s;
                }
            }
        }
        let mut frame = fixture::frame(width as u32, height as u32, sources);
        frame.map_id = "MnWinona".into();
        let reserved = vec![false; count];
        let (mesh, claimed) = render(&frame, &reserved);
        assert_eq!(claimed.iter().filter(|&&v| v).count(), 192);
        assert_eq!(mesh.rigid_buildings.len(), 3);
        // Actual production path reserves the complete source before lower
        // priority atlas owners, and early append makes the late route a no-op.
        let grid = GridGeometry {
            width,
            height,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: -32.,
            origin_z: -32.,
        };
        let mut early = TerrainMeshData {
            authored_cells: vec![None; count],
            footing_heights: vec![0.; count],
            ..Default::default()
        };
        let mut reservations = vec![false; count];
        let mut early_claimed = vec![false; count];
        let cells = frame.tiles.iter().collect::<Vec<_>>();
        reserve(&frame, &cells, &grid, &mut reservations);
        assert_eq!(reservations.iter().filter(|v| **v).count(), 192);
        append_landmarks(&mut early, &frame, &cells, &grid, &mut early_claimed);
        assert_eq!(early.rigid_buildings.len(), 3);
        assert_eq!(early_claimed, reservations);
        let mut p = northstar::Paintings::default();
        let mut late = vec![false; count];
        super::super::append_facades(
            &mut early,
            &frame,
            &cells,
            &vec![CellShape::Flat; count],
            &grid,
            &mut late,
            &early_claimed,
            &mut p,
        );
        assert_eq!(early.rigid_buildings.len(), 3);
        assert!(!late.contains(&true));
        frame.tiles[(2 * 13 - 6) * width + 2 * 19 - 2]
            .source
            .tile_index = 1;
        assert_eq!(
            render(&frame, &reserved).1.iter().filter(|&&v| v).count(),
            128
        );
        frame.map_id = "MnRochester".into();
        assert!(!render(&frame, &reserved).1.contains(&true));
    }
}
