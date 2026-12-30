//! Boats moored off Minnesota's public piers. These are
//! decorative meshes with no actor, controller or collision footprint.

mod model;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::{
    AlphaMode, App, Assets, Color, Commands, Component, Handle, IVec2, IntoScheduleConfigs, Local,
    Mesh, Mesh3d, MeshMaterial3d, Quat, Query, Res, ResMut, StandardMaterial, Time,
    Transform, UVec2, Update, Vec2, Vec3, Visibility,
};
use crystal_render_api::{VisualWorldFrame, WorldRenderSet};

use self::model::Hull;
use crate::profile::CellShape;
use crate::{
    ReducedMotion, TerrainCacheKey, TerrainRevisionCache, VOXEL_RENDER_LAYER, VoxelViewStatus,
    cave_water, footing,
};

// Addresses are in each town's own 16px movement squares. Keep the far
// wilderness quiet and the boats near the beaches, ferry slips and promenades.
fn moorings(map: &str) -> &'static [(i32, i32, Hull)] {
    use Hull::{Canoe, Catboat, Cutter, Sloop, Sunfish};
    match map {
        "MnBemidji" => &[(32, 33, Cutter)],
        "MnBoundaryWaters" => &[(18, 14, Canoe), (87, 14, Canoe)],
        "MnBrainerd" => &[(45, 13, Sunfish), (55, 20, Sloop)],
        "MnDetroitLakes" => &[(15, 28, Sloop), (23, 31, Sunfish)],
        "MnDuluth" => &[
            (29, 69, Cutter),
            (61, 59, Sloop),
            (76, 70, Sunfish),
            (106, 72, Cutter),
        ],
        "MnGrandMarais" => &[(19, 22, Cutter), (11, 28, Sloop)],
        "MnGrandRapids" => &[(22, 38, Sunfish)],
        "MnLakeItasca" => &[(26, 18, Catboat)],
        "MnLeechLake" => &[(38, 18, Catboat), (34, 32, Cutter)],
        "MnMankato" => &[(34, 28, Sloop)],
        "MnMilleLacs" => &[(22, 20, Sloop), (38, 26, Cutter)],
        "MnMinneapolis" => &[(14, 40, Sunfish), (32, 32, Cutter), (22, 60, Catboat)],
        "MnMoorhead" => &[(7, 12, Sunfish)],
        "MnR15C00R00" => &[(38, 17, Hull::Skiff)],
        "MnStCloud" => &[(28, 20, Catboat)],
        "MnStPaul" => &[
            (12, 53, Cutter),
            (31, 53, Catboat),
            (45, 53, Sloop),
            (61, 53, Sunfish),
        ],
        "MnWinona" => &[(27, 8, Cutter)],
        _ => &[],
    }
}

#[derive(Clone, Copy)]
struct Mooring {
    hull: Hull,
    position: Vec3,
    phase: f32,
    marais: bool,
}

#[derive(Default)]
struct Harbor {
    key: Option<TerrainCacheKey>,
    sites: Vec<Mooring>,
}

