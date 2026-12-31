use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Instant;

use bevy::prelude::{Mat4, Quat, Transform, Vec3};
use crystal_render_api::VisualBattleFrame;

use super::{
    BODY, CREST, HEAD, LEFT, LEFT_FOOT, RIGHT, RIGHT_CREST, RIGHT_FOOT, RIGHT_TIP, ROSTER,
    RegionalSpeciesArt, is_regional_species, prepare_regional_species,
};
use crate::battle_view;
use crate::species_rig::{self, Clip, Playback, SpeciesRig};
use crate::{BattleViewStatus, regional_mesh};

/// Read the compiled, curated roster even when the test pack is incomplete.
pub(crate) fn review_names() -> impl Iterator<Item = &'static str> {
    ROSTER.iter().map(|&(id, _)| id)
}

fn check_skin(rig: &SpeciesRig) {
    let name = rig.species.name();
    let mesh = &rig.neutral;
    let (lo, hi) = rig.neutral_bounds;
    assert!(lo.y.abs() < 0.0001 && (hi.y - 1.).abs() < 0.0001, "{name}");
    assert!(
        (hi - lo).min_element() > 0.10,
        "{name} has insufficient volume"
    );
    assert!(
        mesh.positions.len() <= 20_000,
        "{name} exceeds the rig budget"
    );
    assert_eq!(mesh.positions.len(), mesh.normals.len());
    assert_eq!(mesh.positions.len(), mesh.colors.len());
    assert!(
        mesh.indices
            .iter()
            .all(|&i| (i as usize) < mesh.positions.len())
    );
    assert!(
        mesh.normals
            .iter()
            .all(|n| Vec3::from_array(*n).is_normalized())
    );
    assert!(
        rig.joint_weights
            .iter()
            .all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 0.0001)
    );
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        // Any two keys in this cap have positive dot product. The shortest
        // crossfade therefore stays in the same cone as the spline controls.
        assert!(
            rig.clip(clip)
                .rotations
                .iter()
                .flatten()
                .all(|q| q.is_normalized() && q.w > std::f32::consts::FRAC_1_SQRT_2),
            "{name} {clip:?} can flip hemisphere during a crossfade"
        );
        let seconds = rig.clip(clip).duration * 0.42;
        rig.sample_into(clip, seconds, Playback::Clamp, &mut pose)
            .expect("sample regional clip");
        rig.skin_matrices_into(&pose, &mut matrices)
            .expect("skin matrices");
        let mut motion = 0.0_f32;
        for (i, &point) in mesh.positions.iter().enumerate() {
            let p = rig.skin_point(i, &matrices);
            assert!(
                p.cmpge(rig.animated_bounds.0).all() && p.cmple(rig.animated_bounds.1).all(),
                "{name} escaped its {clip:?} envelope"
            );
            motion = motion.max(p.distance(Vec3::from_array(point)));
        }
        assert!(motion > 0.001, "{name} static {clip:?}");
    }
    let phase = rig.locomotion_phase_delta(0.1, 0.1, 1.);
    rig.sample_locomotion(0.7, phase, 1., &mut pose);
    assert!(pose.iter().all(|joint| joint.to_matrix().is_finite()));
    rig.sample_swimming(0.7, phase, 1., &mut pose);
    assert!(pose.iter().all(|joint| joint.to_matrix().is_finite()));
}

#[test]
fn only_active_species_can_read_pack_art() {
    for name in ["POUCHID", "kindlit", "BIRCHIT", "KETTLURK"] {
        assert!(is_regional_species(name));
    }
    for name in [
        "",
        "KNOTHUCK",
        "SKIPLIT",
        "OREVIATHAN",
        "CYNDAQUIL",
        "../kindlit",
    ] {
        assert!(!prepare_regional_species(name, |_| panic!(
            "unexpected read for {name}"
        )));
    }
}

#[test]
fn named_field_actors_accept_only_matching_fallback_icons() {
    let sparkveil = super::slot("SPARKVEIL").expect("active Sparkveil");
    let hushbat = super::slot("HUSHBAT").expect("active Hushbat");
    assert!(super::matches_actor_art(sparkveil, "icon_staryu"));
    assert!(super::matches_actor_art(hushbat, "icon_bug"));
    assert!(!super::matches_actor_art(sparkveil, "icon_bug"));
    assert!(!super::matches_actor_art(hushbat, "icon_staryu"));
    assert!(!super::matches_actor_art(hushbat, "gfx/icons/bug.png"));
    assert!(super::actor_id("ICON_BUG", "icon_bug").is_none());
}

fn fixture_art() -> RegionalSpeciesArt {
    let mut art = RegionalSpeciesArt {
        front: vec![0; 56 * 56 / 4],
        back: vec![0; 48 * 48 / 4],
        palette: [[255; 3], [255, 0, 0], [0, 0, 255], [0; 3]],
    };
    for row in 0..8 {
        art.front[(3 * 7 + 3) * 16 + 2 * row] = 255;
        art.back[(2 * 6 + 2) * 16 + 2 * row + 1] = 255;
    }
    art
}

// These are the original 18 cast Wreckquiem chain rings, not a blanket
// genus-one allowance for an arbitrary closed sculpt. The part name is
// the actual native anatomy key, including its joint and authored ordinal.
const WRECKQUIEM_CHAIN_RINGS: [&str; 18] = [
    "1/cast shoulder chain eyelet -1-21",
    "3/cast open chain link -1 0-22",
    "3/cast open chain link -1 1-23",
    "3/cast open chain link -1 2-24",
    "3/cast open chain link -1 3-25",
    "9/cast open chain link -1 4-26",
    "9/cast open chain link -1 5-27",
    "9/cast open chain link -1 6-28",
    "9/cast open chain link -1 7-29",
    "1/cast shoulder chain eyelet 1-33",
    "4/cast open chain link 1 0-34",
    "4/cast open chain link 1 1-35",
    "4/cast open chain link 1 2-36",
    "4/cast open chain link 1 3-37",
    "10/cast open chain link 1 4-38",
    "10/cast open chain link 1 5-39",
    "10/cast open chain link 1 6-40",
    "10/cast open chain link 1 7-41",
];

fn assert_wreckquiem_chain_ring(part: &crate::species_rig::Anatomy, indices: &[u32]) {
    use std::collections::{BTreeMap, BTreeSet};

    assert_eq!(part.vertices.len(), 128, "{}", part.name);
    assert_eq!(part.indices.len(), 768, "{}", part.name);
    let mut edges = BTreeMap::<(u32, u32), (usize, i32)>::new();
    let mut adjacent = BTreeMap::<u32, BTreeSet<u32>>::new();
    for tri in indices.chunks_exact(3) {
        for e in 0..3 {
            let a = tri[e];
            let b = tri[(e + 1) % 3];
            assert!(part.vertices.contains(&(a as usize)), "{}", part.name);
            assert!(part.vertices.contains(&(b as usize)), "{}", part.name);
            assert_ne!(a, b, "{}", part.name);
            let edge = edges.entry((a.min(b), a.max(b))).or_default();
            edge.0 += 1;
            edge.1 += if a < b { 1 } else { -1 };
            adjacent.entry(a).or_default().insert(b);
            adjacent.entry(b).or_default().insert(a);
        }
    }
    assert_eq!(edges.len(), 384, "{}", part.name);
    assert!(edges.values().all(|&(n, direction)| n == 2 && direction == 0), "{}", part.name);
    let mut visited = BTreeSet::new();
    let mut pending = vec![part.vertices.start as u32];
    while let Some(v) = pending.pop() {
        if visited.insert(v) {
            pending.extend(adjacent[&v].iter().copied());
        }
    }
    assert_eq!(visited.len(), part.vertices.len(), "{}", part.name);
    // Every edge has two oppositely oriented faces, all vertices belong to
    // one connected component, and V-E+F=0: one genuine closed ring.
    assert_eq!(part.vertices.len() + part.indices.len() / 3, edges.len(), "{}", part.name);
}

#[test]
fn every_active_species_has_a_distinct_closed_sculpt_and_rig() {
    use std::collections::HashMap;
    use std::hash::{DefaultHasher, Hash as _, Hasher as _};

    let mut shapes = HashMap::new();
    for &(_, name) in ROSTER {
        let rig = fixture(name);
        check_skin(&rig);
        let mesh = &rig.neutral;
        let mut shape = DefaultHasher::new();
        for &vertex in &mesh.positions {
            vertex.map(f32::to_bits).hash(&mut shape);
        }
        if let Some(other) = shapes.insert(shape.finish(), name) {
            panic!("{name} reuses the geometry of {other}");
        }
        assert_eq!(mesh.positions.len(), rig.joint_indices.len(), "{name}");
        assert_eq!(mesh.positions.len(), rig.joint_weights.len(), "{name}");
        assert!(
            rig.joint_weights
                .iter()
                .flatten()
                .all(|w| (0.0..=1.0).contains(w)),
            "{name}"
        );
        assert!(rig.anatomy.len() > 1, "{name} has no articulated parts");
        let mut seen_chain_rings = std::collections::BTreeSet::new();
        for part in &rig.anatomy {
            // A closed genus-zero loft has two more vertices than half
            // its triangle count. Its signed volume must face outward.
            if name.eq_ignore_ascii_case("wreckquiem")
                && WRECKQUIEM_CHAIN_RINGS.contains(&part.name.as_str())
            {
                assert!(seen_chain_rings.insert(part.name.as_str()), "duplicate {}", part.name);
                assert_wreckquiem_chain_ring(part, &mesh.indices[part.indices.clone()]);
            } else {
                assert_eq!(part.indices.len(), 6 * (part.vertices.len() - 2), "{name}: {}", part.name);
            }
            let mut volume = 0.;
            for face in mesh.indices[part.indices.clone()].as_chunks::<3>().0 {
                let [a, b, c] = face.map(|id| Vec3::from_array(mesh.positions[id as usize]));
                let normal = (b - a).cross(c - a);
                assert!(
                    normal.length_squared() > 0.,
                    "{name} degenerate {}",
                    part.name
                );
                volume += a.dot(normal);
            }
            assert!(volume > 0., "{name} inverted {}", part.name);
        }
        if name.eq_ignore_ascii_case("wreckquiem") {
            assert_eq!(seen_chain_rings.len(), WRECKQUIEM_CHAIN_RINGS.len());
        }
    }
}

