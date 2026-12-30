//! Northstar's individual human meshes share the field skeleton and all its
//! animation controllers. The source name is also the worker cache identity.
mod authored_body;
mod authored_wardrobe;
mod major_portraits;
mod everyday_portraits;
mod clothes;
pub(crate) mod detail;
mod face;
pub(crate) mod field_ice;
pub(crate) mod field_miner;
mod gear;
mod occupation_authored;
mod player;
mod proportions;
mod surface;
mod wardrobes;

use crate::mesh::SurfaceMeshData;
use crate::npc_appearance::Look;
use crate::open_people::PersonRig;
use bevy::math::Vec3;
use bevy::prelude::Mesh;
use bevy::render::mesh::VertexAttributeValues;
use crystal_render_api::northstar_cast as designs;
use designs::{CAST, Cut, Design, EXTENDED_CAST_GROUPS};
pub(crate) use surface::{BONES, DIGITS, Figure};

/// Pairs of skin joints along the shoulder, elbow and knee on each side.
/// The outward-facing half of the fold is expressed in fitted bind space.
pub(crate) fn bends(rig: &PersonRig) -> [([u16; 2], Vec3); 6] {
    let bone = |slot: u16| rig.northstar_bones[usize::from(slot)];
    std::array::from_fn(|i| {
        let (_, arm, leg) = surface::SIDES[i / 3];
        let (slots, outside) = match i % 3 {
            0 => ([surface::SHOULDERS, arm], Vec3::Y),
            1 => ([arm, arm + 1], Vec3::NEG_Z),
            _ => ([leg, leg + 1], Vec3::Z),
        };
        (slots.map(bone), outside)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Model(u16);

// Static, indexed identities keep lookup and actor-worker requests cheap, even
// in the busy Fairgrounds. Only currently visible bodies are instantiated.
// Voss's current approved native portrait is the short-cropped olive
// greatcoat leader, not the superseded sleeveless blue officer. Keep this
// 3D-only design separate from the verified classic packed sprite/palette.
static VOSS_3D: Design = designs::field_design(
    "mn_portrait_ice_enforcer", false, [1.53, 1.17],
    [0xf7ce9c, 0x252523, 0x4a5a20, 0x202018, 0x323d16, 0xf7ce9c, 0x171918],
    (designs::Hair::Crop, designs::Hat::None, Cut::Peacoat, designs::Mark::Cuffs),
);

// The approved Reed battle card uses burgundy hair and overshirt ink.
// Keep the packed indexed field sprite untouched; only the fitted 3D skin changes.
static REED_3D: Design = designs::field_design(
    "mn_rival_reed", false, [1.35, 1.14],
    [0xffbc8b, 0x85213e, 0xa52952, 0x30283a, 0xffe3ca, 0xf0a743, 0xe3d5bb],
    (designs::Hair::Shag, designs::Hat::None, Cut::Shirt, designs::Mark::Map),
);

static MODELS: std::sync::LazyLock<Vec<&'static Design>> = std::sync::LazyLock::new(|| {
    CAST.iter()
        .chain(EXTENDED_CAST_GROUPS.iter().flat_map(|group| group.iter()))
        .chain(wardrobes::WARDROBES.iter())
        .collect()
});
static MODEL_IDS: std::sync::LazyLock<std::collections::BTreeMap<&'static str, u16>> =
    std::sync::LazyLock::new(|| {
        MODELS
            .iter()
            .enumerate()
            .map(|(i, d)| (d.source, u16::try_from(i).expect("model identity capacity")))
            .collect()
    });

impl Model {
    pub(crate) fn find(source: &str) -> Option<Self> {
        if !source.starts_with("mn_") {
            return None;
        }
        let source = match source {
            "mn_portrait_champion" => "mn_casey",
            "mn_link_trade" => "mn_resident_receptionist_wardrobe_link_trade",
            "mn_link_battle" => "mn_resident_receptionist_wardrobe_link_battle",
            "mn_link_time" => "mn_resident_receptionist_wardrobe_link_time",
            "mn_portrait_city_cyclist_m" => "mn_city_cyclist_m",
            "mn_portrait_city_cyclist_f" => "mn_city_cyclist_f",
            // The field normally publishes canonical model IDs. A direct
            // sprite-bank lookup must resolve to the same North Star rider.
            "mn_player_m_bike" | "mn_player_m_canoe" | "mn_canoe_chris" => "mn_player_m",
            "mn_player_f_bike" | "mn_player_f_canoe" | "mn_canoe_kris" => "mn_player_f",
            _ => source,
        };
        MODEL_IDS.get(source).copied().map(Self)
    }
    pub(crate) fn design(self) -> &'static Design {
        let d = MODELS[usize::from(self.0)];
        match d.source {
            "mn_portrait_ice_enforcer" => &VOSS_3D,
            "mn_rival_reed" => &REED_3D,
            _ => d,
        }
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
        let body = clothes::build(&mut data, d);
        face::build(&mut data, d);
        let first_gear = data.positions.len();
        gear::build(&mut data, d, &body);
        face::fit_head_equipment(&mut data, d, first_gear);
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
            finishes,
        } = figure;
        for ids in &mut joints {
            *ids = ids.map(|slot| rig.northstar_bones[slot as usize]);
        }
        let mut surface = SurfaceMeshData {
            uvs: detail::coordinates(positions.len(), finishes),
            positions,
            normals,
            colors,
            indices,
            ..Default::default()
        };
        crate::open_people_skin::shading::apply_northstar(rig, &mut surface);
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
    use super::{BONES, CAST, DIGITS, Model};
    use crate::battle_view::trainers;
    use crate::new_bark_actors::character_meshes::{CharacterKind, kind_for_source};
    use std::collections::HashSet;

    #[test]
    fn ice_field_chibi_grade_keeps_every_shoe_hand_and_original_battle_figure() {
        use super::{field_ice, surface::HEAD};
        use bevy::math::Vec3;
        let bone_ids = std::array::from_fn(|i| i as u16);
        for source in ["mn_portrait_ice_agent", "mn_portrait_ice_operative", "mn_portrait_ice_enforcer",
            "mn_ice_dax", "mn_ice_tova", "mn_ice_bell"] {
            let m = Model::find(source).unwrap();
            let base = m.figure();
            let mut positions = base.positions.clone();
            let mut normals = base.normals.clone();
            let reach = field_ice::grade(source, &mut positions, &mut normals, &base.joints, &bone_ids).unwrap();
            assert!((0.08..0.4).contains(&reach), "{source} field envelope");
            let head = base.joints.iter().position(|j| j[0] == HEAD).unwrap();
            // The authored face starts with 12 rings of 40 skull points;
            // measure just that continuous skull, not hair or a helmet.
            let span = |ps: &[[f32; 3]]| {
                let (lo, hi) = ps[head..head + 480].iter().map(|p| Vec3::from_array(*p))
                    .fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo,hi), p| (lo.min(p),hi.max(p)));
                hi - lo
            };
            let before = span(&base.positions);
            let after = span(&positions);
            assert!(after.x > before.x * 1.16 && after.y > before.y * 1.08,
                "{source} must improve actual facial silhouette rather than root scale");
            for (i, p) in base.positions.iter().enumerate() {
                if p[1] < 0.49 || matches!(base.joints[i][0], 7 | 10 | 13 | 16) {
                    assert_eq!(positions[i], *p, "{source}: shoe/hand anchor {i}");
                }
            }
            assert!(positions.iter().flatten().all(|x| x.is_finite()));
            assert!(normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
            // Regenerating the same battle model returns exactly the base
            // figure. The field GPU grade is only applied to a separate copy.
            assert_eq!(m.figure().positions, base.positions);
        }
        let player = Model::find("mn_player_m").unwrap().figure();
        let mut p = player.positions.clone();
        let mut n = player.normals.clone();
        assert!(field_ice::grade("mn_player_m", &mut p, &mut n, &player.joints, &bone_ids).is_none());
        assert_eq!(p, player.positions);
        assert_eq!(n, player.normals);
    }

    #[test]
    fn ice_uniforms_share_the_field_palette_and_skin_the_frost_crest_to_the_coat() {
        use super::surface::{CHEST, SHOULDERS, pigment};
        for source in [
            "mn_portrait_ice_agent", "mn_portrait_ice_operative", "mn_portrait_ice_enforcer",
            "mn_ice_dax", "mn_ice_tova", "mn_ice_bell",
        ] {
            let d = crystal_render_api::northstar_cast::find(source).unwrap();
            let model = Model::find(source).unwrap();
            assert_eq!((d.skin, d.top, d.bottom, d.hair_color), (model.design().skin,
                model.design().top, model.design().bottom, model.design().hair_color));
            let f = model.figure();
            let icy = pigment(0xc0a36b);
            let mut front = false;
            let mut back = false;
            for ((p, c), j) in f.positions.iter().zip(&f.colors).zip(&f.joints) {
                if *c == icy && matches!(j[0], CHEST | SHOULDERS) {
                    front |= p[2] > 0.15;
                    back |= p[2] < -0.15;
                }
            }
            assert!(front && back, "{source}: missing front or back skin-bound crystal");
        }
    }
    #[test]
    fn voss_native_revised_olive_coat_preserves_the_existing_body_and_skin() {
        let model=Model::find("mn_portrait_ice_enforcer").unwrap();
        let old=CAST.iter().find(|d|d.source==model.source()).unwrap();
        let d=model.design();
        assert_eq!((d.height,d.width,d.female),(old.height,old.width,old.female));
        assert_eq!(d.top,0x4a5a20);
        assert_eq!(d.accent,0xc0a36b);
        assert!(d.hair==super::designs::Hair::Crop);
        let f=model.figure();
        assert_eq!(f.positions.len(),f.joints.len());
        assert_eq!(f.positions.len(),f.weights.len());
        assert!(f.positions.iter().flatten().all(|x|x.is_finite()));
        assert!(f.weights.iter().all(|w|(w.iter().sum::<f32>()-1.).abs()<0.0001));
        for joint in [5u16,6,8,9] {
            assert!(f.joints.iter().zip(&f.colors).any(|(j,c)|j[0]==joint && c[1]>c[0] && c[0]>c[2]),"olive sleeve must cover live arm joint {joint}");
        }
    }

    #[test]
    fn uncustomized_trainers_wear_the_fitted_field_model() {
        use super::surface::HEAD;
        for source in ["mn_player_m", "mn_player_f"] {
            let model = Model::find(source).expect("default trainer");
            let mesh = model.figure();
            let fitted = super::player::starter(model.design());
            assert_eq!(mesh.positions, fitted.positions);
            assert_eq!(mesh.joints, fitted.joints);
            for [knuckle, _, thumb] in DIGITS {
                for joint in [knuckle, thumb] {
                    assert!(
                        mesh.joints.iter().zip(&mesh.weights).any(|(ids, weights)| {
                            ids.iter().zip(weights).any(|(&id, &w)| id == joint && w > 0.8)
                        }),
                        "{source} has no moving vertices on {}",
                        BONES[usize::from(joint)],
                    );
                }
            }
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
    fn anatomical_fit_preserves_graded_heads_and_keeps_occupational_veils_attached() {
        use super::surface::{Figure, HEAD};
        for source in [
            "mn_portrait_fisher",
            "mn_var_schoolboy_copper",
            "mn_var_beekeeper",
            "mn_story_ivy",
        ] {
            let model = Model::find(source).expect("native role");
            let d = model.design();
            let mut figure = Figure::default();
            let body = super::clothes::build(&mut figure, d);
            super::face::build(&mut figure, d);
            let gear = figure.positions.len();
            super::gear::build(&mut figure, d, &body);
            let original = figure.positions.clone();
            super::face::fit_head_equipment(&mut figure, d, gear);
            if source == "mn_var_beekeeper" {
                let head_prop = (gear..figure.positions.len())
                    .find(|&i| figure.joints[i][0] == HEAD)
                    .expect("native head wearable geometry");
                assert_ne!(original[head_prop], figure.positions[head_prop]);
                assert!(figure.positions[head_prop][0].abs() <= original[head_prop][0].abs());
            }
            let fitted = figure.positions.clone();
            let weights = figure.weights.clone();
            let joints = figure.joints.clone();
            super::proportions::fit(&mut figure, d);
            for (i, joint) in figure.joints.iter().enumerate() {
                if joint[0] == HEAD {
                    assert_eq!(
                        figure.positions[i], fitted[i],
                        "{source} head was fitted twice"
                    );
                }
            }
            assert_eq!(figure.weights, weights);
            assert_eq!(figure.joints, joints);
            assert!(
                figure
                    .positions
                    .iter()
                    .zip(fitted)
                    .any(|(p, old)| *p != old)
            );
        }
    }

    #[test]
    fn native_road_wardrobes_and_civilian_designs_have_weighted_model_identities() {
        use std::collections::HashSet;
        let mut sources = HashSet::new();
        for d in super::MODELS.iter() {
            assert!(sources.insert(d.source), "duplicate {}", d.source);
            let model = Model::find(d.source).expect("shared authored identity");
            assert_eq!(model.source(), d.source);
            assert_eq!(
                kind_for_source(d.source),
                Some(CharacterKind::Northstar(model))
            );
            assert_eq!(
                trainers::kind(d.source),
                Some(CharacterKind::Northstar(model))
            );
            assert_eq!(
                crate::new_bark_actors::authored_source(d.source),
                Some(d.source)
            );
        }
        // 448 after Ivy, + one portrait-matched named Jo, + silver and
        // copper fossil researcher wardrobes. Jo's original patch updated
        // the CAST count but not this aggregate identity receipt.
        assert_eq!(sources.len(), 461);
        for added in ["mn_story_jo", "mn_var_fossil_researcher_silver",
                      "mn_var_fossil_researcher_copper"] {
            assert!(sources.contains(added), "missing exact named identity {added}");
        }
        let json: serde_json::Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/npcs/route-variety-v1/wardrobes.json"
        ))
        .unwrap();
        let researchers: serde_json::Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/npcs/route-variety-v1/researcher-variants.json"
        )).unwrap();
        let occupations:serde_json::Value=serde_json::from_str(include_str!(
            "../../../planning/minnesota/npcs/route-variety-v1/occupation-variants.json"
        )).unwrap();
        let cyclists: serde_json::Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/npcs/route-variety-v1/cyclist-variants.json"
        )).unwrap();
        let local: serde_json::Value = serde_json::from_str(include_str!(
            "../../../planning/minnesota/npcs/route-variety-v1/local-distinct-variants.json"
        )).unwrap();
        let mut meshes = HashSet::new();
        for row in json.as_array().unwrap().iter().chain(researchers.as_array().unwrap()).chain(occupations.as_array().unwrap()).chain(cyclists.as_array().unwrap()).chain(local.as_array().unwrap()) {
            let source = row["id"].as_str().unwrap();
            let model = Model::find(source)
                .expect("every exact native field and battle wardrobe is volumetric");
            let palette: std::collections::HashSet<u32> = row["field"]["palette"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    u32::from_str_radix(v.as_str().unwrap().trim_start_matches('#'), 16).unwrap()
                })
                .collect();
            let design = model.design();
            assert!(
                [
                    design.skin,
                    design.hair_color,
                    design.top,
                    design.bottom,
                    design.trim,
                    design.accent,
                    design.boots
                ]
                .iter()
                .all(|c| palette.contains(c)),
                "{source} is not the native color wardrobe"
            );
            let f = model.figure();
            let n = f.positions.len();
            assert!(
                n > 1000 && n <= 32_000,
                "{source} model vertex envelope {n}"
            );
            assert_eq!(
                [
                    f.normals.len(),
                    f.colors.len(),
                    f.joints.len(),
                    f.weights.len()
                ],
                [n; 4]
            );
            assert!(f.indices.iter().all(|&idx| (idx as usize) < n));
            assert!(
                f.joints
                    .iter()
                    .flatten()
                    .all(|&j| usize::from(j) < BONES.len())
            );
            assert!(
                f.weights
                    .iter()
                    .all(|w| (w.iter().sum::<f32>() - 1.).abs() < 0.0001)
            );
            assert!(f.positions.iter().flatten().all(|v| v.is_finite()));
            use std::hash::{Hash, Hasher};
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            for v in f
                .positions
                .iter()
                .flatten()
                .chain(f.colors.iter().flatten())
            {
                v.to_bits().hash(&mut hash);
            }
            assert!(
                meshes.insert(hash.finish()),
                "duplicate volumetric wardrobe {source}"
            );
        }
        assert_eq!(meshes.len(), 73);
        for source in [
            "mn_ice_dax",
            "mn_ice_tova",
            "mn_ice_bell",
            "mn_cabin_adena",
            "mn_duty_city_a",
            "mn_north_bell_captain",
            "mn_resident_scientist_wardrobe_gray",
            "mn_resident_receptionist_wardrobe_link_trade",
        ] {
            assert!(
                Model::find(source).is_some(),
                "{source} keeps its exact face/costume"
            );
        }
        #[cfg(feature = "actor-worker")]
        for source in [
            "mn_var_miner",
            "mn_var_camp_cook",
            "mn_resident_scientist_wardrobe_gray",
        ] {
            assert_eq!(
                crate::actor_worker::key_for_source(source)
                    .expect("worker model identity")
                    .source,
                source
            );
        }
    }

    #[test]
    fn cast_has_distinct_indexed_skins_and_shared_portrait_identities() {
        let mut sources = HashSet::new();
        let mut meshes = HashSet::new();
        assert_eq!(CAST.len(), 82);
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
