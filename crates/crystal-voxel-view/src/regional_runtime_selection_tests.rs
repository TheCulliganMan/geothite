//! Native selection coverage is deliberately separate from the compact
//! sculpt fixtures: the real pack can now select a different studio rig.
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::{FIGURES, ROSTER, RegionalSpeciesArt, prepare_regional_species};
use crate::species_rig::{self, Clip, Playback, SpeciesRig};
use bevy::prelude::{Mat4, Transform, Vec3};

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing all active Minnesota species"]
fn verified_pack_selects_authored_kettlurk_wave_but_retains_other_studio_figures() {
    let pack = crystal_assets::read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("verified Northstar pack path"),
    )
    .expect("verified Northstar pack");
    for token in ["kettlurk", "kindlit", "mispair", "shedstag"] {
        let index = super::slot(token).expect("active roster token");
        let id = ROSTER[index].0;
        assert!(prepare_regional_species(id, |key| pack
            .runtime_files()
            .get(key)
            .cloned()));
        let rig = species_rig::for_species(id).expect("selected live native rig");
        assert_eq!(rig.species.name(), token);
        assert!(std::ptr::eq(rig, species_rig::motion::world_rig(rig)));
        assert_eq!(
            rig.studio.is_some(),
            token != "kettlurk",
            "{id}: exact selection path"
        );
        assert!(prepare_regional_species(id, |_| panic!(
            "{id}: cached rig reread"
        )));
        if token == "kettlurk" {
            // The archive remains present and loadable, distinct from the
            // original live compact breaker, for future artist revisions.
            let archived =
                species_rig::studio::figure(token, FIGURES[index]).expect("retained studio figure");
            assert!(archived.studio.is_some());
            let art = RegionalSpeciesArt::read(token, |key| pack.runtime_files().get(key).cloned())
                .expect("original complete four-ink art");
            let sculpt = crate::regional_mesh::build(token, &art).expect("authored wave");
            let reference = super::skin(token, sculpt);
            assert_eq!(rig.neutral, reference.neutral);
            assert_eq!(rig.joint_indices, reference.joint_indices);
            assert_eq!(rig.joint_weights, reference.joint_weights);
            assert!(
                rig.anatomy
                    .iter()
                    .any(|p| p.name.contains("/interwoven current-"))
            );
            assert!(
                rig.anatomy
                    .iter()
                    .any(|p| p.name.contains("/tiny pointed spectral gaze-"))
            );
            assert_ne!(rig.neutral.positions, archived.neutral.positions);
        }
    }
}

// The studio importer reports ONE aggregate Anatomy record for a whole
// figure. Flooding that record is vacuous. Derive actual mesh components
// from the selected index stream, without joining or removing art pieces.
fn root(parent: &mut [usize], i: usize) -> usize {
    let mut j = i;
    while parent[j] != j {
        j = parent[j];
    }
    let mut k = i;
    while parent[k] != k {
        let next = parent[k];
        parent[k] = j;
        k = next;
    }
    j
}
fn union(parent: &mut [usize], a: usize, b: usize) {
    let a = root(parent, a);
    let b = root(parent, b);
    if a != b {
        parent[b] = a;
    }
}
fn components(vertices: usize, indices: &[u32]) -> Vec<Vec<usize>> {
    let mut parent = (0..vertices).collect::<Vec<_>>();
    let mut used = vec![false; vertices];
    for tri in indices.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        used[a] = true;
        used[b] = true;
        used[c] = true;
        union(&mut parent, a, b);
        union(&mut parent, a, c);
    }
    assert!(
        used.iter().all(|&v| v),
        "selected mesh has an orphaned vertex"
    );
    let mut by_root = BTreeMap::<usize, Vec<usize>>::new();
    for i in 0..vertices {
        by_root.entry(root(&mut parent, i)).or_default().push(i);
    }
    let mut parts = by_root.into_values().collect::<Vec<_>>();
    parts.sort_by_key(|p| (std::cmp::Reverse(p.len()), p[0]));
    parts
}