/// Review the three rebuilt first-hour partners through the canonical skin,
/// normalizing only to the existing unit reference. Keep all native clips,
/// limb/jaw/eye joints and ground contact without creating a new runtime ID.
#[test]
fn seed_cheek_native_rigs_keep_closed_anatomy_and_existing_motion() {
    for name in ["nibbin", "cacheek", "furrowbank"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert!(rig.anatomy.iter().any(|part| part.name.contains("continuous curled striped brush")));
        assert!(rig.anatomy.iter().any(|part| part.name.contains("sculpted seed cheek skull")));
        assert_eq!(rig.anatomy.iter().filter(|part| part.name.contains("long ivory digging claw")).count(),
                   if name == "nibbin" { 0 } else { 6 });
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing seed-cheek motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn milkweed_native_rigs_keep_original_crest_sails_and_hover_motion() {
    for name in ["podlet", "flossail", "parafloss"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing milkweed native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn chorus_native_rigs_keep_webbed_limbs_singing_jaw_and_existing_motion() {
    for name in ["chorip", "choirbog"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("continuous three-webbed rear foot")).count(), 2);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing chorus native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn cloud_insect_families_preserve_native_skin_and_motion() {
    for name in ["dewdant", "barricant", "midgebit", "skeeterex"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing cloud-authored insect motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn quill_brace_native_rigs_keep_gripping_limbs_brush_and_existing_motion() {
    for name in ["bristub", "latchquill"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("curved climbing claw")).count(), 12);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing quill brace native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn cloud_rice_family_keeps_original_native_panicle_and_motion() {
    for name in ["riceling", "reedraft", "zizalith"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing cloud rice-family motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn tag_duck_native_rigs_keep_feather_signals_pivots_and_drum_motion() {
    for (name, crests) in [("tapduck", 1), ("dartduck", 2), ("greytag", 4)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("native signal crest feather")).count(), crests);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing tag duck native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn cloud_wetland_and_lure_families_keep_native_skin_and_motion() {
    for name in ["hissip", "crosspout", "contrakett", "trollure", "crappeller"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing cloud-authored wetland and lure motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn cloud_beet_family_keeps_original_native_root_and_eye_motion() {
    for name in ["zapsap", "tapacitor", "beetynamo"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing cloud-authored beet motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn mayfly_hatch_native_rigs_keep_tripod_and_flapping_wing_motion() {
    for name in ["mayquip", "hatchrush"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("jointed tapering insect leg")).count(), 6);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("long paired annulated mayfly cercus")).count(), 2);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing mayfly native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn cloud_marsh_and_oak_families_keep_original_native_skin_and_motion() {
    for name in ["wrigglet", "pupump", "mosquitan", "burrbud", "burroot"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing native marsh and oak motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn prairie_drum_native_rigs_keep_barred_fan_stamping_toes_and_drum_motion() {
    for (name, tail) in [("pipboom", 5), ("boomruff", 7), ("prairondo", 11)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("broad barred resonating tail rectrix")).count(), tail);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing prairie drum motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn bluestem_native_rigs_keep_rooting_feet_and_dueling_blade_motion() {
    for (name, blades) in [("bluestip", 0), ("stembolt", 2), ("prairion", 2)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("curved fighting grass blade")).count(), blades);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing bluestem native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn bison_native_rigs_keep_grounded_cloven_hooves_and_brush_motion() {
    for name in ["sodcalf", "rumblehide", "thundraze"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("individual cloven bison hoof digit")).count(), 8);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing bison native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn mill_spirit_native_rigs_keep_engraved_discs_and_existing_hover_motion() {
    for (name, stones) in [("oatlet", 0), ("millimp", 2), ("flourgeist", 2)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("engraved recessed grinding millstone disc")).count(), stones);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing grain mill spirit native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn twine_dragons_native_rigs_keep_lariat_bights_and_existing_slide_motion() {
    for (name, arms) in [("knotlet", 0), ("lasserp", 2), ("knotitan", 2)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("genuine open looped rope arm bight")).count(), arms);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing twine dragon native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn badger_native_rigs_keep_braced_forepaws_claws_and_grounded_motion() {
    for name in ["settkit", "braclaw", "riftmaul"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("individual ivory earth-shear claw")).count(), 6);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing earth-shear badger native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn pendulop_native_rig_keeps_weight_arc_and_original_leap_motion() {
    let rig = fixture("pendulop");
    assert_eq!(rig.species.name(), "pendulop");
    check_skin(&rig);
    assert!(rig.anatomy.iter().any(|p| p.name.contains("solid faceted blue pendulum weight")));
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in [0, 2, 4] {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                .expect("existing native pendulum mouse motion clip");
            check_attachments(&rig, &pose, frame);
        }
    }
}
#[test]
fn apple_native_rigs_keep_veined_leaf_hinges_and_fermentation_cheek_motion() {
    for (name, cheeks) in [("crispip", 0), ("cidermaw", 2)] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("inflated fermentation pressure cheek")).count(), cheeks);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing apple native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn barbelisk_native_angular_armor_fins_and_heterocercal_tail_stay_attached() {
    let rig=fixture("barbelisk");
    check_skin(&rig);
    for joint in [LEFT_FOOT,RIGHT_FOOT,RIGHT,RIGHT_TIP] {
        assert!(rig.joint_indices.iter().zip(&rig.joint_weights).any(|(ids,w)|ids.iter().zip(w).any(|(&j,&v)|usize::from(j)==joint && v>0.5)));
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {for frame in 0..=12 {
        rig.sample_into(clip,rig.clip(clip).duration*frame as f32/12.,Playback::Clamp,&mut pose).expect("native articulated sturgeon");
        check_attachments(&rig,&pose,frame);
    }}
}

#[test]
fn verdigrim_native_wolf_ore_anatomy_keeps_four_feet_mandible_and_tail_attached() {
    let rig=fixture("verdigrim");
    assert_eq!(rig.species.name(),"verdigrim");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("grounded nugget-knuckle paw")).count(),4);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("articulated living canine mandible")).count(),1);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("angular copper wolf ear")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("single fused nugget tail")).count(),1);
    for joint in [LEFT_FOOT,RIGHT_FOOT,super::LEFT_HIND,super::RIGHT_HIND,super::JAW,super::BRUSH,CREST,RIGHT_CREST] {
        assert!(rig.joint_indices.iter().zip(&rig.joint_weights).any(|(ids,w)|ids.iter().zip(w).any(|(&j,&v)|usize::from(j)==joint && v>0.5)),"joint {joint} has no actual owned skin");
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {for frame in 0..=12 {
        rig.sample_into(clip,rig.clip(clip).duration*frame as f32/12.,Playback::Clamp,&mut pose).expect("original native wolf clip");
        check_attachments(&rig,&pose,frame);
    }}
    for frame in 0..=12 {
        let t=frame as f32/12.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn kensigard_native_rig_keeps_incised_stele_and_limb_motion() {
    let rig = fixture("kensigard");
    assert_eq!(rig.species.name(), "kensigard");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("incised fictional rune")).count(), 1);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in [0, 2, 4] {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                .expect("existing runestone native motion clip");
            check_attachments(&rig, &pose, frame);
        }
    }
}
#[test]
fn peat_clinker_native_rigs_keep_ember_crest_and_coal_limb_motion() {
    for name in ["emberm", "smoulden", "cinderfen"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("swept ember flame with hot core")).count(), 2);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing peat clinker native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn berry_muffin_native_rigs_keep_folded_crown_and_wrist_motion() {
    for name in ["berryboo", "muffiend"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("five-lobed wrist berry calyx")).count(), 2);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing blueberry native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
#[test]
fn griddle_cake_native_rigs_keep_syrup_wrist_owners_and_ground_motion() {
    for name in ["flapip", "stackajack"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("rounded hanging maple syrup wrist curl")).count(), 2);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing griddle cake native motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}
// A closed mesh can still have floating feet. Flood through overlapping
// bounds after skinning to catch gaps even when another part hides them.
// Return every part outside the same original connected component so
// the broad roster audit can report all failures without catching panics
// or weakening the strict per-pose predicate.
fn disconnected_attachment_bounds<'a>(mut parts: Vec<(Vec3, Vec3, &'a str)>) -> Vec<&'a str> {
    let mut connected = vec![parts.swap_remove(0)];
    while let Some((lo, hi, _)) = connected.pop() {
        for i in (0..parts.len()).rev() {
            let (a, b, _) = parts[i];
            // Allow a seam of less than one pixel at 128 px model height.
            if (lo - b).max(a - hi).max_element() < 1. / 128. {
                connected.push(parts.swap_remove(i));
            }
        }
    }
    parts.into_iter().map(|(_, _, part)| part).collect()
}

fn detached_parts<'a>(rig: &'a SpeciesRig, pose: &[Transform]) -> Vec<&'a str> {
    let mut matrices = vec![Mat4::IDENTITY; pose.len()];
    rig.skin_matrices_into(pose, &mut matrices)
        .expect("attachment pose");
    let mut parts = Vec::new();
    for part in &rig.anatomy {
        let (lo, hi) =
            species_rig::point_bounds(part.vertices.clone().map(|v| rig.skin_point(v, &matrices)));
        parts.push((lo, hi, part.name.as_str()));
    }
    disconnected_attachment_bounds(parts)
}

fn check_attachments(rig: &SpeciesRig, pose: &[Transform], frame: usize) {
    if let Some(part) = detached_parts(rig, pose).first() {
        panic!("{}: {part} detached at frame {frame}", rig.species.name());
    }
}

#[test]
fn attachment_flood_reports_all_disconnected_parts_without_relaxing_strict_seam() {
    let bounds = |name, x0, x1| (Vec3::new(x0, 0., 0.), Vec3::new(x1, 1., 1.), name);
    let parts = vec![
        bounds("root", 0., 1.),
        bounds("subpixel seam", 1. + 1. / 256., 2.),
        bounds("exact threshold", 2. + 1. / 128., 3.),
        bounds("remote limb", 10., 11.),
    ];
    let detached: std::collections::BTreeSet<_> =
        disconnected_attachment_bounds(parts).into_iter().collect();
    assert_eq!(detached, ["exact threshold", "remote limb"].into_iter().collect::<std::collections::BTreeSet<_>>());
}

// Mesh bounds alone can overlap even if a thin ear or tendril has
// swung clear of its root. Track the nearest point on the moving part
// relative to the parent through the poses that used to open a seam.
#[test]
fn narrow_appendages_bend_at_their_roots() {
    for (name, parent, child) in [
        ("flurrit", HEAD, RIGHT_CREST),
        ("hareskift", HEAD, RIGHT_CREST),
        ("rustlebee", HEAD, RIGHT_CREST),
        ("riceling", HEAD, CREST),
        ("cyprielle", RIGHT, RIGHT_TIP),
        ("memofold", RIGHT, RIGHT_TIP),
        ("recallisk", RIGHT, RIGHT_TIP),
    ] {
        let rig = fixture(name);
        let pivot = rig.joints[child].bind.translation;
        let distance = |i: usize| Vec3::from_array(rig.neutral.positions[i]).distance(pivot);
        let root = (0..rig.neutral.positions.len())
            .filter(|&i| usize::from(rig.joint_indices[i][0]) == child)
            .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
            .expect("moving surface");
        assert!(distance(root) < 0.06, "{name} pivot outside its root");
        let bind = Vec3::from_array(rig.neutral.positions[root]);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut skin = vec![Mat4::IDENTITY; rig.joints.len()];
        for i in 0..40 {
            let t = i as f32 / 40.;
            for moving in [false, true] {
                if moving {
                    rig.sample_locomotion(
                        t * rig.clip(Clip::Idle).duration,
                        TAU * (t + 0.22),
                        1.,
                        &mut pose,
                    );
                } else {
                    rig.sample_into(
                        Clip::Attack,
                        t * rig.clip(Clip::Attack).duration,
                        Playback::Clamp,
                        &mut pose,
                    )
                    .expect("attack pose");
                }
                rig.skin_matrices_into(&pose, &mut skin)
                    .expect("skinned pose");
                let gap = rig
                    .skin_point(root, &skin)
                    .distance(skin[parent].transform_point3(bind));
                assert!(gap < 0.016, "{name} slipped {gap} at phase {t}");
            }
        }
    }
}

#[test]
fn pasquib_curled_stem_caps_follow_the_living_root_without_freezing_toes() {
    check_curled_crocus_stem_caps("pasquib", 43.);
}

#[test]
fn thawbonnet_curled_stem_caps_follow_the_living_root_without_freezing_toes() {
    check_curled_crocus_stem_caps("thawbonnet", 55.);
}

fn check_curled_crocus_stem_caps(name: &'static str, stem_top: f32) {
    let rig = fixture(name);
    check_skin(&rig);
    let stem = rig
        .anatomy
        .iter()
        .find(|p| p.name.contains("/living tapered stem-"))
        .expect("authored living stem");
    let bounds = species_rig::point_bounds(
        stem.vertices.clone().map(|i| Vec3::from_array(rig.neutral.positions[i])),
    );
    assert!((bounds.0.y - 2. / 109.).abs() < 0.0001);
    assert!((bounds.1.y - stem_top / 109.).abs() < 0.0001);
    let mut rooted = Vec::new();
    for foot in [LEFT_FOOT, RIGHT_FOOT] {
        let part = rig.anatomy.iter().find(|p| {
            p.name.starts_with(&format!("{foot}/")) && p.name.contains("/curled stem foot ")
        }).expect("actual curled stem foot");
        // First vertex is the buried longitudinal loft cap; last is the
        // original ground-contact tip. Neither surface was re-sculpted.
        let root = part.vertices.start;
        let toe = part.vertices.end - 1;
        let p = Vec3::from_array(rig.neutral.positions[root]);
        assert!(p.cmpgt(bounds.0).all() && p.cmplt(bounds.1).all());
        assert!((p.y - 22. / 109.).abs() < 0.0001);
        assert_eq!(rig.joint_indices[root], [foot as u16, BODY as u16, 0, 0]);
        assert_eq!(rig.joint_weights[root][0], 0.);
        let body = super::smooth(p.y / 0.22);
        assert!((rig.joint_weights[root][1] - body).abs() < 0.0001);
        assert!((rig.joint_weights[root][2] - (1. - body)).abs() < 0.0001);
        assert!(rig.neutral.positions[toe][1].abs() < 0.0001);
        assert_eq!(rig.joint_weights[toe], [1., 0., 0., 0.]);
        // All ground-contact stem vertices keep their original full foot
        // bearing. Only the inner root and its transition change.
        for i in part.vertices.clone().filter(|&i| rig.neutral.positions[i][1] <= 0.06) {
            assert_eq!(rig.joint_weights[i], [1., 0., 0., 0.]);
        }
        rooted.push((root, p, body, toe, foot));
    }
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
    let verify = |pose: &[Transform], frame: usize, matrices: &mut [Mat4]| {
        check_attachments(&rig, pose, frame);
        rig.skin_matrices_into(pose, matrices).expect("rooted crocus pose");
        for &(root, p, body, toe, foot) in &rooted {
            let stem_p = matrices[BODY].transform_point3(p) * body + p * (1. - body);
            assert!(rig.skin_point(root, matrices).distance(stem_p) < 0.0001);
            let original_toe = Vec3::from_array(rig.neutral.positions[toe]);
            assert!(rig.skin_point(toe, matrices).distance(
                matrices[foot].transform_point3(original_toe)) < 0.0001);
        }
    };
    for frame in 0..32 {
        let t = frame as f32 / 32.;
        rig.sample_locomotion(t * rig.clip(Clip::Idle).duration, TAU * (t + 0.22), 1., &mut pose);
        verify(&pose, frame, &mut matrices);
    }
    for clip in Clip::ALL {
        for frame in 0..=12 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 12., Playback::Clamp, &mut pose)
                .expect("unchanged native crocus clip");
            verify(&pose, frame, &mut matrices);
        }
    }
}

#[test]
fn moving_limbs_stay_attached_through_strides_and_battle_extremes() {
    const DETAIL_LIMIT: usize = 8;
    let mut checked_species = 0;
    let mut checked_frames = 0;
    let mut failed_frames = 0;
    let mut detached_conditions = 0;
    let mut failures = Vec::new();
    for &(_, name) in ROSTER {
        // The paired mittens and hovering antlers retain their intentional
        // silhouette gaps, but their sewn/spectral tethers are real geometry.
        // They are no longer blanket exceptions to the strict native flood.
        checked_species += 1;
        let rig = fixture(name);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut species_failed_frames = 0;
        let mut species_detachments = 0;
        let mut details = Vec::new();
        let mut observe = |pose: &[Transform], label: &str, frame: usize| {
            checked_frames += 1;
            let detached = detached_parts(&rig, pose);
            if detached.is_empty() {
                return;
            }
            species_failed_frames += 1;
            species_detachments += detached.len();
            for part in detached {
                if details.len() < DETAIL_LIMIT {
                    details.push(format!("{label} frame {frame}: {part}"));
                }
            }
        };
        for frame in 0..8 {
            let t = frame as f32 / 8.;
            let time = t * rig.clip(Clip::Idle).duration;
            let phase = TAU * (t + 0.22);
            rig.sample_locomotion(time, phase, 1., &mut pose);
            observe(&pose, "locomotion", frame);
            if super::aquatic(name) {
                rig.sample_swimming(time, phase, 1., &mut pose);
                observe(&pose, "swimming", 8 + frame);
            }
        }
        for (i, (cue, t)) in [
            (Clip::Idle, 0.375),
            (Clip::Attack, 0.50),
            (Clip::Attack, 0.75),
            (Clip::Hit, 0.125),
            (Clip::Hit, 0.50),
        ]
        .into_iter()
        .enumerate()
        {
            rig.sample_into(cue, t * rig.clip(cue).duration, Playback::Clamp, &mut pose)
                .expect("battle pose");
            let label = match cue { Clip::Idle => "idle", Clip::Attack => "attack", Clip::Hit => "hit" };
            observe(&pose, label, 16 + i);
        }
        if species_failed_frames > 0 {
            failed_frames += species_failed_frames;
            detached_conditions += species_detachments;
            failures.push(format!(
                "{name}: {species_failed_frames} failed sampled frames, {species_detachments} detached part/frame conditions; {}{}",
                details.join("; "),
                if species_detachments > details.len() {
                    format!("; {} additional conditions omitted", species_detachments - details.len())
                } else {
                    String::new()
                },
            ));
        }
    }
    assert_eq!(checked_species, ROSTER.len(), "every active species, including haunted knit and whitetail");
    eprintln!("motion attachment audit: {checked_species} species, {checked_frames} sampled frames, {} failed species, {failed_frames} failed frames, {detached_conditions} detached part/frame conditions", failures.len());
    assert!(
        failures.is_empty(),
        "{} failed species, {failed_frames}/{checked_frames} sampled frames, {detached_conditions} disconnected part/frame conditions (first {DETAIL_LIMIT} per species):\n{}",
        failures.len(),
        failures.join("\n"),
    );
}

