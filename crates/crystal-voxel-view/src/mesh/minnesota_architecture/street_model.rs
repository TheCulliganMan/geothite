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

/// Tiny source-authenticated, lot-local relief fit. The incoming native
/// artwork has specific ornamental overhangs or a buried foundation sole:
/// move only those edge courses, leaving doorway, roof and floor geometry.
#[derive(Clone, Copy)]
pub(super) enum LotReliefFit {
    BemidjiBrass,
    StCloudBrass,
    BrainerdTimber,
    MankatoFoundation,
    MoorheadSnow,
}
impl LotReliefFit {
    pub(super) fn clinic(town: &str, door: [i32;2]) -> Option<Self> {
        match (town,door) {
            ("MnBemidji",[31,9])=>Some(Self::BemidjiBrass),
            ("MnStCloud",[7,9])=>Some(Self::StCloudBrass),
            ("MnBrainerd",[9,21])=>Some(Self::BrainerdTimber),
            ("MnMankato",[21,11])=>Some(Self::MankatoFoundation),
            _=>None,
        }
    }
    pub(super) fn merchant(town: &str, door: [i32;2], snow: bool) -> Option<Self> {
        match (town,door,snow) {
            ("MnMankato",[33,21],_)=>Some(Self::MankatoFoundation),
            ("MnMoorhead",[25,11],true)=>Some(Self::MoorheadSnow),
            _=>None,
        }
    }
    // Shrink the last source pixel of the ornament toward the exact lot
    // boundary. The inner seam and original surface heights stay fixed;
    // the reciprocal Jacobian keeps faceted timber/brass normals correct.
    fn horizontal(x: f32, left: f32, right: f32) -> (f32,f32) {
        if (-left..1.).contains(&x) {
            let k=1./(1.+left);
            (1.+(x-1.)*k,k)
        } else if (63. ..=64.+right).contains(&x) {
            let k=1./(1.+right);
            (63.+(x-63.)*k,k)
        } else { (x,1.) }
    }
    fn front(z: f32, protrusion: f32) -> (f32,f32) {
        if (-1. ..=protrusion).contains(&z) {
            let k=1./(1.+protrusion);
            (-1.+(z+1.)*k,k)
        } else { (z,1.) }
    }
    pub(super) fn apply(self, out: &mut SurfaceMeshData, first: usize, anchor: Vec3, unit: Vec3) {
        for i in first..out.positions.len() {
            let p=Vec3::from_array(out.positions[i]);
            let mut q=(p-anchor)/unit;
            let original=q;
            let mut derivative=Vec3::ONE;
            match self {
                // Actual GLB brass lip extrema z+.201044 and +.066707.
                // Only their authenticated high/corner trim regions, never
                // the doorway or full facade depth, receive the relief fit.
                Self::BemidjiBrass if (53.4..55.).contains(&q.y) && (16.0..48.).contains(&q.x) => {
                    (q.z,derivative.z)=Self::front(q.z,0.202);
                }
                Self::StCloudBrass if (14.4..49.).contains(&q.y) && (56.2..57.4).contains(&q.x) => {
                    (q.z,derivative.z)=Self::front(q.z,0.068);
                }
                // Actual structural timber's x extrema -.595974 / +64.55259.
                Self::BrainerdTimber if (4.0..34.1).contains(&q.y) && (-61.1..-10.9).contains(&q.z) => {
                    (q.x,derivative.x)=Self::horizontal(q.x,0.597,0.554);
                }
                // The same authored bluestone sole extends 0.01976 pixels
                // below grade in both Mankato public lots. No visible stone,
                // curb or original doorway datum is lowered or raised.
                Self::MankatoFoundation if (-0.0205..0.).contains(&q.y)
                    && (11.7..36.3).contains(&q.x) && (-8.95..-0.45).contains(&q.z) => {
                    q.y=0.;
                }
                // Only the imported seasonal roof drift's outside edges;
                // each is 0.27817 pixels over the identical clear lot.
                Self::MoorheadSnow if (52.8..54.).contains(&q.y) && (-60.8..-7.7).contains(&q.z) => {
                    (q.x,derivative.x)=Self::horizontal(q.x,0.280,0.280);
                }
                _=>{}
            }
            if q!=original {
                out.positions[i]=(anchor+q*unit).to_array();
                if derivative != Vec3::ONE {
                    let normal=Vec3::from_array(out.normals[i]);
                    out.normals[i]=(normal/derivative).normalize_or(normal).to_array();
                }
            }
        }
    }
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