fn disconnected(bounds: &[(Vec3, Vec3)]) -> Vec<usize> {
    assert!(!bounds.is_empty());
    let mut seen = vec![false; bounds.len()];
    seen[0] = true;
    let mut pending = vec![0];
    while let Some(i) = pending.pop() {
        let (lo, hi) = bounds[i];
        for (j, &(a, b)) in bounds.iter().enumerate() {
            // Exactly the previous strict 1/128 seam tolerance. No species
            // exemptions and no synthetic single-part studio shortcut.
            if !seen[j] && (lo - b).max(a - hi).max_element() < 1. / 128. {
                seen[j] = true;
                pending.push(j);
            }
        }
    }
    seen.iter()
        .enumerate()
        .filter_map(|(i, &v)| (!v).then_some(i))
        .collect()
}

#[test]
fn selected_studio_attachment_scan_preserves_component_boundaries() {
    let parts = components(6, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(parts, vec![vec![0, 1, 2], vec![3, 4, 5]]);
    let a = (Vec3::ZERO, Vec3::ONE);
    let b = (Vec3::new(1. + 1. / 128., 0., 0.), Vec3::new(2., 1., 1.));
    assert_eq!(disconnected(&[a, b]), vec![1]);
    let c = (Vec3::new(1. + 1. / 256., 0., 0.), Vec3::new(2., 1., 1.));
    assert!(disconnected(&[a, c]).is_empty());
}

#[test]
#[ignore = "requires CRYSTAL_RENDER_TEST_PACK containing all active Minnesota species"]
fn all_225_selected_runtime_models_pass_real_index_component_motion_audit() {
    let pack = crystal_assets::read_verified_compiled_game_pack(
        std::env::var_os("CRYSTAL_RENDER_TEST_PACK").expect("verified Northstar pack path"),
    )
    .expect("verified Northstar pack");
    let mut studio = 0;
    let mut compact = 0;
    let mut frames = 0;
    let mut shapes = HashMap::new();
    let mut failures = Vec::new();
    for &(id, token) in ROSTER {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            assert!(
                pack.data().pokemon.contains_key(id),
                "{id}: missing active species"
            );
            assert!(
                prepare_regional_species(id, |key| pack.runtime_files().get(key).cloned()),
                "{id}"
            );
            let rig: &SpeciesRig = species_rig::for_species(id).expect("selected live rig");
            assert_eq!(rig.species.name(), token);
            assert!(std::ptr::eq(rig, species_rig::motion::world_rig(rig)));
            if rig.studio.is_some() {
                studio += 1;
            } else {
                compact += 1;
            }
            if rig.studio.is_some() != (token != "kettlurk") {
                failures.push(format!("{id}: wrong selected native path"));
            }
            let mesh = &rig.neutral;
            let n = mesh.positions.len();
            assert!(
                (1..=20_000).contains(&n) && (3..=120_000).contains(&mesh.indices.len()),
                "{id}: native budget"
            );
            assert!(
                mesh.indices.len().is_multiple_of(3)
                    && mesh.indices.iter().all(|&i| (i as usize) < n),
                "{id}: index coverage"
            );
            assert_eq!(mesh.normals.len(), n, "{id}");
            assert_eq!(mesh.colors.len(), n, "{id}");
            assert_eq!(mesh.uvs.len(), n, "{id}");
            assert_eq!(rig.joint_indices.len(), n, "{id}");
            assert_eq!(rig.joint_weights.len(), n, "{id}");
            assert!(
                mesh.positions.iter().flatten().all(|v| v.is_finite()),
                "{id}"
            );
            assert!(
                mesh.normals
                    .iter()
                    .all(|n| Vec3::from_array(*n).is_normalized()),
                "{id}"
            );
            assert!(
                rig.joint_weights
                    .iter()
                    .all(|w| w.iter().all(|&v| (0.0..=1.0).contains(&v))
                        && (w.iter().sum::<f32>() - 1.).abs() < 0.0001),
                "{id}: skin weights"
            );
            assert!(
                rig.joint_indices
                    .iter()
                    .flatten()
                    .all(|&j| (j as usize) < rig.joints.len()),
                "{id}: skin joints"
            );
            let mut hasher = DefaultHasher::new();
            for point in &mesh.positions {
                point.map(f32::to_bits).hash(&mut hasher);
            }
            if let Some(other) = shapes.insert(hasher.finish(), token) {
                failures.push(format!("{id}: duplicate geometry {other}"));
            }
            let parts = components(n, &mesh.indices);
            let neutral_bounds = parts
                .iter()
                .map(|part| {
                    species_rig::point_bounds(
                        part.iter().map(|&i| Vec3::from_array(mesh.positions[i])),
                    )
                })
                .collect::<Vec<_>>();
            let neutral_detached = disconnected(&neutral_bounds);
            let mut pose = vec![Transform::IDENTITY; rig.joints.len()];
            let mut matrices = vec![Mat4::IDENTITY; rig.joints.len()];
            let mut failed_frames = 0;
            let mut details = Vec::new();
            let mut observe = |pose: &[Transform], label: &str, frame: usize| {
                frames += 1;
                rig.skin_matrices_into(pose, &mut matrices)
                    .expect("selected native skin matrices");
                let bounds = parts
                    .iter()
                    .map(|part| {
                        species_rig::point_bounds(
                            part.iter().map(|&i| rig.skin_point(i, &matrices)),
                        )
                    })
                    .collect::<Vec<_>>();
                let finite = bounds
                    .iter()
                    .all(|(lo, hi)| lo.is_finite() && hi.is_finite());
                let detached = disconnected(&bounds);
                if !finite || !detached.is_empty() {
                    failed_frames += 1;
                    if details.len() < 8 {
                        details.push(format!(
                            "{label} {frame}: finite {finite}, detached indexed components {:?}",
                            &detached[..detached.len().min(8)]
                        ));
                    }
                }
            };
            for step in 0..8 {
                let t = step as f32 / 8.;
                let seconds = t * rig.clip(Clip::Idle).duration;
                let phase = TAU * (t + 0.22);
                rig.sample_locomotion(seconds, phase, 1., &mut pose);
                observe(&pose, "travel", step);
                if super::aquatic(token) {
                    rig.sample_swimming(seconds, phase, 1., &mut pose);
                    observe(&pose, "swim", step);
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
                    .expect("selected native cue");
                observe(&pose, "battle", i);
            }
            if !neutral_detached.is_empty() || failed_frames > 0 {
                failures.push(format!("{id}: {} indexed components, {} neutral disjoint components, {failed_frames} failed motion frames; {}",parts.len(),neutral_detached.len(),details.join("; ")));
            }
        }));
        if let Err(error) = outcome {
            let reason = error
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| error.downcast_ref::<&str>().map(|v| (*v).to_owned()))
                .unwrap_or_else(|| "non-text native validation failure".to_owned());
            failures.push(format!("{id}: {reason}"));
        }
    }
    eprintln!(
        "selected runtime audit: {studio} studio, {compact} compact, {frames} actual indexed-component sampled frames; {} failures",
        failures.len()
    );
    assert!(
        failures.is_empty(),
        "selected runtime failures (not compact fixture claims):\n{}",
        failures.join("\n")
    );
    assert_eq!(
        studio, 224,
        "exactly the other active models use the new native studio path"
    );
    assert_eq!(
        compact, 1,
        "only Kettlurk retains its authored native compact breaker"
    );
    assert_eq!(
        shapes.len(),
        225,
        "all active selected native geometries must be distinct"
    );
}