#[test]
fn every_face_has_an_attached_gaze_and_a_short_reversible_blink() {
    for &(_, name) in ROSTER {
        let rig = fixture(name);
        let n = rig.joints.len();
        assert!(n > super::EYES, "{name} has no expression");
        let mut pose = vec![Transform::IDENTITY; n];
        let mut matrices = vec![Mat4::IDENTITY; n];
        let duration = rig.clip(Clip::Idle).duration;
        let mut shut = 0;
        for frame in 0..=240 {
            let t = duration * frame as f32 / 240.;
            rig.sample_into(Clip::Idle, t, Playback::Loop, &mut pose)
                .expect("idle sample");
            rig.skin_matrices_into(&pose, &mut matrices)
                .expect("face transforms");
            if pose[super::EYES].scale.y < 0.3 {
                shut += 1;
            }
            for lid in (super::EYES..n).step_by(super::EYE_TRACKS) {
                let parent = rig.joints[lid].parent.expect("skull or eye stalk");
                assert!(parent < super::JOINTS);
                assert_eq!(rig.joints[lid + 1].parent, Some(lid));
                assert_eq!(rig.joints[lid + 2].parent, Some(parent));
                let edge = pose[lid + 2];
                assert!(edge.scale.y >= 0.34);
                if pose[lid].scale.y < 0.14 {
                    let radius = rig.joints[lid + 1].bind.translation.z;
                    assert!(edge.translation.z - pose[lid].translation.z >= radius * 0.28);
                    assert!(pose[lid + 1].translation.z < radius * 0.72);
                }
                let local = matrices[parent].inverse() * matrices[lid + 1];
                assert!(local.determinant() > 0.09, "{name} collapsed an eye");
                assert!(
                    local
                        .transform_vector3(Vec3::X)
                        .abs_diff_eq(Vec3::X, 0.00001)
                );
                assert!(
                    local
                        .transform_vector3(Vec3::Z)
                        .abs_diff_eq(Vec3::Z, 0.00001)
                );
            }
        }
        assert!(
            (1..=18).contains(&shut),
            "{name} held a blink for {shut}/240 frames"
        );
    }
}

/// Independent authored reference, bypassing the production lazy selector
/// and its shared cache. Native studio artifacts intentionally differ from
/// the portable compact sculpts. Select the expected *source* explicitly,
/// then callers may compare it to the actual pack-prepared renderer rig.
pub(crate) fn pack_authored_fixture(
    id: &str,
    name: &'static str,
    pack: &crystal_assets::CompiledGamePack,
) -> SpeciesRig {
    let index = super::slot(id).expect("active regional species");
    assert_eq!(super::ROSTER[index], (id, name));
    let art = RegionalSpeciesArt::read(name, |key| pack.runtime_files().get(key).cloned())
        .filter(RegionalSpeciesArt::complete)
        .expect("exact original complete pack art");
    #[cfg(not(target_arch = "wasm32"))]
    if name != "kettlurk" {
        let rig = species_rig::studio::figure(name, super::FIGURES[index])
            .expect("independently decoded native authored GLB");
        assert!(rig.studio.is_some(), "{id}: expected studio selection");
        return rig;
    }
    let mut compact = regional_mesh::build(name, &art).expect("independent compact authored sculpt");
    // Match the documented model input contract: palette metadata is owned
    // by the cache, not by the geometric rig. No production selector call.
    let _paint = std::mem::take(&mut compact.paint);
    let rig = super::skin(name, compact);
    assert!(rig.studio.is_none(), "{id}: expected compact selection");
    rig
}

// This helper never populates a production species slot with test art.
pub(crate) fn fixture(name: &'static str) -> SpeciesRig {
    super::skin(
        name,
        regional_mesh::build(name, &fixture_art()).expect("test skin"),
    )
}

#[test]
fn volume_retains_front_and_rear_pigments_and_rejects_truncated_banks() {
    let mut art = fixture_art();
    let model = regional_mesh::build("pouchid", &art).expect("synthetic portrait pair");
    let mesh = &model.mesh;
    assert!(
        mesh.positions
            .iter()
            .zip(&mesh.colors)
            .any(|(p, c)| p[2] > 0.3 && c[0] == 1.)
    );
    assert!(
        mesh.positions
            .iter()
            .zip(&mesh.colors)
            .any(|(p, c)| p[2] < -0.3 && c[2] == 1.)
    );
    check_skin(&super::skin("pouchid", model));
    art.front.fill(0);
    assert!(regional_mesh::build("pouchid", &art).is_none());
    let mut art = fixture_art();
    art.back.pop();
    assert!(regional_mesh::build("pouchid", &art).is_none());
}

#[test]
fn palette_swaps_match_freshly_painted_petals_eyes_fur_and_fins() {
    for name in ["pouchid", "rustlebee", "kindlit", "musketunge"] {
        let mut art = fixture_art();
        let original = regional_mesh::build(name, &art).expect("normal skin");
        let mut colors = original.mesh.colors.clone();
        let normal = art.palette;
        art.palette = [[255; 3], [37, 239, 194], [91, 38, 132], [0; 3]];
        regional_mesh::apply_palette(&original.paint, art.palette, &mut colors);
        let alternate = regional_mesh::build(name, &art).expect("alternative skin");
        assert!(
            colors != original.mesh.colors,
            "{name} retained every pigment"
        );
        assert!(
            colors == alternate.mesh.colors,
            "{name} lost a painted blend"
        );
        regional_mesh::apply_palette(&original.paint, normal, &mut colors);
        assert!(colors == original.mesh.colors, "{name} failed to restore");
    }
}

#[test]
fn swimming_tail_forks_bend_at_the_spine() {
    for &(_, name) in ROSTER {
        if super::gait(name) != Some(super::Gait::Swim) {
            continue;
        }
        let rig = fixture(name);
        let base = rig.joints[RIGHT].bind.translation;
        let fork = rig.joints[RIGHT_TIP].bind.translation;
        assert!(fork.z < base.z - 0.15, "{name} tail needs a rear hinge");
        for fin in [LEFT_FOOT, RIGHT_FOOT] {
            let mut anchored = false;
            let mut free = false;
            for (indices, weights) in rig.joint_indices.iter().zip(&rig.joint_weights) {
                if usize::from(indices[0]) == fin {
                    anchored |= usize::from(indices[1]) == BODY && weights[1] == 1.;
                    free |= weights[0] == 1.;
                }
            }
            assert!(
                anchored && free,
                "{name} fin {fin} needs an attached root and a free tip"
            );
        }
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        for frame in 0..32 {
            let phase = TAU * frame as f32 / 32.;
            rig.sample_swimming(0., phase, 1., &mut pose);
            rig.skin_matrices_into(&pose, &mut matrices)
                .expect("swimming skin matrices");
            let seam = matrices[RIGHT].transform_point3(fork);
            let attachment = matrices[RIGHT_TIP].transform_point3(fork);
            assert!(seam.abs_diff_eq(attachment, 0.0001), "{name} tail detached");
        }
    }
}

#[test]
fn kindlit_snowshoe_limbs_keep_original_battle_scale_and_live_foot_owners() {
    let rig = fixture("kindlit");
    check_skin(&rig);
    let (lo, hi) = rig.neutral_bounds;
    // Same native extent before/after the four continuous limbs and skull.
    assert!(lo.abs_diff_eq(Vec3::new(-0.35399494, 0., -0.49675414), 1e-5));
    assert!(hi.abs_diff_eq(Vec3::new(0.35399494, 1., 0.49675414), 1e-5));
    for (name, owner) in [("foot_left", LEFT_FOOT), ("foot_right", RIGHT_FOOT),
        ("hind_left", super::LEFT_HIND), ("hind_right", super::RIGHT_HIND)] {
        let part = rig.anatomy.iter().find(|p| p.name.contains(&format!("continuous snowshoe {name}")))
            .expect("complete independently articulated lynx leg");
        let floor = part.vertices.clone().filter(|&i| rig.neutral.positions[i][1] < 0.03);
        assert!(floor.clone().count() >= 10, "{name} foot has no broad contact");
        assert!(floor.clone().all(|i| rig.joint_indices[i][0] as usize == owner));
        assert!(floor.clone().all(|i| rig.joint_weights[i][0] > 0.95));
        assert!(part.vertices.clone().any(|i| rig.neutral.positions[i][1] > 0.37));
    }
    // The expressive eye bank is broad and shallow, not a pair of
    // floating glass beads; retain the independent native pupil owner.
    let eye_points = rig.neutral.positions.iter().zip(&rig.joint_indices)
        .filter(|(p, j)| p[0] > 0. && j[0] as usize == super::EYES + 1)
        .map(|(p, _)| Vec3::from_array(*p));
    let (eye_lo, eye_hi) = species_rig::point_bounds(eye_points);
    let eye_span = eye_hi - eye_lo;
    assert!(eye_span.x > 0.072 && eye_span.y > 0.080 && eye_span.z < 0.021,
        "Kindlit moving pupil must stay broad, tall and shallow: {eye_span:?}");
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("continuous masked lynx skull")).count(), 1);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("continuous snowshoe")).count(), 4);
}

#[test]
fn field_gaze_leads_the_body_without_turning_planted_feet() {
    let rig = fixture("kindlit");
    let bind: Vec<_> = rig.joints.iter().map(|joint| joint.bind).collect();
    for side in [-1., 1.] {
        let mut pose = bind.clone();
        super::look_into_turn(&mut pose, 0.48 * side, 1.);
        let forward = |index: usize| side * (pose[index].rotation * Vec3::Z).x;
        assert!(forward(HEAD) > forward(CREST));
        assert!(forward(CREST) > forward(BODY));
        assert!(forward(BODY) > 0.);
        assert_eq!(pose[LEFT_FOOT], bind[LEFT_FOOT]);
        assert_eq!(pose[RIGHT_FOOT], bind[RIGHT_FOOT]);
    }
}

#[test]
fn breathing_and_reactions_move_the_silhouette_without_sliding_the_soles() {
    for name in ["pouchid", "kindlit", "birchit", "voyagear", "knotitan"] {
        let rig = fixture(name);
        let bind: Vec<_> = rig.joints.iter().map(|joint| joint.bind).collect();
        let mut pose = bind.clone();
        let mut matrices = vec![Mat4::IDENTITY; pose.len()];
        for clip in Clip::ALL {
            let mut peak = 0.0_f32;
            let mut previous = bind[HEAD].translation;
            for frame in 0..=64 {
                let t = frame as f32 / 64.;
                rig.sample_into(
                    clip,
                    rig.clip(clip).duration * t,
                    Playback::Clamp,
                    &mut pose,
                )
                .expect("sample key or halfway between keys");
                if frame == 0 || frame == 64 {
                    assert_eq!(pose, bind);
                }
                let head = pose[HEAD].translation;
                assert!(
                    head.distance(previous) < 0.035,
                    "{name} discontinuity in {clip:?}"
                );
                previous = head;
                if clip == Clip::Attack && frame == 10 {
                    assert!(
                        head.z - bind[HEAD].translation.z < -0.06,
                        "{name} missing anticipation"
                    );
                }
                if clip == Clip::Attack && frame == 32 {
                    assert!(
                        head.z - bind[HEAD].translation.z > 0.14,
                        "{name} missing lunge"
                    );
                    assert!(
                        pose[CREST].translation.z - bind[CREST].translation.z
                            > head.z - bind[HEAD].translation.z
                    );
                }
                if clip == Clip::Hit && frame == 16 {
                    assert!(
                        head.z - bind[HEAD].translation.z < -0.14,
                        "{name} missing recoil"
                    );
                }
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("matrices");
                for (i, &point) in rig.neutral.positions.iter().enumerate() {
                    let p = rig.skin_point(i, &matrices);
                    let delta = p.distance(Vec3::from_array(point));
                    if point[1] == 0. {
                        assert!(delta < 0.00001, "{name} planted foot moved by {delta}");
                    }
                    assert!(p.y >= -0.00001, "{name} crossed the floor in {clip:?}");
                    if point[1] == 1. {
                        peak = peak.max(delta);
                    }
                }
            }
            let minimum = if clip == Clip::Idle { 0.055 } else { 0.17 };
            assert!(peak > minimum, "{name} {clip:?} moved only {peak}");
        }
    }
}

#[test]
fn field_contacts_cancel_forward_travel_and_recover_in_the_air() {
    for (name, contact) in [("pouchid", 0.33), ("kindlit", 0.40), ("birchit", 0.56)] {
        let rig = fixture(name);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut highest = 0.0_f32;
        for tick in 0..=96 {
            let t = tick as f32 / 96.;
            rig.sample_locomotion(t * 0.4, t * TAU, 1., &mut pose);
            let left = pose[LEFT_FOOT].translation - rig.joints[LEFT_FOOT].bind.translation;
            let right = pose[RIGHT_FOOT].translation - rig.joints[RIGHT_FOOT].bind.translation;
            if t < contact {
                let travel = t * rig.walk_cycle;
                assert!((left.z + travel - 0.5 * contact * rig.walk_cycle).abs() < 0.00001);
                assert_eq!(left.y, 0.);
            }
            if name == "pouchid" {
                assert_eq!(left, right, "both feet hop together");
            } else if tick == 24 {
                assert!(right.y > 0.06, "opposite foot should recover");
            }
            highest = highest.max(left.y);
        }
        assert!(highest > 0.09);
        rig.sample_locomotion(0., 1.8, 0., &mut pose);
        for (joint, bind) in pose.iter().zip(&rig.joints) {
            assert_eq!(*joint, bind.bind);
        }
    }
}

