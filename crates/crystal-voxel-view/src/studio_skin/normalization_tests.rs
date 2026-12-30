//! Prove the exact selected studio source animation survives unit-height
//! registration, including models with a nonzero original floor.
use super::*;
use crate::species_rig::studio::Boundary;

fn matrices(joints: &[Joint], pose: &[Transform]) -> Vec<Mat4> {
    let mut matrices = vec![Mat4::IDENTITY; joints.len()];
    for (i, joint) in joints.iter().enumerate() {
        let local = pose[i].to_matrix();
        matrices[i] = joint.parent.map_or(local, |p| matrices[p] * local);
    }
    for (m, joint) in matrices.iter_mut().zip(joints) {
        *m *= joint.inverse_bind;
    }
    matrices
}

#[test]
fn partner_folds_around_planted_paws_then_tucks_them_in_flight() {
    use crate::regional_species::{Gait, HopPose};

    let source = crate::model_storage::include_model!("models/northstar_figures/kindlit.glb");
    let rig = figure("kindlit", source).expect("authored partner");
    let action = rig.studio.as_ref().expect("studio performance");
    assert!(action.paws.len() >= 4);
    let neutral: Vec<_> = rig.joints.iter().map(|joint| joint.bind).collect();
    let mut pose = neutral.clone();
    for phase in [-0.105, 0.44, 1.075] {
        pose.copy_from_slice(&neutral);
        action.hop(&mut pose, HopPose::sample(phase, Gait::Bound, 0.));
        let skin = matrices(&rig.joints, &pose);
        for &paw in &action.paws {
            if (0.0..1.0).contains(&phase) {
                let at = rig.joints[paw].inverse_bind.inverse().w_axis.truncate();
                assert!(skin[paw].transform_point3(at).y > at.y + 0.01);
            } else {
                assert!(skin[paw].abs_diff_eq(Mat4::IDENTITY, 1e-4));
            }
        }
    }
}

