//! Editable original Blender Lake Superior agate family, evaluated closed parts
//! attached to the existing Northstar mineral-family skin and four-ink palette.
use super::super::super::{BODY, CREST, HEAD, LEFT, LEFT_TIP, Model, RIGHT, RIGHT_TIP};
use crate::regional_species::{LEFT_FOOT, LEFT_HIND, RIGHT_FOOT, RIGHT_HIND};
use bevy::prelude::Vec3;

#[derive(serde::Deserialize)]
struct Asset {
    schema: u8,
    parts: Vec<Part>,
}
#[derive(serde::Deserialize)]
struct Part {
    species: String,
    name: String,
    joint: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    pigments: Vec<[f32; 3]>,
    indices: Vec<u32>,
}
static AGATES: std::sync::LazyLock<Asset> = std::sync::LazyLock::new(|| {
    let asset: Asset = serde_json::from_str(include_str!(
        "../../../models/northstar_species/agate-family.json"
    ))
    .expect("checked original Lake Superior agate family");
    assert_eq!(asset.schema, 1);
    asset
});
fn joint(name: &str) -> usize {
    match name {
        "body" => BODY,
        "head" => HEAD,
        "crest" => CREST,
        "left" => LEFT,
        "right" => RIGHT,
        "tip_left" => LEFT_TIP,
        "tip_right" => RIGHT_TIP,
        "foot_left" => LEFT_FOOT,
        "foot_right" => RIGHT_FOOT,
        "hind_left" => LEFT_HIND,
        "hind_right" => RIGHT_HIND,
        _ => panic!("invalid native agate skin joint"),
    }
}
pub(super) fn append(m: &mut Model, species: &str) {
    for p in AGATES.parts.iter().filter(|p| p.species == species) {
        let owner = joint(&p.joint);
        let n = p.positions.len();
        assert_eq!(p.normals.len(), n);
        assert_eq!(p.pigments.len(), n);
        assert_eq!(p.indices.len(), 6 * (n - 2), "closed agate anatomy");
        assert!(p.indices.iter().all(|&i| (i as usize) < n));
        let first = m.mesh.positions.len();
        let start = m.mesh.indices.len();
        m.mesh.positions.extend(&p.positions);
        m.mesh.normals.extend(
            p.normals
                .iter()
                .map(|n| Vec3::from_array(*n).normalize_or(Vec3::Y).to_array()),
        );
        m.mesh.colors.extend(p.pigments.iter().map(|w| {
            let w = Vec3::from_array(*w).clamp(Vec3::ZERO, Vec3::ONE);
            (w / w.element_sum().max(1.)).extend(1.).to_array()
        }));
        m.mesh.uvs.extend(std::iter::repeat_n([0.; 2], n));
        m.owners.extend(std::iter::repeat_n(owner, n));
        m.mesh
            .indices
            .extend(p.indices.iter().map(|i| first as u32 + i));
        m.parts.push(crate::species_rig::Anatomy {
            name: format!("{owner}/{}-{}", p.name, m.parts.len()),
            vertices: first..m.mesh.positions.len(),
            indices: start..m.mesh.indices.len(),
            material: 0,
        });
    }
}
#[cfg(test)]
#[test]
fn original_agate_family_keeps_distinct_native_limb_and_360_cut_stone_anatomy() {
    use crate::regional_mesh::Gaze;
    for (species, count, owners) in [
        ("agatot", 7, &[HEAD, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT][..]),
        (
            "bandrake",
            21,
            &[
                HEAD, BODY, LEFT, RIGHT, LEFT_FOOT, RIGHT_FOOT, LEFT_HIND, RIGHT_HIND,
            ][..],
        ),
        (
            "fortigard",
            22,
            &[
                HEAD, BODY, CREST, LEFT, RIGHT, LEFT_TIP, RIGHT_TIP, LEFT_FOOT, RIGHT_FOOT,
            ][..],
        ),
    ] {
        let parts: Vec<_> = AGATES
            .parts
            .iter()
            .filter(|p| p.species == species)
            .collect();
        assert_eq!(parts.len(), count);
        assert!(parts.iter().map(|p| p.positions.len()).sum::<usize>() <= 17_000);
        for p in &parts {
            assert!(p.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                p.normals
                    .iter()
                    .all(|&n| (Vec3::from_array(n).length() - 1.).abs() < 0.002)
            );
            assert!(
                p.pigments
                    .iter()
                    .all(|w| w.iter().all(|v| (0.0..=1.0).contains(v))
                        && w.iter().sum::<f32>() <= 1.00001)
            );
            assert_eq!(p.indices.len(), 6 * (p.positions.len() - 2));
            let mut edges = std::collections::BTreeMap::new();
            for tri in p.indices.chunks_exact(3) {
                for i in 0..3 {
                    let (a, b) = (tri[i], tri[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                }
            }
            assert!(edges.values().all(|&n| n == 2));
        }
        if species != "fortigard" {
            let face = parts
                .iter()
                .find(|p| p.name == "polished agate face stone")
                .unwrap();
            let center_z = if species == "bandrake" { 33. } else { 0. };
            for sign in [-1., 1.] {
                assert!(
                    face.positions
                        .iter()
                        .zip(&face.pigments)
                        .filter(|(p, w)| (p[2] - center_z) * sign > 0. && w[0] > 0.7)
                        .count()
                        > 40,
                    "the white quartz course must wrap both face directions"
                );
            }
        } else {
            let front = parts
                .iter()
                .find(|p| p.name == "cut front agate fortification shield")
                .unwrap();
            let back = parts
                .iter()
                .find(|p| p.name == "cut rear agate deep core shield")
                .unwrap();
            let dark = |p: &Part| p.pigments.iter().filter(|w| w[2] > 0.7).count();
            assert!(
                dark(back) > dark(front) * 3 / 2,
                "actual rear cut has the broader slate core"
            );
            for p in [front, back] {
                assert!(p.pigments.iter().filter(|w| w[0] > 0.7).count() > 100);
                assert!(p.pigments.iter().filter(|w| w[1] > 0.7).count() > 100);
            }
        }
        let mut m = Model::new(
            [[255; 3], [239, 132, 58], [82, 99, 123], [0; 3]],
            Gaze::for_species(species),
        );
        append(&mut m, species);
        assert_eq!(m.parts.len(), parts.len());
        assert_eq!(m.owners.len(), m.mesh.positions.len());
        for owner in owners {
            assert!(m.owners.contains(owner));
        }
        for p in &m.parts {
            assert!(
                m.owners[p.vertices.clone()]
                    .iter()
                    .all(|j| *j == m.owners[p.vertices.start])
            );
        }
    }
}

#[cfg(test)]
#[test]
fn bandrake_native_white_quartz_v_clears_face_and_wraps_rear_under_slate() {
    let parts: Vec<_> = AGATES.parts.iter().filter(|p| p.species == "bandrake").collect();
    assert_eq!(parts.len(), 21);
    let face = parts.iter().find(|p| p.name == "polished agate face stone").unwrap();
    let torso = parts.iter().find(|p| p.name == "long low agate drake torso").unwrap();
    // The V dips below the facial mouth, then rises toward either flank.
    let central_white: Vec<_> = face.positions.iter().zip(&face.pigments)
        .filter(|(p,w)| p[0].abs() < 10. && p[2] > 55. && w[0] > 0.8).collect();
    assert!(central_white.len() >= 10);
    assert!(central_white.iter().all(|(p,_)| p[1] < 40.));
    for sign in [-1., 1.] {
        assert!(face.positions.iter().zip(&face.pigments)
            .filter(|(p,w)| p[0]*sign > 20. && p[1] > 44. && w[0] > 0.8).count() > 20);
    }
    // The exposed rear mineral course is broad and continues around both
    // sides below the actual dorsal plates, not under the hidden belly.
    assert!(torso.positions.iter().zip(&torso.pigments)
        .filter(|(p,w)| p[2] < -35. && p[1] > 43. && w[0] > 0.8).count() >= 50);
    for sign in [-1., 1.] {
        assert!(torso.positions.iter().zip(&torso.pigments)
            .filter(|(p,w)| p[0]*sign > 20. && p[1] > 43. && w[0] > 0.8).count() > 20);
    }
}

#[cfg(test)]
#[test]
fn fortigard_native_pointed_shield_has_actual_slate_relief_and_one_arm_band() {
    let adult=AGATES.parts.iter().filter(|p|p.species=="fortigard").collect::<Vec<_>>();
    assert_eq!(adult.len(),22);
    assert!(adult.iter().map(|p|p.positions.len()).sum::<usize>()<=16_500);
    let rear=adult.iter().find(|p|p.name=="cut rear agate deep core shield").unwrap();
    // Old rear shield was a smooth uniform slate oval (depth range
    // under .11 per inner ring). Actual source F006 has fused raised
    // slate blocks, with clean seams incised in the original solid slab.
    for ring in [36,38,40,42] {
        let coords=&rear.positions[1+(ring-1)*64..1+ring*64];
        let zmin=coords.iter().map(|p|p[2]).fold(f32::INFINITY,f32::min);
        let zmax=coords.iter().map(|p|p[2]).fold(f32::NEG_INFINITY,f32::max);
        assert!(zmax-zmin>2.2, "actual rear crust geometry, not a decal");
    }
    for arm in adult.iter().filter(|p|p.name=="continuous striped orange mineral arm") {
        let mut bands=0;
        let mut in_white=false;
        for ring in 1..28 {
            let white=arm.pigments[1+(ring-1)*30][0]>0.7;
            if white && !in_white { bands+=1; }
            in_white=white;
        }
        assert_eq!(bands,1,"one broad native white arm stripe");
    }
}

#[cfg(test)]
#[test]
fn agatot_original_slate_crown_and_small_fractured_fists() {
    let parts: Vec<_> = AGATES.parts.iter().filter(|p| p.species == "agatot").collect();
    let stone = parts.iter().find(|p| p.name == "polished agate face stone").unwrap();
    // Original back art visibly has bright mineral chips across the navy
    // crown. Check the actual wrapped vertex material, not a texture tag.
    for sign in [-1., 1.] {
        assert!(stone.positions.iter().zip(&stone.pigments)
            .filter(|(v, w)| v[1] > 60. && sign*v[2] > 0. && w[0] > 0.5)
            .count() > 10);
    }
    let fists: Vec<_> = parts.iter().filter(|p| p.name == "little dark stone fist").collect();
    assert_eq!(fists.len(), 2);
    for fist in fists {
        assert!(fist.pigments.iter().filter(|p| p[0] > 0.25 && p[2] > 0.4).count() >= 70);
    }
}
