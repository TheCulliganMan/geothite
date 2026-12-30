//! Fitted copper work, marquetry and mineral glaze on one authored step.
//! Every inlay has a single owner. The support and the room's palette are
//! read at placement time because a connected floor can cross a paint seam.
use std::sync::OnceLock;

use bevy::color::ColorToComponents;
use bevy::math::{IVec2, Quat, Vec3};
use bevy::prelude::Color;
use crystal_render_api::minnesota_places::{self, Inlay, Print};
use crystal_render_api::{VisualSourceRegion, VisualTile};

use super::super::append_solid_quad;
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
    let mineral = if print.is_spindle() {
        None
    } else {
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
        Some(name)
    };
    let origin = region.map_or(IVec2::ZERO, |r| r.origin);
    let first = IVec2::new(print.x, print.y) * 2 + origin - surface.frame.grid_origin;
    let g = surface.grid;
    if first.min_element() < 0 || first.x + 2 > g.width as i32 || first.y + 2 > g.height as i32 {
        return mineral.is_some();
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
        return mineral.is_some();
    }
    let (w, _, n, _) = g.bounds(x, z);
    let root = Vec3::new(w + g.tile_width, floor + g.tile_height * 0.004, n + g.tile_height);
    let scale = Vec3::new(g.tile_width, g.tile_height * 0.65, g.tile_height);
    let inks = paint(print.inks);
    let Some(name) = mineral else {
        spindle(mesh, root, scale, inks);
        return true;
    };
    let Some(model) = inscription(name) else {
        return false;
    };
    // Reference enamels are the four sRGB colors in northstar_enamel.glaze.
    let original = paint([[255, 243, 153], [248, 166, 58], [39, 132, 143], [20, 48, 69]]);
    model.append(mesh, root, scale, Quat::IDENTITY, |_, normal, glaze, _| {
        let index = original.iter().position(|v| v.distance_squared(glaze) < 0.00001).unwrap_or(3);
        let pigment = inks[index] * (0.71 + 0.27 * normal.y);
        (pigment, ATLAS_PAINT_UV)
    });
    true
}

// Bookmatch the four spindle points in pairs of differently cut veneers.
// Each lozenge and its two narrow stringers meet on the same plane. Open
// spaces between pieces leave the underlying boards and grain visible.
fn spindle(out: &mut SurfaceMeshData, root: Vec3, scale: Vec3, inks: [Vec3; 4]) {
    let [light, honey, chestnut, dark] = inks;
    let ivory = light.lerp(Vec3::new(1., 0.78, 0.45), 0.66);
    let walnut = dark * 0.44;
    for (u, v) in [
        (Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::NEG_X),
        (Vec3::NEG_X, Vec3::NEG_Z),
        (Vec3::NEG_Z, Vec3::X),
    ] {
        let mut veneer = |xy: [[f32; 2]; 4], tint: Vec3| {
            let points = xy.map(|[x, y]| (root + (u * x + v * y) * scale).to_array());
            append_solid_quad(out, points, Vec3::Y.to_array(), tint.extend(1.).to_array());
        };
        veneer([[0., 0.93], [0., 1.], [1., 0.], [0.93, 0.]], walnut);
        veneer([[0., 0.88], [0., 0.93], [0.93, 0.], [0.88, 0.]], ivory);
        veneer([[0.46, 0.65], [0.68, 0.68], [0.65, 0.46], [0.55, 0.55]], dark);
        veneer([[0., 0.16], [0., 0.81], [0.17, 0.34], [0., 0.16]], honey);
        veneer([[0.16, 0.], [0.34, 0.17], [0.81, 0.], [0.16, 0.]], walnut);
        veneer([[0.08, 0.08], [0.15, 0.27], [0.33, 0.33], [0.27, 0.15]], chestnut);
    }
    let heart = [Vec3::NEG_X, Vec3::Z, Vec3::X, Vec3::NEG_Z];
    append_solid_quad(
        out,
        heart.map(|d| (root + d * scale * 0.16).to_array()),
        Vec3::Y.to_array(),
        ivory.extend(1.).to_array(),
    );
}