fn sample(rig: &SpeciesRig, clip: Clip, phase: f32) -> Vec<Transform> {
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    rig.sample_into(
        clip,
        phase * rig.clip(clip).duration,
        Playback::Loop,
        &mut pose,
    )
    .expect("regional clip");
    pose
}

#[test]
fn idle_loop_preserves_velocity_through_neutral_and_wraps_all_hinges() {
    for name in [
        "kindlit",
        "pouchid",
        "birchit",
        "hushbat",
        "rustlebee",
        "kettlurk",
        "pikeling",
        "knotitan",
    ] {
        let rig = fixture(name);
        let before = sample(&rig, Clip::Idle, -0.004);
        let after = sample(&rig, Clip::Idle, 0.004);
        let seam = sample(&rig, Clip::Idle, 1.);
        for (index, joint) in rig.joints.iter().enumerate() {
            assert_eq!(seam[index], joint.bind, "loop endpoint {}", joint.name);
            let incoming = joint.bind.translation - before[index].translation;
            let outgoing = after[index].translation - joint.bind.translation;
            assert!(
                incoming.abs_diff_eq(outgoing, 1e-5),
                "{} translation popped",
                joint.name
            );
            let turn = before[index].rotation * after[index].rotation;
            assert!(
                turn.abs_diff_eq(Quat::IDENTITY, 1e-5),
                "{} rotation popped",
                joint.name
            );
        }
    }
}

#[test]
fn floating_species_clear_the_floor_between_breaths_and_during_windup() {
    for name in ["mispair", "wreckquiem", "polarisma", "barbelisk", "rillbow"] {
        let rig = fixture(name);
        let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        for clip in [Clip::Idle, Clip::Attack] {
            for frame in 0..128 {
                let pose = sample(&rig, clip, frame as f32 / 128.);
                rig.skin_matrices_into(&pose, &mut matrices)
                    .expect("floating pose");
                for (i, point) in rig.neutral.positions.iter().enumerate() {
                    if point[1] < 0.3 {
                        let y = rig.skin_point(i, &matrices).y;
                        assert!(
                            y >= -0.00001,
                            "{name} dipped to {y} at {clip:?} frame {frame}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn kettlurk_battle_plants_both_wave_feet_without_losing_native_swirl() {
    let rig=fixture("kettlurk");
    assert!(super::gait("kettlurk")==Some(super::Gait::Hover));
    assert!(super::battle_support_gait("kettlurk",super::Gait::Hover)==super::Gait::Step);
    assert!(!species_rig::motion::battle_hovers("KETTLURK"));
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("arm whitewater seam")).count(), 4);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("palm whitewater seam")).count(), 0);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("/upper current arm-")).count(), 2);
    let feet:Vec<_>=rig.anatomy.iter().filter(|p|p.name.contains("/braced water foot-")).collect();
    assert_eq!(feet.len(),2);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    let mut matrices=vec![Mat4::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=64 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/64.,Playback::Clamp,&mut pose).expect("guardian native clip");
            if frame % 8 == 0 { check_attachments(&rig, &pose, frame); }
            let root=pose[0];
            species_rig::motion::battle_float(&rig,&mut pose);
            assert_eq!(pose[0],root,"no presentation-only flight clearance");
            assert_eq!(pose[LEFT_FOOT],rig.joints[LEFT_FOOT].bind,"left support slipped");
            assert_eq!(pose[RIGHT_FOOT],rig.joints[RIGHT_FOOT].bind,"right support slipped");
            rig.skin_matrices_into(&pose,&mut matrices).expect("guardian native skin");
            for foot in &feet {
                let floor=foot.vertices.clone().map(|i|rig.skin_point(i,&matrices).y).fold(f32::INFINITY,f32::min);
                assert!(floor.abs()<0.008,"{} lost contact at {clip:?} frame {frame}: {floor}",foot.name);
            }
        }
    }
    let whirl=sample(&rig,Clip::Idle,0.08);
    assert!(whirl[RIGHT].translation.z-whirl[LEFT].translation.z>0.18,"original opposing-arm Swirl gesture");
}

#[test]
fn hopping_returns_to_contact_without_a_wrist_or_torso_snap() {
    let rig = fixture("pouchid");
    let cycle = |t: f32| {
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        rig.sample_locomotion(0., TAU * t, 1., &mut pose);
        pose
    };
    for contact in [0.33, 1.] {
        let before = cycle(contact - 0.001);
        let at = cycle(contact);
        let after = cycle(contact + 0.001);
        for i in [BODY, HEAD, LEFT, RIGHT_TIP, LEFT_FOOT] {
            let incoming = at[i].rotation * before[i].rotation.conjugate();
            let outgoing = after[i].rotation * at[i].rotation.conjugate();
            assert!(
                incoming.abs_diff_eq(outgoing, 0.0001),
                "joint {i} snapped at {contact}"
            );
            let approach = at[i].translation - before[i].translation;
            let departure = after[i].translation - at[i].translation;
            assert!(
                approach.abs_diff_eq(departure, 0.0001),
                "joint {i} slid at {contact}"
            );
        }
    }
}

#[test]
fn family_gestures_read_in_the_first_two_beats_and_drive_distinct_attacks() {
    let kindlit = fixture("kindlit");
    let pouchid = fixture("pouchid");
    let voyagear = fixture("voyagear");
    let stalk = sample(&kindlit, Clip::Idle, 0.36);
    let flower = sample(&pouchid, Clip::Idle, 0.62);
    let paddle = sample(&voyagear, Clip::Idle, 0.36);
    assert!(stalk[HEAD].translation.y < kindlit.joints[HEAD].bind.translation.y - 0.08);
    let spread = |pose: &[Transform]| pose[RIGHT_CREST].translation.x - pose[CREST].translation.x;
    assert!(spread(&flower) - spread(&sample(&pouchid, Clip::Idle, 0.)) > 0.075);
    assert!(paddle[LEFT].translation.z - paddle[RIGHT].translation.z > 0.09);
    let whirl = sample(&fixture("kettlurk"), Clip::Idle, 0.08);
    assert!(whirl[RIGHT].translation.z - whirl[LEFT].translation.z > 0.18);
    let blossom = sample(&pouchid, Clip::Attack, 0.5);
    let stroke = sample(&voyagear, Clip::Attack, 0.5);
    assert!(blossom[BODY].rotation.y > 0.10 && stroke[BODY].rotation.y < -0.10);
    let recoil = sample(&kindlit, Clip::Hit, 0.25);
    let rebound = sample(&kindlit, Clip::Hit, 0.67);
    assert!(recoil[HEAD].translation.z - kindlit.joints[HEAD].bind.translation.z < -0.16);
    assert!(rebound[HEAD].translation.z - kindlit.joints[HEAD].bind.translation.z > 0.04);
}

#[test]
fn wingbeats_flex_the_weighted_tip_and_change_cadence_by_family() {
    for (name, beats) in [("silohawk", 4), ("hushbat", 6), ("rustlebee", 9)] {
        let rig = fixture(name);
        let tip = rig
            .neutral
            .positions
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                rig.joint_indices[*i][0] as usize == RIGHT_TIP && rig.joint_weights[*i][0] > 0.9
            })
            .max_by(|(_, a), (_, b)| a[0].total_cmp(&b[0]))
            .map(|(i, _)| i)
            .expect("outermost weighted wing point");
        let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        let mut low = f32::INFINITY;
        let mut high = f32::NEG_INFINITY;
        let mut bend = 0.0_f32;
        let mut rises = 0;
        let mut raised = false;
        for frame in 0..=192 {
            let pose = sample(&rig, Clip::Idle, frame as f32 / 192.);
            rig.skin_matrices_into(&pose, &mut matrices)
                .expect("wing matrices");
            let point = rig.skin_point(tip, &matrices);
            low = low.min(point.y);
            high = high.max(point.y);
            bend = bend.max(pose[RIGHT_TIP].rotation.angle_between(pose[RIGHT].rotation));
            let up = pose[RIGHT].rotation.z > 0.02;
            rises += usize::from(up && !raised);
            raised = up;
        }
        assert_eq!(rises, beats, "{name} flap count");
        assert!(bend > 0.45, "{name} rigid wing");
        assert!(high - low > 0.18, "{name} lost silhouette motion");
    }
}