#[test]
fn native_studio_normalization_preserves_actual_skin_pose_and_dex_measurement() {
    let models = [
        (
            "agatot",
            crate::model_storage::include_model!("models/northstar_figures/agatot.glb"),
        ),
        (
            "emberm",
            crate::model_storage::include_model!("models/northstar_figures/emberm.glb"),
        ),
        (
            "rillbow",
            crate::model_storage::include_model!("models/northstar_figures/rillbow.glb"),
        ),
        (
            "keypout",
            crate::model_storage::include_model!("models/northstar_figures/keypout.glb"),
        ),
        (
            "kindlit",
            crate::model_storage::include_model!("models/northstar_figures/kindlit.glb"),
        ),
        (
            "cindore",
            crate::model_storage::include_model!("models/northstar_figures/cindore.glb"),
        ),
    ];
    let mut nonzero_floors = 0;
    let mut nonunit_heights = 0;
    for (name, source) in models {
        let data = model_storage::decode_bytes(source).expect("exact archived studio GLB");
        let document = gltf::Gltf::from_slice(&data).unwrap();
        let bytes = document.blob.as_deref().unwrap();
        let orig_skin = document.skins().next().unwrap();
        let (original_joints, _) = skeleton(&orig_skin, bytes).unwrap();
        let primitive = document
            .meshes()
            .next()
            .unwrap()
            .primitives()
            .next()
            .unwrap();
        let reader = primitive.reader(|_| Some(bytes));
        let original_positions = reader.read_positions().unwrap().collect::<Vec<_>>();
        let original_ids = reader
            .read_joints(0)
            .unwrap()
            .into_u16()
            .collect::<Vec<_>>();
        let original_weights = reader
            .read_weights(0)
            .unwrap()
            .into_f32()
            .collect::<Vec<_>>();
        let raw_bounds =
            species_rig::point_bounds(original_positions.iter().copied().map(Vec3::from_array));
        let space = StandingSpace::new(raw_bounds).unwrap();
        nonzero_floors += usize::from(raw_bounds.0.y.abs() > 0.0001);
        nonunit_heights += usize::from((raw_bounds.1.y - raw_bounds.0.y - 1.).abs() > 0.0001);
        let rig = figure(name, source).expect("normalized selected studio model");
        let performance = rig.studio.as_ref().unwrap();
        assert!(
            rig.neutral_bounds.0.y.abs() < 0.0001 && (rig.neutral_bounds.1.y - 1.).abs() < 0.0001,
            "{name} true unit height"
        );
        assert_eq!(rig.joints[0].bind, Transform::IDENTITY);
        assert_eq!(rig.joints[0].inverse_bind, Mat4::IDENTITY);
        assert_eq!(rig.joint_indices[..original_ids.len()], original_ids);
        assert_eq!(
            rig.joint_weights[..original_weights.len()],
            original_weights
        );
        for (i, &p) in original_positions.iter().enumerate() {
            assert!(
                space
                    .point(Vec3::from_array(p))
                    .abs_diff_eq(Vec3::from_array(rig.neutral.positions[i]), 0.000001),
                "{name} original surface vertex {i}"
            );
        }
        // The game sizes fish longitudinally and terrestrial species by
        // standing height. After a uniform coordinate change the real
        // world-space dimensions must remain exactly proportional.
        let id = name.to_ascii_uppercase();
        let old_scale =
            crate::battle_layout::model_scale(&id, Some(1.75), raw_bounds.0, raw_bounds.1).unwrap();
        let new_scale = crate::battle_layout::model_scale(
            &id,
            Some(1.75),
            rig.neutral_bounds.0,
            rig.neutral_bounds.1,
        )
        .unwrap();
        assert!(
            (new_scale * space.scale - old_scale).abs() < 0.00001,
            "{name} real Dex dimension unchanged"
        );
        if !rig.ground_vertices.is_empty() {
            let floor = rig
                .ground_vertices
                .iter()
                .map(|&i| rig.neutral.positions[i][1])
                .fold(f32::INFINITY, f32::min);
            assert!(
                floor.abs() < 0.0001,
                "{name} actual contact is at unit floor"
            );
        }
        let sweeps: Sweeps = species_rig::read_extras(orig_skin.extras()).unwrap();
        assert_eq!(performance.regions.len(), sweeps.regions.len());
        for (&actual, source) in performance.regions.iter().zip(sweeps.regions) {
            let expected = space.box_bounds(bounds(source).unwrap());
            assert!(
                actual.0.abs_diff_eq(expected.0, 0.000001)
                    && actual.1.abs_diff_eq(expected.1, 0.000001),
                "{name} canonical camera region"
            );
        }
        let mut source_pose = vec![Transform::IDENTITY; original_joints.len()];
        let mut normalized_pose = vec![Transform::IDENTITY; rig.joints.len()];
        let mut normalized_matrices = vec![Mat4::IDENTITY; rig.joints.len()];
        for (take_name, last, normalized_take, boundary) in [
            ("idle", 48, &performance.cues[0], Boundary::Loop),
            ("attack", 44, &performance.cues[1], Boundary::Rest),
            ("hit", 20, &performance.cues[2], Boundary::Rest),
            ("travel", 32, &performance.stride, Boundary::Loop),
        ] {
            let raw_take = take(&document, bytes, take_name, original_joints.len(), last).unwrap();
            for phase in [0.11, 0.25, 0.50, 0.76, 0.92] {
                raw_take.sample(phase, boundary, 1., &original_joints, &mut source_pose);
                normalized_take.sample(phase, boundary, 1., &rig.joints, &mut normalized_pose);
                let raw_matrices = matrices(&original_joints, &source_pose);
                rig.skin_matrices_into(&normalized_pose, &mut normalized_matrices)
                    .unwrap();
                for i in
                    (0..original_positions.len()).step_by((original_positions.len() / 96).max(1))
                {
                    let p = Vec3::from_array(original_positions[i]);
                    let raw = original_ids[i]
                        .iter()
                        .zip(original_weights[i])
                        .fold(Vec3::ZERO, |out, (&j, w)| {
                            out + raw_matrices[j as usize].transform_point3(p) * w
                        });
                    let expected = space.point(raw);
                    let actual = rig.skin_point(i, &normalized_matrices);
                    assert!(
                        actual.abs_diff_eq(expected, 0.00015),
                        "{name} {take_name}({phase}) vertex {i}: {actual:?} != {expected:?}"
                    );
                }
            }
        }
    }
    assert!(
        nonzero_floors >= 2 && nonunit_heights >= 5,
        "real adversarial source figures, not an identity-scale-only fixture"
    );
}
