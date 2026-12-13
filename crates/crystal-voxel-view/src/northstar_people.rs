//! Northstar's individual human meshes share the field skeleton and all its
//! animation controllers. The source name is also the worker cache identity.
mod clothes;
mod face;
mod gear;
mod player;
mod proportions;
mod surface;

use crate::mesh::SurfaceMeshData;
use crate::npc_appearance::Look;
use crate::open_people::PersonRig;
use bevy::math::Vec3;
use bevy::prelude::Mesh;
use bevy::render::mesh::VertexAttributeValues;
use crystal_render_api::northstar_cast as designs;
use designs::{CAST, Cut, Design};
pub(crate) use surface::Figure;

pub(crate) const BONES: [&str; 17] = surface::BONES;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Model(u8);

impl Model {
    pub(crate) fn find(source: &str) -> Option<Self> {
        if !source.starts_with("mn_") {
            return None;
        }
        let source = match source {
            "mn_portrait_champion" => "mn_casey",
            "mn_portrait_city_cyclist_m" => "mn_city_cyclist_m",
            "mn_portrait_city_cyclist_f" => "mn_city_cyclist_f",
            "mn_player_m_bike" | "mn_player_m_canoe" => "mn_player_m",
            "mn_player_f_bike" | "mn_player_f_canoe" => "mn_player_f",
            _ => source,
        };
        CAST.iter()
            .position(|d| d.source == source)
            .map(|i| Self(i as u8))
    }
    fn design(self) -> &'static Design {
        &CAST[self.0 as usize]
    }
    pub(crate) fn source(self) -> &'static str {
        self.design().source
    }
    pub(crate) fn look(self) -> Look {
        let d = self.design();
        let rgb = |x: u32| [(x >> 16) as u8, (x >> 8) as u8, x as u8];
        Look {
            base: if d.female {
                "human-female"
            } else {
                "human-male"
            },
            texture_key: d.source,
            shirt: rgb(d.top),
            lower: rgb(d.bottom),
            hair: rgb(d.hair_color),
            hairstyle: "none",
            hat: "none",
            costume: "northstar",
            accessories: "",
            width: d.width,
            height: d.height,
        }
    }
    pub(crate) fn long_coat(self) -> bool {
        matches!(
            self.design().cut,
            Cut::Robe | Cut::Formal | Cut::Dress | Cut::Coat | Cut::Skirt | Cut::Peacoat
        )
    }
    fn figure(self) -> Figure {
        let d = self.design();
        if matches!(d.source, "mn_player_m" | "mn_player_f") {
            return player::starter(d);
        }
        let mut data = Figure::default();
        clothes::build(&mut data, d);
        face::build(&mut data, d);
        gear::build(&mut data, d);
        proportions::fit(&mut data, d);
        data
    }
    pub(crate) fn mesh(self, rig: &PersonRig) -> (Mesh, (Vec3, Vec3)) {
        Self::skin(self.figure(), rig)
    }

    pub(crate) fn player_mesh(
        self,
        rig: &PersonRig,
        style: crystal_render_api::PlayerStyle,
    ) -> (Mesh, (Vec3, Vec3)) {
        Self::skin(player::figure(self.design(), style), rig)
    }

    fn skin(figure: Figure, rig: &PersonRig) -> (Mesh, (Vec3, Vec3)) {
        let Figure {
            positions,
            normals,
            colors,
            indices,
            mut joints,
            weights,
        } = figure;
        for ids in &mut joints {
            *ids = ids.map(|slot| rig.northstar_bones[slot as usize]);
        }
        let mut surface = SurfaceMeshData {
            uvs: vec![[0., 0.]; positions.len()],
            positions,
            normals,
            colors,
            indices,
            ..Default::default()
        };
        crate::open_people_skin::shading::apply(rig, &mut surface);
        let mut mesh = surface.into_mesh();
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_JOINT_INDEX,
            VertexAttributeValues::Uint16x4(joints),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
        // Include tall headwear, carried props and the lateral sweep of a cape
        // through a turn. The original envelope also includes extended arms.
        let (min, max) = rig.locomotion_bounds();
        let extra = Vec3::new(0.32, 0.54, 0.67);
        (mesh, (min - extra, max + extra))
    }
}

#[cfg(test)]
mod tests {
    use super::{BONES, CAST, Model};
    use crate::battle_view::trainers;
    use crate::new_bark_actors::character_meshes::{CharacterKind, kind_for_source};
    use std::collections::HashSet;