#[test]
fn swimmers_use_synchronized_feet_alternating_paddles_or_tail_propulsion() {
    for name in ["contrakett", "voyagear", "musketunge"] {
        let rig = fixture(name);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        rig.sample_swimming(0., 0., 1., &mut pose);
        let reach = pose[LEFT].translation.z - pose[RIGHT].translation.z;
        if name == "voyagear" {
            assert!(reach > 0.28);
        } else if name == "contrakett" {
            assert!(reach.abs() < 0.001 && pose[LEFT].translation.z > 0.10);
        }
        rig.sample_swimming(0., TAU * 0.25, 1., &mut pose);
        match name {
            "contrakett" => assert!(
                pose[LEFT_FOOT].translation.z < -0.11 && pose[RIGHT_FOOT].translation.z < -0.11
            ),
            "voyagear" => assert!(
                pose[LEFT_FOOT].translation.z < -0.11 && pose[RIGHT_FOOT].translation.z > 0.11
            ),
            _ => assert!(pose[RIGHT_TIP].rotation.angle_between(pose[RIGHT].rotation) > 0.35),
        }
        for tick in 0..=60 {
            let t = tick as f32 / 60.;
            rig.sample_swimming(t * rig.clip(Clip::Idle).duration, TAU * t, 1., &mut pose);
            assert!(
                pose[0].translation.y.abs() < 0.02,
                "excessive root lift for {name}"
            );
        }
        rig.sample_swimming(0., 2., 0., &mut pose);
        for (joint, bind) in pose.iter().zip(&rig.joints) {
            assert_eq!(*joint, bind.bind);
        }
    }
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing all active Minnesota species"]
fn active_pack_species_share_live_battle_and_field_skins() {
    use crystal_render_api::VisualPokemonModelPalette;

    // The pack stores two RGB555 rows in shiny.pal. Both portraits use
    // white and black endpoints around these two replacement pigments.
    fn shiny_palette(bytes: &[u8]) -> [[u8; 3]; 4] {
        let mut palette = [[255; 3], [0; 3], [0; 3], [0; 3]];
        let mut rows = std::str::from_utf8(bytes)
            .expect("shiny palette text")
            .lines()
            .filter_map(|line| line.trim().strip_prefix("RGB"));
        for pigment in &mut palette[1..3] {
            let mut values = rows.next().expect("shiny RGB row").split(',');
            for channel in pigment {
                let value: u8 = values
                    .next()
                    .expect("shiny channel")
                    .trim()
                    .parse()
                    .expect("RGB555 value");
                assert!(value <= 31);
                *channel = (value << 3) | (value >> 2);
            }
            assert!(values.next().is_none());
        }
        assert!(rows.next().is_none());
        palette
    }

    let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("regional pack path");
    let pack =
        crystal_assets::read_verified_compiled_game_pack(path).expect("verified regional pack");
    let mut cold = Vec::new();
    let mut vertices = 0;
    for &(id, token) in ROSTER {
        assert!(pack.data().pokemon.contains_key(id), "missing {id}");
        let height = pack.data().pokedex_entries[id].height_digits;
        assert!(height > 0 && height % 100 < 12, "invalid size for {id}");
        let start = Instant::now();
        assert!(
            prepare_regional_species(id, |key| pack.runtime_files().get(key).cloned()),
            "{id}"
        );
        cold.push(start.elapsed());
        assert!(prepare_regional_species(id, |_| panic!(
            "cached skin reread for {id}"
        )));
        let rig = species_rig::for_species(id).expect("modeled battle skin");
        assert_eq!(rig.species.name(), token);
        let field_rig = species_rig::motion::world_rig(rig);
        assert!(std::ptr::eq(rig, field_rig));
        let mut art = RegionalSpeciesArt::read(token, |key| pack.runtime_files().get(key).cloned())
            .expect("complete normal art bank");
        let normal = art.palette;
        let shiny = pack
            .runtime_files()
            .get(&format!("gfx/pokemon/{token}/shiny.pal"))
            .expect("shiny palette in verified pack");
        art.palette = shiny_palette(shiny);
        let mut palette = VisualPokemonModelPalette {
            normal,
            appearance: art.palette,
        };
        let mut variant = crate::pokemon_appearance::mesh(&rig.neutral, palette, Some(rig));
        let reference = if rig.studio.is_some() {
            let mut copy = rig.neutral.clone();
            species_rig::studio::repaint(&rig.neutral.colors, normal, art.palette, &mut copy.colors);
            copy
        } else {
            regional_mesh::build(token, &art).expect("direct shiny reference").mesh
        };
        assert!(
            variant.colors != rig.neutral.colors,
            "{id} static shiny colors"
        );
        assert!(
            variant == reference,
            "{id} shiny paint or geometry mismatch"
        );
        palette.appearance = normal;
        crate::pokemon_appearance::apply_palette(&mut variant.colors, palette, Some(field_rig));
        assert!(
            variant == rig.neutral,
            "{id} failed to restore the normal skin"
        );
        assert_eq!(
            crate::authored_actor_source(&format!("species:{id}:icon_monster")),
            Some(id)
        );
        let icon = pack.data().menu_icons[id].to_ascii_lowercase();
        assert_eq!(
            crate::authored_actor_source(&format!("species:{id}:{icon}")),
            Some(id),
            "{id} using {icon}"
        );
        assert_eq!(
            crate::authored_actor_source(&format!("species:{id}:pokemon_overworld:{token}:normal")),
            Some(id)
        );
        vertices += rig.neutral.positions.len();
        check_skin(rig);
    }
    cold.sort_unstable();
    eprintln!(
        "{} skins, {} vertices, median first use {:?}, p95 {:?}",
        ROSTER.len(),
        vertices,
        cold[cold.len() / 2],
        cold[cold.len() * 95 / 100]
    );
    assert!(
        crate::authored_actor_source("species:KINDLIT:pokemon_overworld:birchit:normal").is_none()
    );

    let mut app = battle_view::tests::headless_battle_app();
    {
        let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
        frame.map_id = Arc::from("MnDevilsKettle");
        for (battler, name) in frame
            .battlers
            .iter_mut()
            .flatten()
            .zip(["VOYAGEAR", "KETTLURK"])
        {
            battler.species_id = Arc::from(name);
            let digits = pack.data().pokedex_entries[name].height_digits;
            battler.pokedex_size_m = Some(f32::from(digits / 100 * 12 + digits % 100) * 0.0254);
        }
    }
    app.update();
    app.update();
    let status = app.world().resource::<BattleViewStatus>();
    assert!(status.active, "{status:?}");
    assert_eq!(status.modeled_species, ["VOYAGEAR", "KETTLURK"]);
    assert!(status.source_art_species.is_empty());
}

/// The same authored model and dimension conversion drive battle framing,
/// field followers and Surf. Verify the full fish branch on original sculpts,
/// independent of source palette or whether a candidate pack can load yet.
#[test]
fn northstar_fish_measure_longitudinal_body_instead_of_fin_height() {
    use crate::battle_layout::{
        WORLD_UNITS_PER_METER, model_scale, reference_span, world_reference_span,
    };
    for name in [
        "jiglet",
        "trollure",
        "crappeller",
        "lutebrisk",
        "cinderfin",
        "brinebraze",
        "scutlet",
        "barbelisk",
        "pinglet",
        "paddarray",
        "rillbow",
        "torrout",
        "keypout",
        "latchusk",
        "pikeling",
        "pikeman",
        "musketunge",
    ] {
        let rig = fixture(name);
        let id = name.to_ascii_uppercase();
        let (min, max) = rig.neutral_bounds;
        let ext = max - min;
        assert!(ext.z > 0.0, "{name}: finite length");
        let span = reference_span(&id, min, max);
        assert!((span - ext.z).abs() < 1e-5, "{name}: wrong axis");
        assert!(
            (world_reference_span(&id, &rig) - span).abs() < 1e-5,
            "{name}: battle/field disagree"
        );
        let scaled = model_scale(&id, Some(1.0), min, max).unwrap();
        assert!(
            (scaled * ext.z - WORLD_UNITS_PER_METER).abs() < 1e-5,
            "{name}: meter conversion"
        );
        if matches!(name, "musketunge" | "barbelisk" | "pikeman") {
            assert!(
                ext.z > ext.y * 1.15,
                "{name}: expected longitudinal sculpt, {ext:?}"
            );
        }
    }
    for name in ["birchit", "voyagear", "yodeloon", "kettlurk", "bankmaw"] {
        let rig = fixture(name);
        let (min, max) = rig.neutral_bounds;
        assert_eq!(
            reference_span(&name.to_ascii_uppercase(), min, max),
            (max - min).y,
            "{name}: non-fish must retain its own physical axis"
        );
    }
}

/// Focused actual pack fixture: real model banks, live battle scene layout
/// and authoritative Dex heights at representative evolutionary stages. No
/// journey traversal, no saves and no second full game playthrough.
#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing current Minnesota species"]
fn native_regional_fish_evolutions_keep_3d_models_and_pack_lengths() {
    use crate::battle_layout::{
        WORLD_UNITS_PER_METER, model_scale, reference_span, world_reference_span,
    };
    let path = std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("regional pack path");
    let pack =
        crystal_assets::read_verified_compiled_game_pack(path).expect("verified regional pack");
    for ids in [
        ["PIKELING", "MUSKETUNGE"],
        ["SCUTLET", "BARBELISK"],
        ["JIGLET", "CRAPPELLER"],
        ["KEYPOUT", "LATCHUSK"],
    ] {
        let mut app = battle_view::tests::headless_battle_app();
        {
            let mut frame = app.world_mut().resource_mut::<VisualBattleFrame>();
            frame.map_id = Arc::from("MnBoundaryWaters");
            for (battler, id) in frame.battlers.iter_mut().flatten().zip(ids) {
                assert!(
                    prepare_regional_species(id, |key| pack.runtime_files().get(key).cloned()),
                    "{id}: own model"
                );
                let token = id.to_ascii_lowercase();
                let art =
                    RegionalSpeciesArt::read(&token, |key| pack.runtime_files().get(key).cloned())
                        .expect("actual source front/back");
                assert!(art.front.iter().any(|v| *v != 0) && art.back.iter().any(|v| *v != 0));
                let rig = species_rig::for_species(id).expect("own rig");
                assert_eq!(rig.species.name(), token);
                let (min, max) = rig.neutral_bounds;
                let ext = max - min;
                let digits = pack.data().pokedex_entries[id].height_digits;
                assert!(digits > 0 && digits % 100 < 12);
                let meters = f32::from(digits / 100 * 12 + digits % 100) * 0.0254;
                let scale = model_scale(id, Some(meters), min, max).expect("actual battle scale");
                assert!((scale * ext.z / WORLD_UNITS_PER_METER - meters).abs() < 1e-5);
                assert!(
                    (world_reference_span(id, rig) - reference_span(id, min, max)).abs() < 1e-5
                );
                battler.species_id = Arc::from(id);
                battler.pokedex_size_m = Some(meters);
            }
        }
        app.update();
        app.update();
        let status = app.world().resource::<BattleViewStatus>();
        assert!(status.active, "{ids:?}: {status:?}");
        assert_eq!(status.modeled_species, ids);
        assert!(status.source_art_species.is_empty(), "{ids:?}: 2D fallback");
    }
}

#[test]
fn snapper_native_original_shell_and_independent_bite_remain_attached_in_motion() {
    for name in ["mudnip","bankmaw"] {
        let rig=fixture(name);
        check_skin(&rig);
        assert!(rig.anatomy.iter().any(|p|p.name.contains("full dome carapace")));
        assert!(rig.anatomy.iter().any(|p|p.name.contains("independently hinged broad lower beak")));
        assert!(rig.anatomy.iter().any(|p|p.name.contains("upturned articulated tail end")));
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                let at=step as f32/4.0*rig.clip(clip).duration;
                rig.sample_into(clip,at,Playback::Clamp,&mut pose).expect("actual snapper rig pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);
            check_attachments(&rig,&pose,12+step);
            rig.sample_swimming(t,t*TAU,1.,&mut pose);
            check_attachments(&rig,&pose,16+step);
        }
    }
}

#[test]
fn curd_native_rigs_keep_batter_fist_owners_and_existing_drum_motion() {
    for name in ["curdlet", "squeakurd"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("fried batter fist")).count(), if name == "curdlet" { 0 } else { 2 });
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4., Playback::Clamp, &mut pose)
                    .expect("existing curd family motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}


#[test]
fn native_sanctuary_snails_preserve_shell_aperture_and_attached_moving_face() {
    for name in ["snugslug","mantlsnail","cloisterra"] {
        let rig=fixture(name);
        check_skin(&rig);
        assert!(rig.anatomy.iter().any(|p|p.name.contains("closed living shell with carved bilateral spiral")));
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("embedded continuous spiral growth ridge")).count(),2);
        assert!(rig.anatomy.iter().any(|p|p.name.contains("curved animated lower snail lip")));
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                let at=step as f32/4.*rig.clip(clip).duration;
                rig.sample_into(clip,at,Playback::Clamp,&mut pose).expect("original snail native pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);
            check_attachments(&rig,&pose,12+step);
        }
    }
}


#[test]
fn native_driftless_karst_rock_jaws_and_braces_remain_attached_in_real_poses() {
    for name in ["driptip","sinknook","karstalker"] {
        let rig=fixture(name);
        check_skin(&rig);
        assert!(rig.anatomy.iter().any(|p|p.name.contains("irregular fused limestone torso")));
        if name=="karstalker" {
            assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("upper pendant cave-column tooth")).count(),3);
            assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("lower rising cave-column tooth")).count(),3);
            assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("arched hooked front stone brace")).count(),2);
        }
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                let at=step as f32/4.0*rig.clip(clip).duration;
                rig.sample_into(clip,at,Playback::Clamp,&mut pose).expect("real native karst articulated pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);
            check_attachments(&rig,&pose,12+step);
        }
    }
}


#[test]
fn cloud_winter_and_bluff_species_keep_native_skin_and_motion() {
    for name in ["flurrit", "hareskift", "owletch", "hollowl", "gloamowl",
        "clinklaw", "trapnack", "tactunnel", "driftpeg", "fencicle",
        "rimeguard", "burrowbill", "bankwing", "tussnip", "silksod", "dakotaskip", "vanechick", "silohawk", "rustlebee", "patchebee", "rivetqueen", "clickit", "windhopper", "skimnymph", "rimefoil", "vergloom", "loomlet", "inverveil", "sparkveil", "aurorill", "polarisma", "chislet", "buttermuse", "hatchit", "doublehex", "pipcorn", "pufflare", "popummel", "scraplow", "plowzer", "doughlin", "crumcone", "pailbaron", "sludgeski", "totlit", "casserogre", "bitterry", "pucklet", "skatuff", "goalossus"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in [0, 2, 4] {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 4.,
                    Playback::Clamp, &mut pose)
                    .expect("original native cloud-authored family motion clip");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn native_orthocone_chamber_shell_and_articulated_tendrils_remain_attached_in_poses() {
    for name in ["siphlet","obelurk"] {
        let rig=fixture(name);check_skin(&rig);
        assert!(rig.anatomy.iter().any(|p|p.name.contains("continuous articulated chambered orthocone shell")));
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("broad grasping cephalopod fin")).count(),2);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("curved weight-bearing muscular tendril")).count(),4);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate(){
            for step in 0..4 {
                let at=step as f32/4.*rig.clip(clip).duration;
                rig.sample_into(clip,at,Playback::Clamp,&mut pose).expect("actual native orthocone pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4{
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
            rig.sample_swimming(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,16+step);
        }
    }
}

#[test]
fn native_legendary_babehemoth_ox_horns_single_yoke_and_four_hooves_keep_real_poses() {
    let rig=fixture("babehemoth");check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("great upward crescent ivory ox horn")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("individual cloven white blue hoof toe")).count(),8);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("white raised tail brush lock")).count(),3);
    assert!(rig.anatomy.iter().any(|p|p.name.contains("single muscular ox barrel with snowy shoulder yoke")));
    let (lo,hi)=rig.neutral_bounds;
    assert!(hi.z-lo.z>hi.y-lo.y,"legendary ox retains longitudinal body rather than biped shape");
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate(){
        for step in 0..4{
            rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native legendary ox pose");
            check_attachments(&rig,&pose,i*4+step);
        }
    }
    for step in 0..4{
        let t=step as f32/4.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
    }
}

#[test]
fn native_prairie_rattlers_keep_coiling_body_and_articulated_mouth_and_rattle() {
    for species in ["hushiss","castanake"] {
        let rig=fixture(species);check_skin(&rig);
        for name in ["continuous sinuous prairie serpent body","broad articulated lower jaw","tapered ascending rattlesnake tail"] {
            assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),1);
        }
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("segmented interlocking raised rattle")).count(),usize::from(species=="hushiss"));
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("cupped resonator")).count(),2*usize::from(species=="castanake"));
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native prairie serpent pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
        }
    }
}

#[test]
fn native_trilobites_have_pleural_shell_and_articulated_digging_claws_in_poses() {
    for (i,species) in ["trilume","panoplite"].into_iter().enumerate() {
        let rig=fixture(species);check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("overlapping three-lobed fossil shell pleuron")).count(),5);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("adult sculpted digging claw finger")).count(),4*i);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("articulated segmented crawling limb")).count(),6);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native trilobite pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
        }
    }
}

#[test]
fn native_pothollow_keeps_deep_pool_and_four_feet_across_creature_poses() {
    let rig=fixture("pothollow");check_skin(&rig);
    for name in ["continuous deep concave pothole shell","reflecting water volume inside open basin","independent rounded lower mouth jaw"] {
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),1);
    }
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("webbed toe lobe")).count(),12);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
        for step in 0..4 {
            rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native Pothollow pose");
            check_attachments(&rig,&pose,i*4+step);
        }
    }
    for step in 0..4 {
        let t=step as f32/4.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
        rig.sample_swimming(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,16+step);
    }
}

#[test]
fn native_folded_paper_family_distinct_notes_and_articulation_remain_attached() {
    for (i,species) in ["jotlet","memofold","recallisk"].into_iter().enumerate() {
        let rig=fixture(species);check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("single folded rectangular front note face")).count(),1);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("raised overlapping upper guardian note")).count(),if i==2 {2}else{0});
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("flat upturned paper toe")).count(),2);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native folded paper pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
        }
    }
}

#[test]
fn native_mining_starters_ore_crown_pellet_heart_and_furnace_articulation() {
    for (i,species) in ["cindore","pelletor","mesablast"].into_iter().enumerate() {
        let rig=fixture(species);check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("splitting molten iron ore crown")).count(),if i<2{1}else{0});
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("bright molten circular pellet heart")).count(),if i==1{1}else{0});
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("hollow flared iron furnace chimney")).count(),if i==2{1}else{0});
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("faceted articulated ore fist")).count(),2);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
            for step in 0..4 {
                rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native ore starter pose");
                check_attachments(&rig,&pose,i*4+step);
            }
        }
        for step in 0..4 {
            let t=step as f32/4.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
        }
    }
}

#[test]
fn native_taconite_dragons_progressive_shell_jaw_claws_and_tail_stay_attached() {
    for (i,species) in ["taconib","pelletank","taconarch"].into_iter().enumerate() {
        let rig=fixture(species);check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("overlapping wrapped taconite dorsal armor scute")).count(),[2,3,3][i]);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("individual ivory ore dragon claw")).count(),12);
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("mature fluted ore crown swept shield blade")).count(),if i==2{2}else{0});
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("long muscular armored ore dragon tail")).count(),1);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for (i,clip) in Clip::ALL.into_iter().enumerate() {
            for step in 0..=8 {
                rig.sample_into(clip,step as f32/8.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native taconite dragon pose");
                check_attachments(&rig,&pose,i*9+step);
            }
        }
        for step in 0..=16 {
            let t=step as f32/16.;
            rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,Clip::ALL.len()*9+step);
        }
    }
}

#[test]
fn native_lutebrisk_keeps_three_dorsal_fins_and_forked_tail_in_swimming_poses() {
    let rig=fixture("lutebrisk");check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("individual curved dorsal fin")).count(),3);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("individual forked caudal fin lobe")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("independent pectoral ray fan")).count(),2);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for (i,clip) in [Clip::Idle,Clip::Attack,Clip::Hit].into_iter().enumerate() {
        for step in 0..4 {
            rig.sample_into(clip,step as f32/4.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native Lutebrisk pose");
            check_attachments(&rig,&pose,i*4+step);
        }
    }
    for step in 0..4 {
        let t=step as f32/4.;
        rig.sample_swimming(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,12+step);
    }
}

