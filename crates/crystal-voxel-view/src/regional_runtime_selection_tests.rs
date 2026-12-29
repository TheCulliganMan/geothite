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

// Mispair is explicitly two separately complete floating mittens: the
// authored source prompt requires a transparent gap, with no joined torso.
// Neutral membership is fixed for the whole audit, never rediscovered per
// frame (which could conceal a broken cuff, thumb, or ornament).
fn mispair_islands(bounds: &[(Vec3, Vec3)]) -> Option<[Vec<usize>; 2]> {
    let other = disconnected(bounds);
    let first: Vec<_> = (0..bounds.len()).filter(|i| !other.contains(i)).collect();
    let counts = [first.len(), other.len()];
    if counts != [47, 56] && counts != [56, 47] {
        return None;
    }
    let second_bounds: Vec<_> = other.iter().map(|&i| bounds[i]).collect();
    if !disconnected(&second_bounds).is_empty() {
        return None;
    }
    Some([first, other])
}

fn mispair_frame(
    bounds: &[(Vec3, Vec3)],
    parts: &[Vec<usize>],
    islands: &[Vec<usize>; 2],
    point: impl Fn(usize) -> Vec3,
    standing_height: f32,
) -> Result<(), String> {
    let mut extents = Vec::new();
    let mut members = Vec::new();
    for island in islands {
        let local: Vec<_> = island.iter().map(|&i| bounds[i]).collect();
        let detached = disconnected(&local);
        if !detached.is_empty() {
            return Err(format!("mitten detached indexed components {:?}", detached.iter().map(|&i| island[i]).collect::<Vec<_>>()));
        }
        extents.push(species_rig::point_bounds(local.iter().flat_map(|&(lo, hi)| [lo, hi])));
        members.push(island.iter().flat_map(|&i| parts[i].iter().copied()).collect::<Vec<_>>());
    }
    // Real source motion has separately floating mittens, with their centers
    // crossing during attack. Keep both complete and within the authored
    // travel/cue envelope without falsely forbidding crossed projection.
    let center = |(lo, hi): (Vec3, Vec3)| (lo + hi) * 0.5;
    let span = (center(extents[0]) - center(extents[1])).length() / standing_height;
    let gap = (extents[0].0 - extents[1].1)
        .max(extents[1].0 - extents[0].1)
        .max_element() / standing_height;
    if !(0.55..=1.05).contains(&span) || gap > 0.18 {
        return Err(format!("mitten pair left authored spacing: center {span}, projected gap {gap}"));
    }
    // AABB overlap is not physical contact in a crossing pose. Check the
    // actual selected indexed vertices using spatial buckets, not the AABB
    // alone. The two mittens must retain real visible air between their
    // surfaces; no hidden connection or touching-vertex shortcut.
    let seam = standing_height / 128.;
    let cell = |p: Vec3| (p / seam).floor().as_ivec3();
    let mut buckets = HashMap::<_, Vec<Vec3>>::new();
    for &v in &members[1] {
        let p = point(v);
        buckets.entry(cell(p)).or_default().push(p);
    }
    for &v in &members[0] {
        let p = point(v);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let near = cell(p) + bevy::prelude::IVec3::new(x, y, z);
                    if buckets.get(&near).is_some_and(|points| points.iter().any(|q| q.distance_squared(p) < seam * seam)) {
                        return Err("mitten surfaces lost their authored transparent gap".into());
                    }
                }
            }
        }
    }
    Ok(())
}
#[test]
fn two_mitten_rule_keeps_each_authored_island_strict_and_disallows_extra_detachment() {
    let points: Vec<_> = (0..103)
        .map(|i| if i < 47 {
            Vec3::new(-0.72 + 0.67 * i as f32 / 46., 0.5, 0.)
        } else {
            Vec3::new(0.035 + 0.685 * (i - 47) as f32 / 55., 0.5, 0.)
        }).collect();
    let bounds: Vec<_> = points.iter().map(|&p| (p - Vec3::splat(0.01), p + Vec3::splat(0.01))).collect();
    let parts: Vec<_> = (0..103).map(|i| vec![i]).collect();
    let islands = mispair_islands(&bounds).expect("two explicitly separate intact mittens");
    assert_eq!(islands.each_ref().map(Vec::len), [47, 56]);
    assert!(mispair_frame(&bounds, &parts, &islands, |i| points[i], 1.).is_ok());
    let mut broken = bounds.clone();
    broken[2] = (Vec3::splat(1.8), Vec3::splat(1.9));
    assert!(mispair_frame(&broken, &parts, &islands, |i| points[i], 1.).is_err());
    assert!(mispair_islands(&broken).is_none());
    let mut too_far = bounds.clone();
    for i in 47..103 {
        too_far[i].0.x += 0.30;
        too_far[i].1.x += 0.30;
    }
    assert!(mispair_frame(&too_far, &parts, &islands, |i| points[i], 1.).is_err());
    assert!(mispair_frame(&bounds, &parts, &islands, |i| if i == 47 { points[46] } else { points[i] }, 1.).is_err());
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
            let standing_height = rig.neutral_bounds.1.y - rig.neutral_bounds.0.y;
            let mitten_islands = if token == "mispair" {
                let islands = mispair_islands(&neutral_bounds).expect("exactly the original two complete mitten islands (47 and 56 components)");
                mispair_frame(&neutral_bounds, &parts, &islands, |i| Vec3::from_array(mesh.positions[i]), standing_height)
                    .expect("authored neutral mitten spacing and individual attachment");
                Some(islands)
            } else {
                None
            };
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
                let mitten_failure = mitten_islands.as_ref().and_then(|islands| {
                    mispair_frame(&bounds, &parts, islands, |i| rig.skin_point(i, &matrices), standing_height).err()
                });
                let bad_attachment = if mitten_islands.is_some() { mitten_failure.is_some() } else { !detached.is_empty() };
                if !finite || bad_attachment {
                    failed_frames += 1;
                    if details.len() < 8 {
                        details.push(format!(
                            "{label} {frame}: finite {finite}, detached indexed components {:?}; individual mitten failure {mitten_failure:?}",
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
            if (mitten_islands.is_none() && !neutral_detached.is_empty()) || failed_frames > 0 {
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