    #[test]
    fn uncustomized_trainers_wear_the_fitted_field_model() {
        use super::surface::HEAD;
        for source in ["mn_player_m", "mn_player_f"] {
            let model = Model::find(source).expect("default trainer");
            let mesh = model.figure();
            let fitted = super::player::starter(model.design());
            assert_eq!(mesh.positions, fitted.positions);
            assert_eq!(mesh.joints, fitted.joints);
            let mut head_radius = 0_f32;
            let mut shoulder_radius = 0_f32;
            for (p, joints) in mesh.positions.iter().zip(&mesh.joints) {
                if joints[0] == HEAD {
                    // The ponytail is head-weighted too. It trails behind
                    // the skull and can swing well past either shoulder.
                    if p[2] >= 0.0 && p[1] > 2.65 {
                        head_radius = head_radius.max(p[0].abs());
                    }
                } else if (2.2..2.4).contains(&p[1]) && p[0].abs() < 0.49 {
                    shoulder_radius = shoulder_radius.max(p[0].abs());
                }
            }
            assert!(
                head_radius > 0.25 && head_radius < shoulder_radius,
                "{source} cap radius {head_radius} vs shoulders {shoulder_radius}"
            );
        }
    }

    #[test]
    fn cast_has_distinct_indexed_skins_and_shared_portrait_identities() {
        let mut sources = HashSet::new();
        let mut meshes = HashSet::new();
        assert_eq!(CAST.len(), 81);
        for d in CAST {
            assert!(sources.insert(d.source));
            let model = Model::find(d.source).expect("canonical field identity");
            let kind = Some(CharacterKind::Northstar(model));
            assert_eq!(kind_for_source(d.source), kind);
            assert_eq!(trainers::kind(d.source), kind);
            assert_eq!(
                crate::new_bark_actors::authored_source(d.source),
                Some(d.source)
            );
            let f = model.figure();
            let n = f.positions.len();
            assert!(n > 1000 && n <= 24_000);
            assert_eq!(
                [
                    f.normals.len(),
                    f.colors.len(),
                    f.joints.len(),
                    f.weights.len()
                ],
                [n; 4]
            );
            assert!(f.indices.len().is_multiple_of(3));
            assert!(f.indices.iter().all(|&x| (x as usize) < n));
            assert!(f.positions.iter().flatten().all(|x| x.is_finite()));
            assert!(f.colors.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
            assert!(
                f.joints
                    .iter()
                    .flatten()
                    .all(|&j| (j as usize) < BONES.len())
            );
            assert!(
                f.weights
                    .iter()
                    .all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001)
            );
            assert!(
                f.normals
                    .iter()
                    .all(|n| super::Vec3::from_array(*n).is_normalized())
            );
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            use std::hash::{Hash, Hasher};
            for x in f
                .positions
                .iter()
                .flatten()
                .chain(f.colors.iter().flatten())
            {
                x.to_bits().hash(&mut hash);
            }
            assert!(meshes.insert(hash.finish()), "duplicate mesh {}", d.source);
        }
        for (source, target) in [
            ("mn_portrait_champion", "mn_casey"),
            ("mn_portrait_city_cyclist_f", "mn_city_cyclist_f"),
            ("mn_portrait_city_cyclist_m", "mn_city_cyclist_m"),
            ("mn_player_m_bike", "mn_player_m"),
            ("mn_player_f_canoe", "mn_player_f"),
        ] {
            assert_eq!(trainers::kind(source), kind_for_source(target));
        }
        assert_eq!(kind_for_source("teacher"), Some(CharacterKind::Teacher));
        assert!(Model::find("mn_rock").is_none());
    }
    #[test]
    #[ignore = "requires the installed open human rigs"]
    fn every_body_has_two_supported_feet_and_a_valid_pose() {
        use crate::human_locomotion::{HumanLocomotion, ShoeSupport};
        use std::sync::Arc;
        for d in CAST {
            let model = Model::find(d.source).expect("catalogued");
            let kind = CharacterKind::Northstar(model);
            let rig = crate::open_people::get(model.look().base).expect("installed human rig");
            let (mesh, (min, max)) = model.mesh(rig);
            assert!(min.is_finite() && max.is_finite() && min.cmplt(max).all());
            let f = model.figure();
            let ids: Vec<_> = f
                .joints
                .iter()
                .map(|j| j.map(|n| rig.northstar_bones[n as usize]))
                .collect();
            let shoe = ShoeSupport::from_surface(rig, &f.positions, &ids, &f.weights);
            let gait = HumanLocomotion::with_support(rig, kind, Arc::new(shoe));
            let mut pose = rig.nodes.clone();
            for run in [0., 1.] {
                for frame in 0..8 {
                    gait.sample(
                        rig,
                        frame as f32 * std::f32::consts::FRAC_PI_4,
                        run,
                        &mut pose,
                    );
                    assert!(pose.iter().all(|node| node.translation.is_finite()
                        && node.rotation.is_finite()
                        && node.scale.is_finite()));
                    for &joint in &rig.northstar_bones {
                        let index = joint as usize;
                        let matrix =
                            crate::human_locomotion::world(rig, &pose, rig.skin_nodes[index])
                                * rig.inverse_binds[index];
                        assert!(matrix.is_finite() && matrix.determinant() > 0.);
                    }
                }
            }
            assert_eq!(mesh.count_vertices(), f.positions.len());
        }
    }
}
