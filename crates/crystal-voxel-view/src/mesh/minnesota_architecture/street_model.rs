//! Street-level models in source pixels, measured from the southwest corner.
//! The map's exact drawing and native doorway have already been identified.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec2, Vec3};

use super::{Facade, Style, arcades, clinic_fronts, dwellings, market_fronts};
use crate::mesh::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, housewares, mark_authored_rect, northstar,
};
use crate::model_storage::{Source, pieces};

#[cfg(test)]
mod tests;

/// A model for an exact parcel, installed after its native drawing is identified.
pub(super) struct Front {
    source: Source<'static>,
    footprint: [f32; 2],
    max_indices: usize,
    flues: &'static [[f32; 3]],
    kitchen: bool,
    kit: OnceLock<Option<pieces::Collection>>,
}

impl Front {
    pub(super) const fn new(source: Source<'static>, footprint: [f32; 2]) -> Self {
        Self::large(source, footprint, 240_000)
    }

    pub(super) const fn large(source: Source<'static>, footprint: [f32; 2], max_indices: usize) -> Self {
        Self {
            source,
            footprint,
            max_indices,
            flues: &[],
            kitchen: false,
            kit: OnceLock::new(),
        }
    }

    pub(super) const fn heated(mut self, flues: &'static [[f32; 3]]) -> Self {
        self.flues = flues;
        self
    }

    pub(super) const fn kitchen(mut self, flues: &'static [[f32; 3]]) -> Self {
        self.kitchen = true;
        self.heated(flues)
    }

    pub(super) fn fire(
        &self, mesh: &mut TerrainMeshData, anchor: Vec3, unit: Vec3, doorway: Vec2, snow: bool,
    ) {
        if self.kitchen || snow {
            for &outlet in self.flues {
                housewares::flue(mesh, anchor, unit, doorway, outlet);
            }
        }
    }

    pub(super) fn parts(&self) -> Option<&pieces::Collection> {
        self.kit
            .get_or_init(|| pieces::street(self.source, self.max_indices, self.footprint))
            .as_ref()
    }
}

/// Place both seasons on the same lot. Garden plants give way to drifts
/// without changing the doorway or the base shell.
pub(super) fn shell(
    out: &mut SurfaceMeshData,
    parts: &pieces::Collection,
    anchor: Vec3,
    unit: Vec3,
    snow: bool,
    [name, winter]: [&str; 2],
) -> bool {
    let (Some(body), Some(cap)) = (parts.get(name), parts.get(winter)) else {
        return false;
    };
    let seasonal = if snow { Some(cap) } else { parts.get("Garden") };
    for piece in std::iter::once(body).chain(seasonal) {
        housewares::place(out, piece, anchor, unit, Quat::IDENTITY, false);
    }
    true
}

/// Pack an axle in vertical facade coordinates. Carrying the offset in
/// source pixels keeps the shadows attached on sloping and adjacent lots.
pub(super) fn axle(
    out: &mut SurfaceMeshData,
    rotor: &pieces::Piece,
    anchor: Vec3,
    unit: Vec3,
    center: [f32; 2],
    role: f32,
) {
    rotor.append(out, anchor, unit, Quat::IDENTITY, |local, _, ink, _| {
        let p = local / unit;
        let lever = Vec3::new(p.x - center[0], 0., p.y - center[1]);
        (ink, crate::scenery_finish::rotor(role, lever))
    });
}

/// Place a complete lot on its matched native drawing. The entire
/// building, including equipment and any painted surfaces, fades as one.
pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    town: &str,
    door: [i32; 2],
    site: Facade,
    paintings: &mut northstar::Paintings,
    snow: bool,
) -> bool {
    if site.double || site.west_sign {
        return false;
    }
    let arcade = arcades::select(town, door, site);
    let home = dwellings::select(town, door, site);
    let standard = matches!(site.style, Style::Clinic | Style::Market)
        && (site.width, site.height, site.roof_rows, site.door) == (8, 8, 4, 2);
    if arcade.is_none() && home.is_none() && !standard {
        return false;
    }
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    let mut anchor = Vec3::new(west, 0., south);
    let mut scale = housewares::unit(grid);
    if town == "MnGrandMarais" {
        // Leave 2.5 source pixels inside the rear lane's close-camera
        // clearance. Scale about the real door, not the roof center.
        anchor += Vec3::new(2.52, 0., -2.56) * scale;
        scale *= Vec3::new(0.895, 0.92, 0.92);
    }
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let out = &mut mesh.solid;
    match site.style {
        Style::Clinic => {
            if !clinic_fronts::install_at(out, town, door, anchor, scale, snow) {
                return false;
            }
        }
        Style::Market => {
            if !market_fronts::install_at(out, town, door, anchor, scale, snow) {
                return false;
            }
            if town == "MnGrandMarais" {
                market_fronts::paint_gate(&mut paintings.surface, grid, site, anchor, scale);
            }
        }
        _ => {
            if let Some(model) = home {
                if !dwellings::install(out, model, anchor, scale, snow) {
                    return false;
                }
            } else if !arcade.is_some_and(|lot| lot.install(out, anchor, scale, snow)) {
                return false;
            }
        }
    }
    mesh.coverage_fade_ranges.push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    let rect = [site.left, site.top, site.width, site.height];
    if let Some(model) = home {
        model.fire(mesh, anchor, scale, Vec2::new(x, z), snow);
        crate::mesh::atlas_houses::cabin_lawn(mesh, grid, rect, snow);
    }
    mark_authored_rect(mesh, grid, rect, "northstar/street-front");
    true
}
