//! Fitted copper work and mineral glaze over one complete authored step.
//! Every inlay has a single owner. The support and the room's palette are
//! read at placement time because a connected floor can cross a paint seam.
use std::sync::OnceLock;

use bevy::color::ColorToComponents;
use bevy::math::{IVec2, Quat, Vec3};
use bevy::prelude::Color;
use crystal_render_api::minnesota_places::{self, Inlay, Print};
use crystal_render_api::{VisualSourceRegion, VisualTile};

use super::{CellShape, Surface, SurfaceMeshData};
use crate::model_storage::{include_model, pieces};
use crate::scenery_finish::ATLAS_PAINT_UV;

fn inscription(name: &str) -> Option<&'static pieces::Piece> {
    static INLAYS: OnceLock<Option<pieces::Collection>> = OnceLock::new();
    INLAYS.get_or_init(|| {
        pieces::read(
            include_model!("models/northstar_geology/inscriptions.glb"),
            82_000,
        )
    }).as_ref()?.get(name)
}

fn paint(inks: [[u8; 3]; 4]) -> [Vec3; 4] {
    inks.map(|[r, g, b]| {
        Vec3::from_slice(&Color::srgb_u8(r, g, b).to_linear().to_f32_array()[..3])
    })
}

fn name(kind: Inlay) -> Option<&'static str> {
    Some(match kind {
        Inlay::Trilume => "Trilume",
        Inlay::Twin => "Twin",
        Inlay::Stripe => "Stripe",
        Inlay::Drain => "Drain",
        Inlay::Rivet => "Rivet",
        Inlay::Tread => "Tread",
        Inlay::Vent => "VentPlate",
        Inlay::Spar => "Spar",
        Inlay::Shale => "Shale",
        Inlay::Frost => "Frost",
        Inlay::Lamp => "OilMark",
        Inlay::Key => "MapleKey",
        Inlay::Ripple | Inlay::Wake => return None,
    })
}

pub(super) fn append(
    surface: &Surface<'_>,
    mesh: &mut SurfaceMeshData,
    cells: &[&VisualTile],
    region: Option<&VisualSourceRegion>,
    print: Print,
) -> bool {
    let owner = region.map_or(surface.frame.map_id.as_ref(), |r| r.map_id.as_ref());
    if !crate::minnesota::cave(owner) {
        return false;
    }
    let Some(kind) = minnesota_places::inlay(&print) else {
        return false;
    };
    let Some(name) = name(kind) else {
        // Native receiving pools already animate these reflections.
        return true;
    };
    let origin = region.map_or(IVec2::ZERO, |r| r.origin);
    let first = IVec2::new(print.x, print.y) * 2 + origin - surface.frame.grid_origin;
    let g = surface.grid;
    if first.min_element() < 0 || first.x + 2 > g.width as i32 || first.y + 2 > g.height as i32 {
        return true;
    }
    let x = first.x as usize;
    let z = first.y as usize;
    let i = z * g.width + x;
    let Some(&floor) = surface.heights.get(i) else {
        return true;
    };
    if !floor.is_finite() || ![i, i + 1, i + g.width, i + g.width + 1].into_iter().all(|j| {
        let Some(t) = cells.get(j) else {
            return false;
        };
        !t.priority
            && surface.frame.source_region_at(t.column, t.row) == region
            && surface.frame.source_map_at(t.column, t.row) == owner
            && surface.heights.get(j).is_some_and(|h| (h - floor).abs() < g.tile_height * 0.004)
            && matches!(surface.shapes.get(j),
                Some(CellShape::Flat) | Some(CellShape::PlaneAt { height: 0. }))
    }) {
        return true;
    }
    let Some(model) = inscription(name) else {
        return false;
    };
    let (w, _, n, _) = g.bounds(x, z);
    let root = Vec3::new(w + g.tile_width, floor + g.tile_height * 0.004, n + g.tile_height);
    let scale = Vec3::new(g.tile_width, g.tile_height * 0.65, g.tile_height);
    let inks = paint(print.inks);
    // Reference enamels are the four sRGB colors in northstar_enamel.glaze.
    let original = paint([[255, 243, 153], [248, 166, 58], [39, 132, 143], [20, 48, 69]]);
    model.append(mesh, root, scale, Quat::IDENTITY, |_, normal, glaze, _| {
        let index = original.iter().position(|v| v.distance_squared(glaze) < 0.00001).unwrap_or(3);
        let pigment = inks[index] * (0.71 + 0.27 * normal.y);
        (pigment, ATLAS_PAINT_UV)
    });
    true
}