// The canvas porter has two rear buckles seated in its authored pack.
// Exercise all native motion clips at finer spacing than the full roster
// sweep so the old floating buckle cannot hide inside broad neutral bounds.
#[test]
fn portabeau_rear_pack_buckles_keep_canvas_attachment() {
    let rig = fixture("portabeau");
    check_skin(&rig);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 8.,
                Playback::Clamp, &mut pose).expect("native Portabeau pose");
            check_attachments(&rig, &pose, frame);
        }
    }
}

/// Exhaustive source-registered native geometry scan. A failing species must
/// not stop discovery of the other independently authored models.
#[test]
fn northstar_225_native_geometry_and_motion_budget_receipt() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let mut failed = Vec::new();
    let mut checked = 0;
    for &(_, name) in ROSTER {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let rig = fixture(name);
            assert_eq!(rig.species.name(), name);
            check_skin(&rig);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            for clip in Clip::ALL {
                for phase in [0., 0.5, 1.] {
                    rig.sample_into(clip, rig.clip(clip).duration * phase,
                        Playback::Clamp, &mut pose).expect("native authored clip");
                    check_attachments(&rig, &pose, (phase * 4.) as usize);
                }
            }
        }));
        checked += 1;
        if let Err(error) = outcome {
            let reason = error.downcast_ref::<String>().cloned()
                .or_else(|| error.downcast_ref::<&str>().map(|v| (*v).to_owned()))
                .unwrap_or_else(|| "non-text native validation failure".to_owned());
            failed.push(format!("{name}: {reason}"));
        }
    }
    assert_eq!(checked, 225, "exact active Northstar roster");
    assert!(failed.is_empty(), "native failures ({}):\n{}", failed.len(), failed.join("\n"));
}

#[test]
fn native_mispair_both_animated_eye_edges_stay_seated_in_real_knit_sockets() {
    let rig=fixture("mispair");
    check_skin(&rig);
    // Both independently moving parents must keep their existing
    // three gaze tracks, and every real closed part stays attached.
    assert_eq!(rig.joints.len(), super::EYES+2*super::EYE_TRACKS);
    // The disconnected component used to be the *entire* second
    // mitten, although the flood reported its final face part. Require
    // the real closed tether and full attachment weights at both ends.
    let cord=rig.anatomy.iter().find(|p|p.name=="1/knit tether").unwrap();
    let i=cord.vertices.clone().min_by(|&a,&b|rig.neutral.positions[a][0]
        .total_cmp(&rig.neutral.positions[b][0])).unwrap();
    let j=cord.vertices.clone().max_by(|&a,&b|rig.neutral.positions[a][0]
        .total_cmp(&rig.neutral.positions[b][0])).unwrap();
    assert_eq!(rig.joint_indices[i][0],LEFT as u16);
    assert_eq!(rig.joint_weights[i][0],1.);
    assert_eq!(rig.joint_indices[j][1],RIGHT as u16);
    assert_eq!(rig.joint_weights[j][1],1.);
    assert_eq!(cord.indices.len(),6*(cord.vertices.len()-2));
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for phase in [0.,0.25,0.5,0.75,1.] {
            rig.sample_into(clip,rig.clip(clip).duration*phase,Playback::Clamp,&mut pose).expect("native paired mitten pose");
            check_attachments(&rig,&pose,(phase*4.)as usize);
        }
    }
}

#[test]
fn mispair_distinct_mittens_keep_their_sewn_tether_in_dense_hover_and_battle() {
    let rig = fixture("mispair");
    check_skin(&rig);
    let bounds = |part: &species_rig::Anatomy| {
        species_rig::point_bounds(part.vertices.clone().map(|v| Vec3::from_array(rig.neutral.positions[v])))
    };
    let find = |owner: usize, label: &str| {
        rig.anatomy.iter().find(|p| p.name.starts_with(&format!("{owner}/{label}-"))).unwrap()
    };
    let left = find(LEFT, "mitten");
    let right = find(RIGHT, "mitten");
    assert!(bounds(right).0.x - bounds(left).1.x > 0.08, "two distinct mittens, not a fused torso");
    let cord = rig.anatomy.iter().find(|p| p.name == "1/knit tether").unwrap();
    let overlaps = |a: &species_rig::Anatomy, b: &species_rig::Anatomy| {
        let (lo, hi) = bounds(a);
        let (b_lo, b_hi) = bounds(b);
        (lo - b_hi).max(b_lo - hi).max_element() < 0.
    };
    for owner in [LEFT, RIGHT] {
        assert!(overlaps(cord, find(owner, "knit cuff")), "cord must seat within both actual cuff volumes");
    }
    assert!(rig.anatomy.iter().filter(|p| p.name.contains("knit tether")).count() == 1);
    assert!(cord.vertices.clone().any(|i| {
        let weights = rig.joint_weights[i];
        rig.joint_indices[i][0] == LEFT as u16 && rig.joint_indices[i][1] == RIGHT as u16
            && weights[0] > 0.20 && weights[1] > 0.20
    }), "real dual-arm skin through the middle of the cord");
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for step in 0..32 {
        let t = step as f32 / 32.;
        rig.sample_locomotion(t * rig.clip(Clip::Idle).duration, TAU * (t + 0.22), 1., &mut pose);
        check_attachments(&rig, &pose, step);
    }
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16., Playback::Clamp, &mut pose)
                .expect("native paired mitten clip");
            check_attachments(&rig, &pose, frame);
        }
    }
}

#[test]
fn shedstag_separate_spectral_antler_beams_keep_head_tethers_in_dense_gait_and_battle() {
    let rig = fixture("shedstag");
    check_skin(&rig);
    let bounds = |part: &species_rig::Anatomy| {
        species_rig::point_bounds(part.vertices.clone().map(|v| Vec3::from_array(rig.neutral.positions[v])))
    };
    let skull = rig.anatomy.iter().find(|p| p.name.contains("/tapered cervid face and muzzle-")).unwrap();
    let (skull_lo, skull_hi) = bounds(skull);
    for (owner, sign) in [(CREST, -1), (RIGHT_CREST, 1)] {
        let beam = rig.anatomy.iter().find(|p| p.name.starts_with(&format!("{owner}/shed guardian antler main beam "))).unwrap();
        let tether = rig.anatomy.iter().find(|p| p.name.starts_with(&format!("{HEAD}/spectral shed-antler tether {sign}-"))).unwrap();
        let (beam_lo, beam_hi) = bounds(beam);
        let gap = if sign < 0 { skull_lo.x - beam_hi.x } else { beam_lo.x - skull_hi.x };
        assert!(gap > 0.06, "the floating bone branch must not become a rooted ordinary skull antler");
        let (tether_lo, tether_hi) = bounds(tether);
        for (lo, hi) in [(beam_lo, beam_hi), (skull_lo, skull_hi)] {
            assert!((tether_lo - hi).max(lo - tether_hi).max_element() < 0.,
                "source spectral tether spans its original beam and real skull, not an invented solid bridge");
        }
        assert!(tether.vertices.clone().all(|i| rig.joint_indices[i][0] == HEAD as u16
            && rig.joint_weights[i][0] > 0.99));
        assert!(beam.vertices.clone().any(|i| rig.joint_indices[i][0] == owner as u16
            && rig.joint_weights[i][0] > 0.99));
    }
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("/spectral shed-antler tether ")).count(), 2);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for step in 0..32 {
        let t = step as f32 / 32.;
        rig.sample_locomotion(t * rig.clip(Clip::Idle).duration, TAU * (t + 0.22), 1., &mut pose);
        check_attachments(&rig, &pose, step);
    }
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16., Playback::Clamp, &mut pose)
                .expect("native spectral whitetail clip");
            check_attachments(&rig, &pose, frame);
        }
    }
}

#[test]
fn native_musketunge_pressure_gills_and_face_remain_attached_in_all_clips() {
    let rig = fixture("musketunge");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("hinged pressure gill")).count(), 2);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("pressure eye pupil")).count(), 2);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16.,
                Playback::Clamp, &mut pose).expect("native Musketunge pressure pose");
            check_attachments(&rig, &pose, frame);
        }
    }
    for frame in 0..=16 {
        let t = frame as f32 / 16.;
        rig.sample_swimming(t, t * TAU, 1., &mut pose);
        check_attachments(&rig, &pose, frame);
    }
}

#[test]
fn borealynx_frost_and_ember_capes_keep_native_skin_and_planted_poses() {
    let rig = fixture("borealynx");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("continuous dorsal ember neck ruff")).count(), 1);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 8.,
                Playback::Clamp, &mut pose).expect("native Borealynx pose");
            check_attachments(&rig, &pose, frame);
        }
    }
    for frame in 0..=8 {
        let t = frame as f32 / 8.;
        rig.sample_locomotion(t, t * TAU, 1., &mut pose);
        check_attachments(&rig, &pose, frame);
    }
}

#[test]
fn pitchwick_and_pyropine_branching_roots_keep_the_stem_and_distal_toes_attached() {
    for (name, raw_height) in [("pitchwick",96.0), ("pyropine",135.0)] {
        let rig=fixture(name);
        check_skin(&rig);
        let stem=rig.anatomy.iter().find(|p|p.name.contains("/heartwood body-")).expect("actual trunk");
        let bounds=species_rig::point_bounds(stem.vertices.clone().map(|i|Vec3::from_array(rig.neutral.positions[i])));
        let mut roots=Vec::new();
        for foot in [LEFT_FOOT,RIGHT_FOOT] {
            let find=|label:&str|rig.anatomy.iter().find(|p|p.name.starts_with(&format!("{foot}/"))&&p.name.contains(label)).unwrap();
            let root=find("/grounded living root-");
            let toe=find("/secondary root toe-");
            let cap=root.vertices.start;
            let buried=Vec3::from_array(rig.neutral.positions[cap]);
            assert!(buried.cmpgt(bounds.0).all() && buried.cmplt(bounds.1).all());
            let y=(19.-1.04068)/(raw_height-1.04068);
            assert!((buried.y-y).abs()<0.0001);
            let free=super::smooth(buried.y/0.22);
            assert_eq!(rig.joint_indices[cap],[foot as u16,BODY as u16,0,0]);
            assert_eq!(rig.joint_weights[cap][0],0.);
            assert!((rig.joint_weights[cap][1]-free).abs()<0.0001);
            assert!((rig.joint_weights[cap][2]-(1.-free)).abs()<0.0001);
            let branch=toe.vertices.start;
            let branch_point=Vec3::from_array(rig.neutral.positions[branch]);
            let root_box=species_rig::point_bounds(root.vertices.clone().map(|i|Vec3::from_array(rig.neutral.positions[i])));
            assert!(branch_point.cmpgt(root_box.0).all() && branch_point.cmplt(root_box.1).all());
            // Same normalized spatial field for both intersecting lofts;
            // branch still receives its independent walking foot motion.
            for i in root.vertices.clone().chain(toe.vertices.clone()) {
                let (ids,weights)=super::pine_root_bearing(foot,rig.neutral.positions[i][1],buried.y);
                assert_eq!(rig.joint_indices[i],ids.map(|id|id as u16));
                assert!(rig.joint_weights[i].into_iter().zip(weights).all(|(a,b)|(a-b).abs()<0.0001));
            }
            assert!((0.66..0.69).contains(&rig.joint_weights[branch][0]));
            let tips=[root.vertices.end-1,toe.vertices.end-1];
            for i in tips { assert_eq!(rig.joint_weights[i],[1.,0.,0.,0.]); }
            roots.push((cap,buried,free,foot,tips));
        }
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        let mut matrices=vec![Mat4::IDENTITY;rig.joints.len()];
        let verify=|pose:&[Transform],frame:usize,matrices:&mut[Mat4]| {
            check_attachments(&rig,pose,frame);
            rig.skin_matrices_into(pose,matrices).expect("living rooted pine");
            for &(cap,buried,free,foot,tips) in &roots {
                let anchor=matrices[BODY].transform_point3(buried)*free+matrices[0].transform_point3(buried)*(1.-free);
                assert!(rig.skin_point(cap,matrices).distance(anchor)<0.0001);
                for i in tips {
                    let original=Vec3::from_array(rig.neutral.positions[i]);
                    assert!(rig.skin_point(i,matrices).distance(matrices[foot].transform_point3(original))<0.0001);
                }
            }
        };
        for frame in 0..32 {
            let t=frame as f32/32.;
            rig.sample_locomotion(t*rig.clip(Clip::Idle).duration,TAU*(t+0.22),1.,&mut pose);
            verify(&pose,frame,&mut matrices);
        }
        for clip in Clip::ALL {
            for frame in 0..=12 {
                rig.sample_into(clip,rig.clip(clip).duration*frame as f32/12.,Playback::Clamp,&mut pose).expect("original pine motion");
                verify(&pose,frame,&mut matrices);
            }
        }
    }
}

#[test]
fn pyropine_three_lanterns_and_rear_scales_keep_native_rig_attachment() {
    let rig = fixture("pyropine");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("closed resin lantern organ")).count(),3);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("rear overlapping resin-edged cone scale")).count(),3);
    let mut pose = vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Pyropine pose");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn castanake_paired_resonator_cups_remain_attached_through_every_native_clip() {
    let rig=fixture("castanake");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("cupped resonator")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("grown resonator stem")).count(),2);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Castanake paired tail");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn parafloss_domed_silk_ribs_follow_native_crest_and_hover_clips() {
    let rig=fixture("parafloss");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("grown domed silk fork rib")).count(),4);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("grown lateral silk fan rib")).count(),4);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Parafloss domed canopy");
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn thundraze_three_lightning_mane_planes_keep_native_bison_rig() {
    let rig=fixture("thundraze");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("continuous layered shaggy high bison mane")).count(),1);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("upturned solid keratin bison horn")).count(),2);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Thundraze lightning mane");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn recallisk_seven_primary_note_faces_remain_attached_through_native_articulation() {
    let rig=fixture("recallisk");
    check_skin(&rig);
    for (name,count) in [
        ("single folded rectangular front note face",1),
        ("raised overlapping upper guardian note",2),
        ("outer bent reminder hand page",2),
        ("broad folded base note",2),
    ] {
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),count);
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native seven-note Recallisk");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn reverloon_wave_lobes_follow_native_wing_and_resonator_motion() {
    let rig = fixture("reverloon");
    check_skin(&rig);
    for (name, count) in [
        ("spectral wave lobe", 2),
        ("primary feather", 6),
        ("scapular feathers", 2),
        ("call resonator", 1),
    ] {
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains(name)).count(), count);
    }
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip, rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp, &mut pose).expect("native Reverloon echo wings");
            check_attachments(&rig, &pose, frame);
        }
    }
    for frame in 0..=8 {
        let t = frame as f32/8.;
        rig.sample_locomotion(t, t*TAU, 1., &mut pose);
        check_attachments(&rig, &pose, frame);
    }
}

