//! Register mineral detail on the completed three-dimensional surface.
use super::*;
use crate::minnesota::habitat::{self, Habitat};
use crate::minnesota::{self, SnowLine};
use bevy::prelude::Vec2;

pub(super) fn local_geology(map: &str) -> bool {
    minnesota::route(map) || matches!(map, "MnDuluth" | "MnBrainerd" | "MnBemidji")
}

/// Register after the last slope deformation. Winter coverage uses the
/// original position in the owning map, even on a connected map's shoulder.
pub(super) fn finish_on_map(
    surface: &mut SurfaceMeshData,
    g: &GridGeometry,
    frame: &VisualWorldFrame,
) {
    let regional = |map: &str| {
        local_geology(map)
            || !matches!(SnowLine::for_ground(frame.snow_ground, map), SnowLine::Clear)
    };
    let local = regional(&frame.map_id) || frame.source_regions.iter().any(|r| regional(&r.map_id));
    register(
        surface,
        g,
        frame.grid_origin.to_array(),
        &frame.source_regions,
        local.then_some(frame),
    );
}

fn register(
    surface: &mut SurfaceMeshData,
    g: &GridGeometry,
    origin: [i32; 2],
    regions: &[crystal_render_api::VisualSourceRegion],
    regional: Option<&VisualWorldFrame>,
) {
    // Several adjacent facets share an owner. Cache only that tile's
    // transform and melt line so fractional samples still vary by vertex.
    let mut last_tile = None;
    let mut tile_origin = Vec2::ZERO;
    let mut rock_origin = Vec2::ZERO;
    let mut snow = SnowLine::Clear;
    let mut mineral = 0.;
    for (i, (position, uv)) in surface.positions.iter().zip(&mut surface.uvs).enumerate() {
        if uv[0] >= -9000. {
            continue;
        }
        let source = super::mineral_coords::point(*position, *uv, g, origin, regions);
        let target = Vec2::new(
            g.origin_x + source.x * g.tile_width,
            g.origin_z + source.y * g.tile_height,
        );
        let placed = Vec2::new(position[0], position[2]);
        let delta = placed - target;
        // Repeated objects can retain distant donor paint. That is not proof
        // of a local geological deformation and must not relocate their art.
        if delta.length() > g.tile_width.max(g.tile_height) * 4. {
            continue;
        }
        // All geometry fitting has finished. The same native material and
        // source-map phase now follow the real slope in each projection.
        uv[0] -= delta.x;
        uv[1] -= delta.y;
        if let Some(frame) = regional
            && (-50_000.0..-30_000.0).contains(&uv[1])
        {
            let col = (source.x.floor() as u32).min(frame.grid_size.x.saturating_sub(1));
            let row = (source.y.floor() as u32).min(frame.grid_size.y.saturating_sub(1));
            if last_tile != Some((col, row)) {
                tile_origin = frame.scenery_grid_origin_at(col, row).as_vec2();
                let owner = frame.scenery_map_at(col, row);
                snow = SnowLine::for_ground(frame.snow_ground, owner);
                rock_origin = tile_origin + Vec2::from_array(habitat::origin(owner));
                mineral = if local_geology(owner) {
                    let local = Vec2::new(col as f32 + 0.5, row as f32 + 0.5) + tile_origin;
                    // Continuous pigment ramp in voxel_surface. Zero retains
                    // the original bed in adjacent unclassified terrain.
                    match Habitat::at(owner, local.to_array()) {
                        Habitat::Iron => 0.25,
                        Habitat::Bluffs | Habitat::Bottomland => 0.5,
                        // The two offshore stacks weather below the spray line.
                        // Keep a one-cell margin for sculpted cap and foot vertices.
                        Habitat::Superior
                            if super::mountain_flanks::offshore_center(owner)
                                .is_some_and(|center| (local - center).abs().max_element() < 9.) =>
                        {
                            1.25
                        }
                        Habitat::Superior => 1.,
                        _ => 0.75,
                    }
                } else {
                    0.
                };
                last_tile = Some((col, row));
            }
            let cover = snow.cover((source + tile_origin).to_array());
            // Preserve the linear shading and register every vertex of a
            // face together, including bare stone along the melting edge.
            let [red, green, blue, alpha] = surface.colors[i];
            let value = 0.2126 * red / 0.35 + 0.7152 * green / 0.245 + 0.0722 * blue / 0.12;
            // The regional shader uses red only for contact shadow,
            // saturating before white. Reserve values above white for
            // windblown dust or packed snow on the last walkable stone.
            let shade = if mineral > 0. { value.min(1.) } else { value };
            surface.colors[i] = [shade, cover, mineral, alpha];
            if mineral > 0. {
                // One continuous register across connected streets and routes.
                // Melt lines above are local to the owning map. Cracks and
                // strata follow the final position, including the wall inset.
                let p = placed - Vec2::new(g.origin_x, g.origin_z)
                    + rock_origin * Vec2::new(g.tile_width, g.tile_height);
                *uv = [-10_000. - p.x, -80_000. - p.y];
            } else {
                uv[1] -= 40_000.;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::{IVec2, UVec2, Vec3};

    fn finish(
        surface: &mut SurfaceMeshData,
        g: &GridGeometry,
        origin: [i32; 2],
        regions: &[crystal_render_api::VisualSourceRegion],
    ) {
        register(surface, g, origin, regions, None);
    }

    fn fixture(g: &GridGeometry, origin: [i32; 2], tag: f32) -> SurfaceMeshData {
        let source = [
            Vec3::new(2., 0., 3.),
            Vec3::new(2., 2., 3.),
            Vec3::new(3., 2., 3.),
        ];
        let mut mesh = SurfaceMeshData::default();
        mesh.positions = source
            .map(|p| {
                [
                    g.origin_x + p.x * g.tile_width + p.y * g.tile_width * 0.35,
                    p.y * g.tile_height,
                    g.origin_z + p.z * g.tile_height - p.y * g.tile_height * 0.40,
                ]
            })
            .to_vec();
        mesh.uvs = source
            .map(|p| {
                [
                    -10000. - (p.x + origin[0] as f32) * g.tile_width,
                    -tag - (p.z + origin[1] as f32) * g.tile_height,
                ]
            })
            .to_vec();
        mesh.normals = vec![[0., 0., 1.]; 3];
        mesh.colors = vec![[0.34, 0.22, 0.11, 1.]; 3];
        mesh.indices = vec![0, 1, 2];
        mesh
    }

    #[test]
    fn sculpted_stone_paint_covers_the_real_slope_without_changing_pigment_or_geometry() {
        for size in [8., 32., 64.] {
            for tag in [20000., 40000., 60000.] {
                let g = GridGeometry {
                    width: 12,
                    height: 12,
                    tile_width: size,
                    tile_height: size,
                    origin_x: -size * 6.,
                    origin_z: -size * 6.,
                };
                let origin = [20, 10];
                let mut mesh = fixture(&g, origin, tag);
                let original = mesh.clone();
                finish(&mut mesh, &g, origin, &[]);
                for (p, uv) in mesh.positions.iter().zip(&mesh.uvs) {
                    let actual = Vec2::new(p[0] - g.origin_x, p[2] - g.origin_z)
                        + Vec2::new(origin[0] as f32 * size, origin[1] as f32 * size);
                    assert!((uv[0] - (-10000. - actual.x)).abs() < 0.01);
                    assert!((uv[1] - (-tag - actual.y)).abs() < 0.01);
                }
                assert_eq!(mesh.positions, original.positions);
                assert_eq!(mesh.normals, original.normals);
                assert_eq!(mesh.colors, original.colors);
                assert_eq!(mesh.indices, original.indices);
                assert_ne!(
                    mesh.uvs[1][1], original.uvs[1][1],
                    "a sloped wall must not repeat one flat-coordinate row"
                );
            }
        }
    }

    #[test]
    fn winter_rock_follows_the_owning_melt_line_without_moving_the_sculpt() {
        let g = GridGeometry {
            width: 12,
            height: 12,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut frame = VisualWorldFrame {
            map_id: "MnElyShorePass".into(),
            grid_origin: IVec2::new(10, 8),
            grid_size: UVec2::splat(12),
            ..Default::default()
        };
        let origin = frame.grid_origin.to_array();
        let rock = fixture(&g, origin, 40000.);
        let mut registered = rock.clone();
        finish(&mut registered, &g, origin, &[]);
        let mut winter = rock.clone();
        finish_on_map(&mut winter, &g, &frame);
        assert_eq!(winter.positions, rock.positions);
        assert_eq!(winter.normals, rock.normals);
        assert_eq!(winter.indices, rock.indices);
        for (i, expected) in [0.5, 0.5, 0.375].into_iter().enumerate() {
            assert_eq!(winter.colors[i][1], expected);
            assert_eq!(winter.uvs[i][1], registered.uvs[i][1] - 40000.);
        }
        let shift = IVec2::new(-96, 0);
        frame.source_regions = [crystal_render_api::VisualSourceRegion {
            map_id: frame.map_id.clone(),
            origin: shift,
            size: UVec2::splat(96),
        }]
        .into();
        frame.grid_origin += shift;
        frame.map_id = "MnGrandMarais".into();
        let mut connected = rock.clone();
        finish_on_map(&mut connected, &g, &frame);
        assert_eq!(winter, connected);
        frame.source_regions = Default::default();
        frame.grid_origin -= shift;
        let mut thawed = rock.clone();
        finish_on_map(&mut thawed, &g, &frame);
        assert_eq!(thawed.colors, rock.colors);
        frame.map_id = "MnBemidji".into();
        let mut summer = fixture(&g, origin, 60000.);
        let mut comparison = summer.clone();
        finish_on_map(&mut summer, &g, &frame);
        finish(&mut comparison, &g, origin, &[]);
        assert_eq!(summer, comparison, "volcanic paint has a separate shader");
    }

    #[test]
    fn thaw_preserves_route_geology_but_releases_the_mankato_snow_material() {
        let g = GridGeometry {
            width: 12, height: 12, tile_width: 8., tile_height: 8.,
            origin_x: 0., origin_z: 0.,
        };
        // The original raw native exposed rock families include the Mankato
        // 0a all-WALL stone and Route3 0a/68..73 mountain courses. Their
        // sculpt already emits this exact mineral shader tag.
        for (map,origin) in [("MnMankato",[12,8]),("MnR03C00R00",[8,60]),("MnR03C00R01",[32,8])] {
            let mut frame = VisualWorldFrame {
                map_id: map.into(), grid_origin: IVec2::from_array(origin),
                grid_size: UVec2::splat(12), snow_ground: Some(true),
                ..Default::default()
            };
            let rock = fixture(&g, origin, 40000.);
            let mut clear = rock.clone();
            finish(&mut clear, &g, origin, &[]);
            let mut winter = rock.clone();
            finish_on_map(&mut winter, &g, &frame);
            assert_eq!(winter.positions, clear.positions);
            assert_eq!(winter.normals, clear.normals);
            assert_eq!(winter.indices, clear.indices);
            let offset = habitat::origin(map);
            let mineral = if minnesota::route(map) { 0.5 } else { 0. };
            for (winter_uv, clear_uv) in winter.uvs.iter().zip(&clear.uvs) {
                assert_eq!(winter_uv[0], clear_uv[0]);
                assert_eq!(winter_uv[1], clear_uv[1] - 40_000. - offset[1] * g.tile_height);
            }
            assert!(winter.colors.iter().all(|rgba| rgba[1] == 1. && rgba[2] == mineral));
            frame.snow_ground = Some(false);
            let mut thawed = rock.clone();
            finish_on_map(&mut thawed, &g, &frame);
            if minnesota::route(map) {
                for color in &mut winter.colors {
                    color[1] = 0.;
                }
                assert_eq!(thawed, winter);
            } else {
                assert_eq!(thawed, clear);
            }
            frame.map_id = "MnMankatoGym".into();
            frame.snow_ground = Some(true);
            let mut indoor = rock.clone();
            finish_on_map(&mut indoor, &g, &frame);
            assert_eq!(indoor, clear);
            frame.map_id = map.into();
            let mut unrelated = fixture(&g, origin, 60000.);
            let mut reference = unrelated.clone();
            finish_on_map(&mut unrelated, &g, &frame);
            finish(&mut reference, &g, origin, &[]);
            assert_eq!(unrelated,reference);
        }
    }

    #[test]
    fn projected_detail_keeps_its_source_phase_through_scrolls_and_connected_paint() {
        let g = GridGeometry {
            width: 12,
            height: 12,
            tile_width: 32.,
            tile_height: 32.,
            origin_x: -192.,
            origin_z: -192.,
        };
        let origin = [20, 10];
        let mut a = fixture(&g, origin, 40000.);
        let mut b = a.clone();
        let scroll = GridGeometry {
            origin_x: g.origin_x + 32.,
            origin_z: g.origin_z + 32.,
            ..g
        };
        finish(&mut a, &g, origin, &[]);
        finish(&mut b, &scroll, [21, 11], &[]);
        assert_eq!(
            a, b,
            "source paint must stay fixed when the terrain rectangle shifts"
        );
        let mut active = fixture(&g, origin, 40000.);
        let mut connected = active.clone();
        let shift = IVec2::new(16, -8);
        for uv in &mut connected.uvs {
            uv[0] += shift.x as f32 * 32.;
            uv[1] += shift.y as f32 * 32.;
        }
        let region = [crystal_render_api::VisualSourceRegion {
            map_id: "neighbor".into(),
            origin: shift,
            size: UVec2::splat(80),
        }];
        finish(&mut active, &g, origin, &region);
        finish(&mut connected, &g, origin, &region);
        for (a, b) in active.uvs.iter().zip(&connected.uvs) {
            assert!((b[0] - a[0] - shift.x as f32 * 32.).abs() < 0.001);
            assert!((b[1] - a[1] - shift.y as f32 * 32.).abs() < 0.001);
        }
    }

    #[test]
    fn atlas_paint_other_domains_and_distant_repeated_art_are_preserved() {
        let g = GridGeometry {
            width: 12,
            height: 12,
            tile_width: 8.,
            tile_height: 8.,
            origin_x: 0.,
            origin_z: 0.,
        };
        let mut mesh = fixture(&g, [0, 0], 40000.);
        mesh.uvs[0] = [0.25, 0.5];
        mesh.uvs[1] = crate::scenery_finish::SOURCE_STONE_UV;
        mesh.positions[2][0] += g.tile_width * 32.;
        let original = mesh.clone();
        finish(&mut mesh, &g, [0, 0], &[]);
        assert_eq!(mesh, original);
    }
}