impl Harbor {
    fn collect(&mut self, frame: &VisualWorldFrame, heights: &[f32]) {
        self.sites.clear();
        let mut inspect = |map: &str, origin: IVec2, size: UVec2| {
            for &(x, y, hull) in moorings(map) {
                let local = IVec2::new(x, y) * 2 + IVec2::ONE;
                let center = local + origin - frame.grid_origin;
                // The entire 3x3 play-square patch must be live, unobscured
                // water on the same map. Reject cropped or padded map edges,
                // nearby reeds, bridge tiles and stale addresses in older packs.
                let margin = IVec2::splat(3);
                if local.min_element() < 3
                    || (local + margin).cmpgt(size.as_ivec2()).any()
                    || center.min_element() < 3
                    || (center + margin).cmpgt(frame.grid_size.as_ivec2()).any()
                {
                    continue;
                }
                // The finished mesh lowers open water and lifts some inland
                // pools. The support plane retains the same half-pixel offset
                // above the surface in either case.
                let index = center.y as usize * frame.grid_size.x as usize + center.x as usize;
                let Some(&support) = heights.get(index) else {
                    continue;
                };
                let clear = (center.y - 3..center.y + 3).all(|row| {
                    (center.x - 3..center.x + 3).all(|column| {
                        let index = row as usize * frame.grid_size.x as usize + column as usize;
                        let at = |tile: &&crystal_render_api::VisualTile| {
                            tile.row == row as u32 && tile.column == column as u32
                        };
                        let tile = frame
                            .tiles
                            .get(index)
                            .filter(at)
                            .or_else(|| frame.tiles.iter().find(at));
                        heights
                            .get(index)
                            .is_some_and(|h| (h - support).abs() < 0.01)
                            && tile.is_some_and(|tile| {
                                !tile.priority
                                    && frame.source_map_at(tile.column, tile.row) == map
                                    && cave_water::live_outdoor_water(tile, map)
                            })
                    })
                });
                if clear {
                    let p = (center.as_vec2() - frame.grid_size.as_vec2() * 0.5) * frame.tile_size;
                    self.sites.push(Mooring {
                        hull,
                        position: Vec3::new(
                            p.x,
                            support + CellShape::Water.surface_height(frame.tile_size.y),
                            p.y,
                        ),
                        phase: ((x * 13 + y * 7) % 37) as f32 * 0.17,
                        marais: map == "MnGrandMarais",
                    });
                }
            }
        };
        for region in frame.source_regions.iter() {
            inspect(&region.map_id, region.origin, region.size);
        }
        if frame.source_regions.is_empty()
            && let Some(size) = frame.source_map_size_core_tiles
        {
            inspect(&frame.map_id, IVec2::ZERO, size * 2);
        }
    }
}

#[derive(Component)]
struct Craft {
    hull: Hull,
    wake: bool,
    original: Handle<Mesh>,
    harbor: Option<Handle<Mesh>>,
}

// Keep the hull, its full swing and its wake within the same authenticated
// 48px mooring. Each boat has room for 20px of hull on either side.
fn marais_hull(hull: Hull) -> Option<crate::mesh::SurfaceMeshData> {
    let (key, size) = match hull {
        Hull::Sloop => ("sailboat", 13.5),
        Hull::Cutter => ("cutter", 9.),
        _ => return None,
    };
    let mut hull = crate::mesh::SurfaceMeshData::default();
    crate::mesh::atlas_art::append(&mut hull, key, [0.; 3], [size; 3], 0.).then_some(hull)
}

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, crate::scene_setup::on_demand(setup)).add_systems(
        Update,
        sync.after(crate::sync_voxel_view)
            .in_set(WorldRenderSet::RenderSync),
    );
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let spray = meshes.add(model::wake().into_mesh());
    for hull in Hull::ALL {
        let material = materials.add(StandardMaterial {
            double_sided: true,
            cull_mode: None,
            perceptual_roughness: 0.78,
            ..Default::default()
        });
        let boat = meshes.add(hull.model().into_mesh());
        let harbor = marais_hull(hull).map(|hull| meshes.add(hull.into_mesh()));
        for (mesh, wake) in [(boat, false), (spray.clone(), true)] {
            commands.spawn((
                Craft {
                    hull,
                    wake,
                    original: mesh.clone(),
                    harbor: harbor.clone(),
                },
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                RenderLayers::layer(VOXEL_RENDER_LAYER),
                NotShadowCaster,
            ));
        }
    }
}