#[test]
fn bandrake_quartz_vein_keeps_native_four_pillar_feet_and_articulation() {
    let rig = fixture("bandrake");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("squared grounded slate paw")).count(), 4);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("rounded dorsal slate nodule")).count(), 7);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native mineral guardian");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t = frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn goalossus_grown_ice_armor_keeps_original_asymmetric_hand_and_skate_contact() {
    let rig = fixture("goalossus");
    check_skin(&rig);
    for (name,count) in [
        ("broad white sculpted yoke armor",1),
        ("left asymmetric goalie ice blocker pad",1),
        ("right cupped goalie catching pocket",1),
        ("level icy skate runner with rolled toe",2),
    ] {
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),count);
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Goalossus grown ice guard");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn cloisterra_native_shelter_arch_and_upper_sensory_tips_remain_attached() {
    let rig=fixture("cloisterra");
    check_skin(&rig);
    for (name,count) in [
        ("raised sanctuary sensory stalk",2),
        ("rounded sanctuary sensory tip",2),
        ("side sanctuary chamber swept shell lobe",2),
        ("scalloped lower sanctuary shell rim",2),
    ] {
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),count);
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Cloisterra sanctuary foliage");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn waywolf_native_swept_pelt_and_level_brush_keep_four_paw_motion() {
    let rig=fixture("waywolf");
    check_skin(&rig);
    for (name,count) in [
        ("swept directional mane",6),
        ("shaped three-toe paw",4),
        ("white tipped sweeping tail",1),
    ] {
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(name)).count(),count);
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/8.,
                Playback::Clamp,&mut pose).expect("native Waywolf trail pelt");
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=8 {
        let t=frame as f32/8.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn native_bunjant_log_fists_and_shoulder_plates_remain_attached_through_motion() {
    let rig = fixture("bunjant");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("massive root fist palm")).count(), 2);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("rear draped shoulder moss")).count(), 6);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 8.,
                Playback::Clamp, &mut pose).expect("native Bunjant articulated timber");
            check_attachments(&rig, &pose, frame);
        }
    }
    for frame in 0..=16 {
        let t = frame as f32 / 16.;
        rig.sample_locomotion(t, t * TAU, 1., &mut pose);
        check_attachments(&rig, &pose, frame);
    }
}

#[test]
fn native_vernacape_frost_collar_and_petal_mantle_remain_connected_in_motion() {
    let rig = fixture("vernacape");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("rear collar sepal")).count(), 2);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=8 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 8.,
                Playback::Clamp, &mut pose).expect("native Vernacape petal articulation");
            check_attachments(&rig, &pose, frame);
        }
    }
}

#[test]
fn native_forest_legends_heavy_gestures_keep_all_wood_and_moss_attached() {
    for name in ["bunjant", "vergloom"] {
        let rig = fixture(name);
        assert_eq!(rig.species.name(), name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in 0..=16 {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16.,
                    Playback::Clamp, &mut pose).expect("native rooted heavy gesture");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn native_vergloom_long_forelock_and_hidden_eyes_stay_attached_through_motion() {
    let rig = fixture("vergloom");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("matted beard strand")).count(), 5);
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16.,
                Playback::Clamp, &mut pose).expect("native hanging moss cryptid");
            check_attachments(&rig, &pose, frame);
        }
    }
}

#[test]
fn native_aurora_four_ray_family_keeps_star_and_all_curtains_through_motion() {
    for name in ["sparkveil", "aurorill", "polarisma"] {
        let rig = fixture(name);
        check_skin(&rig);
        assert_eq!(rig.anatomy.iter().filter(|p| p.name.contains("continuous four-point north-star")).count(), 1);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in 0..=16 {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16.,
                    Playback::Clamp, &mut pose).expect("native articulated aurora curtains");
                check_attachments(&rig, &pose, frame);
            }
        }
    }
}

#[test]
fn native_wreckquiem_real_chain_links_and_bell_remain_attached_through_motion() {
    let rig=fixture("wreckquiem");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("cast open chain link")).count(),16);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("open concave bell chamber")).count(),1);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.,
                Playback::Clamp,&mut pose).expect("native chain and bell motion");
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn native_fortigard_fused_slate_crust_and_arms_remain_attached_during_all_clips() {
    let rig=fixture("fortigard");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("cut rear agate deep core shield")).count(),1);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.,
                Playback::Clamp,&mut pose).expect("native agate fortress motion");
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn native_riftmaul_wedge_forelimbs_and_fused_fur_planes_stay_attached() {
    let rig=fixture("riftmaul");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("powerful excavating forelimb")).count(),2);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.,
                Playback::Clamp,&mut pose).expect("native badger asymmetric bracing pose");
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn native_lakernaut_recessed_ore_holds_and_single_steam_stay_attached_through_motion() {
    let rig=fixture("lakernaut");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("open orange-rimmed ore hold cup")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("separate dark cargo ore clast")).count(),6);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.,
                Playback::Clamp,&mut pose).expect("native living ore loader");
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn inverveil_true_creature_retains_two_eyes_hooked_fins_and_live_pose() {
    let rig = fixture("inverveil");
    check_skin(&rig);
    for side in ["left", "right"] {
        for label in ["true creature eye dark socket", "true creature white eye", "true creature focused pupil"] {
            assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains(&format!("{label} {side}-"))).count(),1);
        }
        let fin=rig.anatomy.iter().find(|p|p.name.contains(&format!("lower curled current wrist {side}-"))).expect("real hooked lift-fin");
        let points=&rig.neutral.positions[fin.vertices.clone()];
        // Native normalized coordinates preserve the inward hook and raised tip.
        let hi_y=points.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
        let lo_y=points.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);
        let out=points.iter().map(|v|v[0].abs()).fold(0.0_f32,f32::max);
        assert!(hi_y-lo_y>0.12);
        assert!(out-points.last().unwrap()[0].abs()>0.05);
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn babehemoth_crescent_yoke_and_gait_keep_authentic_attachment() {
    let rig=fixture("babehemoth");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
    for frame in 0..=16 {
        let t=frame as f32/16.0;
        rig.sample_locomotion(t,t*TAU,1.0,&mut pose);
        check_attachments(&rig,&pose,frame);
    }
}

