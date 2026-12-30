//! Native freshwater Pokémon for the Winona and Leech Lake aquariums.
//! The terrain worker can build these without warming a battle or seeing a save.

use std::sync::OnceLock;

use bevy::prelude::{Quat, Vec3};

use super::{Gaze, Model, aquatic, residents};
use crate::mesh::SurfaceMeshData;
use crate::regional_species::{LEFT_FOOT, RIGHT, RIGHT_FOOT, RIGHT_TIP};
use crate::species_rig::point_bounds;

#[derive(Clone, Copy)]
pub(crate) enum Swimmer {
    Pikeling,
    Jiglet,
    Keypout,
    Rillbow,
}

impl Swimmer {
    pub(super) fn model(self) -> &'static Model {
        static SKINS: [OnceLock<Model>; 4] = [const { OnceLock::new() }; 4];
        SKINS[self as usize].get_or_init(|| {
            let (token, palette) = match self {
                Self::Pikeling => residents::PIKELING,
                Self::Jiglet => residents::JIGLET,
                Self::Keypout => residents::KEYPOUT,
                Self::Rillbow => residents::RILLBOW,
            };
            let mut model = Model::new(palette, Gaze::for_species(token));
            assert!(aquatic::sculpt(&mut model, token), "missing nursery sculpt");
            model.finish();
            model
        })
    }

    /// Face down the local +X lane. Keep the same proportions as the battle
    /// sculpt, including the tall lure and the tails curled to one side.
    pub(crate) fn fit(self, length: f32, height: f32, phase: f32) -> SurfaceMeshData {
        let model = self.model();
        let mut mesh = model.mesh.clone();
        let [root, tip] = model.tail.expect("caudal hinges on nursery species");
        let forward = model.neck - tip;
        let align = Quat::from_rotation_y(forward.z.atan2(forward.x));
        let (lo, hi) = point_bounds(mesh.positions.iter().map(|p| align * Vec3::from_array(*p)));
        let center = (lo + hi) * 0.5;
        let radius = mesh.positions.iter().map(|p| {
            let d = align * Vec3::from_array(*p) - center;
            d.x.hypot(d.z)
        }).fold(0., f32::max);
        let scale = (length / (2. * radius)).min(height / (hi.y - lo.y));
        let local = |p: Vec3| (align * p - center) * scale;

        // UV.x selects a hinge and tempo. The fraction offsets the stroke
        // for each lane. UV.y packs a local lever arm, in 1/32 world units.
        let stroke = 86_712. + self as usize as f32 + phase / 16.;
        for (i, &joint) in model.owners.iter().enumerate() {
            let p = local(Vec3::from_array(mesh.positions[i]));
            mesh.positions[i] = p.to_array();
            mesh.normals[i] = (align * Vec3::from_array(mesh.normals[i])).to_array();
            mesh.uvs[i] = match joint {
                RIGHT | RIGHT_TIP => {
                    let d = p - local(root);
                    [stroke, lever(d.x, d.z)]
                }
                LEFT_FOOT | RIGHT_FOOT => {
                    let d = p - local(model.hinges[joint].expect("pectoral socket"));
                    let side = if joint == LEFT_FOOT { 4. } else { 8. };
                    [stroke + side, lever(d.y, d.z)]
                }
                _ => [86_724., 85_000.],
            };
        }
        mesh
    }
}

/// Pack two components of a pivot arm for the scenery vertex program.
pub(super) fn lever(a: f32, b: f32) -> f32 {
    let encode = |v: f32| (v * 32. + 2048.).round().clamp(0., 4095.) as u32;
    (encode(a) | (encode(b) << 12)) as f32
}
