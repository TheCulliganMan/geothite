//! Street-level models in source pixels, measured from the southwest corner.
//! The map's exact drawing and native doorway have already been identified.

use std::sync::OnceLock;

use bevy::math::{Quat, Vec2, Vec3};

use super::{Facade, Style, arcades, canal_fronts, clinic_fronts, dwellings, market_fronts};
use crate::mesh::{
    GridGeometry, SurfaceMeshData, TerrainMeshData, housewares, mark_authored_rect, northstar,
};
use crate::model_storage::{Source, pieces};

mod baptism_cabin;
mod civic;

#[cfg(test)]
mod tests;

type Exhibit = fn(&mut SurfaceMeshData, Vec3, Vec3);

#[derive(Clone, Copy)]
enum Drive {
    Wind([f32; 2]),
    Water([f32; 2]),
}

/// A model for an exact parcel, installed after its native drawing is identified.
pub(super) struct Front {
    source: Source<'static>,
    footprint: [f32; 2],
    max_indices: usize,
    flues: &'static [[f32; 3]],
    kitchen: bool,
    drive: Option<Drive>,
    exhibit: Option<Exhibit>,
    // Center in model coordinates and radius in the dial's own source pixels.
    dial: Option<([f32; 3], f32)>,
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
            drive: None,
            exhibit: None,
            dial: None,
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

    const fn wind_driven(mut self, center: [f32; 2]) -> Self {
        self.drive = Some(Drive::Wind(center));
        self
    }

    const fn water_driven(mut self, center: [f32; 2]) -> Self {
        self.drive = Some(Drive::Water(center));
        self
    }

    const fn exhibit(mut self, install: Exhibit) -> Self {
        self.exhibit = Some(install);
        self
    }

    pub(super) const fn clock(mut self, center: [f32; 3], radius: f32) -> Self {
        self.dial = Some((center, radius));
        self
    }

    pub(super) fn place_street(
        &self,
        out: &mut SurfaceMeshData,
        anchor: Vec3,
        scale: Vec3,
        snow: bool,
    ) -> bool {
        let Some(parts) = self.parts() else { return false };
        let drive = match self.drive {
            Some(Drive::Wind(center)) => Some(("WindRotor", center, 86_756.)),
            Some(Drive::Water(center)) => Some(("WaterWheel", center, 86_757.)),
            None => None,
        };
        if drive.is_some_and(|(part, _, _)| !parts.contains_key(part)) {
            return false;
        }
        if !self.place_shell(out, parts, anchor, scale, snow, ["Street", "StreetSnow"]) {
            return false;
        }
        if let Some((part, center, speed)) = drive {
            axle(out, &parts[part], anchor, scale, center, speed);
        }
        if let Some(install) = self.exhibit {
            install(out, anchor, scale);
        }
        true
    }

    /// Match the dial to its case before appending any part of a building.
    pub(super) fn place_shell(
        &self,
        out: &mut SurfaceMeshData,
        parts: &pieces::Collection,
        anchor: Vec3,
        scale: Vec3,
        snow: bool,
        names: [&str; 2],
    ) -> bool {
        let dial = match self.dial {
            Some((center, radius)) => {
                let Some(face) = parts.get("StreetDial") else { return false };
                Some((face, anchor + Vec3::from_array(center) * scale, radius))
            }
            None => None,
        };
        if !shell(out, parts, anchor, scale, snow, names) {
            return false;
        }
        if let Some((face, at, radius)) = dial {
            housewares::dial(out, face, at, scale, Quat::IDENTITY, 0., radius);
        }
        true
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
    if let Some(flag) = parts.get("HarborFlag")
        && let Some([lo, hi]) = flag.x_bounds()
        && hi > lo
    {
        housewares::pennant(out, flag, anchor, unit, Quat::IDENTITY, lo, hi - lo);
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
pub(in crate::mesh) fn axle(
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
    if site.double {
        return false;
    }
    let home = dwellings::select(town, door, site);
    // The two readable reels are built into the Game Corner. Other signed
    // houses need the original placard and its full facade.
    if site.west_sign && (town != "MnMinneapolis" || home.is_none()) {
        return false;
    }
    let canal = canal_fronts::select(town, door, site);
    let arcade = arcades::select(town, door, site);
    let civic = civic::select(town, door, site);
    let standard = matches!(site.style, Style::Clinic | Style::Market)
        && (site.width, site.height, site.roof_rows, site.door) == (8, 8, 4, 2);
    if canal.is_none() && arcade.is_none() && home.is_none() && civic.is_none() && !standard {
        return false;
    }
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, site.top + site.height - 1);
    let mut anchor = Vec3::new(west, 0., south);
    let mut scale = housewares::unit(grid);
    if town == "MnGrandMarais" {
        // Leave 2.5 source pixels inside the rear lane's close-camera
        // clearance. Scale about the real door, not the roof center.
        let sill = (site.door + 1) as f32 * 8.;
        anchor += Vec3::new(0.105 * sill, 0., -2.56) * scale;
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
            if let Some(lot) = canal {
                if !lot.install(out, anchor, scale, snow) {
                    return false;
                }
            } else if let Some(model) = civic {
                if !model.place_street(out, anchor, scale, snow) {
                    return false;
                }
            } else if let Some(model) = home {
                if !dwellings::install(out, model, anchor, scale, snow) {
                    return false;
                }
                if town == "MnR11C00R00" && door == [23, 21] {
                    baptism_cabin::finish(out, start, anchor, scale, snow);
                }
            } else if !arcade.is_some_and(|lot| lot.install(out, anchor, scale, snow)) {
                return false;
            }
        }
    }
    mesh.coverage_fade_ranges.push(start..mesh.solid.positions.len());
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    let rect = [site.left, site.top, site.width, site.height];
    if let Some(lot) = canal {
        lot.front.fire(mesh, anchor, scale, Vec2::new(x, z), snow);
    } else if let Some(model) = civic.or(home) {
        model.fire(mesh, anchor, scale, Vec2::new(x, z), snow);
        if matches!(town, "MnMinneapolis" | "MnStPaul") && site.width >= 8 {
            crate::mesh::atlas_houses::shop_floor(mesh, grid, rect, site.door + 1, snow);
        } else if home.is_some() {
            crate::mesh::atlas_houses::cabin_lawn(mesh, grid, rect, (town, door, site.door + 1), snow);
        }
    }
    mark_authored_rect(mesh, grid, rect, "northstar/street-front");
    true
}