#[test]
fn mesablast_recessed_arm_fireboxes_keep_articulated_native_motion() {
    let rig=fixture("mesablast");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn revertail_two_marked_leaf_decoys_and_regenerative_rings_keep_native_motion() {
    let rig=fixture("revertail");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn tactunnel_five_lobed_nose_and_purple_spade_limbs_keep_native_motion() {
    let rig=fixture("tactunnel");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn snowplow_beasts_four_spring_feet_keep_native_walk_and_charge_motion() {
    for name in ["scraplow","plowzer"] {
        let rig=fixture(name);
        check_skin(&rig);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for clip in Clip::ALL {
            for frame in 0..=16 {
                rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
                check_attachments(&rig,&pose,frame);
            }
        }
        for frame in 0..=16 {
            let t=frame as f32/16.0;
            rig.sample_locomotion(t,t*TAU,1.0,&mut pose);
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn rimefoil_broad_ice_sails_keep_native_wing_attachment_and_motion() {
    let rig=fixture("rimefoil");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn pelletor_twin_rear_ports_follow_native_body_and_all_motion_clips() {
    let rig=fixture("pelletor");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn whitewhirl_broad_banking_fans_keep_native_distal_motion_and_attachments() {
    let rig=fixture("whitewhirl");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn burrowbill_folded_wings_and_forked_tail_keep_native_skin_and_motion() {
    let rig=fixture("burrowbill");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn splitbeam_four_point_star_and_signal_jewels_keep_native_optical_motion() {
    let rig=fixture("splitbeam");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn mosquitan_two_true_flight_wings_keep_native_skin_and_distal_motion() {
    let rig=fixture("mosquitan");
    check_skin(&rig);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn kettlurk_continuous_curtain_arm_skin_moves_from_body_through_arm_into_distal_joint() {
    let rig=fixture("kettlurk");
    check_skin(&rig);
    let arms=rig.anatomy.iter().filter(|p|p.name.contains("/upper current arm-")).collect::<Vec<_>>();
    assert_eq!(arms.len(),2);
    for (part,arm,tip) in [(arms[0],LEFT,super::LEFT_TIP),(arms[1],RIGHT,RIGHT_TIP)] {
        let actual=|i:usize,j:usize|rig.joint_indices[i].iter().zip(rig.joint_weights[i]).filter(|(id,_)|**id as usize==j).map(|(_,w)|w).sum::<f32>();
        let start=part.vertices.start;
        let end=part.vertices.end-1;
        assert!(actual(start,BODY)>0.99);
        assert!(actual(start+1+18*20,arm)>0.90);
        assert!(actual(end,tip)>0.99);
        for i in 1..52 {
            let a=start+1+(i-1)*20;
            let b=a+20;
            for joint in [BODY,arm,tip] {
                assert!((actual(a,joint)-actual(b,joint)).abs()<0.13);
            }
        }
    }
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn kettlurk_rolls_a_continuous_crest_without_sliding_the_gaze_or_wash() {
    let rig = fixture("kettlurk");
    let weight = |i:usize,j:usize| rig.joint_indices[i].iter().zip(rig.joint_weights[i])
        .filter(|(owner,_)| **owner as usize==j).map(|(_,w)|w).sum::<f32>();
    let crest = rig.anatomy.iter().filter(|p|p.name.contains("/raised blade of spiral foam-"))
        .max_by_key(|p|p.vertices.len()).expect("upper crest");
    let neck = rig.anatomy.iter().find(|p|p.name.contains("/slanted neck and shoulder surge-")).unwrap();
    let apron = rig.anatomy.iter().filter(|p|p.name.contains("/raised blade of spiral foam-"))
        .min_by_key(|p|p.vertices.len()).expect("groundward apron");
    let mask = rig.anatomy.iter().find(|p|p.name.contains("/angular water mask-")).unwrap();
    let higher = crest.vertices.clone().max_by(|&a,&b|rig.neutral.positions[a][1]
        .total_cmp(&rig.neutral.positions[b][1])).unwrap();
    let low = apron.vertices.clone().min_by(|&a,&b|rig.neutral.positions[a][1]
        .total_cmp(&rig.neutral.positions[b][1])).unwrap();
    assert!(weight(higher,HEAD)>0.99, "actual curl must carry the moving head");
    assert!(weight(low,0)>0.99, "wash stays supported by the stationary root");
    for part in [crest,neck,apron] {
        for i in part.vertices.clone() {
            let y = rig.neutral.positions[i][1];
            let (joints,weights) = super::kettlurk_crest_bearing(y);
            assert_eq!(rig.joint_indices[i],joints.map(|j|j as u16));
            assert_eq!(rig.joint_weights[i],weights);
        }
    }
    // Actual source intersections with the mask, at the crest and neck.
    // Keep their near-neighbour vertices together in all existing clips.
    let pair = |part:&crate::species_rig::Anatomy| {
        part.vertices.clone().filter(|&i|rig.neutral.positions[i][1]>0.70)
            .flat_map(|i| mask.vertices.clone().map(move |j| (i,j)))
            .min_by(|&(i,j),&(a,b)| {
                let distance=|u,v|Vec3::from_array(rig.neutral.positions[u])
                    .distance_squared(Vec3::from_array(rig.neutral.positions[v]));
                distance(i,j).total_cmp(&distance(a,b))
            }).unwrap()
    };
    let pairs=[pair(crest),pair(neck)];
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    let mut matrices=vec![Mat4::IDENTITY;rig.joints.len()];
    let point=Vec3::from_array(rig.neutral.positions[higher]);
    let mut rolling=0.0_f32;
    for clip in Clip::ALL {
        for tick in 0..=32 {
            rig.sample_into(clip,rig.clip(clip).duration*tick as f32/32.,
                Playback::Clamp,&mut pose).unwrap();
            rig.skin_matrices_into(&pose,&mut matrices).unwrap();
            if tick%8==0 { check_attachments(&rig,&pose,tick); }
            if clip==Clip::Idle {
                let actual=rig.skin_point(higher,&matrices);
                rolling=rolling.max(actual.distance(matrices[BODY].transform_point3(point)));
            }
            for (i,j) in pairs {
                let gap=Vec3::from_array(rig.neutral.positions[i])
                    .distance(Vec3::from_array(rig.neutral.positions[j]));
                assert!(gap<0.01,"actual source contact");
                assert!(rig.skin_point(i,&matrices).distance(rig.skin_point(j,&matrices))
                    <gap+0.025,"crest or neck detached from the face at {clip:?}/{tick}");
            }
            let wash=rig.skin_point(low,&matrices);
            assert!(wash.y>=-0.008,"lower wash penetrated the ground");
        }
    }
    assert!(rolling>0.055,"crest merely rotates rigidly with the old body");
}

#[test]
fn kettlurk_six_current_fingers_keep_their_bearing_ring_through_live_gestures() {
    let rig = fixture("kettlurk");
    let fingers: Vec<_> = rig.anatomy.iter()
        .filter(|p| p.name.contains("/curved web finger-")).collect();
    assert_eq!(fingers.len(), 6);
    let bearings: Vec<_> = fingers.iter().map(|finger| {
        let (arm, tip) = if finger.name.starts_with(&format!("{}/", super::LEFT_TIP)) {
            (LEFT, super::LEFT_TIP)
        } else {
            (RIGHT, RIGHT_TIP)
        };
        let parent = rig.anatomy.iter().find(|p| {
            p.name.starts_with(&format!("{arm}/")) && p.name.contains("/upper current arm-")
        }).unwrap();
        let root = finger.vertices.start;
        let (near, t) = crate::kettlurk_flow::nearest_loft_ring(
            &rig.neutral.positions[parent.vertices.clone()], 20, rig.neutral.positions[root],
        );
        let bearing = parent.vertices.start + near;
        assert!(t > 0.70, "finger has to belong to distal sheet");
        assert_eq!(rig.joint_indices[root], rig.joint_indices[bearing]);
        for (finger_weight, bearing_weight) in rig.joint_weights[root].iter().zip(rig.joint_weights[bearing]) {
            assert!((*finger_weight - bearing_weight).abs() < 0.00001,
                "root leaves the moving current's exact influence");
        }
        let end = finger.vertices.end - 1;
        assert!(rig.joint_indices[end].iter().zip(rig.joint_weights[end])
            .any(|(&j, w)| usize::from(j) == tip && w > 0.99));
        let gap = Vec3::from_array(rig.neutral.positions[root])
            .distance(Vec3::from_array(rig.neutral.positions[bearing]));
        assert!(gap < 0.05, "root starts on the physical water sheet");
        (root, bearing, gap, &finger.name)
    }).collect();
    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=64 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 64.,
                Playback::Clamp, &mut pose).unwrap();
            rig.skin_matrices_into(&pose, &mut matrices).unwrap();
            for (root, bearing, gap, name) in &bearings {
                let posed_gap = rig.skin_point(*root, &matrices).distance(rig.skin_point(*bearing, &matrices));
                assert!(posed_gap <= gap * 1.05 + 0.001,
                    "{name}: finger detached from the curtain at {clip:?} frame {frame}");
            }
        }
    }
}

#[test]
fn whitetail_scruff_bends_with_head_and_juvenile_leaf_ears_follow_their_roots() {
    for name in ["velvawn","shedstag"] {
        let rig=fixture(name);
        let neck=rig.anatomy.iter().find(|p|p.name.contains("/arched deer throat and scruff-")).unwrap();
        let weight=|i:usize,j:usize|rig.joint_indices[i].iter().zip(rig.joint_weights[i])
            .filter(|(id,_)|**id as usize==j).map(|(_,w)|w).sum::<f32>();
        let start=neck.vertices.start;
        let end=neck.vertices.end-1;
        assert!(weight(start,BODY)>0.99);
        assert!(weight(end,HEAD)>0.99);
        assert!(neck.vertices.clone().any(|i|weight(i,BODY)>0.25 && weight(i,HEAD)>0.25));
        for row in 1..26 {
            let a=start+1+(row-1)*32;
            let b=a+32;
            assert!((weight(a,HEAD)-weight(b,HEAD)).abs()<0.22);
        }
        if name=="velvawn" {
            for (joint,side) in [(CREST,"-1"),(RIGHT_CREST,"1")] {
                let ear=rig.anatomy.iter().find(|p|p.name.contains(&format!("/cupped deer ear {side}-"))).unwrap();
                assert!(weight(ear.vertices.end-2,joint)>0.9);
            }
        } else {
            let left=&rig.joints[CREST].bind.translation;
            let right=&rig.joints[RIGHT_CREST].bind.translation;
            assert!(left.x<0. && right.x>0. && (left.z-right.z).abs()<0.001);
        }
    }
}

#[test]
fn whitetail_four_authored_ankles_keep_split_hooves_planted_and_bear_the_gait() {
    for name in ["velvawn", "shedstag"] {
        let rig = fixture(name);
        check_skin(&rig);
        let hooves: Vec<_> = rig.anatomy.iter().filter(|p| p.name.contains("/cloven hoof ")).collect();
        assert_eq!(hooves.len(), 8);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        for clip in Clip::ALL {
            for frame in 0..=16 {
                rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 16.,
                    Playback::Clamp, &mut pose).unwrap();
                check_attachments(&rig, &pose, frame);
                for j in [LEFT_FOOT, RIGHT_FOOT, super::LEFT_HIND, super::RIGHT_HIND] {
                    assert_eq!(pose[j], rig.joints[j].bind, "{name} ankle displaced in {clip:?}");
                }
                rig.skin_matrices_into(&pose, &mut matrices).unwrap();
                for part in &hooves {
                    let floor = part.vertices.clone().map(|i| rig.skin_point(i, &matrices).y)
                        .fold(f32::INFINITY, f32::min);
                    assert!(floor.abs() < 0.008, "grounded hoof lifted in {clip:?}: {}", part.name);
                }
            }
        }
        for step in 0..=20 {
            let phase = step as f32 / 20.;
            rig.sample_locomotion(phase * rig.clip(Clip::Idle).duration, TAU * phase, 1., &mut pose);
            check_attachments(&rig, &pose, step);
        }
    }
}

#[test]
fn flying_bat_wrist_patagium_and_thumb_share_the_real_anatomical_span() {
    for name in ["deepulse", "noctector"] {
        let rig = fixture(name);
        check_skin(&rig);
        let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        for (arm, tip) in [(LEFT, super::LEFT_TIP), (RIGHT, RIGHT_TIP)] {
            let patagium = rig.anatomy.iter().find(|p| {
                p.name.starts_with(&format!("{arm}/")) && p.name.contains("/continuous scalloped flight patagium")
            }).unwrap();
            let lead = rig.anatomy.iter().find(|p| {
                p.name.starts_with(&format!("{arm}/")) && p.name.contains("/leading shoulder wrist")
            }).unwrap();
            let root = patagium.vertices.start;
            let end = patagium.vertices.end - 1;
            let wrist = lead.vertices.end - 1;
            assert!(Vec3::from_array(rig.neutral.positions[root])
                .distance(rig.joints[arm].bind.translation) < 0.01);
            assert!(Vec3::from_array(rig.neutral.positions[wrist])
                .distance(rig.joints[tip].bind.translation) < 0.01);
            assert_eq!(rig.joint_indices[root][0], BODY as u16);
            assert!(rig.joint_weights[root][0] > 0.99);
            assert_eq!(rig.joint_indices[end][2], tip as u16);
            assert!(rig.joint_weights[end][2] > 0.99);
            for part in [patagium, lead] {
                for i in part.vertices.clone() {
                    let p = Vec3::from_array(rig.neutral.positions[i]);
                    let (joints, weights) = super::flying_bat_bearing(arm, p.x, &rig.joints);
                    assert_eq!(rig.joint_indices[i], joints.map(|j| j as u16));
                    assert_eq!(rig.joint_weights[i], weights);
                }
            }
            let mut motion = [0.0_f32; 3];
            for clip in Clip::ALL {
                for frame in 0..=32 {
                    rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 32.,
                        Playback::Clamp, &mut pose).unwrap();
                    rig.skin_matrices_into(&pose, &mut matrices).unwrap();
                    if frame % 8 == 0 { check_attachments(&rig, &pose, frame); }
                    let attached = matrices[BODY].transform_point3(Vec3::from_array(rig.neutral.positions[root]));
                    assert!(rig.skin_point(root, &matrices).distance(attached) < 0.002);
                    let rigid_end = matrices[arm].transform_point3(Vec3::from_array(rig.neutral.positions[end]));
                    let flex = rig.skin_point(end, &matrices).distance(rigid_end);
                    let index = match clip { Clip::Idle => 0, Clip::Attack => 1, Clip::Hit => 2 };
                    motion[index] = motion[index].max(flex);
                }
            }
            assert!(motion.iter().all(|&d| d > 0.025), "distal membrane remains flexible {name}: {motion:?}");
        }
    }
}

#[test]
fn whitewhirl_weather_tail_bends_behind_flight_without_leaving_its_bearing_root() {
    let rig = fixture("whitewhirl");
    check_skin(&rig);
    let tails: Vec<_> = rig.anatomy.iter()
        .filter(|p| p.name.contains("/attached tail feather streamer-")).collect();
    assert_eq!(tails.len(), 3);
    for part in &tails {
        let start = part.vertices.start;
        let end = part.vertices.end - 1;
        assert_eq!(rig.joint_indices[start][0], BODY as u16);
        assert_eq!(rig.joint_weights[start][0], 1.);
        assert_eq!(rig.joint_indices[end][1], super::BRUSH as u16);
        assert_eq!(rig.joint_weights[end][1], 1.);
        for row in 1..28 {
            let a = start + 1 + (row - 1) * 24;
            let b = a + 24;
            let step = rig.joint_weights[b][1] - rig.joint_weights[a][1];
            assert!(step >= 0. && step <= 0.10,
                "the feather must not hinge abruptly on any ring");
        }
    }

    let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
    let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
    for clip in Clip::ALL {
        let mut extension = [0.0_f32; 3];
        for frame in 0..=32 {
            rig.sample_into(clip, rig.clip(clip).duration * frame as f32 / 32.,
                Playback::Clamp, &mut pose).unwrap();
            rig.skin_matrices_into(&pose, &mut matrices).unwrap();
            if frame % 8 == 0 { check_attachments(&rig, &pose, frame); }
            for (part, departure) in tails.iter().zip(&mut extension) {
                let root = part.vertices.start;
                let end = part.vertices.end - 1;
                let body_root = matrices[BODY].transform_point3(Vec3::from_array(rig.neutral.positions[root]));
                assert!(rig.skin_point(root, &matrices).abs_diff_eq(body_root, 0.00001));
                let rigid_end = matrices[BODY].transform_point3(Vec3::from_array(rig.neutral.positions[end]));
                *departure = (*departure).max(rig.skin_point(end, &matrices).distance(rigid_end));
                for v in part.vertices.clone() {
                    let p = rig.skin_point(v, &matrices);
                    assert!(p.cmpge(rig.animated_bounds.0).all() && p.cmple(rig.animated_bounds.1).all());
                    assert!(p.y > -0.01, "weather plume struck the floor");
                }
            }
        }
        assert!(extension.iter().all(|&d| d > 0.06),
            "all three vanes need visibly independent follow-through in {clip:?}: {extension:?}");
    }
    for name in ["snowpip", "squallfin"] {
        let juvenile = fixture(name);
        for part in juvenile.anatomy.iter().filter(|p| p.name.contains("/short attached tail feather-")) {
            assert!(part.vertices.clone().all(|i| juvenile.joint_indices[i]
                .iter().zip(juvenile.joint_weights[i]).all(|(&joint, w)| joint != super::BRUSH as u16 || w == 0.)));
        }
    }
}

#[test]
fn driftpeg_four_native_paws_stay_attached_through_original_motion() {
    let rig=fixture("driftpeg");
    check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("/broad planted snowy paw")).count(),4);
    for id in [LEFT_FOOT,RIGHT_FOOT,super::LEFT_HIND,super::RIGHT_HIND] {
        assert!(rig.joint_indices.iter().zip(&rig.joint_weights).any(|(indices,weights)|
            indices.iter().zip(weights).any(|(&joint,&weight)|usize::from(joint)==id && weight>0.65)));
    }
    assert!(rig.joints[LEFT_FOOT].bind.translation.z>rig.joints[super::LEFT_HIND].bind.translation.z+0.45);
    assert!(rig.joints[RIGHT_FOOT].bind.translation.z>rig.joints[super::RIGHT_HIND].bind.translation.z+0.45);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn evolved_ice_fence_quadrupeds_keep_all_four_native_feet_and_open_rail_attachment() {
    for name in ["fencicle","rimeguard"] {
        let rig=fixture(name);
        check_skin(&rig);
        assert!(super::gait(name)==Some(super::Gait::Step));
        assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("/wide four-footed snowy paw")).count(),4);
        for id in [LEFT_FOOT,RIGHT_FOOT,super::LEFT_HIND,super::RIGHT_HIND] {
            assert!(rig.joint_indices.iter().zip(&rig.joint_weights).any(|(indices,weights)|
                indices.iter().zip(weights).any(|(&joint,&weight)|usize::from(joint)==id && weight>0.65)));
        }
        assert!(rig.joints[LEFT_FOOT].bind.translation.z>rig.joints[super::LEFT_HIND].bind.translation.z+0.65);
        assert!(rig.joints[RIGHT_FOOT].bind.translation.z>rig.joints[super::RIGHT_HIND].bind.translation.z+0.65);
        let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
        for clip in Clip::ALL {
            for frame in 0..=16 {
                rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
                check_attachments(&rig,&pose,frame);
            }
        }
    }
}

#[test]
fn sludgeski_single_horn_and_two_native_ski_feet_keep_slide_motion() {
    let rig=fixture("sludgeski");
    check_skin(&rig);
    assert!(super::gait("sludgeski")==Some(super::Gait::Slide));
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("/elongated articulated upturned ice ski-")).count(),2);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("/single swept jagged dark slush horn-")).count(),1);
    let horn=rig.anatomy.iter().find(|p|p.name.contains("/single swept jagged dark slush horn-")).unwrap();
    let pivot=rig.joints[CREST].bind.translation;
    assert!(horn.vertices.clone().any(|v|Vec3::from_array(rig.neutral.positions[v]).distance(pivot)<0.04));
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for clip in Clip::ALL {
        for frame in 0..=16 {
            rig.sample_into(clip,rig.clip(clip).duration*frame as f32/16.0,Playback::Clamp,&mut pose).unwrap();
            check_attachments(&rig,&pose,frame);
        }
    }
}

#[test]
fn talursa_cliff_slabs_and_six_columns_remain_rooted_during_native_bear_motion() {
    let rig=fixture("talursa");check_skin(&rig);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("adult broad angular dorsal basalt slab")).count(),5);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("adult exposed broken basalt flank column")).count(),6);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("plantigrade paw")).count(),4);
    assert_eq!(rig.anatomy.iter().filter(|p|p.name.contains("grounded ivory claw")).count(),12);
    let mut pose=vec![Transform::IDENTITY;rig.joints.len()];
    for (i,clip) in Clip::ALL.into_iter().enumerate() {
        for step in 0..=8 {
            rig.sample_into(clip,step as f32/8.*rig.clip(clip).duration,Playback::Clamp,&mut pose).expect("native cliff bear pose");
            check_attachments(&rig,&pose,i*9+step);
        }
    }
    for step in 0..=16 {
        let t=step as f32/16.;
        rig.sample_locomotion(t,t*TAU,1.,&mut pose);check_attachments(&rig,&pose,Clip::ALL.len()*9+step);
    }
}
