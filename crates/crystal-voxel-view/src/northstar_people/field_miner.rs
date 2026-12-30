//! The exact native Mankato/Ridge miners had a gold dome which hid all
//! facial detail at the existing field camera. Fit the real imported
//! helmet/optic and the existing face, preserving the shared battle body.
use super::{Model, face, occupation_authored};
use bevy::math::{Mat3, Quat, Vec3, vec3 as v};

pub(crate) fn supported(source: &str) -> bool {
    matches!(source, "mn_var_miner" | "mn_var_miner_wardrobe_meg")
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn shell(p: Vec3) -> Vec3 {
    // Reduce the opaque flange where it crosses the face's viewing cone,
    // not the physical crown that protects the scalp. Lift the front rim
    // and tuck its edge back beneath the lamp assembly.
    let front = smooth((p.z - 0.11) / 0.29);
    let brim = 1. - smooth((p.y - 3.12) / 0.17);
    let mut q = p;
    q.x *= 0.965;
    q.y = 3.16 + (q.y - 3.16) * 0.94 + 0.083 * front * brim;
    q.z = p.z * (1. - 0.038 * front) - 0.065 * front * brim;
    q
}

fn facial(p: Vec3) -> Vec3 {
    // The actual cheek, white eye corner, pupil, nose and lips move in the
    // same field-only surface, not a displaced sticker. Do not expand the
    // upper scalp beneath the real fitted helmet or the long rear ponytail.
    let lower = smooth((p.y - 2.58) / 0.17);
    let upper = 1. - smooth((p.y - 3.05) / 0.18);
    let face = lower * upper;
    let aperture = face * smooth((p.z - 0.12) / 0.20);
    v(
        p.x * (1. + 0.12 * face),
        p.y + 0.012 * aperture,
        p.z + 0.092 * aperture,
    )
}

/// Find the actual imported hardhat vertex range in prepared geometry.
/// The source fitter is shared with the normal figure. Reject partial or
/// ambiguous matches rather than editing an unrelated face, hair or prop.
fn source_range(model: Model, points: &[[f32; 3]]) -> Option<(usize, Vec<bool>)> {
    let d = model.design();
    let raw = occupation_authored::hardhat_field_source(d)?;
    let tilt = Quat::from_rotation_x(-0.076);
    let hat_pivot = v(0., 3.37, 0.);
    let origin = face::portrait_origin(d);
    let scale = face::portrait_scale(d);
    let required: Vec<_> = raw
        .into_iter()
        .map(|(p, lamp)| {
            let q = hat_pivot + tilt * (Vec3::from_array(p) - hat_pivot);
            (
                (origin + (q - face::PORTRAIT_PIVOT) * scale).to_array(),
                lamp,
            )
        })
        .collect();
    let equal =
        |a: [f32; 3], b: [f32; 3]| Vec3::from_array(a).abs_diff_eq(Vec3::from_array(b), 1e-5);
    let first = required.first()?.0;
    let mut matches = points.windows(required.len()).enumerate().filter(|(_, p)| {
        equal(p[0], first) && p.iter().zip(&required).all(|(&a, &(b, _))| equal(a, b))
    });
    let (start, _) = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    Some((start, required.into_iter().map(|(_, lamp)| lamp).collect()))
}

/// Grade only Meg and the miner whose actual native captures show the
/// helmet/face mismatch. All hands, shoes, work clothes and joints are
/// untouched. Return the measured displacement for the field-only AABB.
pub(crate) fn grade(
    model: Model,
    positions: &mut [[f32; 3]],
    normals: &mut [[f32; 3]],
    joints: &[[u16; 4]],
    bone_ids: &[u16; super::BONES.len()],
) -> Option<f32> {
    if !supported(model.source()) {
        return None;
    }
    assert_eq!(positions.len(), normals.len());
    assert_eq!(positions.len(), joints.len());
    let (start, lamp) = source_range(model, positions)?;
    let end = start + lamp.len();
    let mut lamp_lo = Vec3::splat(f32::INFINITY);
    let mut lamp_hi = Vec3::splat(f32::NEG_INFINITY);
    for (p, &is_lamp) in positions[start..end].iter().zip(&lamp) {
        if is_lamp {
            let p = Vec3::from_array(*p);
            lamp_lo = lamp_lo.min(p);
            lamp_hi = lamp_hi.max(p);
        }
    }
    if !lamp_lo.is_finite() {
        return None;
    }
    // Tip the entire real bracket/bezel/optic assembly about its rear mount.
    // This points the headlamp toward the standard field view while keeping
    // its physical base seated against the actual shell, not a floating orb.
    let lamp_pivot = v(0., (lamp_lo.y + lamp_hi.y) * 0.5, lamp_lo.z);
    let lamp_turn = Quat::from_rotation_x(-0.38);
    let optic = |p: Vec3| {
        lamp_pivot + v(0., 0.036, -0.015) + lamp_turn * ((p - lamp_pivot) * v(1.12, 1.08, 1.))
    };
    let head = bone_ids[4];
    let mut reach = 0_f32;
    for i in 0..positions.len() {
        if joints[i][0] != head {
            continue;
        }
        let is_hat = (start..end).contains(&i);
        let is_lamp = is_hat && lamp[i - start];
        let warp = |p: Vec3| {
            if is_lamp {
                optic(p)
            } else if is_hat {
                shell(p)
            } else {
                facial(p)
            }
        };
        let p = Vec3::from_array(positions[i]);
        let next = warp(p);
        if next == p {
            continue;
        }
        reach = reach.max(next.distance(p));
        positions[i] = next.to_array();
        let h = 0.001;
        let derivative = |axis: Vec3| (warp(p + h * axis) - warp(p - h * axis)) / (2. * h);
        let jac = Mat3::from_cols(
            derivative(Vec3::X),
            derivative(Vec3::Y),
            derivative(Vec3::Z),
        );
        let normal = Vec3::from_array(normals[i]);
        normals[i] = (jac.inverse().transpose() * normal)
            .normalize_or(normal)
            .to_array();
    }
    Some(reach)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn miner_field_helmet_matches_actual_source_and_never_moves_limb_anchors() {
        let bone_ids = std::array::from_fn(|i| i as u16);
        for name in ["mn_var_miner", "mn_var_miner_wardrobe_meg"] {
            let model = Model::find(name).unwrap();
            let base = model.figure();
            let (start, lamp) =
                source_range(model, &base.positions).expect("exact authored hardhat sequence");
            assert!(lamp.len() > 1000 && lamp.iter().filter(|&&flag| flag).count() > 100);
            let end = start + lamp.len();
            assert!(base.joints[start..end].iter().all(|j| j[0] == 4));
            let mut p = base.positions.clone();
            let mut normals = base.normals.clone();
            let reach = grade(model, &mut p, &mut normals, &base.joints, &bone_ids)
                .expect("held miner field figure");
            assert!((0.07..0.32).contains(&reach));
            let mut lens_lift = 0_f32;
            for (i, old) in base.positions.iter().enumerate() {
                if base.joints[i][0] != 4 {
                    assert_eq!(p[i], *old, "{name} unchanged work clothing and legs");
                    assert_eq!(normals[i], base.normals[i]);
                } else if (start..end).contains(&i) && lamp[i - start] {
                    lens_lift = lens_lift.max(p[i][1] - old[1]);
                }
            }
            assert!(
                lens_lift > 0.045,
                "real mounted headlamp tips into the field viewer"
            );
            assert!(normals.iter().all(|n| Vec3::from_array(*n).is_normalized()));
            assert_eq!(
                model.figure().positions,
                base.positions,
                "battle base unchanged"
            );
            let mut broken = base.positions.clone();
            broken[start + 3][0] += 0.01;
            assert!(
                source_range(model, &broken).is_none(),
                "unverified hat range is rejected"
            );
        }
        assert!(!supported("mn_var_field_ranger"));
        assert!(!supported("mn_player_m"));
    }
}
