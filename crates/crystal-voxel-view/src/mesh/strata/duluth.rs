//! The hillside keeps its authored rise, paths and two-cell stair openings.
//! Dress the actual top of solid rock after the shared relief has settled.

use std::sync::OnceLock;

use bevy::math::{IVec2, Quat, UVec2, Vec3};
use crystal_render_api::{VisualTile, VisualTileSource, VisualWorldFrame};

use super::Seat;
use crate::city_lights;
use crate::mesh::{GridGeometry, SurfaceMeshData, TerrainMeshData, outdoor_mountains, wooded_terraces};
use crate::minnesota;
use crate::model_storage::{include_model, pieces};
use crate::profile::CellShape;
use crate::scenery_finish::{ATLAS_PAINT_UV, ATLAS_STONE_UV};

pub(in crate::mesh) fn hill_street(at: IVec2, source: &VisualTileSource) -> bool {
    (4..=83).contains(&at.y)
        && (4..=243).contains(&at.x)
        && !wooded_terraces::duluth_garden(at)
        && matches!(source.tileset_id.as_ref(), "johto" | "johto_modern")
        && matches!(source.metatile_id, 0x68..=0x72)
}

fn library() -> Option<&'static pieces::Collection> {
    static KIT: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    KIT.get_or_init(|| {
        pieces::read(include_model!("models/northstar_geology/rampart.glb"), 24_000)
    })
    .as_ref()
}

pub(in crate::mesh) fn newels(
    surface: &mut SurfaceMeshData,
    ends: [Vec3; 2],
    unit: f32,
    snow: bool,
) -> bool {
    let Some(kit) = library() else { return false };
    let (Some(post), Some(glass), Some(cap)) =
        (kit.get("Newel"), kit.get("RailLight"), kit.get("NewelSnow"))
    else {
        return false;
    };
    let scale = Vec3::splat(unit);
    let paint = |_: Vec3, _: Vec3, rgb: Vec3, _: Vec3, finish: [f32; 2]| (rgb, finish);
    for p in ends {
        post.append_finished(surface, p, scale, Quat::IDENTITY, paint);
        if snow {
            cap.append_finished(surface, p, scale, Quat::IDENTITY, paint);
        }
        let start = surface.positions.len();
        glass.append_finished(surface, p, scale, Quat::IDENTITY, paint);
        let end = surface.positions.len();
        city_lights::mark_window(surface, start..end, start, false);
    }
    true
}

fn facing(source: &VisualTileSource) -> Option<f32> {
    use std::f32::consts::FRAC_PI_2;
    match source.metatile_id {
        0x68 => Some(-FRAC_PI_2),
        0x69 => Some(FRAC_PI_2),
        0x72 => Some(0.),
        _ => None,
    }
}

pub(super) fn shoulder(
    mesh: &mut TerrainMeshData,
    frame: &VisualWorldFrame,
    cells: &[&VisualTile],
    shapes: &[CellShape],
    g: &GridGeometry,
    i: usize,
    seat: Seat,
) {
    let tile = cells[i];
    let at = frame.scenery_grid_origin_at(tile.column, tile.row)
        + IVec2::new(tile.column as i32, tile.row as i32);
    if !hill_street(at, &tile.source) || seat.slope > 0.33 {
        return;
    }
    let seed = super::lattice(at.x.wrapping_add(34), at.y.wrapping_sub(117));
    let coping = facing(&tile.source).filter(|_| seat.slope < 0.13 && seed > 0.67);
    if coping.is_none() && !super::local_minimum(at.x, at.y, 1, super::lattice(at.x - 43, at.y + 83)) {
        return;
    }
    // The chosen vertex may have receded from its nominal grid joint.
    // Keep the whole rotated piece within the four cells meeting there.
    for j in [i, i - 1, i - g.width, i - g.width - 1] {
        let t = cells[j];
        if t.priority
            || mesh.authored_cells[j].is_some()
            || frame.scenery_map_at(t.column, t.row) != "MnDuluth"
            || !hill_street(at, &t.source)
            || !outdoor_mountains::permanent(&t.source, shapes[j])
            || outdoor_mountains::walking_surface(frame, UVec2::new(t.column, t.row))
        {
            return;
        }
    }
    let Some(kit) = library() else { return };
    let [name, verge, drift] = if coping.is_some() {
        ["Coping", "CopingVerge", "CopingSnow"]
    } else if seed < 0.42 {
        ["Jasper", "JasperVerge", "JasperSnow"]
    } else {
        ["Basalt", "BasaltVerge", "BasaltSnow"]
    };
    let snow = minnesota::frame_snow_cover(frame, "MnDuluth", at.as_vec2().to_array());
    let (Some(rock), Some(dressing)) = (
        kit.get(name),
        kit.get(if snow >= 0.5 { drift } else { verge }),
    ) else {
        return;
    };
    let turn = Quat::from_rotation_y(coping.unwrap_or(4.67 * seed - 2.41));
    let unit = g.tile_width.min(g.tile_height);
    let reach = (0.954 - seat.offset).min(0.73 + 0.211 * seed);
    let width = unit * reach / rock.radius().max(dressing.radius());
    let scale = Vec3::new(width, width * (0.917 + 0.211 * seed), width);
    let root = seat.point - Vec3::Y * width * (0.028 + seat.slope * 0.277);
    rock.append(&mut mesh.solid, root, scale, turn, |p, _, rgb, _| {
        let tint = 0.88 + 0.16 * (p.y / width + seed).clamp(0., 1.);
        (rgb * tint, ATLAS_STONE_UV)
    });
    dressing.append(&mut mesh.solid, root, scale, turn, |_, _, rgb, _| (rgb, ATLAS_PAINT_UV));
}