fn pose(site: Mooring, origin: Vec3, unit: f32, t: f32) -> (Transform, Transform) {
    let drift = t * 0.48 + site.phase;
    let wave = t * 2.1 + site.phase;
    let close_moored = matches!(site.hull, Hull::Canoe | Hull::Skiff);
    let swing = if close_moored { 0.21 } else if site.marais { 0.36 } else { 1. };
    let course = if close_moored {
        0.146 + 0.063 * drift.sin()
    } else if site.marais {
        (match site.hull {
            Hull::Sloop => -0.48,
            _ => 1.29,
        }) + 0.11 * drift.sin()
    } else {
        0.53 * site.phase.cos() + 0.28 * drift.sin()
    };
    let heading = Quat::from_rotation_y(course);
    let position = origin
        + site.position
        + Vec3::new(4.35 * drift.sin(), 0., 2.2 * (drift * 1.4).cos()) * unit * swing;
    let boat = Transform {
        translation: position + Vec3::Y * (0.28 * unit * wave.sin()),
        rotation: heading
            * Quat::from_rotation_x(0.115 * swing * (wave * 0.69).sin())
            * Quat::from_rotation_z(0.052 * swing * wave.cos()),
        scale: Vec3::splat(unit),
    };
    let wake = Transform {
        translation: position,
        rotation: heading,
        scale: if close_moored {
            Vec3::new(2.05, 1., 1.51) * (unit * (1. + 0.024 * wave.cos()))
        } else if site.marais {
            Vec3::new(
                2.12,
                1.,
                if site.hull == Hull::Sloop {
                    1.8
                } else {
                    2.12
                },
            ) * (unit * (1. + 0.026 * wave.cos()))
        } else {
            Vec3::splat(unit * (1. + 0.073 * wave.cos()))
        },
    };
    (boat, wake)
}

#[allow(clippy::too_many_arguments)]
fn sync(
    frame: Res<VisualWorldFrame>,
    status: Res<VoxelViewStatus>,
    cache: Res<TerrainRevisionCache>,
    time: Res<Time>,
    reduced: Option<Res<ReducedMotion>>,
    mut harbor: Local<Harbor>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut fleet: Query<(
        &Craft,
        &mut Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let retained = cache.built_frame.as_ref().filter(|source| {
        frame.active && status.active && source.connected_source_shift(&frame).is_some()
    });
    let Some((source, offset)) = retained.zip(crate::retained_terrain_transform(&frame, &cache))
    else {
        for (_, _, _, _, mut visibility) in &mut fleet {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
        }
        return;
    };
    if harbor.key != cache.key {
        harbor.collect(source, &cache.built_footing_heights);
        harbor.key.clone_from(&cache.key);
    }
    let t = if reduced.is_some_and(|r| r.0) {
        0.
    } else {
        time.elapsed_secs()
    };
    let unit = source.tile_size.min_element() / 8.;
    for (craft, mut mesh, handle, mut transform, mut visibility) in &mut fleet {
        let distance = |site: &Mooring| {
            let p = offset.translation + site.position;
            Vec2::new(p.x, -p.z).distance_squared(frame.view_center)
        };
        let nearest = harbor
            .sites
            .iter()
            .filter(|s| s.hull == craft.hull)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let Some(&site) = nearest else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        };
        let selected = craft
            .harbor
            .as_ref()
            .filter(|_| site.marais && !craft.wake)
            .unwrap_or(&craft.original);
        if &mesh.0 != selected {
            mesh.0 = selected.clone();
        }
        let (boat, wake) = pose(site, offset.translation, unit, t);
        // Fade out before a canoe or swimmer reaches the hull.
        // The same material serves the hull and its waterline.
        let point = Vec2::new(boat.translation.x, -boat.translation.z);
        let clearance = frame
            .actors
            .iter()
            .map(|actor| footing::actor_ground_point(&frame, actor).distance(point) / unit)
            .fold(f32::INFINITY, f32::min);
        let minimum = if site.marais { 31. } else { 23. };
        let opacity = ((clearance - minimum) / 10.).clamp(0., 1.);
        let tint = Color::srgba(1., 1., 1., opacity);
        if !craft.wake
            && materials
                .get(&handle.0)
                .is_some_and(|m| m.base_color != tint)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.base_color = tint;
            material.alpha_mode = if opacity < 1. {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            };
        }
        let expected = if opacity > 0. {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *visibility != expected {
            *visibility = expected;
        }
        let next = if craft.wake { wake } else { boat };
        if *transform != next {
            *transform = next;
        }
    }
}

#[cfg(test)]
mod tests;
